/// The levels of entities inside entities that the XML parser (roxmltree 0.20) reads. It refuses a
/// deeper one.
const XML_ENTITY_LEVELS: usize = 10;

/// The deepest recursion of roxmltree, or more. The parser calls itself for each start tag, and
/// reads the value of an entity as XML with the same recursion.
/// The scan must read comments, CDATA sections, instructions, the document type, and quoted values
/// as the parser does.
pub fn xml_nesting(text: &[u8]) -> usize {
    let (deepest, entity) = tag_nesting(text, true);
    deepest.saturating_add(XML_ENTITY_LEVELS.saturating_mul(entity))
}

fn tag_nesting(text: &[u8], doctype: bool) -> (usize, usize) {
    let mut depth = 0usize;
    let mut deepest = 0usize;
    let mut entity = 0usize;
    let mut at = 0usize;
    while let Some(rest) = text.get(at..) {
        let Some(open) = rest.iter().position(|&b| b == b'<') else {
            break;
        };
        at += open;
        let rest = &text[at..];
        if rest.starts_with(b"<!--") {
            at = after(text, at + 4, b"-->");
        } else if rest.starts_with(b"<![CDATA[") {
            at = after(text, at + 9, b"]]>");
        } else if rest.starts_with(b"<?") {
            at = after(text, at + 2, b"?>");
        } else if doctype && rest.starts_with(b"<!DOCTYPE") {
            let (end, values) = doctype_end(text, at + 9);
            entity = entity.max(values);
            at = end;
        } else if rest.starts_with(b"<!") {
            at = after(text, at + 2, b">");
        } else if rest.starts_with(b"</") {
            depth = depth.saturating_sub(1);
            at = after(text, at + 2, b">");
        } else {
            let (end, empty) = start_tag_end(text, at + 1);
            depth = depth.saturating_add(1);
            deepest = deepest.max(depth);
            if empty {
                depth -= 1;
            }
            at = end;
        }
    }
    (deepest, entity)
}

fn after(text: &[u8], from: usize, needle: &[u8]) -> usize {
    text.get(from..)
        .and_then(|rest| rest.windows(needle.len()).position(|w| w == needle))
        .map_or(text.len(), |found| from + found + needle.len())
}

fn start_tag_end(text: &[u8], from: usize) -> (usize, bool) {
    let mut at = from;
    while let Some(&byte) = text.get(at) {
        match byte {
            b'"' | b'\'' => at = after(text, at + 1, &[byte]),
            b'>' => return (at + 1, at > from && text[at - 1] == b'/'),
            _ => at += 1,
        }
    }
    (text.len(), false)
}

/// As the parser reads it: a declaration of the internal subset that is no entity ends at its first
/// `>`, without quotes.
fn doctype_end(text: &[u8], from: usize) -> (usize, usize) {
    let mut at = from;
    loop {
        match text.get(at).copied() {
            None => return (text.len(), 0),
            Some(quote @ (b'"' | b'\'')) => at = after(text, at + 1, &[quote]),
            Some(b'[') => {
                at += 1;
                break;
            }
            Some(b'>') => return (at + 1, 0),
            Some(_) => at += 1,
        }
    }
    let mut values = 0usize;
    while let Some(rest) = text.get(at..) {
        if rest.is_empty() {
            break;
        }
        if rest.starts_with(b"<!--") {
            at = after(text, at + 4, b"-->");
        } else if rest.starts_with(b"<?") {
            at = after(text, at + 2, b"?>");
        } else if rest.starts_with(b"<!ENTITY") {
            at += 8;
            while let Some(&byte) = text.get(at) {
                match byte {
                    b'"' | b'\'' => {
                        let end = after(text, at + 1, &[byte]);
                        let value = text.get(at + 1..end.saturating_sub(1)).unwrap_or(&[]);
                        values = values.max(tag_nesting(value, false).0);
                        at = end;
                    }
                    b'>' => {
                        at += 1;
                        break;
                    }
                    _ => at += 1,
                }
            }
        } else if rest.starts_with(b"<!") {
            at = after(text, at + 2, b">");
        } else if rest.starts_with(b"]") {
            return (after(text, at + 1, b">"), values);
        } else {
            at += 1;
        }
    }
    (text.len(), values)
}

#[cfg(test)]
#[path = "xml_nesting_tests.rs"]
mod tests;
