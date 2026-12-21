//! Readwyn: the marks of Japanese and Chinese that take the font of the language, not the
//! font of their text (`READWYN.md`, "The fallbacks of a family"). The faces of the UI have
//! a Latin em dash and Latin quotation marks, so these marks never reach a fallback, and
//! next to Han characters they look wrong. The text systems of Linux
//! (`platform/linux/text_system.rs`) and Windows (`platform/windows/direct_write.rs`) apply
//! the same rule: the ranges of `mark_runs` take the family of `mark_family`.

/// The family that draws the dash, the ellipsis, and the quotation marks of
/// Japanese and Chinese (`mark_runs`): the first family of the fallbacks, the font of the
/// language of the app. The faces of the UI have a Latin em dash and Latin quotation marks,
/// narrower than their cells: "——" drew as two dashes with a gap, and "“" and "”" touched
/// the Han characters beside them. The marks of a font of these languages fill their cells.
/// `None` in the other languages. Each text system gets the fallbacks of every font and the
/// language of the app from `PlatformTextSystem::set_fallbacks`.
pub(crate) fn mark_family<'a, S>(families: &'a [S], locale: &str) -> Option<&'a S> {
    let language = locale.split(['-', '_']).next().unwrap_or_default();
    if matches!(language, "ja" | "zh") {
        families.first()
    } else {
        None
    }
}

/// Whether a quotation mark (U+2018, U+2019, U+201C, U+201D) opens a quote (`Some(true)`)
/// or closes it (`Some(false)`); `None` for another character. A quotation mark of
/// Japanese and Chinese (`mark_runs`) fills one em, as a Han character does, and stands at
/// the side of its cell next to the text that it quotes: an opening mark at the end of its
/// cell, a closing mark at the start. The fonts of these languages on Linux (Noto Sans CJK)
/// draw the mark so; the fonts of Windows draw it narrow, and the text system of Windows
/// adds the rest of the cell (`DirectWriteState::layout_line`).
pub(crate) fn opens_a_quote(c: char) -> Option<bool> {
    match c {
        '\u{2018}' | '\u{201C}' => Some(true),
        '\u{2019}' | '\u{201D}' => Some(false),
        _ => None,
    }
}

