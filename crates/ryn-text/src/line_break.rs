//! The places where a line may break without a space: in Japanese, Chinese, or Korean
//! text, and after a hyphen. GPUI breaks the lines of most UI text. Readwyn breaks the lines
//! itself in these places, and each uses this rule: the reader layout of `ryn-view`
//! (`docs/reading/reader.md`, "Japanese, Chinese, and Korean"), the fitted text of `ryn-ui`
//! (`fit::fit_text` and the lines of the lookup panel), the title size of a drawn cover, the
//! spine titles and the plain covers of the 3D library (`ryn-render3d`), and the cut of the
//! first lines of `ryn-quicklook`. The vendored GPUI cannot depend on Readwyn: its wrapper
//! has its own copy of the same rule (`vendor/gpui/READWYN.md`, "The line breaks of
//! Japanese, Chinese, and Korean"). If you change the rule, change both copies and their
//! tests.
//!
//! - Japanese and Chinese write no spaces between words. A line may break between two of
//!   their characters ([`breaks_between_characters`]), and between such a character and a
//!   neighbour of another script.
//! - A line never starts with a character of [`may_not_start_line`] and never ends with a
//!   character of [`may_not_end_line`].
//! - A run of digits or of Latin letters keeps the rules of its own script: no break
//!   inside it.
//! - Korean writes spaces between words ([`is_hangul`]). A Korean word breaks only at a
//!   space, as a word of Latin text, and inside the word only if the word alone is wider
//!   than the line. The system UIs of macOS and Windows break Korean the same way.
//! - The other scripts keep their rules: a break at a space, and inside a word only if the
//!   word alone is wider than the line.
//! - A word of any script may break after a hyphen before a letter: "heart-" / "beats"
//!   ([`breaks_after_hyphen`]), as a browser breaks it (`BookHighlights.dc.html`). No other
//!   hyphen is added, and a line does not break before a hyphen. A hyphen between a Latin
//!   name and a suffix of another script ("calibre-இலிருந்து") is not such a place.
//! - An opening parenthesis "(" right after a letter of a script that separates its words
//!   with spaces does not start a line: the Korean particle pairs "을(를)", "이(가)", and
//!   "은(는)", and the Latin plural "Transcript(s)". This rule never breaks there, because
//!   Korean and Latin text break only at a space. GPUI has the same rule
//!   (`vendor/gpui/READWYN.md`, "The change: a parenthesis after a letter"). After a Han
//!   character or a kana, a line still breaks before "(" by the rule of Japanese and
//!   Chinese.

/// True for a character of a script that writes no spaces between its words, where a line
/// may break between any two characters: the Han ideographs, Hiragana, Katakana,
/// Bopomofo, Yi, the CJK punctuation and symbols, and the full-width and half-width forms
/// (other than the half-width Hangul). Hangul is not one of them ([`is_hangul`]).
pub fn breaks_between_characters(c: char) -> bool {
    matches!(c,
        // CJK Radicals Supplement, Kangxi Radicals, Ideographic Description Characters,
        // CJK Symbols and Punctuation, Hiragana, Katakana, Bopomofo
        '\u{2E80}'..='\u{2FFF}'
        | '\u{3000}'..='\u{312F}'
        // Kanbun, Bopomofo Extended, CJK Strokes, Katakana Phonetic Extensions, Enclosed
        // CJK Letters and Months, CJK Compatibility, CJK Unified Ideographs Extension A
        | '\u{3190}'..='\u{4DBF}'
        // CJK Unified Ideographs, Yi Syllables and Radicals
        | '\u{4E00}'..='\u{A4CF}'
        // CJK Compatibility Ideographs
        | '\u{F900}'..='\u{FAFF}'
        // Vertical Forms, CJK Compatibility Forms, Small Form Variants
        | '\u{FE10}'..='\u{FE1F}'
        | '\u{FE30}'..='\u{FE6F}'
        // Halfwidth and Fullwidth Forms, without the half-width Hangul
        | '\u{FF00}'..='\u{FF9F}'
        | '\u{FFE0}'..='\u{FFEF}'
        // Kana Supplement, Kana Extended-A, Small Kana Extension
        | '\u{1B000}'..='\u{1B16F}'
        // CJK Unified Ideographs Extension B and later, CJK Compatibility Ideographs
        // Supplement
        | '\u{20000}'..='\u{3FFFF}'
    )
}

