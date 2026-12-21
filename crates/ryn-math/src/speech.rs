//! The words of a formula, made from its structure: the speech style. The owner chose the
//! clear words of this style (`docs/engine/maths.md`, "The decisions of the owner").
//!
//! The words are English text (`Out::render`). A screen reader and a voice of Listen pause
//! at each comma, colon, and semicolon. An element with the wrong number of children speaks
//! what it has. It does not panic.
//!
//! - **One item.** An identifier, a number, a text, a common fraction, or a minus sign
//!   before an identifier or a number is one item (`is_simple`). A part of one item needs
//!   no words for its start and its end.
//! - **A longer part tells where it starts and where it ends.** Each part of more than one
//!   item starts with words that the form for one item never uses, and ends with an end
//!   word. An end word has a pause before it and after it. The end word stays also at the
//!   end of the formula, so that each form has one meaning.
//!
//! `docs/engine/maths.md`, "The speech style", gives the table of the constructs: the words
//! of each construct for one item and for more than one item.
//!
//! - **A fraction in a fraction** always has the long form, also a fraction of one item
//!   over one item: "the fraction the fraction a, over b, end fraction, over c, end
//!   fraction". A common fraction stays "one half".
//! - **Fences.** A pair of fences around one item says nothing: `(x)` is "x". Around more,
//!   the fences speak: "open paren x plus 1 close paren", "open bracket 0, 1 close paren".
//!   An open fence without its close fence speaks as "open paren". A pair of bars is an
//!   absolute value, a pair of double bars a norm.
//! - **Functions.** A function name (`sin`, `cos`, `log`, `ln`, `lim`, ...), an identifier
//!   before `&ApplyFunction;`, or a letter before a group in parentheses of simple items
//!   applies to the item after it: "sine of x", "f of x, y", "sine squared of x", "log base
//!   2 of x". A group of simple items in parentheses loses its parentheses after "of". A
//!   longer argument keeps them: "sine of open paren x plus 1 close paren".
//! - **Large operators** say their limits and "of" before the next item: "sum from i equals
//!   1 to n of i squared", "integral from 0 to 1 of x d x", "sum over i of x sub i", "limit
//!   as x goes to 0 of ...".
//! - **Tables.** A table in parentheses or brackets is a matrix, between bars a determinant,
//!   alone a table: "the 2 by 2 matrix; row 1: a, b; row 2: c, d; end matrix". The label of
//!   `mlabeledtr` is not spoken.
//! - **Operators.** Each operator and relation has its words: "plus", "minus", "times",
//!   "divided by", "equals", "is less than or equal to", "is an element of", "goes to", "dot
//!   dot dot". A comma, a semicolon, and a colon are pauses. Invisible times and the
//!   function application say nothing. Invisible plus is "and": "2 and one quarter". An
//!   unknown operator speaks as its character.
//! - **Intent.** An `intent` of MathML 4 on an element gives its words: a name
//!   ("x-coordinate" is "x coordinate"), a number, or a reference `$name` to the descendant
//!   with `arg="name"`. A head with arguments is "head of argument, argument":
//!   `binomial($n,$k)` is "binomial of n, k". A property alone (`:unit`), an intent that
//!   does not parse, or a reference without its part speak the element as without an
//!   intent.

use std::slice;

use crate::intent::{self, Intent};
use crate::names;
use crate::symbols::{self, Fence, Operator, Pause};
use crate::tree::{Kind, Node};
use crate::words::{self, Word};

/// The deepest nesting that the speech follows: the elements and the fenced groups. The
/// parts deeper than it say nothing. `MAX_DEPTH` limits the elements, and
/// `MAX_FENCE_NESTING` the fenced groups of one row.
pub(crate) const MAX_SPEECH_DEPTH: usize = 2 * crate::MAX_DEPTH;
/// The most fenced groups open at one time in one row. A deeper open fence speaks as an
/// operator.
const MAX_FENCE_NESTING: usize = 32;

/// The words and pauses of a formula, in order.
#[derive(Default)]
pub(crate) struct Out {
    pieces: Vec<Piece>,
}

enum Piece {
    Text(String),
    Pause(Pause),
}

impl Out {
    fn word(&mut self, word: Word) {
        self.text(word.text());
    }

    fn text(&mut self, text: &str) {
        if !text.is_empty() {
            self.pieces.push(Piece::Text(text.to_owned()));
        }
    }

