//! The markup of a description from outside (a book file, a metadata source): only the tags
//! of plain formatting stay (`docs/security.md`, "Outbound connections"). [`next_tag`] is
//! the rule of the texts that lose all their tags: which `<` opens a tag, and which is text.

use std::ops::Range;

/// The tags that [`plain_formatting`] keeps, without their attributes.
const KEPT_TAGS: [&str; 6] = ["p", "br", "i", "b", "em", "strong"];

/// The elements whose content [`plain_formatting`] drops with them: their content is code.
const DROPPED_CONTENT: [&str; 2] = ["script", "style"];

/// The range of the first tag of `text`, from its `<` to the end of its `>`, or `None` if
/// no tag is in `text`. A `<` opens a tag if a letter, `/` and a letter, `?` and a letter,
/// or `!` follows, and if a `>` comes before the next `<` (after `!`, a comment can hold a
/// `<`). Each other `<` is text, for example in "<3", "</3", "a < b", and "X<Y": a person
/// writes it, and the words after it must stay.
///
/// A loop that goes on after each tag takes a time that is linear in the length of the
/// text: each call scans the text to the end of its tag once.
pub fn next_tag(text: &str) -> Option<Range<usize>> {
    let mut from = 0;
    while let Some(offset) = text[from..].find('<') {
        let start = from + offset;
        let inside = &text[start + 1..];
        if inside.starts_with('!') {
            // Without a ">" here, no later "<" opens a tag either.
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

/// `text` with only the tags of plain formatting (`p`, `br`, `i`, `b`, `em`, `strong`),
/// without their attributes. Every other tag goes, and the content of `script` and `style`
/// goes too. So no element, attribute, link, or address of `text` stays: a script, an event
/// attribute, a form, an image, a style sheet, or a link of another scheme. A `<` that opens
/// no tag becomes `&lt;`: the name of a tag starts with a letter, so "<3" is text.
///
/// Each byte of the text is scanned a bounded number of times, so the time is linear in the
/// length of the text.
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
        if !name.starts_with(|c: char| c.is_ascii_alphabetic()) {
            // A "<" that opens no tag is text. The search for its ">" does not run, so
            // a run of "<" does not scan the rest of the text once for each "<".
            if skip_until.is_none() {
                out.push_str("&lt;");
            }
            rest = tail;
            continue;
        }
        let Some(close) = tag_end(after) else {
            // No ">" ends the tag, so no later "<" opens a tag either: the rest is text.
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

/// The offset of the `>` that ends the tag at the start of `tag`: the first `>` outside the
/// quotes of an attribute value, so a `>` in a value does not end the tag early.
fn tag_end(tag: &str) -> Option<usize> {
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

/// The longest description that the app keeps of a source from outside, in bytes: 1 MiB.
/// A longer description is cut and ends in "…" (`crate::cut`, [`cut_markup`]). A real
/// description has some KB. A default value of a calibre library gave a description of
/// 60 MB for each book, and an answer of Open Library a description of 58 MB; the app writes
/// each description into the log and the cache (`docs/security.md`).
pub const MAX_DESCRIPTION_BYTES: usize = 1024 * 1024;

/// `html` cut to at most `max` bytes, with "…" at the end of a cut, for markup that
/// [`plain_formatting`] or an escape of `crate::escape` made: there, each `<` opens a tag
/// and each `&` opens a character reference. The cut never leaves a part of a tag or of a
/// character reference: it ends before the `<` or the `&` that it would cut. A tag that the
/// cut leaves open stays open. An `html` of at most `max` bytes stays as it is.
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
