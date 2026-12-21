//! The selectors of the CSS of a book, and the elements that they match.
//!
//! A selector is a chain of compound selectors joined by combinators: the descendant
//! (` `), the child (`>`), the next sibling (`+`), and a later sibling (`~`). A compound
//! selector holds a tag or `*`, an ID, classes, attribute tests (`[a]`, `=`, `~=`, `|=`,
//! `^=`, `$=`, `*=`, with the flag ` i`), and the pseudo-classes `:first-child`,
//! `:nth-child()`, `:first-of-type`, `:nth-of-type()`, `:root`, `:link`, and `:not()` of
//! simple selectors. The namespace prefix of an attribute (`epub|type`) matches the prefix
//! of the attribute in the file (`epub:type`).
//!
//! The reader reads a chapter from its start to its end, so it cannot know what comes
//! after an element: a selector with a pseudo-class that looks ahead (`:last-child`,
//! `:only-child`, `:empty`) or with any other pseudo-class or a pseudo-element
//! (`::first-letter`) is skipped. [`parse_with_pseudo`] reads a selector that ends with
//! `::before` or `::after`.
//!
//! A book controls its style sheets, so the matching is bounded (`docs/security.md`): an
//! element keeps at most [`MAX_SIBLINGS`] earlier siblings for `~`, and the caller counts
//! each compound selector that a match tests.

use std::collections::VecDeque;

/// The most earlier siblings of an element that a match of `+` and `~` sees.
pub const MAX_SIBLINGS: usize = 32;

/// The longest selector, in compound selectors. A longer selector is skipped.
const MAX_COMPOUNDS: usize = 32;

/// The nodes that an [`Ancestry`] keeps for the next elements, so an element that starts
/// takes the memory of one that ended.
const MAX_SPARE: usize = 64;

/// Copies `text` into `to`, in the memory that `to` has.
fn copy_into(to: &mut String, text: &str) {
    to.clear();
    to.push_str(text);
}

/// The counters of the ancestor filter of an [`Ancestry`].
const FILTER_SIZE: usize = 4096;

/// The key of a tag (`kind` `t`), an ID (`#`), a class (`.`), or an attribute name (`[`)
/// in the ancestor filter: the FNV-1a hash of the kind and the text.
fn filter_key(kind: u8, text: &str) -> u32 {
    let mut hash = ryn_hash::Fnv1a32::new();
    hash.write(&[kind]);
    hash.write(text.as_bytes());
    hash.finish()
}

/// The counter of `key` in the ancestor filter.
fn filter_slot(key: u32) -> usize {
    key as usize % FILTER_SIZE
}

/// One element, as the selectors see it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Element {
    pub tag: String,
    pub id: Option<String>,
    /// Sorted, without duplicates.
    pub classes: Vec<String>,
    /// The attributes, with their names in lower case.
    pub attrs: Vec<(String, String)>,
    /// The place among the element siblings, from 1.
    pub index: u32,
    /// The place among the element siblings of the same tag, from 1.
    pub type_index: u32,
}

impl Element {
    /// The names of the attributes of the element, in lower case.
    pub fn attribute_names(&self) -> impl Iterator<Item = &str> {
        self.attrs.iter().map(|(n, _)| n.as_str())
    }

    fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }

    /// The keys of the element in the ancestor filter: its tag, its ID, its classes, and
    /// the names of its attributes.
    fn filter_keys(&self) -> impl Iterator<Item = u32> + '_ {
        std::iter::once(filter_key(b't', &self.tag))
            .chain(self.id.iter().map(|id| filter_key(b'#', id)))
            .chain(self.classes.iter().map(|c| filter_key(b'.', c)))
            .chain(self.attrs.iter().map(|(n, _)| filter_key(b'[', n)))
    }
}

#[derive(Debug, Default)]
struct Node {
    element: Element,
    /// The last children that ended, at most [`MAX_SIBLINGS`].
    children: VecDeque<Element>,
    /// The children that started so far, and of each tag (if the selectors test the
    /// tags of siblings: [`Ancestry::keep_types`]). An element has few tags of children,
    /// so a list is faster than a map.
    count: u32,
    tags: Vec<(String, u32)>,
    /// Where the keys of the element start in [`Ancestry::keys`].
    keys_at: usize,
}

