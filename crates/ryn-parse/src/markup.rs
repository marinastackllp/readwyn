use std::ops::Range;

const KEPT_TAGS: [&str; 6] = ["p", "br", "i", "b", "em", "strong"];

const DROPPED_CONTENT: [&str; 2] = ["script", "style"];

pub fn next_tag(text: &str) -> Option<Range<usize>> {
    let mut from = 0;
    while let Some(offset) = text[from..].find('<') {
        let start = from + offset;
        let inside = &text[start + 1..];
        if inside.starts_with('!') {
            return inside.find('>').map(|end| start..start + end + 2);
        }
        let name = inside.strip_prefix(['/', '?']).unwrap_or(inside);
        if name.starts_with(|c: char| c.is_ascii_alphabetic())
            && let Some(end) = inside.find(['<', '>'])
            && inside[end..].starts_with('>')
        {
            return Some(start..start + end + 2);
        }
        from = start + 1;
    }
    None
}

pub fn plain_formatting(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    let mut skip_until: Option<String> = None;
    while let Some(open) = rest.find('<') {
        let (before, after) = rest.split_at(open);
        if skip_until.is_none() {
            out.push_str(before);
        }
        let tail = &after[1..];
        let closing = tail.starts_with('/');
        let name: String = tail
            .trim_start_matches('/')
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric())
            .collect::<String>()
            .to_ascii_lowercase();
        let declaration = skip_until.is_none() && opens_declaration(tail);
        if !declaration && !name.starts_with(|c: char| c.is_ascii_alphabetic()) {
            // Before the search for the `>`: else a run of `<` scans the rest of the text once for
            // each `<`.
            if skip_until.is_none() {
                out.push_str("&lt;");
            }
            rest = tail;
            continue;
        }
        let Some(close) = tag_end(after) else {
            if skip_until.is_none() {
                out.push_str(&after.replace('<', "&lt;"));
            }
            rest = "";
            break;
        };
        let inside = &after[1..close];
        rest = &after[close + 1..];
        if let Some(until) = &skip_until {
            if closing && &name == until {
                skip_until = None;
            }
            continue;
        }
        if DROPPED_CONTENT.contains(&name.as_str()) {
            if !closing && !inside.ends_with('/') {
                skip_until = Some(name);
            }
            continue;
        }
        if KEPT_TAGS.contains(&name.as_str()) {
            match (name.as_str(), closing) {
                ("br", _) => out.push_str("<br/>"),
                (_, true) => out.push_str(&format!("</{name}>")),
                (_, false) => out.push_str(&format!("<{name}>")),
            }
        }
    }
    if skip_until.is_none() {
        out.push_str(rest);
    }
    out
}

fn opens_declaration(tail: &str) -> bool {
    tail.starts_with('!')
        || tail
            .strip_prefix('?')
            .is_some_and(|name| name.starts_with(|c: char| c.is_ascii_alphabetic()))
}

pub fn comment_end(text: &str) -> Option<usize> {
    let dashes = text
        .strip_prefix("<!")
        .filter(|inside| inside.starts_with("--"))?;
    // From the first dash: `<!-->` and `<!--->` are whole comments.
    dashes.find("-->").map(|at| 2 + at + 3)
}

fn tag_end(tag: &str) -> Option<usize> {
    if tag.starts_with("<!--") {
        return comment_end(tag).map(|end| end - 1);
    }
    if opens_declaration(&tag[1..]) {
        return tag.find('>');
    }
    let mut quote = None;
    for (offset, byte) in tag.bytes().enumerate() {
        match (quote, byte) {
            (None, b'>') => return Some(offset),
            (None, b'"' | b'\'') => quote = Some(byte),
            (Some(open), _) if open == byte => quote = None,
            _ => {}
        }
    }
    None
}

/// A longer description from outside is cut. A real one has some KB; a calibre library and Open
/// Library gave 60 MB and 58 MB.
pub const MAX_DESCRIPTION_BYTES: usize = 1024 * 1024;

/// Only for markup that [`plain_formatting`] or `crate::escape` made: there, each `<` opens a tag
/// and each `&` opens a reference.
pub fn cut_markup(html: &str, max: usize) -> String {
    if html.len() <= max {
        return html.to_owned();
    }
    let mark = crate::cut::CUT_MARK;
    let mut end = crate::cut::floor_boundary(html, max.saturating_sub(mark.len_utf8()));
    let head = &html[..end];
    if let Some(open) = head.rfind('<')
        && !head[open..].contains('>')
    {
        end = open;
    }
    let head = &html[..end];
    if let Some(open) = head.rfind('&')
        && !head[open..].contains(';')
    {
        end = open;
    }
    let mut out = html[..end].to_owned();
    out.push(mark);
    out
}

#[cfg(test)]
#[path = "markup_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "markup_bare_bracket_tests.rs"]
mod bare_bracket_tests;