/// True for a letter of Hangul: the syllables, the jamo, and the half-width forms. Korean
/// separates its words with spaces.
pub fn is_hangul(c: char) -> bool {
    matches!(c,
        '\u{1100}'..='\u{11FF}'
        | '\u{3130}'..='\u{318F}'
        | '\u{A960}'..='\u{A97F}'
        | '\u{AC00}'..='\u{D7FF}'
        | '\u{FFA0}'..='\u{FFDC}'
    )
}

/// True for a character that may not start a line: a closing bracket or quote, a full stop,
/// a comma, a colon, a question or exclamation mark, the middle dot of Japanese, the
/// separator dot "·" (`ryn_api::text_units::dots_after_words`), the prolonged sound mark,
/// an iteration mark, an ellipsis, a small kana, a mark that joins the character before it
/// (a combining mark, a variation selector, the zero width joiner), and the word joiner
/// U+2060, which joins the characters on both sides of it.
pub fn may_not_start_line(c: char) -> bool {
    matches!(c,
        // Closing brackets and quotes
        '」' | '』' | '）' | '］' | '｝' | '〕' | '〉' | '》' | '】' | '〙' | '〗' | '〟'
        | '\u{2019}' | '\u{201D}' | '｠' | '»' | ')' | ']' | '}'
        // Full stops, commas, colons, question and exclamation marks
        | '、' | '。' | '，' | '．' | '・' | '：' | '；' | '？' | '！'
        | '.' | ',' | ':' | ';' | '?' | '!'
        // The separator dot, also right after a word: "어린이·청소년" of Korean
        | '·'
        // The prolonged sound mark, the iteration marks, the ellipses
        | 'ー' | '々' | '〻' | 'ゝ' | 'ゞ' | 'ヽ' | 'ヾ' | '…' | '‥'
        // The small kana
        | 'ぁ' | 'ぃ' | 'ぅ' | 'ぇ' | 'ぉ' | 'っ' | 'ゃ' | 'ゅ' | 'ょ' | 'ゎ' | 'ゕ' | 'ゖ'
        | 'ァ' | 'ィ' | 'ゥ' | 'ェ' | 'ォ' | 'ッ' | 'ャ' | 'ュ' | 'ョ' | 'ヮ' | 'ヵ' | 'ヶ'
        | '\u{31F0}'..='\u{31FF}'
        // The marks that join the character before them: combining marks, the combining
        // voiced sound marks of kana, the zero width joiner, and the variation selectors
        | '\u{0300}'..='\u{036F}'
        | '\u{20D0}'..='\u{20FF}'
        | '\u{3099}'..='\u{309A}'
        | '\u{200D}'
        | '\u{2060}'
        | '\u{FE00}'..='\u{FE0F}'
        | '\u{E0100}'..='\u{E01EF}'
    )
}

/// True for a character that may not end a line: an opening bracket or quote, also the low
/// quotation marks that open a quote in German and Polish ("„", "‚"), and the word joiner
/// U+2060 ([`may_not_start_line`]).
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

/// True if a line may break between `before` and `after`, two characters next to each
/// other without a space, with `previous` the character before `before` (`None` at the
/// start of the text): by the rule of Japanese and Chinese ([`breaks_beside_cjk`]), or
/// after a hyphen ([`breaks_after_hyphen`]). A space is never one of them: the caller
/// breaks at a space by the rule of its own script.
pub fn breaks_between(previous: Option<char>, before: char, after: char) -> bool {
    breaks_beside_cjk(before, after)
        || previous.is_some_and(|previous| breaks_after_hyphen(previous, before, after))
}