/// The open elements of a chapter, from the outermost, with the earlier siblings of each.
/// The first node is the document, which is no element.
#[derive(Debug)]
pub struct Ancestry {
    nodes: Vec<Node>,
    /// The earlier siblings that each element keeps: at most [`MAX_SIBLINGS`].
    siblings: usize,
    /// The elements count their children of each tag (`:nth-of-type()`).
    types: bool,
    /// The keys of the open elements in the ancestor filter, the outermost first: an
    /// element that ends takes its keys out without finding them again.
    keys: Vec<u32>,
    /// Nodes of elements that ended, for the next elements: at most [`MAX_SPARE`].
    spare: Vec<Node>,
    /// A counting filter of the keys of the open elements ([`Element::filter_keys`]): a
    /// counter that is 0 means that no open element has a key of that counter. A counter
    /// that reaches 255 stays at 255, so the filter never misses a key.
    filter: Vec<u8>,
}

impl Default for Ancestry {
    fn default() -> Ancestry {
        Ancestry {
            nodes: vec![Node::default()],
            siblings: MAX_SIBLINGS,
            types: true,
            keys: Vec::new(),
            spare: Vec::new(),
            filter: vec![0; FILTER_SIZE],
        }
    }
}

impl Ancestry {
    /// Keeps `count` earlier siblings of each element from now on, at most
    /// [`MAX_SIBLINGS`]: the siblings that the selectors of a sheet can test
    /// ([`Selector::siblings`]).
    pub fn keep_siblings(&mut self, count: usize) {
        self.siblings = count.min(MAX_SIBLINGS);
    }

    /// Counts the children of each tag from now on if `types` is true: the selectors of a
    /// sheet test the place of an element among the siblings of its tag
    /// ([`Selector::tests_types`]).
    pub fn keep_types(&mut self, types: bool) {
        self.types = types;
    }

    /// An element starts inside the innermost open element.
    pub fn open(&mut self, tag: &str, attrs: &[(&str, String)]) {
        self.open_with(tag, attrs, |_| true);
    }

    /// An element starts inside the innermost open element. It keeps its ID, its classes,
    /// and the attributes whose name (in lower case) `keep` takes: the attributes that
    /// the selectors of a sheet test.
    pub fn open_with(&mut self, tag: &str, attrs: &[(&str, String)], keep: impl Fn(&str) -> bool) {
        let parent = self.nodes.last_mut().expect("the document node stays");
        parent.count = parent.count.saturating_add(1);
        let type_index = if !self.types {
            0
        } else if let Some((_, of_tag)) = parent.tags.iter_mut().find(|(t, _)| t == tag) {
            *of_tag = of_tag.saturating_add(1);
            *of_tag
        } else {
            parent.tags.push((tag.to_owned(), 1));
            1
        };
        let index = parent.count;
        let keys_at = self.keys.len();
        let mut node = self.spare.pop().unwrap_or_default();
        node.keys_at = keys_at;
        let element = &mut node.element;
        copy_into(&mut element.tag, tag);
        element.id = None;
        element.index = index;
        element.type_index = type_index;
        let mut classes = 0;
        let mut kept = 0;
        for (name, value) in attrs {
            if name.eq_ignore_ascii_case("class") {
                for class in value.split_whitespace() {
                    match element.classes.get_mut(classes) {
                        Some(to) => copy_into(to, class),
                        None => element.classes.push(class.to_owned()),
                    }
                    classes += 1;
                }
            } else if name.eq_ignore_ascii_case("id") {
                element.id = Some(value.trim().to_owned()).filter(|v| !v.is_empty());
            }
            // Most names are in lower case already: no copy for a name that goes.
            let lower;
            let name: &str = if name.bytes().any(|b| b.is_ascii_uppercase()) {
                lower = name.to_ascii_lowercase();
                &lower
            } else {
                name
            };
            if keep(name) {
                match element.attrs.get_mut(kept) {
                    Some((to_name, to_value)) => {
                        copy_into(to_name, name);
                        copy_into(to_value, value);
                    }
                    None => element.attrs.push((name.to_owned(), value.clone())),
                }
                kept += 1;
            }
        }
        element.classes.truncate(classes);
        element.attrs.truncate(kept);
        element.classes.sort_unstable();
        element.classes.dedup();
        self.keys.extend(element.filter_keys());
        for &key in &self.keys[keys_at..] {
            let counter = &mut self.filter[filter_slot(key)];
            *counter = counter.saturating_add(1);
        }
        self.nodes.push(node);
    }