    fn pause(&mut self, pause: Pause) {
        self.pieces.push(Piece::Pause(pause));
    }

    /// An end word, with a pause before it and after it.
    fn end(&mut self, word: Word) {
        self.pause(Pause::Comma);
        self.word(word);
        self.pause(Pause::Comma);
    }

    fn append(&mut self, other: Out) {
        self.pieces.extend(other.pieces);
    }

    /// The words as text: a space between two words, and the strongest pause between them
    /// as a comma, a colon, or a semicolon. No pause at the start or at the end.
    pub(crate) fn render(&self) -> String {
        let mut text = String::new();
        let mut pending: Option<Pause> = None;
        for piece in &self.pieces {
            match piece {
                Piece::Pause(pause) => pending = pending.max(Some(*pause)),
                Piece::Text(words) => {
                    if !text.is_empty() {
                        match pending {
                            Some(Pause::Comma) => text.push(','),
                            Some(Pause::Colon) => text.push(':'),
                            Some(Pause::Semicolon) => text.push(';'),
                            None => {}
                        }
                        text.push(' ');
                    }
                    text.push_str(words);
                    pending = None;
                }
            }
        }
        text
    }
}

/// Where a part of the formula is.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Ctx {
    depth: usize,
    /// The part is in a fraction: a fraction in it tells where it ends.
    in_fraction: bool,
}

impl Ctx {
    fn deeper(self) -> Ctx {
        Ctx {
            depth: self.depth + 1,
            ..self
        }
    }

    fn too_deep(self) -> bool {
        self.depth > MAX_SPEECH_DEPTH
    }
}

/// The words of a node alone.
pub(crate) fn node_text(node: &Node) -> String {
    let mut out = Out::default();
    node_words(node, Ctx::default(), &mut out);
    out.render()
}

/// The words of a row of nodes alone.
pub(crate) fn nodes_text(nodes: &[Node]) -> String {
    let mut out = Out::default();
    row_words(nodes, Ctx::default(), &mut out);
    out.render()
}

/// The words of one item of a row alone.
pub(crate) fn item_text(item: &Item<'_>) -> String {
    let mut out = Out::default();
    item_words(item, Ctx::default(), &mut out);
    out.render()
}

// The items of a row.

/// An item of a row: a node, or a group between two fences.
#[derive(Debug)]
pub(crate) enum Item<'a> {
    Node(&'a Node),
    Fenced(Fenced<'a>),
}

#[derive(Debug)]
pub(crate) struct Fenced<'a> {
    pub(crate) open: &'a Node,
    pub(crate) close: &'a Node,
    pub(crate) inner: Vec<Item<'a>>,
}

impl Fenced<'_> {
    fn chars(&self) -> (char, char) {
        let first = |node: &Node| node.text.chars().next().unwrap_or(' ');
        (first(self.open), first(self.close))
    }

    fn is_parens(&self) -> bool {
        self.chars() == ('(', ')')
    }

    /// The table that is the only content of the group, if it has one.
    pub(crate) fn table(&self) -> Option<&Node> {
        match self.inner.as_slice() {
            [Item::Node(node)] => Some(unwrap(node)).filter(|node| node.kind == Kind::Table),
            _ => None,
        }
    }
}

/// Whether a node takes no place in the speech and the navigation.
pub(crate) fn ignorable(node: &Node) -> bool {
    matches!(
        node.kind,
        Kind::Space
            | Kind::Phantom
            | Kind::NoScript
            | Kind::PreScripts
            | Kind::Annotation
            | Kind::AnnotationXml
    ) || (node.kind == Kind::Operator && node.text.is_empty())
}

