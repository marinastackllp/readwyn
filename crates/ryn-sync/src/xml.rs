//! A small XML element tree. Service responses are small, so a tree is simpler than a
//! streaming reader.

use std::borrow::Cow;

use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Element {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    /// The direct text content: text, CDATA, and entity references.
    pub text: String,
    pub children: Vec<Element>,
}

impl Element {
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }

    pub fn children<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Element> + 'a {
        self.children.iter().filter(move |c| c.name == name)
    }

    /// The first element on a `/`-separated path of child names.
    pub fn at(&self, path: &str) -> Option<&Element> {
        path.split('/').try_fold(self, |element, name| {
            element.children.iter().find(|c| c.name == name)
        })
    }

    /// The trimmed text at `path`. `None` if the element is missing or the text is empty.
    pub fn text_at(&self, path: &str) -> Option<String> {
        self.at(path).and_then(Element::trimmed_text)
    }

    pub fn trimmed_text(&self) -> Option<String> {
        let text = self.text.trim();
        (!text.is_empty()).then(|| text.to_owned())
    }

    /// The first descendant (depth first) with this name, or this element.
    pub fn find(&self, name: &str) -> Option<&Element> {
        if self.name == name {
            return Some(self);
        }
        self.children.iter().find_map(|c| c.find(name))
    }
}

/// The deepest nesting of elements that [`parse`] accepts. A Goodreads response nests
/// about 6 levels deep. [`Element::find`] and the drop of a tree recurse once for each
/// level, so a deeper document from a hostile service would overflow the stack and end
/// the process (`docs/security.md`).
pub const MAX_DEPTH: usize = 256;

/// The most elements and attributes together that [`parse`] accepts in one document. A
/// page of the Goodreads review list has 200 reviews of about 60 elements and 10
/// attributes each (about 14,000). Each element or attribute takes about 100 bytes more
/// than its text, so the limit keeps the tree of a hostile response near 100 MB
/// (`docs/security.md`).
pub const MAX_NODES: usize = 1_000_000;

/// The most attributes that [`parse`] accepts on one element. An element of a Goodreads
/// response has at most 5 (`<shelf>` of the review list). Without a limit, one start tag
/// could fill a whole body with millions of attributes, and the parser unescapes each one
/// and keeps it in the tree (`docs/security.md`).
pub const MAX_ATTRIBUTES: usize = 64;

/// The text of an XML answer, read by its encoding (`docs/security.md`, "Outbound
/// connections"): UTF-16 by its byte order mark, UTF-8 after its byte order mark, Latin-1 if
/// the XML declaration names ISO-8859-1 (each byte is one character), and UTF-8 otherwise.
/// Bytes that are not of the encoding are an error, never replacement characters, and so is
/// a character that XML 1.0 does not allow (a C0 control other than a tab and a line break,
/// a NUL, U+FFFE, U+FFFF): such an answer is not well-formed.
///
/// An answer in UTF-8 is borrowed, not copied: an answer can have up to `BODY_LIMIT`
/// (64 MiB), and a copy would double the memory of the sync (`docs/security.md`).
pub fn decode(bytes: &[u8]) -> Result<Cow<'_, str>, String> {
    let text: Cow<'_, str> = if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        Cow::Owned(utf16(rest, u16::from_le_bytes)?)
    } else if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        Cow::Owned(utf16(rest, u16::from_be_bytes)?)
    } else {
        let bytes = ryn_parse::bytes::without_utf8_bom(bytes);
        if declares_latin1(bytes) {
            Cow::Owned(bytes.iter().map(|&b| char::from(b)).collect())
        } else {
            Cow::Borrowed(
                std::str::from_utf8(bytes)
                    // Not UI text: an error of the XML of a service, for developers.
                    .map_err(|e| format!("the answer is not UTF-8: {e}"))?,
            )
        }
    };
    if let Some(c) = text.chars().find(|&c| !xml_char(c)) {
        return Err(format!(
            // Not UI text: an error of the XML of a service, for developers.
            "the answer holds U+{:04X}, which XML does not allow",
            u32::from(c)
        ));
    }
    Ok(text)
}

fn utf16(bytes: &[u8], read: fn([u8; 2]) -> u16) -> Result<String, String> {
    if !bytes.len().is_multiple_of(2) {
        // Not UI text: an error of the XML of a service, for developers.
        return Err("the UTF-16 answer has an odd number of bytes".to_owned());
    }
    let units = bytes.as_chunks::<2>().0.iter().map(|&pair| read(pair));
    char::decode_utf16(units)
        .collect::<Result<String, _>>()
        // Not UI text: an error of the XML of a service, for developers.
        .map_err(|e| format!("the answer is not UTF-16: {e}"))
}

/// Whether the XML declaration at the start of `bytes` names ISO-8859-1 (or Latin-1).
fn declares_latin1(bytes: &[u8]) -> bool {
    let head = &bytes[..bytes.len().min(256)];
    if !head.starts_with(b"<?xml") {
        return false;
    }
    let Some(end) = head.windows(2).position(|w| w == b"?>") else {
        return false;
    };
    let declaration = String::from_utf8_lossy(&head[..end]).to_ascii_lowercase();
    declaration.split_once("encoding").is_some_and(|(_, rest)| {
        ["iso-8859-1", "iso8859-1", "latin1", "latin-1"]
            .iter()
            .any(|name| rest.contains(name))
    })
}

/// Whether XML 1.0 allows `c` in a document.
fn xml_char(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r')
        || ('\u{20}'..='\u{D7FF}').contains(&c)
        || ('\u{E000}'..='\u{FFFD}').contains(&c)
        || c >= '\u{10000}'
}