    /// False if no open element can have each of `keys` ([`Selector::ancestor_keys`]): then
    /// a selector with these keys does not match. True does not mean that it matches.
    pub fn may_have(&self, keys: &[u32]) -> bool {
        keys.iter().all(|&key| self.filter[filter_slot(key)] > 0)
    }

    /// The innermost open element ends.
    pub fn close(&mut self) {
        if self.nodes.len() <= 1 {
            return;
        }
        let mut node = self.nodes.pop().expect("more than the document node");
        for &key in &self.keys[node.keys_at..] {
            let counter = &mut self.filter[filter_slot(key)];
            if *counter < u8::MAX {
                *counter = counter.saturating_sub(1);
            }
        }
        self.keys.truncate(node.keys_at);
        let parent = self.nodes.last_mut().expect("the document node stays");
        if self.siblings > 0 {
            // The element becomes the last sibling; the node keeps the memory of the
            // sibling that the parent no longer keeps.
            let mut gone = None;
            while parent.children.len() >= self.siblings {
                gone = parent.children.pop_front();
            }
            let element = std::mem::replace(&mut node.element, gone.unwrap_or_default());
            parent.children.push_back(element);
        }
        if self.spare.len() < MAX_SPARE {
            node.children.clear();
            node.tags.clear();
            node.count = 0;
            self.spare.push(node);
        }
    }

    /// The innermost open element.
    pub fn current(&self) -> Option<&Element> {
        (self.nodes.len() > 1).then(|| &self.nodes[self.nodes.len() - 1].element)
    }

    fn element(&self, at: Place) -> &Element {
        match at.sibling {
            None => &self.nodes[at.level].element,
            Some(k) => &self.nodes[at.level - 1].children[k],
        }
    }

    fn parent(&self, at: Place) -> Option<Place> {
        (at.level > 1).then_some(Place {
            level: at.level - 1,
            sibling: None,
        })
    }

    fn previous(&self, at: Place) -> Option<Place> {
        let siblings = &self.nodes[at.level - 1].children;
        let k = match at.sibling {
            None => siblings.len().checked_sub(1)?,
            Some(k) => k.checked_sub(1)?,
        };
        Some(Place {
            level: at.level,
            sibling: Some(k),
        })
    }
}

/// An element of an [`Ancestry`]: an open element at `level`, or its earlier sibling `k`.
#[derive(Debug, Clone, Copy)]
struct Place {
    level: usize,
    sibling: Option<usize>,
}

#[derive(Debug, Clone, PartialEq)]
enum Test {
    Exists,
    Equals(String),
    Word(String),
    Dash(String),
    Prefix(String),
    Suffix(String),
    Contains(String),
}

#[derive(Debug, Clone, PartialEq)]
struct Attr {
    name: String,
    test: Test,
    caseless: bool,
}

