//! The vendored GPUI has its own copy of this rule (`vendor/gpui/READWYN.md`, "The change: the line
//! breaks of Japanese, Chinese, and Korean"). If you change the rule, change both copies and their
//! tests.

use std::borrow::Cow;

pub fn breaks_between_characters(c: char) -> bool {
    matches!(c,
        '\u{2E80}'..='\u{2FFF}'
        | '\u{3000}'..='\u{312F}'
        | '\u{3190}'..='\u{4DBF}'
        | '\u{4E00}'..='\u{A4CF}'
        | '\u{F900}'..='\u{FAFF}'
        | '\u{FE10}'..='\u{FE1F}'
        | '\u{FE30}'..='\u{FE6F}'
        | '\u{FF00}'..='\u{FF9F}'
        | '\u{FFE0}'..='\u{FFEF}'
        | '\u{1B000}'..='\u{1B16F}'
        | '\u{20000}'..='\u{3FFFF}'
    )
}

pub fn is_hangul(c: char) -> bool {
    matches!(c,
        '\u{1100}'..='\u{11FF}'
        | '\u{3130}'..='\u{318F}'
        | '\u{A960}'..='\u{A97F}'
        | '\u{AC00}'..='\u{D7FF}'
        | '\u{FFA0}'..='\u{FFDC}'
    )
}

pub fn may_not_start_line(c: char) -> bool {
    matches!(c,
        '」' | '』' | '）' | '］' | '｝' | '〕' | '〉' | '》' | '】' | '〙' | '〗' | '〟'
        | '\u{2019}' | '\u{201D}' | '｠' | '»' | ')' | ']' | '}'
        | '、' | '。' | '，' | '．' | '・' | '：' | '；' | '？' | '！'
        | '.' | ',' | ':' | ';' | '?' | '!'
        | '·'
        | 'ー' | '々' | '〻' | 'ゝ' | 'ゞ' | 'ヽ' | 'ヾ' | '…' | '‥'
        | 'ぁ' | 'ぃ' | 'ぅ' | 'ぇ' | 'ぉ' | 'っ' | 'ゃ' | 'ゅ' | 'ょ' | 'ゎ' | 'ゕ' | 'ゖ'
        | 'ァ' | 'ィ' | 'ゥ' | 'ェ' | 'ォ' | 'ッ' | 'ャ' | 'ュ' | 'ョ' | 'ヮ' | 'ヵ' | 'ヶ'
        | '\u{31F0}'..='\u{31FF}'
        | '\u{0300}'..='\u{036F}'
        | '\u{20D0}'..='\u{20FF}'
        | '\u{3099}'..='\u{309A}'
        | '\u{200D}'
        | '\u{2060}'
        | '\u{FE00}'..='\u{FE0F}'
        | '\u{E0100}'..='\u{E01EF}'
    )
}

pub fn may_not_end_line(c: char) -> bool {
    matches!(
        c,
        '「' | '『'
            | '（'
            | '［'
            | '｛'
            | '〔'
            | '〈'
            | '《'
            | '【'
            | '〘'
            | '〖'
            | '〝'
            | '\u{2018}'
            | '\u{201C}'
            | '\u{201A}'
            | '\u{201E}'
            | '｟'
            | '«'
            | '('
            | '['
            | '{'
            | '\u{2060}'
    )
}

pub fn breaks_between(previous: Option<char>, before: char, after: char) -> bool {
    breaks_beside_cjk(before, after)
        || previous.is_some_and(|previous| breaks_after_hyphen(previous, before, after))
}

pub fn breaks_beside_cjk(before: char, after: char) -> bool {
    !before.is_whitespace()
        && !after.is_whitespace()
        && (breaks_between_characters(before) || breaks_between_characters(after))
        && !may_not_end_line(before)
        && !may_not_start_line(after)
}

pub fn is_hyphen(c: char) -> bool {
    matches!(c, '-' | '\u{2010}')
}

/// A hyphen that joins a Latin name or a number to a suffix of another script ("calibre-இலிருந்து",
/// "5-இல்") is no break: it stays one word.
pub fn breaks_after_hyphen(previous: char, hyphen: char, after: char) -> bool {
    is_hyphen(hyphen)
        && after.is_alphabetic()
        && !may_not_start_line(after)
        && is_latin_text(previous) == is_latin_text(after)
}

/// Only for the pages of a book: the texts of the app keep the rule of the vendored GPUI. A browser
/// also breaks before the dash, but a printed book keeps the dash at the end of the line.
pub fn breaks_after_dash(previous: char, dash: char, after: char) -> bool {
    dash == '—'
        && after != '—'
        && !after.is_whitespace()
        && !matches!(after, '"' | '\'')
        && !may_not_start_line(after)
        && !previous.is_whitespace()
        && !may_not_end_line(previous)
}

pub fn is_latin_text(c: char) -> bool {
    matches!(c, '\0'..='\u{024F}' | '\u{1E00}'..='\u{1EFF}' | '\u{2000}'..='\u{206F}')
}

pub fn breaks_after_in_long_word(c: char) -> bool {
    matches!(c, '/' | '.' | '-' | '?' | '&' | '—')
}

pub fn break_points(text: &str) -> Vec<usize> {
    points_of(text, breaks_between)
}

pub fn book_break_points(text: &str) -> Vec<usize> {
    points_of(text, |previous, before, after| {
        breaks_between(previous, before, after)
            || previous.is_some_and(|previous| breaks_after_dash(previous, before, after))
    })
}

fn points_of(text: &str, breaks: impl Fn(Option<char>, char, char) -> bool) -> Vec<usize> {
    let mut points = Vec::new();
    let mut previous: Option<char> = None;
    let mut before: Option<char> = None;
    for (at, c) in text.char_indices() {
        if before.is_some_and(|b| breaks(previous, b, c)) {
            points.push(at);
        }
        previous = before;
        before = Some(c);
    }
    points
}

/// The bidi class B of Unicode: each side of such a character has its own direction.
pub fn separates_paragraphs(c: char) -> bool {
    matches!(c, '\n' | '\r' | '\u{1c}'..='\u{1e}' | '\u{85}' | '\u{2029}')
}

/// cosmic-text panics on a line of two paragraphs with different directions. Each space has the
/// byte length of its separator: the glyphs give byte offsets in `text`.
pub fn one_paragraph(text: &str) -> Cow<'_, str> {
    if !text.contains(separates_paragraphs) {
        return Cow::Borrowed(text);
    }
    let space = |c: char| match c.len_utf8() {
        1 => ' ',
        2 => '\u{a0}',
        _ => '\u{2005}',
    };
    let spaced = text
        .chars()
        .map(|c| if separates_paragraphs(c) { space(c) } else { c });
    Cow::Owned(spaced.collect())
}

pub fn breaks_at_space(c: char) -> bool {
    c.is_whitespace() && !matches!(c, '\u{00A0}' | '\u{202F}' | '\u{2007}')
}

/// Each part comes with `true` if a space comes before it in `text`.
pub fn unbreakable_parts(text: &str) -> Vec<(bool, &str)> {
    let mut parts = Vec::new();
    let mut spaced = false;
    for word in text.split(breaks_at_space) {
        if word.is_empty() {
            spaced = true;
            continue;
        }
        let mut start = 0;
        for at in break_points(word) {
            parts.push((spaced, &word[start..at]));
            spaced = false;
            start = at;
        }
        parts.push((spaced, &word[start..]));
        spaced = true;
    }
    if let Some(first) = parts.first_mut() {
        first.0 = false;
    }
    parts
}

#[cfg(test)]
#[path = "line_break_tests.rs"]
mod tests;
