use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

use ryn_parse::{bytes, entities, escape};

use crate::markup::{Tokenizer, declaration_parts, instruction_end};

/// Later declarations are not read. The three entity files of XHTML declare 253 together.
const MAX_ENTITIES: usize = 1_000;

/// The most bytes of one value. A real one holds the address of a namespace or a short phrase.
const MAX_VALUE_SIZE: usize = 4 * 1024;

/// The most bytes of all values, and of all that the file grows, because a value can name other
/// values. An SVG image of Illustrator needs less than 1 KB.
const MAX_EXPANDED_SIZE: usize = 4 * 1024 * 1024;

const OF_XML: [&str; 5] = ["amp", "lt", "gt", "quot", "apos"];

struct Entities<'s> {
    /// An empty value stands for one that is no plain text, or is too large.
    values: HashMap<&'s str, String>,
    unknown: HashSet<&'s str>,
    left: usize,
}

pub(super) fn expand(src: &str) -> Cow<'_, str> {
    expand_within(src, MAX_EXPANDED_SIZE)
}

pub(super) fn expand_within(src: &str, limit: usize) -> Cow<'_, str> {
    let Some(subset) = internal_subset(src) else {
        return Cow::Borrowed(src);
    };
    let mut entities = Entities::declared(subset, limit);
    let mut out = String::with_capacity(src.len());
    let mut tokens = Tokenizer::new(src);
    let mut copied = 0;
    while tokens.next().is_some() {
        let range = tokens.token_range();
        out.push_str(src.get(copied..range.start).unwrap_or_default());
        copied = range.end;
        let mut rest = src.get(range).unwrap_or_default();
        while let Some(at) = rest.find("<![CDATA[") {
            let (plain, section) = rest.split_at(at);
            let end = section.find("]]>").map_or(section.len(), |end| end + 3);
            entities.write(plain, &mut out);
            out.push_str(&section[..end]);
            rest = &section[end..];
        }
        entities.write(rest, &mut out);
    }
    out.push_str(src.get(copied..).unwrap_or_default());
    Cow::Owned(out)
}

fn internal_subset(src: &str) -> Option<&str> {
    let mut rest = bytes::text_without_boms(src);
    loop {
        rest = rest.trim_start();
        let end = if rest.starts_with("<!--") {
            comment_end(rest)
        } else if rest.starts_with("<?") {
            instruction_end(rest)
        } else if rest.starts_with("<!") {
            let (end, subset) = declaration_parts(rest);
            return rest.get(subset? + 1..end);
        } else {
            return None;
        };
        rest = rest.get(end..)?;
    }
}

fn comment_end(src: &str) -> usize {
    src.get(4..)
        .and_then(|rest| rest.find("-->"))
        .map_or(src.len(), |end| end + 7)
}

/// The value is `None` if the entity is a file.
fn entity(declaration: &str) -> Option<(&str, Option<&str>)> {
    let rest = declaration.strip_prefix("<!ENTITY")?.trim_ascii_start();
    let (name, rest) = rest.split_once(|c: char| c.is_ascii_whitespace())?;
    if name == "%" {
        return None;
    }
    let rest = rest.trim_ascii_start();
    let value = ['"', '\'']
        .into_iter()
        .find_map(|quote| rest.strip_prefix(quote)?.split_once(quote))
        .map(|(value, _)| value);
    Some((name, value))
}

fn known(name: &str) -> Option<String> {
    let reference = format!("&{name};");
    let text = entities::decode(&reference);
    (text != reference).then_some(text)
}

/// `value` writes the text of a name, or gives `false` and the reference stays.
fn replaced<'t>(
    text: &'t str,
    mut value: impl FnMut(&'t str, &mut String) -> bool,
    out: &mut String,
) {
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('&') {
        out.push_str(before);
        rest = after;
        let end = after
            .find(|c: char| !(c.is_alphanumeric() || matches!(c, '#' | '_' | '-' | '.' | ':')))
            .unwrap_or(after.len());
        let (name, tail) = after.split_at(end);
        if let Some(tail) = tail.strip_prefix(';')
            && value(name, out)
        {
            rest = tail;
        } else {
            out.push('&');
        }
    }
    out.push_str(rest);
}

impl<'s> Entities<'s> {
    fn declared(subset: &'s str, limit: usize) -> Entities<'s> {
        let mut entities = Entities {
            values: HashMap::new(),
            unknown: HashSet::new(),
            left: limit,
        };
        let mut rest = subset;
        while let Some(at) = rest.find('<')
            && entities.values.len() < MAX_ENTITIES
        {
            rest = &rest[at..];
            let end = if rest.starts_with("<!--") {
                comment_end(rest)
            } else if rest.starts_with("<?") {
                instruction_end(rest)
            } else {
                declaration_parts(rest).0
            };
            // XML takes the first declaration of a name.
            if let Some((name, value)) = rest.get(..end).and_then(entity)
                && !entities.values.contains_key(name)
            {
                let text = value
                    .and_then(|value| entities.plain_text(value))
                    .filter(|text| text.len() <= entities.left)
                    .unwrap_or_default();
                entities.left -= text.len();
                entities.values.insert(name, text);
            }
            rest = rest.get(end..).unwrap_or_default();
        }
        for value in entities.values.values_mut() {
            *value = escape::xml(value);
        }
        entities
    }

    /// An XML parser reads the numbers at the declaration and the names at the reference, so
    /// `&#60;` starts a tag and `&lt;` does not.
    fn plain_text(&self, value: &str) -> Option<String> {
        if value.len() > MAX_VALUE_SIZE {
            return None;
        }
        let mut declared = String::new();
        let number = |name: &str, out: &mut String| {
            let text = name.starts_with('#').then(|| known(name)).flatten();
            out.push_str(text.as_deref().unwrap_or_default());
            text.is_some()
        };
        replaced(value, number, &mut declared);
        if declared.contains('<') {
            return None;
        }
        let mut left = MAX_VALUE_SIZE;
        let mut plain = true;
        let mut text = String::new();
        let part = |name: &str, out: &mut String| {
            let own = self.values.get(name).filter(|_| !OF_XML.contains(&name));
            let text = match own {
                Some(value) => Some(Cow::Borrowed(value.as_str())),
                None => known(name).map(Cow::Owned),
            };
            match text.filter(|text| plain && text.len() <= left) {
                Some(text) => {
                    left -= text.len();
                    out.push_str(&text);
                }
                None => plain = false,
            }
            true
        };
        replaced(&declared, part, &mut text);
        plain.then_some(text)
    }

    fn write(&mut self, markup: &'s str, out: &mut String) {
        let part = |name: &'s str, out: &mut String| {
            if name.starts_with('#') || OF_XML.contains(&name) {
                return false;
            }
            // The subset could also load the names of HTML.
            if !self.values.contains_key(name) && !self.unknown.contains(name) {
                if let Some(text) = known(name) {
                    self.values.insert(name, escape::xml(&text));
                } else if self.unknown.len() < MAX_ENTITIES {
                    self.unknown.insert(name);
                }
            }
            let Some(text) = self.values.get(name) else {
                return false;
            };
            let grown = text.len().saturating_sub(name.len() + 2);
            if grown <= self.left {
                out.push_str(text);
            }
            self.left = self.left.saturating_sub(grown);
            true
        };
        replaced(markup, part, out);
    }
}
