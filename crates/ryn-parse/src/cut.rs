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
