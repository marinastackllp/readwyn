use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;

pub(crate) fn line_start(text: &str, offset: usize) -> usize {
    text[..offset].rfind('\n').map_or(0, |i| i + 1)
}

pub(crate) fn line_end(text: &str, offset: usize) -> usize {
    text[offset..].find('\n').map_or(text.len(), |i| offset + i)
}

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

/// `selected_utf16` is relative to `new_text`, as in `setMarkedText` of macOS and the caret of a
/// Windows composition.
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

/// If the app put a text above the one of the user, the range stays on the text of the user.
pub(crate) fn range_below(old: &str, new: &str, range: Range<usize>) -> Range<usize> {
    let typed = old.trim();
    let above = new.strip_suffix(typed).unwrap_or_default();
    if typed.is_empty() || !above.ends_with('\n') {
        return range;
    }
    let before = old.len() - old.trim_start().len();
    let moved = |at: usize| above.len() + at.saturating_sub(before);
    moved(range.start)..moved(range.end)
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
