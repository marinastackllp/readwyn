//! The cut of a long text to a bound (`docs/security.md`): a text from a file or an answer
//! that is longer than its limit keeps its head, cut at a character, and ends in "…", so
//! the cut shows. Only the head is copied, so a cut of a text of 60 MB takes the memory of
//! its bound. The cut of markup is [`crate::markup::cut_markup`].

/// The mark at the end of a cut text.
pub const CUT_MARK: char = '…';

/// `bytes` as a text, with each byte that is not UTF-8 replaced by U+FFFD. A text longer
/// than `max` bytes is cut at a character to at most `max` bytes and ends in "…". Only the
/// head of a long text is decoded.
pub fn cut_bytes(bytes: &[u8], max: usize) -> String {
    if bytes.len() <= max {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    // A character that the head cuts starts in its last 3 bytes, at `max` or later. The
    // decoding never makes a text shorter, so the cut below drops that character.
    let head = &bytes[..max.saturating_add(3).min(bytes.len())];
    let mut text = String::from_utf8_lossy(head).into_owned();
    text.truncate(floor_boundary(&text, max));
    text.push(CUT_MARK);
    text
}

/// `text`, cut as [`cut_bytes`] cuts it: a text of at most `max` bytes stays as it is.
pub fn cut_text(text: &str, max: usize) -> String {
    if text.len() <= max {
        return text.to_owned();
    }
    let mut head = text[..floor_boundary(text, max)].to_owned();
    head.push(CUT_MARK);
    head
}

/// The largest offset of at most `at` that is a boundary of a character of `text`.
pub(crate) fn floor_boundary(text: &str, at: usize) -> usize {
    let mut end = at.min(text.len());
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    end
}

#[cfg(test)]
#[path = "cut_tests.rs"]
mod tests;
