//! The offsets of the text of a field (`crate::input`): the lines and the words that the
//! keys move by, and the ranges of an edit.

use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;

pub(crate) fn line_start(text: &str, offset: usize) -> usize {
    text[..offset].rfind('\n').map_or(0, |i| i + 1)
}

pub(crate) fn line_end(text: &str, offset: usize) -> usize {
    text[offset..].find('\n').map_or(text.len(), |i| offset + i)
}

/// The word at `offset`, by Unicode word boundaries: a word, a run of spaces, or a
/// punctuation mark. At the end of the text, the last word.
pub(crate) fn word_range(text: &str, offset: usize) -> Range<usize> {
    let mut last = 0..0;
    for (start, segment) in text.split_word_bound_indices() {
        let range = start..start + segment.len();
        if range.contains(&offset) {
            return range;
        }
        last = range;
    }
    last
}

fn is_word(segment: &str) -> bool {
    segment.chars().any(char::is_alphanumeric)
}

/// Where Option+Left goes from `offset`: the start of the word that holds the offset, or
/// of the word before it. Spaces and punctuation are skipped, as in macOS.
pub(crate) fn word_left(text: &str, offset: usize) -> usize {
    text.split_word_bound_indices()
        .rev()
        .find(|(start, segment)| *start < offset && is_word(segment))
        .map_or(0, |(start, _)| start)
}

pub(crate) fn word_right(text: &str, offset: usize) -> usize {
    text.split_word_bound_indices()
        .map(|(start, segment)| (start + segment.len(), segment))
        .find(|(end, segment)| *end > offset && is_word(segment))
        .map_or(text.len(), |(end, _)| end)
}

pub(crate) fn line_range(text: &str, offset: usize, multiline: bool) -> Range<usize> {
    if multiline {
        line_start(text, offset)..line_end(text, offset)
    } else {
        0..text.len()
    }
}

/// The byte offset in `text` of a UTF-16 offset, at most the end of the text.
pub(crate) fn utf8_offset(text: &str, offset_utf16: usize) -> usize {
    let mut bytes = 0;
    let mut utf16_count = 0;
    for ch in text.chars() {
        if utf16_count >= offset_utf16 {
            break;
        }
        utf16_count += ch.len_utf16();
        bytes += ch.len_utf8();
    }
    bytes
}

/// The range of `content` that an edit replaces: the range that the platform gives (in
/// UTF-16), else the marked text, else the selection. It lies inside the content, on char
/// boundaries.
pub(crate) fn edit_range(
    content: &str,
    range_utf16: Option<&Range<usize>>,
    marked: Option<&Range<usize>>,
    selected: &Range<usize>,
) -> Range<usize> {
    let range = range_utf16
        .map(|range| utf8_offset(content, range.start)..utf8_offset(content, range.end))
        .or(marked.cloned())
        .unwrap_or(selected.clone());
    let range = kept_range(content, range);
    range.start..range.end.max(range.start)
}

/// Replaces `range` of `content` with `new_text`. The caret goes after the new text.
pub(crate) fn replace_text(
    content: &str,
    range: Range<usize>,
    new_text: &str,
) -> (String, Range<usize>) {
    let end = range.start + new_text.len();
    (
        content[..range.start].to_owned() + new_text + &content[range.end..],
        end..end,
    )
}

/// Replaces `range` of `content` with the marked text `new_text` of the input method, and
/// gives the new content, the marked range, and the selection. `selected_utf16` is
/// relative to `new_text`, as in `setMarkedText` of macOS and the caret of a Windows
/// composition. Without it, the caret goes after the new text.
pub(crate) fn mark_text(
    content: &str,
    range: Range<usize>,
    new_text: &str,
    selected_utf16: Option<&Range<usize>>,
) -> (String, Option<Range<usize>>, Range<usize>) {
    let (new_content, after) = replace_text(content, range.clone(), new_text);
    let marked = (!new_text.is_empty()).then_some(range.start..after.end);
    let selected = selected_utf16.map_or(after, |selected| {
        let start = range.start + utf8_offset(new_text, selected.start);
        let end = range.start + utf8_offset(new_text, selected.end);
        start..end.max(start)
    });
    (new_content, marked, selected)
}

pub(crate) fn kept_range(text: &str, range: Range<usize>) -> Range<usize> {
    let keep = |mut at: usize| {
        at = at.min(text.len());
        while !text.is_char_boundary(at) {
            at -= 1;
        }
        at
    };
    keep(range.start)..keep(range.end)
}