/// The byte ranges of `text` that take the font of Japanese or Chinese
/// (`mark_family`), in order:
/// - two or more dashes in a row (U+2014, U+2015): the dash of these languages ("——"). A
///   single dash keeps the font of its text.
/// - each midline ellipsis (U+22EF): the ellipsis of Chinese ("選取⋯", "忘記 Sid's iMac⋯").
///   The range of its own makes the text system shape the mark apart from a Latin word
///   before it: in a word that starts with Latin letters ("iMac⋯"), rustybuzz (Linux)
///   shapes the font of the language with the script Latin, and Noto Sans CJK then draws
///   its proportional form of "⋯", on the baseline. Alone, or after a Han character, the
///   mark takes its form of the language, in the middle of the line.
/// - a quotation mark (U+2018, U+2019, U+201C, U+201D) with a character of these languages
///   or their dash next to it, outside or inside ("在“详细信息”中"), and the other mark of
///   its pair. A run of marks counts as one ("“‘书’”"). A mark between Latin words
///   ("“Kindle”"), and an apostrophe ("Sid’s"), keep the font of their text.
pub(crate) fn mark_runs(text: &str) -> Vec<std::ops::Range<usize>> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let end_of = |i: usize| chars.get(i + 1).map_or(text.len(), |&(at, _)| at);
    let is_dash = |c: char| matches!(c, '\u{2014}' | '\u{2015}');
    let is_quote = |c: char| opens_a_quote(c).is_some();
    // The dash of the language: each char of a run of two or more dashes. The ellipsis of
    // the language: each "⋯".
    let mut marks = vec![false; chars.len()];
    let mut i = 0;
    while i < chars.len() {
        let run = chars[i..].iter().take_while(|&&(_, c)| is_dash(c)).count();
        if run >= 2 {
            marks[i..i + run].fill(true);
        }
        if chars[i].1 == '\u{22EF}' {
            marks[i] = true;
        }
        i += run.max(1);
    }
    // A run of quotation marks with a character of the language, or the dash of the
    // language, on either side.
    let language = |i: Option<usize>, marks: &[bool]| {
        i.and_then(|i| chars.get(i).map(|&(_, c)| (i, c)))
            .is_some_and(|(i, c)| {
                crate::LineWrapper::breaks_between_characters(c) || (is_dash(c) && marks[i])
            })
    };
    let mut quotes = vec![false; chars.len()];
    let mut i = 0;
    while i < chars.len() {
        let run = chars[i..].iter().take_while(|&&(_, c)| is_quote(c)).count();
        if run > 0 && (language(i.checked_sub(1), &marks) || language(Some(i + run), &marks)) {
            quotes[i..i + run].fill(true);
        }
        i += run.max(1);
    }
    // The other mark of a pair: an opening mark and the next closing mark of its kind. A
    // closing single mark between two letters of a script with spaces is an apostrophe
    // ("Sid’s"), not the end of a pair.
    let apostrophe = |i: usize| {
        let letter = |i: Option<usize>| {
            i.and_then(|i| chars.get(i)).is_some_and(|&(_, c)| {
                c.is_alphanumeric() && !crate::LineWrapper::breaks_between_characters(c)
            })
        };
        letter(i.checked_sub(1)) && letter(Some(i + 1))
    };
    for (open, close) in [('\u{201C}', '\u{201D}'), ('\u{2018}', '\u{2019}')] {
        let mut opened: Option<usize> = None;
        for (i, &(_, c)) in chars.iter().enumerate() {
            if c == open {
                opened = Some(i);
            } else if c == close
                && !apostrophe(i)
                && let Some(first) = opened.take()
                && (quotes[first] || quotes[i])
            {
                quotes[first] = true;
                quotes[i] = true;
            }
        }
    }
    let mut runs: Vec<std::ops::Range<usize>> = Vec::new();
    for (i, &(at, _)) in chars.iter().enumerate() {
        if marks[i] || quotes[i] {
            match runs.last_mut() {
                Some(last) if last.end == at => last.end = end_of(i),
                _ => runs.push(at..end_of(i)),
            }
        }
    }
    runs
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The marks of `text` in the ranges of `mark_runs`.
    fn marked(text: &str) -> Vec<&str> {
        mark_runs(text)
            .into_iter()
            .map(|range| &text[range])
            .collect()
    }

    #[test]
    fn readwyn_the_font_of_the_marks_is_the_first_fallback_in_japanese_and_chinese() {
        let families = ["Microsoft YaHei UI", "Yu Gothic UI"];
        for locale in ["zh-CN", "zh-TW", "zh_Hans", "ja"] {
            assert_eq!(
                mark_family(&families, locale),
                Some(&families[0]),
                "{locale}"
            );
        }
        for locale in ["en", "ko", "ta", "de"] {
            assert_eq!(mark_family(&families, locale), None, "{locale}");
        }
        assert_eq!(mark_family::<&str>(&[], "zh-CN"), None);
    }

    #[test]
    fn readwyn_a_quotation_mark_opens_or_closes() {
        assert_eq!(opens_a_quote('“'), Some(true));
        assert_eq!(opens_a_quote('‘'), Some(true));
        assert_eq!(opens_a_quote('”'), Some(false));
        assert_eq!(opens_a_quote('’'), Some(false));
        assert_eq!(opens_a_quote('"'), None);
        assert_eq!(opens_a_quote('「'), None);
    }

    #[test]
    fn readwyn_the_marks_of_the_language() {
        // Two or more dashes in a row; a single dash keeps the font of its text.
        assert_eq!(marked("a——b—c"), ["——"]);
        assert_eq!(marked("在——《书》"), ["——"]);
        // Each midline ellipsis.
        assert_eq!(marked("iMac\u{22EF} 置\u{22EF}"), ["\u{22EF}", "\u{22EF}"]);
        // A quotation mark next to a Han character, and the other mark of its pair.
        assert_eq!(marked("在“详细信息”中"), ["“", "”"]);
        assert_eq!(marked("要删除“Short unread books”吗?"), ["“", "”"]);
        assert_eq!(marked("“‘书’”"), ["“‘", "’”"]);
        // A quotation mark between Latin words, and an apostrophe.
        assert!(marked("say “Kindle” now, it’s Sid’s").is_empty());
        assert_eq!(marked("书 it’s ‘g’书"), ["‘", "’"]);
    }
}