/// The items of a row: each pair of fences makes a group. An open fence without its close
/// fence, and a close fence without its open fence, stay single items.
pub(crate) fn group(children: &[Node]) -> Vec<Item<'_>> {
    struct Frame<'a> {
        open: Option<&'a Node>,
        items: Vec<Item<'a>>,
    }
    let mut stack = vec![Frame {
        open: None,
        items: Vec::new(),
    }];
    for child in children.iter().filter(|child| !ignorable(child)) {
        let fence = (child.kind == Kind::Operator)
            .then(|| symbols::fence(&child.text))
            .flatten();
        let room = stack.len() <= MAX_FENCE_NESTING;
        let top_open = stack
            .last()
            .and_then(|frame| frame.open)
            .map(|open| open.text.as_str());
        let closes = match fence {
            Some(Fence::Close) => stack.len() > 1,
            Some(Fence::Both) => top_open == Some(child.text.as_str()),
            _ => false,
        };
        let opens = !closes && room && matches!(fence, Some(Fence::Open | Fence::Both));
        if closes {
            if let Some(frame) = stack.pop()
                && let (Some(open), Some(parent)) = (frame.open, stack.last_mut())
            {
                parent.items.push(Item::Fenced(Fenced {
                    open,
                    close: child,
                    inner: frame.items,
                }));
            }
        } else if opens {
            stack.push(Frame {
                open: Some(child),
                items: Vec::new(),
            });
        } else if let Some(frame) = stack.last_mut() {
            frame.items.push(Item::Node(child));
        }
    }
    while stack.len() > 1 {
        if let Some(frame) = stack.pop()
            && let Some(parent) = stack.last_mut()
        {
            parent.items.extend(frame.open.map(Item::Node));
            parent.items.extend(frame.items);
        }
    }
    stack.pop().map(|frame| frame.items).unwrap_or_default()
}

/// The node inside the wrappers that do not change the meaning: a row with one item,
/// `mstyle`, `mpadded`, and the presentation of `semantics`.
pub(crate) fn unwrap(node: &Node) -> &Node {
    let mut node = node;
    loop {
        let next = match node.kind {
            Kind::Row | Kind::Style | Kind::Padded | Kind::Math | Kind::Other => {
                let mut meaningful = node.children.iter().filter(|c| !ignorable(c));
                match (meaningful.next(), meaningful.next()) {
                    (Some(only), None) if only.attr(names::INTENT).is_none() => only,
                    _ => return node,
                }
            }
            Kind::Semantics => match node.child(0) {
                Some(first) => first,
                None => return node,
            },
            _ => return node,
        };
        if node.attr(names::INTENT).is_some() {
            return node;
        }
        node = next;
    }
}

/// The node of a slice with one meaningful node.
fn only(nodes: &[Node]) -> Option<&Node> {
    let mut meaningful = nodes.iter().filter(|c| !ignorable(c));
    match (meaningful.next(), meaningful.next()) {
        (Some(only), None) => Some(unwrap(only)),
        _ => None,
    }
}

fn digits(node: &Node) -> Option<u32> {
    (node.kind == Kind::Number && node.text.bytes().all(|b| b.is_ascii_digit()))
        .then(|| node.text.parse().ok())
        .flatten()
}

/// The words of a common fraction of small numbers: its numerator and its denominator.
fn common_fraction(node: &Node) -> Option<(Word, Word)> {
    if node.kind != Kind::Fraction {
        return None;
    }
    let numerator = digits(unwrap(node.child(0)?))?;
    let denominator = digits(unwrap(node.child(1)?))?;
    Some((
        Word::numerator(numerator)?,
        Word::denominator(denominator, numerator > 1)?,
    ))
}

fn is_minus(node: &Node) -> bool {
    node.kind == Kind::Operator && matches!(node.text.as_str(), "-" | "\u{2212}")
}

/// Whether a node is one item: an identifier, a number, a text, a common fraction, or a
/// number or an identifier after a minus sign.
pub(crate) fn is_simple(node: &Node) -> bool {
    let node = unwrap(node);
    if node.attr(names::INTENT).is_some() {
        return false;
    }
    match node.kind {
        Kind::Identifier | Kind::Number | Kind::Text | Kind::StringLiteral => true,
        Kind::Fraction => common_fraction(node).is_some(),
        Kind::Row => {
            let meaningful: Vec<&Node> = node.children.iter().filter(|c| !ignorable(c)).collect();
            matches!(meaningful.as_slice(), [minus, item]
                if is_minus(minus) && matches!(unwrap(item).kind, Kind::Identifier | Kind::Number))
        }
        _ => false,
    }
}

fn is_simple_content(nodes: &[Node]) -> bool {
    only(nodes).is_some_and(is_simple)
}

// The nodes.