impl Attr {
    fn matches(&self, element: &Element) -> bool {
        let Some(value) = element.attr(&self.name) else {
            return false;
        };
        let wanted = match &self.test {
            Test::Exists => return true,
            Test::Equals(w)
            | Test::Word(w)
            | Test::Dash(w)
            | Test::Prefix(w)
            | Test::Suffix(w)
            | Test::Contains(w) => w,
        };
        // A test without the flag ` i` compares the text as it is, without a copy.
        let lower;
        let (value, wanted): (&str, &str) = if self.caseless {
            lower = (value.to_lowercase(), wanted.to_lowercase());
            (&lower.0, &lower.1)
        } else {
            (value, wanted)
        };
        match &self.test {
            Test::Exists => true,
            Test::Equals(_) => value == wanted,
            Test::Word(_) => !wanted.is_empty() && value.split_whitespace().any(|w| w == wanted),
            Test::Dash(_) => {
                value == wanted
                    || value
                        .strip_prefix(wanted)
                        .is_some_and(|rest| rest.starts_with('-'))
            }
            Test::Prefix(_) => !wanted.is_empty() && value.starts_with(wanted),
            Test::Suffix(_) => !wanted.is_empty() && value.ends_with(wanted),
            Test::Contains(_) => !wanted.is_empty() && value.contains(wanted),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Pseudo {
    /// `:nth-child(an+b)`; `:first-child` is `(0, 1)`.
    Nth(i32, i32),
    NthOfType(i32, i32),
    Root,
    Not(Box<Compound>),
}

/// True if `index` is `a * n + b` for some n ≥ 0.
fn nth(a: i32, b: i32, index: u32) -> bool {
    let index = index as i64;
    let (a, b) = (a as i64, b as i64);
    if a == 0 {
        return index == b;
    }
    let n = index - b;
    n % a == 0 && n / a >= 0
}

/// A compound selector: a tag or `*`, an ID, classes, attribute tests, and pseudo-classes.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Compound {
    pub tag: Option<String>,
    pub id: Option<String>,
    pub classes: Vec<String>,
    attrs: Vec<Attr>,
    pseudos: Vec<Pseudo>,
}

impl Compound {
    /// The name of the first attribute that the compound tests: an element without it
    /// does not match.
    pub fn first_attribute(&self) -> Option<&str> {
        self.attrs.first().map(|a| a.name.as_str())
    }

    /// True if the compound has nothing but a tag and classes.
    pub fn is_plain(&self) -> bool {
        self.id.is_none() && self.attrs.is_empty() && self.pseudos.is_empty()
    }

    fn matches(&self, element: &Element, root: bool) -> bool {
        self.tag.as_deref().is_none_or(|t| t == element.tag)
            && self
                .id
                .as_deref()
                .is_none_or(|id| element.id.as_deref() == Some(id))
            && self
                .classes
                .iter()
                .all(|c| element.classes.binary_search(c).is_ok())
            && self.attrs.iter().all(|a| a.matches(element))
            && self.pseudos.iter().all(|p| match p {
                Pseudo::Nth(a, b) => nth(*a, *b, element.index),
                Pseudo::NthOfType(a, b) => nth(*a, *b, element.type_index),
                Pseudo::Root => root,
                Pseudo::Not(inner) => !inner.matches(element, root),
            })
    }

    /// The IDs, the classes with the attributes and pseudo-classes, and the tags.
    fn specificity(&self) -> (usize, usize, usize) {
        let mut out = (
            usize::from(self.id.is_some()),
            self.classes.len() + self.attrs.len(),
            usize::from(self.tag.is_some()),
        );
        for pseudo in &self.pseudos {
            match pseudo {
                Pseudo::Not(inner) => {
                    let (a, b, c) = inner.specificity();
                    out = (out.0 + a, out.1 + b, out.2 + c);
                }
                _ => out.1 += 1,
            }
        }
        out
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Combinator {
    Descendant,
    Child,
    Next,
    Later,
}

/// A selector: compound selectors joined by combinators.
#[derive(Debug, Clone, PartialEq)]
pub struct Selector {
    /// The compound of the element itself.
    pub last: Compound,
    /// The compounds to the left of `last`, the nearest first, each with the combinator
    /// that joins it to the compound on its right.
    rest: Vec<(Combinator, Compound)>,
}

impl Selector {
    /// True if the selector is one compound of a tag and classes.
    pub fn is_plain(&self) -> bool {
        self.rest.is_empty() && self.last.is_plain()
    }

    /// The keys of the compounds that must be ancestors of the element
    /// ([`Ancestry::may_have`]): each compound on the left of a descendant or a child
    /// combinator. Its tag, its ID, its classes, and the names of its attributes.
    pub fn ancestor_keys(&self) -> Vec<u32> {
        let mut out = Vec::new();
        for (combinator, compound) in &self.rest {
            if matches!(combinator, Combinator::Descendant | Combinator::Child) {
                out.extend(compound.tag.iter().map(|t| filter_key(b't', t)));
                out.extend(compound.id.iter().map(|id| filter_key(b'#', id)));
                out.extend(compound.classes.iter().map(|c| filter_key(b'.', c)));
                out.extend(compound.attrs.iter().map(|a| filter_key(b'[', &a.name)));
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    /// True if a compound of the selector tests the place of an element among the
    /// siblings of its tag (`:first-of-type`, `:nth-of-type()`).
    pub fn tests_types(&self) -> bool {
        fn of(compound: &Compound) -> bool {
            compound.pseudos.iter().any(|pseudo| match pseudo {
                Pseudo::NthOfType(..) => true,
                Pseudo::Not(inner) => of(inner),
                _ => false,
            })
        }
        of(&self.last) || self.rest.iter().any(|(_, compound)| of(compound))
    }

    /// The earlier siblings that a match can test: [`MAX_SIBLINGS`] for `~`, else the
    /// longest chain of `+`.
    pub fn siblings(&self) -> usize {
        let mut most = 0;
        let mut run = 0;
        for (combinator, _) in &self.rest {
            match combinator {
                Combinator::Later => return MAX_SIBLINGS,
                Combinator::Next => {
                    run += 1;
                    most = most.max(run);
                }
                _ => run = 0,
            }
        }
        most
    }

    /// The names of the attributes that the selector tests, in lower case.
    pub fn attribute_names(&self) -> Vec<String> {
        fn of(compound: &Compound, out: &mut Vec<String>) {
            out.extend(compound.attrs.iter().map(|a| a.name.clone()));
            for pseudo in &compound.pseudos {
                if let Pseudo::Not(inner) = pseudo {
                    of(inner, out);
                }
            }
        }
        let mut out = Vec::new();
        of(&self.last, &mut out);
        for (_, compound) in &self.rest {
            of(compound, &mut out);
        }
        out
    }

    /// The specificity as one number: IDs, then classes, then tags.
    pub fn specificity(&self) -> usize {
        let (mut a, mut b, mut c) = self.last.specificity();
        for (_, compound) in &self.rest {
            let (x, y, z) = compound.specificity();
            a += x;
            b += y;
            c += z;
        }
        a.min(99) * 10_000 + b.min(99) * 100 + c.min(99)
    }

    /// True if the selector matches the innermost open element of `ancestry`. Each
    /// compound that the match tests adds 1 to `work`; at `limit`, the match fails.
    pub fn matches(&self, ancestry: &Ancestry, work: &mut usize, limit: usize) -> bool {
        let level = ancestry.nodes.len() - 1;
        if level == 0 {
            return false;
        }
        let at = Place {
            level,
            sibling: None,
        };
        self.matches_at(ancestry, at, 0, work, limit)
    }

    fn test(
        compound: &Compound,
        ancestry: &Ancestry,
        at: Place,
        work: &mut usize,
        limit: usize,
    ) -> Option<bool> {
        if *work >= limit {
            return None;
        }
        *work += 1;
        let root = at.level == 1 && at.sibling.is_none();
        Some(compound.matches(ancestry.element(at), root))
    }

    /// True if the compound `last` (for `step` 0) or `rest[step - 1]` matches at `at`, and
    /// the compounds to its left match from there.
    fn matches_at(
        &self,
        ancestry: &Ancestry,
        at: Place,
        step: usize,
        work: &mut usize,
        limit: usize,
    ) -> bool {
        let compound = if step == 0 {
            &self.last
        } else {
            &self.rest[step - 1].1
        };
        if Self::test(compound, ancestry, at, work, limit) != Some(true) {
            return false;
        }
        let Some((combinator, _)) = self.rest.get(step) else {
            return true;
        };
        match combinator {
            Combinator::Child => ancestry
                .parent(at)
                .is_some_and(|p| self.matches_at(ancestry, p, step + 1, work, limit)),
            Combinator::Next => ancestry
                .previous(at)
                .is_some_and(|p| self.matches_at(ancestry, p, step + 1, work, limit)),
            Combinator::Descendant => {
                let mut next = ancestry.parent(at);
                while let Some(p) = next {
                    if *work >= limit {
                        return false;
                    }
                    if self.matches_at(ancestry, p, step + 1, work, limit) {
                        return true;
                    }
                    next = ancestry.parent(p);
                }
                false
            }
            Combinator::Later => {
                let mut next = ancestry.previous(at);
                while let Some(p) = next {
                    if *work >= limit {
                        return false;
                    }
                    if self.matches_at(ancestry, p, step + 1, work, limit) {
                        return true;
                    }
                    next = ancestry.previous(p);
                }
                false
            }
        }
    }
}

/// A reader of the text of a selector.
struct Reader<'a> {
    chars: std::iter::Peekable<std::str::Chars<'a>>,
}

impl Reader<'_> {
    fn peek(&mut self) -> Option<char> {
        self.chars.peek().copied()
    }

    fn eat(&mut self, c: char) -> bool {
        if self.peek() == Some(c) {
            self.chars.next();
            true
        } else {
            false
        }
    }

    fn skip_space(&mut self) -> bool {
        let mut any = false;
        while self.peek().is_some_and(char::is_whitespace) {
            self.chars.next();
            any = true;
        }
        any
    }

    /// A name: letters, digits, `-`, `_`, other characters than ASCII, and escapes.
    fn name(&mut self) -> Option<String> {
        let mut out = String::new();
        while let Some(c) = self.peek() {
            if c == '\\' {
                self.chars.next();
                out.push(self.chars.next()?);
            } else if c.is_alphanumeric() || c == '-' || c == '_' || !c.is_ascii() {
                out.push(c);
                self.chars.next();
            } else {
                break;
            }
        }
        (!out.is_empty()).then_some(out)
    }

    fn quoted_or_name(&mut self) -> Option<String> {
        let quote = self.peek()?;
        if quote != '"' && quote != '\'' {
            return self.name();
        }
        self.chars.next();
        let mut out = String::new();
        loop {
            match self.chars.next()? {
                '\\' => out.push(self.chars.next()?),
                c if c == quote => return Some(out),
                c => out.push(c),
            }
        }
    }

    /// The inside of `[...]`, after the `[`.
    fn attr(&mut self) -> Option<Attr> {
        self.skip_space();
        let mut name = if self.eat('*') {
            String::new()
        } else {
            self.name()?
        };
        // A namespace prefix: `epub|type`. `|=` is an operator, not a prefix.
        if self.peek() == Some('|') {
            let mut ahead = self.chars.clone();
            ahead.next();
            if ahead.peek() != Some(&'=') {
                self.chars.next();
                let local = self.name()?;
                name = if name.is_empty() {
                    local
                } else {
                    format!("{name}:{local}")
                };
            }
        }
        let name = name.to_ascii_lowercase();
        self.skip_space();
        if self.eat(']') {
            return Some(Attr {
                name,
                test: Test::Exists,
                caseless: false,
            });
        }
        let op = self.chars.next()?;
        if op != '=' && !self.eat('=') {
            return None;
        }
        self.skip_space();
        let value = self.quoted_or_name()?;
        self.skip_space();
        // The flag ` i` (no case) or ` s` (the case of the file).
        let caseless = matches!(self.peek(), Some('i' | 'I'));
        if matches!(self.peek(), Some('i' | 'I' | 's' | 'S')) {
            self.chars.next();
            self.skip_space();
        }
        if !self.eat(']') {
            return None;
        }
        let test = match op {
            '=' => Test::Equals(value),
            '~' => Test::Word(value),
            '|' => Test::Dash(value),
            '^' => Test::Prefix(value),
            '$' => Test::Suffix(value),
            '*' => Test::Contains(value),
            _ => return None,
        };
        Some(Attr {
            name,
            test,
            caseless,
        })
    }

    /// The argument of `:nth-child()`, up to the `)`.
    fn nth(&mut self) -> Option<(i32, i32)> {
        let mut text = String::new();
        loop {
            match self.chars.next()? {
                ')' => break,
                c => text.push(c),
            }
        }
        let text: String = text
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
            .to_ascii_lowercase();
        match text.as_str() {
            "odd" => return Some((2, 1)),
            "even" => return Some((2, 0)),
            _ => {}
        }
        let number = |s: &str| -> Option<i32> {
            match s {
                "" | "+" => Some(1),
                "-" => Some(-1),
                _ => s.parse().ok(),
            }
        };
        match text.split_once('n') {
            Some((a, b)) => Some((number(a)?, if b.is_empty() { 0 } else { b.parse().ok()? })),
            None => Some((0, text.parse().ok()?)),
        }
    }

    /// A compound selector, if one starts here.
    fn compound(&mut self, nested: bool) -> Option<Compound> {
        let mut out = Compound::default();
        let mut any = false;
        if self.eat('*') {
            any = true;
        } else if let Some(name) = self.name() {
            out.tag = Some(name.to_ascii_lowercase());
            any = true;
        }
        // A namespace prefix of a tag: `svg|image`, `*|p`.
        if self.peek() == Some('|') {
            self.chars.next();
            out.tag = if self.eat('*') {
                None
            } else {
                Some(self.name()?.to_ascii_lowercase())
            };
        }
        loop {
            match self.peek() {
                Some('.') => {
                    self.chars.next();
                    out.classes.push(self.name()?);
                }
                Some('#') => {
                    self.chars.next();
                    let id = self.name()?;
                    if out.id.as_ref().is_some_and(|other| *other != id) {
                        // Two IDs never match one element.
                        out.attrs.push(Attr {
                            name: String::new(),
                            test: Test::Exists,
                            caseless: false,
                        });
                    }
                    out.id = Some(id);
                }
                Some('[') => {
                    self.chars.next();
                    out.attrs.push(self.attr()?);
                }
                Some(':') => {
                    self.chars.next();
                    if self.peek() == Some(':') {
                        // A pseudo-element: the reader has none.
                        return None;
                    }
                    let name = self.name()?.to_ascii_lowercase();
                    let pseudo = match name.as_str() {
                        "first-child" => Pseudo::Nth(0, 1),
                        "first-of-type" => Pseudo::NthOfType(0, 1),
                        "root" => Pseudo::Root,
                        "link" | "any-link" => {
                            out.attrs.push(Attr {
                                name: "href".into(),
                                test: Test::Exists,
                                caseless: false,
                            });
                            any = true;
                            continue;
                        }
                        "nth-child" if self.eat('(') => {
                            let (a, b) = self.nth()?;
                            Pseudo::Nth(a, b)
                        }
                        "nth-of-type" if self.eat('(') => {
                            let (a, b) = self.nth()?;
                            Pseudo::NthOfType(a, b)
                        }
                        "not" if !nested && self.eat('(') => {
                            self.skip_space();
                            let inner = self.compound(true)?;
                            self.skip_space();
                            if !self.eat(')') {
                                return None;
                            }
                            Pseudo::Not(Box::new(inner))
                        }
                        _ => return None,
                    };
                    out.pseudos.push(pseudo);
                }
                _ => break,
            }
            any = true;
        }
        any.then_some(out)
    }
}

/// Reads one selector (no comma). A selector that the reader does not read gives `None`.
pub fn parse(text: &str) -> Option<Selector> {
    let mut reader = Reader {
        chars: text.trim().chars().peekable(),
    };
    let mut compounds = vec![reader.compound(false)?];
    let mut combinators = Vec::new();
    loop {
        let space = reader.skip_space();
        let combinator = match reader.peek() {
            None => break,
            Some('>') => Combinator::Child,
            Some('+') => Combinator::Next,
            Some('~') => Combinator::Later,
            Some(_) if space => Combinator::Descendant,
            Some(_) => return None,
        };
        if combinator != Combinator::Descendant {
            reader.chars.next();
            reader.skip_space();
        }
        combinators.push(combinator);
        compounds.push(reader.compound(false)?);
        if compounds.len() > MAX_COMPOUNDS {
            return None;
        }
    }
    let last = compounds.pop()?;
    let rest = combinators
        .into_iter()
        .rev()
        .zip(compounds.into_iter().rev())
        .collect();
    Some(Selector { last, rest })
}

/// The part of an element that a rule styles: the element itself, or the text that the rule
/// puts before or after it (`::before`, `::after`, and the older `:before`, `:after`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PseudoElement {
    Before,
    After,
}

/// Reads one selector (no comma) that can end with `::before` or `::after`. A selector that
/// the reader does not read gives `None`.
pub fn parse_with_pseudo(text: &str) -> Option<(Selector, Option<PseudoElement>)> {
    let text = text.trim();
    let lower = text.to_ascii_lowercase();
    for (suffix, pseudo) in [
        ("::before", PseudoElement::Before),
        ("::after", PseudoElement::After),
        (":before", PseudoElement::Before),
        (":after", PseudoElement::After),
    ] {
        if lower.ends_with(suffix) {
            let rest = &text[..text.len() - suffix.len()];
            // `::before` alone, or after a combinator, is `*::before`.
            let rest = if rest.trim().is_empty()
                || rest.ends_with(char::is_whitespace)
                || rest.ends_with(['>', '+', '~'])
            {
                format!("{rest}*")
            } else {
                rest.to_owned()
            };
            return parse(&rest).map(|selector| (selector, Some(pseudo)));
        }
    }
    parse(text).map(|selector| (selector, None))
}

#[cfg(test)]
#[path = "selector_tests.rs"]
mod tests;
