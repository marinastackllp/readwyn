pub const CUT_MARK: char = '…';

pub fn cut_bytes(bytes: &[u8], max: usize) -> String {
    if bytes.len() <= max {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    // A character that the head cuts starts at `max` or later. The decoding never makes a text
    // shorter, so `truncate` drops that character.
    let head = &bytes[..max.saturating_add(3).min(bytes.len())];
    let mut text = String::from_utf8_lossy(head).into_owned();
    text.truncate(floor_boundary(&text, max));
    text.push(CUT_MARK);
    text
}

pub fn cut_text(text: &str, max: usize) -> String {
    if text.len() <= max {
        return text.to_owned();
    }
    let mut head = text[..floor_boundary(text, max)].to_owned();
    head.push(CUT_MARK);
    head
}

/// How many characters before a limit of `max` a cut can go back to a space. Chinese and Japanese
/// have no space at most words, so the last one can be anywhere in the text.
pub fn word_reach(max: usize) -> usize {
    (max / 2).min(100)
}

/// `max` counts characters.
pub fn cut_at_word(text: &str, max: usize) -> &str {
    let Some((end, next)) = text.char_indices().nth(max) else {
        return text;
    };
    let head = &text[..end];
    if next.is_whitespace() {
        return head.trim_end();
    }
    let mut near = head.char_indices().rev().take(word_reach(max));
    let space = near.find(|(_, c)| c.is_whitespace());
    space.map_or(head, |(at, _)| head[..at].trim_end())
}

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