fn node_words(node: &Node, ctx: Ctx, out: &mut Out) {
    if ctx.too_deep() {
        return;
    }
    let ctx = ctx.deeper();
    if let Some(text) = node.attr(names::INTENT)
        && intent_words(node, text, ctx, out)
    {
        return;
    }
    if let Some(large) = large(node) {
        large_words(&large, ctx, out);
        return;
    }
    match node.kind {
        Kind::Math
        | Kind::Row
        | Kind::Style
        | Kind::Padded
        | Kind::Error
        | Kind::Other
        | Kind::TableCell
        | Kind::Fenced => row_words(&node.children, ctx, out),
        Kind::Semantics => {
            if let Some(first) = node.child(0) {
                node_words(first, ctx, out);
            }
        }
        Kind::Annotation
        | Kind::AnnotationXml
        | Kind::Phantom
        | Kind::Space
        | Kind::NoScript
        | Kind::PreScripts => {}
        Kind::Identifier => identifier_words(node, out),
        Kind::Number | Kind::Text | Kind::StringLiteral => out.text(&node.text),
        Kind::Operator => operator_words(&node.text, out),
        Kind::Fraction => fraction_words(node, ctx, out),
        Kind::SquareRoot => root_words(&node.children, None, ctx, out),
        Kind::Root => root_words(
            node.child(0).map(slice::from_ref).unwrap_or_default(),
            node.child(1),
            ctx,
            out,
        ),
        Kind::Sub | Kind::Sup | Kind::SubSup => script_words(node, ctx, out),
        Kind::Under | Kind::Over | Kind::UnderOver => under_over_words(node, ctx, out),
        Kind::Multiscripts => multiscript_words(node, ctx, out),
        Kind::Table => table_words(node, TableKind::Table, ctx, out),
        Kind::TableRow | Kind::LabeledRow => {
            for (index, cell) in table_cells(node).enumerate() {
                if index > 0 {
                    out.pause(Pause::Comma);
                }
                node_words(cell, ctx, out);
            }
        }
        Kind::Enclose => enclose_words(node, ctx, out),
    }
}

fn row_words(children: &[Node], ctx: Ctx, out: &mut Out) {
    items_words(&group(children), ctx, out);
}

fn item_words(item: &Item<'_>, ctx: Ctx, out: &mut Out) {
    match item {
        Item::Node(node) => node_words(node, ctx, out),
        Item::Fenced(fenced) => fenced_words(fenced, ctx.deeper(), out),
    }
}

/// Whether an item is something that a function or a large operator applies to.
fn is_operand(item: &Item<'_>) -> bool {
    match item {
        Item::Fenced(_) => true,
        Item::Node(node) => unwrap(node).kind != Kind::Operator,
    }
}

fn is_apply_function(item: Option<&Item<'_>>) -> bool {
    matches!(item, Some(Item::Node(node))
        if node.kind == Kind::Operator && node.text == symbols::APPLY_FUNCTION.to_string())
}

