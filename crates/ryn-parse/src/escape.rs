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

/// In HTML, browsers read the CSS without its references, so the `>` of `a > b` stays. XML does not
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

/// A parser that normalizes attribute values changes plain white space.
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