/// The tree of `text`, with the text of each element. [`parse_reading`] keeps the text of
/// only some elements.
pub fn parse(text: &str) -> Result<Element, String> {
    parse_reading(text, &|_| true)
}

/// The tree of `text`. An element keeps its text only if `reads_text` holds for its name:
/// the text of another element is read and checked as a part of the answer, but not kept.
/// A field that the caller does not read, for example the description of a book in the
/// review list, can hold most of an answer of `BODY_LIMIT` (64 MiB), and the tree would
/// keep a second copy of it (`docs/security.md`).
pub fn parse_reading(text: &str, reads_text: &dyn Fn(&str) -> bool) -> Result<Element, String> {
    let mut reader = Reader::from_str(text);
    let mut stack: Vec<Element> = Vec::new();
    // For each element of `stack`: whether it keeps its text.
    let mut keeps: Vec<bool> = Vec::new();
    let mut root: Option<Element> = None;
    let mut nodes = 0usize;
    loop {
        let event = reader
            .read_event()
            // Not UI text: an error of the XML of a service, for developers.
            .map_err(|e| format!("invalid XML at byte {}: {e}", reader.buffer_position()))?;
        match event {
            Event::Start(start) => {
                count(&mut nodes)?;
                if stack.len() >= MAX_DEPTH {
                    return Err(format!(
                        // Not UI text: an error of the XML of a service, for developers.
                        "the XML is nested more than {MAX_DEPTH} levels deep"
                    ));
                }
                let element = element(&start, &mut nodes)?;
                keeps.push(reads_text(&element.name));
                stack.push(element);
            }
            Event::Empty(start) => {
                count(&mut nodes)?;
                let element = element(&start, &mut nodes)?;
                close(&mut stack, &mut root, element);
            }
            Event::End(_) => {
                // Not UI text: an error of the XML of a service, for developers.
                let element = stack.pop().ok_or("unexpected end tag")?;
                keeps.pop();
                close(&mut stack, &mut root, element);
            }
            // The text of an element is decoded also when the element does not keep it:
            // the decode is a check of the answer, and of a borrowed text it copies nothing.
            Event::Text(text) if !stack.is_empty() => {
                let text = text.decode().map_err(|e| e.to_string())?;
                if let Some(current) = kept_text(&mut stack, &keeps) {
                    current.push_str(&text);
                }
            }
            Event::CData(data) if !stack.is_empty() => {
                let data = data.decode().map_err(|e| e.to_string())?;
                if let Some(current) = kept_text(&mut stack, &keeps) {
                    current.push_str(&data);
                }
            }
            Event::GeneralRef(reference) if !stack.is_empty() => {
                let name = reference.decode().map_err(|e| e.to_string())?;
                let escaped = format!("&{name};");
                let resolved = quick_xml::escape::unescape(&escaped)
                    // Not UI text: an error of the XML of a service, for developers.
                    .map_err(|e| format!("unknown entity `{name}`: {e}"))?;
                if let Some(current) = kept_text(&mut stack, &keeps) {
                    current.push_str(&resolved);
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    if !stack.is_empty() {
        // Not UI text: an error of the XML of a service, for developers.
        return Err("unclosed element".to_owned());
    }
    // Not UI text: an error of the XML of a service, for developers.
    root.ok_or_else(|| "no root element".to_owned())
}

/// The text of the open element, if it keeps its text.
fn kept_text<'a>(stack: &'a mut [Element], keeps: &[bool]) -> Option<&'a mut String> {
    match keeps.last() {
        Some(true) => stack.last_mut().map(|element| &mut element.text),
        _ => None,
    }
}

fn count(nodes: &mut usize) -> Result<(), String> {
    *nodes += 1;
    if *nodes > MAX_NODES {
        return Err(format!(
            // Not UI text: an error of the XML of a service, for developers.
            "the XML has more than {MAX_NODES} elements and attributes"
        ));
    }
    Ok(())
}

fn element(start: &BytesStart<'_>, nodes: &mut usize) -> Result<Element, String> {
    let name = String::from_utf8_lossy(start.local_name().as_ref()).into_owned();
    let mut attrs = Vec::new();
    for (index, attr) in start.attributes().enumerate() {
        if index >= MAX_ATTRIBUTES {
            return Err(format!(
                // Not UI text: an error of the XML of a service, for developers.
                "the element `{name}` has more than {MAX_ATTRIBUTES} attributes"
            ));
        }
        count(nodes)?;
        let attr = attr.map_err(|e| e.to_string())?;
        let key = String::from_utf8_lossy(attr.key.local_name().as_ref()).into_owned();
        // Decoded and unescaped, with its white space: `Attribute::unescape_value` of
        // quick-xml 0.40 and later also normalizes the white space of the value.
        let value = std::str::from_utf8(&attr.value)
            .map_err(|e| quick_xml::Error::from(quick_xml::encoding::EncodingError::from(e)))
            .and_then(|value| quick_xml::escape::unescape(value).map_err(quick_xml::Error::from))
            .map_err(|e| e.to_string())?;
        attrs.push((key, value.into_owned()));
    }
    Ok(Element {
        name,
        attrs,
        ..Element::default()
    })
}

fn close(stack: &mut [Element], root: &mut Option<Element>, element: Element) {
    match stack.last_mut() {
        Some(parent) => parent.children.push(element),
        None => {
            if root.is_none() {
                *root = Some(element);
            }
        }
    }
}

#[cfg(test)]
#[path = "xml_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "xml_deep_nesting_tests.rs"]
mod xml_deep_nesting_tests;

#[cfg(test)]
#[path = "xml_decode_tests.rs"]
mod xml_decode_tests;

#[cfg(test)]
#[path = "xml_kept_texts_tests.rs"]
mod xml_kept_texts_tests;
