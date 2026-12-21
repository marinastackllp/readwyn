//! Writes text into XML and HTML. Each function has its own set of characters:
//!
//! | Function | Becomes an entity | Other |
//! |---|---|---|
//! | [`text`], [`write_text`] | `&`, `<`, `>` | |
//! | [`write_style`] | `&`, `<`, and a `>` after `]]` | A `>` of a child selector stays |
//! | [`write_attr`] | `&`, `<`, `"`, tab, line feed, carriage return | |
//! | [`quoted`] | `&`, `<`, `>`, `"` | |
//! | [`xml`] | `&`, `<`, `>`, `"`, `'` | Drops what XML 1.0 does not allow |

fn write(text: &str, out: &mut String, entity: impl Fn(char) -> Option<&'static str>) {
    let mut start = 0;
    for (i, c) in text.char_indices() {
        if let Some(entity) = entity(c) {
            out.push_str(&text[start..i]);
            out.push_str(entity);
            start = i + c.len_utf8();
        }
    }
    out.push_str(&text[start..]);
}

pub fn write_text(text: &str, out: &mut String) {
    write(text, out, |c| match c {
        '&' => Some("&amp;"),
        '<' => Some("&lt;"),
        '>' => Some("&gt;"),
        _ => None,
    });
}

/// Writes the text of a `style` element. A `>` stays as it is, so that a reader that
/// takes the CSS of the element without its references (as browsers do in HTML) reads
/// the child selector `a > b`. A `>` after `]]` becomes `&gt;`, because XML does not
/// allow `]]>` in text.
pub fn write_style(text: &str, out: &mut String) {
    let mut start = 0;
    for (i, c) in text.char_indices() {
        let entity = match c {
            '&' => "&amp;",
            '<' => "&lt;",
            '>' if text[..i].ends_with("]]") => "&gt;",
            _ => continue,
        };
        out.push_str(&text[start..i]);
        out.push_str(entity);
        start = i + c.len_utf8();
    }
    out.push_str(&text[start..]);
}

pub fn text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    write_text(text, &mut out);
    out
}

/// Writes the value of an attribute in double quotes. Its white space keeps its form in a
/// parser that normalizes attribute values.
pub fn write_attr(text: &str, out: &mut String) {
    write(text, out, |c| match c {
        '&' => Some("&amp;"),
        '<' => Some("&lt;"),
        '"' => Some("&quot;"),
        '\n' => Some("&#10;"),
        '\t' => Some("&#9;"),
        '\r' => Some("&#13;"),
        _ => None,
    });
}

/// Text for an element or an attribute in double quotes.
pub fn quoted(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    write(text, &mut out, |c| match c {
        '&' => Some("&amp;"),
        '<' => Some("&lt;"),
        '>' => Some("&gt;"),
        '"' => Some("&quot;"),
        _ => None,
    });
    out
}

pub fn is_xml_char(c: char) -> bool {
    matches!(c, '\t' | '\n' | '\r' | '\u{20}'..='\u{D7FF}' | '\u{E000}'..='\u{FFFD}' | '\u{10000}'..)
}

/// Text for an XML element or a quoted attribute. A character that XML 1.0 does not
/// allow goes.
pub fn xml(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    write(text, &mut out, |c| match c {
        '&' => Some("&amp;"),
        '<' => Some("&lt;"),
        '>' => Some("&gt;"),
        '"' => Some("&quot;"),
        '\'' => Some("&apos;"),
        c if !is_xml_char(c) => Some(""),
        _ => None,
    });
    out
}

#[cfg(test)]
#[path = "escape_tests.rs"]
mod tests;