/// Whether the items are one simple item, or simple items with commas between them.
fn is_simple_list(items: &[Item<'_>]) -> bool {
    !items.is_empty()
        && items.iter().all(|item| match item {
            Item::Node(node) => {
                is_simple(node)
                    || (node.kind == Kind::Operator
                        && symbols::single(&node.text)
                            .and_then(symbols::operator)
                            .is_some_and(|op| op == Operator::Pause(Pause::Comma)))
            }
            Item::Fenced(_) => false,
        })
}

/// The identifier that names a function, inside its scripts: `sin`, `sin²`, `log₂`.
fn function_name(node: &Node) -> Option<&Node> {
    let node = unwrap(node);
    let name = match node.kind {
        Kind::Sub | Kind::Sup | Kind::SubSup => unwrap(node.child(0)?),
        _ => node,
    };
    (name.kind == Kind::Identifier).then_some(name)
}

/// Whether the item at the start of `items` applies as a function to the item after it.
fn is_function_head(items: &[Item<'_>]) -> bool {
    let Some(Item::Node(node)) = items.first() else {
        return false;
    };
    let Some(name) = function_name(node) else {
        return false;
    };
    if names::function(&name.text).is_some() || is_apply_function(items.get(1)) {
        return true;
    }
    // A letter before a group of simple items in parentheses: `f(x)`, `g(x, y)`.
    let letter = symbols::single(&name.text).is_some_and(char::is_alphabetic);
    letter
        && matches!(items.get(1), Some(Item::Fenced(fenced))
            if fenced.is_parens() && is_simple_list(&fenced.inner))
}

fn items_words(items: &[Item<'_>], ctx: Ctx, out: &mut Out) {
    let mut at = 0;
    while at < items.len() {
        let rest = &items[at..];
        if let Some(Item::Node(node)) = rest.first()
            && large(node).is_some()
        {
            item_words(&rest[0], ctx, out);
            if rest.get(1).is_some_and(is_operand) {
                out.word(Word::Of);
            }
            at += 1;
            continue;
        }
        if is_function_head(rest) {
            item_words(&rest[0], ctx, out);
            let mut next = 1;
            if is_apply_function(rest.get(next)) {
                next += 1;
            }
            if let Some(argument) = rest.get(next).filter(|item| is_operand(item)) {
                out.word(Word::Of);
                match argument {
                    Item::Fenced(fenced) if fenced.is_parens() && is_simple_list(&fenced.inner) => {
                        items_words(&fenced.inner, ctx, out);
                    }
                    _ => item_words(argument, ctx, out),
                }
                next += 1;
            }
            at += next;
            continue;
        }
        item_words(&rest[0], ctx, out);
        at += 1;
    }
}

fn fenced_words(fenced: &Fenced<'_>, ctx: Ctx, out: &mut Out) {
    if ctx.too_deep() {
        return;
    }
    let (open, close) = fenced.chars();
    if let Some(table) = fenced.table() {
        let kind = if symbols::is_bar(open) && symbols::is_bar(close) {
            TableKind::Determinant
        } else {
            TableKind::Matrix
        };
        table_words(table, kind, ctx, out);
        return;
    }
    let simple = matches!(fenced.inner.as_slice(), [Item::Node(node)] if is_simple(node));
    if let Some((start, end)) = symbols::named_pair(open, close) {
        if simple {
            out.word(start);
            items_words(&fenced.inner, ctx, out);
        } else {
            out.word(Word::The);
            out.word(start);
            items_words(&fenced.inner, ctx, out);
            out.end(end);
        }
        return;
    }
    if simple && fenced.is_parens() {
        items_words(&fenced.inner, ctx, out);
        return;
    }
    fence_words(fenced.open, out);
    items_words(&fenced.inner, ctx, out);
    fence_words(fenced.close, out);
}

fn fence_words(node: &Node, out: &mut Out) {
    match symbols::single(&node.text).and_then(symbols::fence_word) {
        Some(word) => out.word(word),
        None => out.text(&node.text),
    }
}

fn identifier_words(node: &Node, out: &mut Out) {
    let text = node.text.as_str();
    if let Some(word) = names::function(text) {
        out.word(word);
        return;
    }
    let Some(c) = symbols::single(text) else {
        out.text(text);
        return;
    };
    let capital = |letter: &str| Word::Capital.fill(&[(words::LETTER, letter)]);
    if let Some((word, is_capital)) = symbols::greek(c) {
        if is_capital {
            out.text(&capital(word.text()));
        } else {
            out.word(word);
        }
    } else if let Some(letter) = symbols::double_struck(c) {
        let letter = capital(letter.encode_utf8(&mut [0; 4]));
        out.text(&Word::DoubleStruck.fill(&[(words::LETTER, &letter)]));
    } else if c.is_ascii_uppercase() {
        let letter = capital(text);
        if node.attr(names::MATHVARIANT) == Some(names::DOUBLE_STRUCK) {
            out.text(&Word::DoubleStruck.fill(&[(words::LETTER, &letter)]));
        } else {
            out.text(&letter);
        }
    } else if let Some(word) = symbols::symbol(c) {
        out.word(word);
    } else {
        out.text(text);
    }
}

fn operator_words(text: &str, out: &mut Out) {
    if let Some(c) = symbols::single(text) {
        match symbols::operator(c) {
            Some(Operator::Word(word)) => out.word(word),
            Some(Operator::Pause(pause)) => out.pause(pause),
            Some(Operator::Silent) => {}
            None => match symbols::fence_word(c) {
                Some(word) => out.word(word),
                None => out.text(text),
            },
        }
        return;
    }
    if let Some(word) = names::operator_name(text)
        .or_else(|| names::function(text))
        .or_else(|| symbols::superscript_mark(text))
    {
        out.word(word);
        return;
    }
    out.text(text);
}

fn fraction_words(node: &Node, ctx: Ctx, out: &mut Out) {
    if let Some((numerator, denominator)) = common_fraction(node) {
        out.word(numerator);
        out.word(denominator);
        return;
    }
    let (numerator, denominator) = (node.child(0), node.child(1));
    let simple =
        !ctx.in_fraction && numerator.is_some_and(is_simple) && denominator.is_some_and(is_simple);
    if simple {
        numerator.inspect(|n| node_words(n, ctx, out));
        out.word(Word::Over);
        denominator.inspect(|d| node_words(d, ctx, out));
        return;
    }
    let inner = Ctx {
        in_fraction: true,
        ..ctx
    };
    out.word(Word::TheFraction);
    numerator.inspect(|n| node_words(n, inner, out));
    out.pause(Pause::Comma);
    out.word(Word::Over);
    denominator.inspect(|d| node_words(d, inner, out));
    out.end(Word::EndFraction);
}

fn root_words(radicand: &[Node], index: Option<&Node>, ctx: Ctx, out: &mut Out) {
    let simple = is_simple_content(radicand);
    let index = index.map(unwrap);
    let head = match index {
        None => Some(Word::SquareRootOf.text().to_owned()),
        Some(index) => match digits(index) {
            Some(2) => Some(Word::SquareRootOf.text().to_owned()),
            Some(3) => Some(Word::CubeRootOf.text().to_owned()),
            Some(n) => Word::ordinal(n)
                .map(|ordinal| format!("{} {}", ordinal.text(), Word::OrdinalRootOf.text())),
            None => None,
        }
        .or_else(|| {
            is_simple(index).then(|| Word::IndexRootOf.fill(&[(words::NUMBER, &node_text(index))]))
        }),
    };
    match (head, index) {
        (Some(head), _) => {
            if !simple {
                out.word(Word::The);
            }
            out.text(&head);
            row_words(radicand, ctx, out);
            if !simple {
                out.end(Word::EndRoot);
            }
        }
        (None, index) => {
            out.word(Word::RootWithIndex);
            index.inspect(|i| node_words(i, ctx, out));
            out.pause(Pause::Comma);
            out.word(Word::Of);
            row_words(radicand, ctx, out);
            out.end(Word::EndRoot);
        }
    }
}

/// Whether a base speaks its own bounds, so that a script after it cannot belong to a
/// part of it.
fn is_bounded(node: &Node) -> bool {
    let node = unwrap(node);
    if is_simple(node) {
        return true;
    }
    match node.kind {
        Kind::Sub | Kind::Sup | Kind::SubSup | Kind::Under | Kind::Over | Kind::UnderOver => {
            node.child(0).is_some_and(is_bounded)
        }
        Kind::SquareRoot | Kind::Root | Kind::Table | Kind::Enclose => true,
        Kind::Fraction => true,
        Kind::Row => matches!(group(&node.children).as_slice(), [Item::Fenced(_)]),
        Kind::Operator => true,
        _ => false,
    }
}

fn base_words(base: Option<&Node>, ctx: Ctx, out: &mut Out) {
    let Some(base) = base else { return };
    let base_is_simple_fraction = unwrap(base).kind == Kind::Fraction
        && common_fraction(unwrap(base)).is_none()
        && !ctx.in_fraction
        && unwrap(base).children.iter().all(is_simple);
    if is_bounded(base) && !base_is_simple_fraction {
        node_words(base, ctx, out);
    } else {
        out.word(Word::Quantity);
        node_words(base, ctx, out);
        out.end(Word::EndQuantity);
    }
}

fn subscript_words(script: &Node, ctx: Ctx, out: &mut Out) {
    if is_simple(script) {
        out.word(Word::Sub);
        node_words(script, ctx, out);
    } else {
        out.word(Word::WithSubscript);
        node_words(script, ctx, out);
        out.end(Word::EndSubscript);
    }
}

fn superscript_words(script: &Node, ctx: Ctx, out: &mut Out) {
    let inner = unwrap(script);
    if inner.kind.is_token()
        && let Some(word) = symbols::superscript_mark(&inner.text)
    {
        out.word(word);
        return;
    }
    match digits(inner) {
        Some(2) => return out.word(Word::Squared),
        Some(3) => return out.word(Word::Cubed),
        Some(n) => {
            if let Some(ordinal) = Word::ordinal(n) {
                out.word(Word::ToThe);
                out.word(ordinal);
                out.word(Word::OrdinalPower);
                return;
            }
        }
        None => {}
    }
    if is_simple(script) {
        out.word(Word::ToThe);
        node_words(script, ctx, out);
    } else {
        out.word(Word::ToThePower);
        node_words(script, ctx, out);
        out.end(Word::EndPower);
    }
}

fn script_words(node: &Node, ctx: Ctx, out: &mut Out) {
    let base = node.child(0);
    let (sub, sup) = match node.kind {
        Kind::Sub => (node.child(1), None),
        Kind::Sup => (None, node.child(1)),
        _ => (node.child(1), node.child(2)),
    };
    let function = base
        .map(unwrap)
        .filter(|b| b.kind == Kind::Identifier && names::function(&b.text).is_some());
    if let (Some(function), Some(sub)) = (function, sub) {
        identifier_words(function, out);
        out.word(Word::Base);
        node_words(sub, ctx, out);
    } else {
        base_words(base, ctx, out);
        sub.inspect(|sub| subscript_words(sub, ctx, out));
    }
    sup.inspect(|sup| superscript_words(sup, ctx, out));
}

/// A large operator with its limits, or a name such as `lim` with its range below it.
pub(crate) struct Large<'a> {
    word: Word,
    lower: Option<&'a Node>,
    upper: Option<&'a Node>,
    /// The range of a name such as `lim`: "as" or "over", not "from".
    range: bool,
}

/// The large operator of a node: `∑`, or `∑` with its limits as scripts.
pub(crate) fn large(node: &Node) -> Option<Large<'_>> {
    let (base, lower, upper) = match node.kind {
        Kind::Operator => (node, None, None),
        Kind::Sub | Kind::Under => (node.child(0)?, node.child(1), None),
        Kind::Sup | Kind::Over => (node.child(0)?, None, node.child(1)),
        Kind::SubSup | Kind::UnderOver => (node.child(0)?, node.child(1), node.child(2)),
        _ => return None,
    };
    let base = unwrap(base);
    match base.kind {
        Kind::Operator => Some(Large {
            word: symbols::single(&base.text).and_then(symbols::large_operator)?,
            lower,
            upper,
            range: false,
        }),
        Kind::Identifier if lower.is_some() && matches!(node.kind, Kind::Under | Kind::Sub) => {
            Some(Large {
                word: names::limit(&base.text)?,
                lower,
                upper,
                range: true,
            })
        }
        _ => None,
    }
}

fn large_words(large: &Large<'_>, ctx: Ctx, out: &mut Out) {
    out.word(large.word);
    match (large.lower, large.upper) {
        (Some(lower), Some(upper)) if !large.range => {
            out.word(Word::From);
            node_words(lower, ctx, out);
            out.word(Word::To);
            node_words(upper, ctx, out);
        }
        (Some(lower), _) => {
            out.word(if large.word == Word::Limit {
                Word::As
            } else {
                Word::OverSet
            });
            node_words(lower, ctx, out);
        }
        (None, Some(upper)) => {
            out.word(Word::To);
            node_words(upper, ctx, out);
        }
        (None, None) => {}
    }
}

fn under_over_words(node: &Node, ctx: Ctx, out: &mut Out) {
    let base = node.child(0);
    let (under, over) = match node.kind {
        Kind::Under => (node.child(1), None),
        Kind::Over => (None, node.child(1)),
        _ => (node.child(1), node.child(2)),
    };
    let accent = |script: Option<&Node>, table: fn(char) -> Option<Word>| {
        script
            .map(unwrap)
            .filter(|s| s.kind.is_token())
            .and_then(|s| symbols::single(&s.text))
            .and_then(table)
    };
    let above = accent(over, symbols::accent_above);
    let below = accent(under, symbols::accent_below);
    base_words(base, ctx, out);
    match (under, below) {
        (Some(_), Some(word)) => out.word(word),
        (Some(under), None) => {
            out.word(Word::With);
            node_words(under, ctx, out);
            out.word(Word::Below);
        }
        _ => {}
    }
    match (over, above) {
        (Some(_), Some(word)) => out.word(word),
        (Some(over), None) => {
            if under.is_some() && below.is_none() {
                out.word(Word::And);
            } else {
                out.word(Word::With);
            }
            node_words(over, ctx, out);
            out.word(Word::Above);
        }
        _ => {}
    }
}

fn multiscript_words(node: &Node, ctx: Ctx, out: &mut Out) {
    let mut children = node.children.iter();
    base_words(children.next(), ctx, out);
    let mut post: Vec<&Node> = Vec::new();
    let mut pre: Vec<&Node> = Vec::new();
    let mut in_pre = false;
    for child in children {
        if child.kind == Kind::PreScripts {
            in_pre = true;
        } else if in_pre {
            pre.push(child);
        } else {
            post.push(child);
        }
    }
    for (index, script) in pre.iter().enumerate() {
        if script.kind == Kind::NoScript {
            continue;
        }
        out.word(if index % 2 == 0 {
            Word::LeftSub
        } else {
            Word::LeftSuper
        });
        node_words(script, ctx, out);
        if !is_simple(script) {
            out.pause(Pause::Comma);
        }
    }
    for (index, script) in post.iter().enumerate() {
        if script.kind == Kind::NoScript {
            continue;
        }
        if index % 2 == 0 {
            subscript_words(script, ctx, out);
        } else {
            superscript_words(script, ctx, out);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TableKind {
    Matrix,
    Determinant,
    Table,
}

/// The rows of a table.
pub(crate) fn table_rows(table: &Node) -> impl Iterator<Item = &Node> {
    table
        .children
        .iter()
        .filter(|row| matches!(row.kind, Kind::TableRow | Kind::LabeledRow))
}

/// The cells of a row of a table, without the label of `mlabeledtr`.
pub(crate) fn table_cells(row: &Node) -> impl Iterator<Item = &Node> {
    let skip = usize::from(row.kind == Kind::LabeledRow);
    row.children
        .iter()
        .filter(|cell| !ignorable(cell))
        .skip(skip)
}

fn table_words(table: &Node, kind: TableKind, ctx: Ctx, out: &mut Out) {
    let rows: Vec<&Node> = table_rows(table).collect();
    let columns = rows
        .iter()
        .map(|row| table_cells(row).count())
        .max()
        .unwrap_or(0);
    let (start, end) = match kind {
        TableKind::Matrix => (Word::Matrix, Word::EndMatrix),
        TableKind::Determinant => (Word::DeterminantOfSize, Word::EndDeterminant),
        TableKind::Table => (Word::Table, Word::EndTable),
    };
    out.text(&start.fill(&[
        (words::ROWS, &rows.len().to_string()),
        (words::COLUMNS, &columns.to_string()),
    ]));
    out.pause(Pause::Semicolon);
    for (index, row) in rows.iter().enumerate() {
        out.text(&Word::Row.fill(&[(words::NUMBER, &(index + 1).to_string())]));
        out.pause(Pause::Colon);
        node_words(row, ctx, out);
        out.pause(Pause::Semicolon);
    }
    out.end(end);
}

fn enclose_words(node: &Node, ctx: Ctx, out: &mut Out) {
    let notation = node.attr(names::NOTATION).unwrap_or_default();
    let mut notations = notation.split_whitespace();
    if notations.clone().any(|n| n == names::RADICAL) {
        root_words(&node.children, None, ctx, out);
    } else if notations.any(|n| names::STRIKES.contains(&n)) {
        out.word(Word::CrossedOut);
        row_words(&node.children, ctx, out);
        out.end(Word::EndCrossedOut);
    } else {
        row_words(&node.children, ctx, out);
    }
}

// Intents.

/// Speaks the intent of `node`. Gives false, and speaks nothing, if the intent does not
/// parse or names a part that the node does not have.
fn intent_words(node: &Node, text: &str, ctx: Ctx, out: &mut Out) -> bool {
    let Some(intent) = intent::parse(text) else {
        return false;
    };
    let mut words = Out::default();
    if !intent_part_words(node, &intent, ctx, &mut words) {
        return false;
    }
    out.append(words);
    true
}

fn intent_part_words(node: &Node, intent: &Intent, ctx: Ctx, out: &mut Out) -> bool {
    if ctx.too_deep() {
        return false;
    }
    match intent {
        Intent::Properties => false,
        Intent::Name(name) | Intent::Number(name) => {
            out.text(name);
            true
        }
        Intent::Reference(name) => match find_argument(node, name) {
            Some(argument) => {
                node_words(argument, ctx.deeper(), out);
                true
            }
            None => false,
        },
        Intent::Apply(head, arguments) => {
            if !intent_part_words(node, head, ctx.deeper(), out) {
                return false;
            }
            if arguments.is_empty() {
                return true;
            }
            out.word(Word::Of);
            for (index, argument) in arguments.iter().enumerate() {
                if index > 0 {
                    out.pause(Pause::Comma);
                }
                if !intent_part_words(node, argument, ctx.deeper(), out) {
                    return false;
                }
            }
            true
        }
    }
}

/// The first descendant of `node` with the attribute `arg="name"`, in document order.
fn find_argument<'a>(node: &'a Node, name: &str) -> Option<&'a Node> {
    let mut stack: Vec<&Node> = node.children.iter().rev().collect();
    while let Some(next) = stack.pop() {
        if next.attr(names::ARG) == Some(name) {
            return Some(next);
        }
        stack.extend(next.children.iter().rev());
    }
    None
}
