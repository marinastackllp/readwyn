//! Units of the text of the UI that a line does not break inside: a path or a key in a
//! sentence, and a separator dot with the word before it. The rules of a line break are
//! in `ryn_text::line_break`; the word joiner comes from `ryn_parse::chars`, the home of
//! the invisible characters of a word.
//!
//! Do not join a word of another script to a Latin word with a word joiner ([`unbroken`] of
//! "Middlemarch - ஹைலைட்டுகள்.md"). Give the text the room of its line instead: the Export
//! menu of the highlights takes the width of its file names. On Linux, GPUI shapes the
//! letters of the other script in a run of their own (`docs/ui/gpui.md`, "A word of two
//! scripts on Linux"), so a no-break space that joins two words of two scripts
//! ("Readwyn\u{a0}→\u{a0}சாதனம்") draws right. A mark of no script after a Latin word
//! ("Kindle，", "43%。") is not a word of another script: in Japanese, Chinese, and Korean it
//! takes the font of the language of the app (`vendor/gpui/READWYN.md`, "The fallbacks of a
//! family").

use ryn_parse::chars::WORD_JOINER;

/// `text` as one unit that a line does not break inside: a path or a file name in a
/// sentence ("~/Calibre Library"). Each space becomes a no-break space, and a word joiner
/// (U+2060) joins each ASCII punctuation mark to its neighbours: GPUI breaks a line before
/// and after "/" (`vendor/gpui/READWYN.md`). A line breaks inside the unit only if the
/// unit alone is wider than the line.
pub fn unbroken(text: &str) -> String {
    let mut joined = String::with_capacity(text.len() * 2);
    let mut previous: Option<char> = None;
    for c in text.chars() {
        if let Some(before) = previous
            && (before.is_ascii_punctuation() || c.is_ascii_punctuation())
        {
            joined.push(WORD_JOINER);
        }
        joined.push(if c == ' ' { '\u{00A0}' } else { c });
        previous = Some(c);
    }
    joined
}

/// `text` with each separator dot ("·") kept on the line of the word before it: the space
/// before the dot becomes a no-break space and a word joiner (U+2060). A line that starts
/// with the dot reads as a list ("· now: Piranesi"). A line may break after the dot. GPUI
/// (`LineWrapper::may_break_before`) and `ryn_text::line_break::may_not_start_line` start no
/// line with the dot either, also right after a syllable ("어린이·청소년" of
/// `library3d.ftl`). A note after a name in its own element ("Home library · open now" of
/// Settings › Libraries) draws the dot with the name, so that the note wraps without it.
pub fn dots_after_words(text: &str) -> String {
    text.replace(" ·", &format!("\u{00A0}{WORD_JOINER}·"))
}

/// `text` with each step mark ("›") of a path of the settings ("Settings › Reading ›
/// Look Up") kept on the line of the step before it: the space before the mark becomes a
/// no-break space and a word joiner (U+2060). A line that starts with "›" reads as a
/// fault. A line may break after the mark.
pub fn steps_after_words(text: &str) -> String {
    text.replace(" ›", &format!("\u{00A0}{WORD_JOINER}›"))
}

/// `text` with a word joiner (U+2060) at each place where a line may break without a space
/// (`ryn_text::line_break::break_points`): a line breaks inside it only at a space. The month of a
/// date stays whole: "8月" of Chinese and Japanese could break between the digit and "月", and a line
/// never breaks inside a date: the months of a date (`ryn_view::stats::month_short`, `month_name`,
/// and the short month of `ryn_view::format`) are joined. GPUI breaks no line on either side of a
/// word joiner (`vendor/gpui/READWYN.md`, "The change: no break at a no-break space", "The change:
/// the wrap of a line of clusters"), and neither does `ryn_text::line_break`, so a joined text
/// stays whole in a text of GPUI. A text without such a place comes back as it is. The texts are
/// messages, few and kept for the process: each joined text is made once.
pub fn joined(text: &'static str) -> &'static str {
    use std::collections::HashMap;
    use std::sync::{LazyLock, Mutex};
    static JOINED: LazyLock<Mutex<HashMap<&'static str, &'static str>>> =
        LazyLock::new(Mutex::default);
    if ryn_text::line_break::break_points(text).is_empty() {
        return text;
    }
    let mut cache = JOINED.lock().unwrap_or_else(|e| e.into_inner());
    cache
        .entry(text)
        .or_insert_with(|| Box::leak(joined_text(text).into_boxed_str()))
}

/// [`joined`] for a text that a message makes with its arguments: a date of the words of a
/// language, "2026年12月から" of `stats-since-month`, does not break between "2026" and
/// "年". A line breaks inside it only at a space: "Since May 2026" stays as it is. A
/// stored date in a sentence is `ryn_api::details::pubdate_shown`.
/// A place beside a word joiner that is there already ("8\u{2060}月" of a joined month)
/// takes no second one.
pub fn joined_text(text: &str) -> String {
    let points = ryn_text::line_break::break_points(text);
    let mut out = String::with_capacity(text.len() + 3 * points.len());
    let mut start = 0;
    for at in points {
        if text[..at].ends_with(WORD_JOINER) || text[at..].starts_with(WORD_JOINER) {
            continue;
        }
        out.push_str(&text[start..at]);
        out.push(WORD_JOINER);
        start = at;
    }
    out.push_str(&text[start..]);
    out
}

/// `text` with each `unit` in it joined ([`joined_text`]): a name in a sentence that a
/// line does not break inside, while the rest of the sentence keeps its places of a
/// break. The direction "デバイス\u{a0}→\u{a0}Readwyn" in the hint of `sync-moves-back`
/// broke inside "デバイス": its no-break spaces hold only the characters beside them. A
/// text without `unit`, or an empty `unit`, comes back as it is. A name of more than one
/// word that a sentence quotes in an argument is joined after the message with this
/// ([`joined_in_message`] for a message that the UI keeps as `&'static str`). A name that a
/// message writes in its own text ("Export Library", the button of Goodreads) has a
/// no-break space (U+00A0) between its words in each language, English too (the test
/// `a_name_in_a_sentence_keeps_its_words_on_one_line` of
/// `crates/ryn-text/tests/translations.rs`).
pub fn joined_in(text: &str, unit: &str) -> String {
    if unit.is_empty() {
        return text.to_owned();
    }
    text.replace(unit, &joined_text(unit))
}

/// [`joined_in`] with each of `units`, for a message that the UI keeps as `&'static str`:
/// the hint of an option of the Sync page names the direction "デバイス\u{a0}→\u{a0}Readwyn".
/// A text without a unit comes back as it is. The texts are messages, few and kept for the
/// process: each joined text is made once.
pub fn joined_in_message(text: &'static str, units: &[&str]) -> &'static str {
    use std::collections::HashSet;
    use std::sync::{LazyLock, Mutex};
    static MADE: LazyLock<Mutex<HashSet<&'static str>>> = LazyLock::new(Mutex::default);
    let joined = units
        .iter()
        .fold(text.to_owned(), |text, unit| joined_in(&text, unit));
    if joined == text {
        return text;
    }
    let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(found) = made.get(joined.as_str()) {
        return found;
    }
    let leaked: &'static str = Box::leak(joined.into_boxed_str());
    made.insert(leaked);
    leaked
}

#[cfg(test)]
#[path = "text_units_tests.rs"]
mod tests;