/// True if a line may break between `before` and `after` by the rule of Japanese and
/// Chinese: one of them is a character of [`breaks_between_characters`], `before` may end
/// a line, and `after` may start one.
pub fn breaks_beside_cjk(before: char, after: char) -> bool {
    !before.is_whitespace()
        && !after.is_whitespace()
        && (breaks_between_characters(before) || breaks_between_characters(after))
        && !may_not_end_line(before)
        && !may_not_start_line(after)
}

/// True for a hyphen that a line may end with: the hyphen-minus `-` and the hyphen U+2010.
/// A dash, a minus sign, and the non-breaking hyphen U+2011 are not.
pub fn is_hyphen(c: char) -> bool {
    matches!(c, '-' | '\u{2010}')
}

/// True if a line may break after `hyphen`, before the letter `after`, with `previous` the
/// character before the hyphen: the compound "heart-beats" breaks as "heart-" / "beats",
/// without another hyphen. No break comes before a digit ("1990-1995"), a punctuation
/// mark, or another hyphen ("--"). No break comes either where the hyphen joins a
/// character of Latin text ([`is_latin_text`]) and a letter of another script: a Latin
/// name or a number with a suffix ("calibre-இலிருந்து", "Kobo-இல்", "5-இல்"), or a Latin
/// word after a word of another script: it stays one word. A compound of one script
/// ("heart-beats", "அறிவியல்-புனைவு") still breaks after its hyphen.
pub fn breaks_after_hyphen(previous: char, hyphen: char, after: char) -> bool {
    is_hyphen(hyphen)
        && after.is_alphabetic()
        && !may_not_start_line(after)
        && is_latin_text(previous) == is_latin_text(after)
}

/// True for a character of Latin text, for the rule of a hyphen ([`breaks_after_hyphen`]):
/// ASCII, Latin-1, Latin Extended-A and -B, Latin Extended Additional, and the general
/// punctuation. The letters, digits, and marks of the other scripts are not.
pub fn is_latin_text(c: char) -> bool {
    matches!(c, '\0'..='\u{024F}' | '\u{1E00}'..='\u{1EFF}' | '\u{2000}'..='\u{206F}')
}

/// True if a word wider than its line may break after `c` without a hyphen: an address, a
/// path, or a number breaks after "/", ".", "-", "?", or "&" ("standardebooks.org/" /
/// "ebooks").
pub fn breaks_after_in_long_word(c: char) -> bool {
    matches!(c, '/' | '.' | '-' | '?' | '&')
}

/// The byte offsets of `text` where a line may break without a space ([`breaks_between`]),
/// in order. A break at a space is not in the list.
pub fn break_points(text: &str) -> Vec<usize> {
    let mut points = Vec::new();
    let mut previous: Option<char> = None;
    let mut before: Option<char> = None;
    for (at, c) in text.char_indices() {
        if before.is_some_and(|b| breaks_between(previous, b, c)) {
            points.push(at);
        }
        previous = before;
        before = Some(c);
    }
    points
}

/// True for a space where a line may break: a white space other than the no-break spaces
/// (U+00A0, U+202F, U+2007), which join two words ("20\u{a0}Oct",
/// `ryn_api::text_units::dots_after_words`). No line breaks on either side of a no-break
/// space, also after a Han character ("8月\u{a0}2026"). GPUI gives no break beside it
/// either (`vendor/gpui/READWYN.md`, "The change: no break at a no-break space").
pub fn breaks_at_space(c: char) -> bool {
    c.is_whitespace() && !matches!(c, '\u{00A0}' | '\u{202F}' | '\u{2007}')
}

/// The parts of `text` that a line never breaks inside, in order: the words between the
/// spaces where a line may break ([`breaks_at_space`]), cut again at each place of
/// [`break_points`]. Each part comes with `true` if a
/// space comes before it in `text` (never for the first part). "「本」です。 two" gives
/// "「本」", "で", "す。", and "two" after a space.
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
