use crate::{FontId, FontRun, Pixels, PlatformTextSystem, SharedString, TextRun, px};
use collections::HashMap;
use std::{iter, sync::Arc};

/// The GPUI line wrapper, used to wrap lines of text to a given width.
pub struct LineWrapper {
    platform_text_system: Arc<dyn PlatformTextSystem>,
    pub(crate) font_id: FontId,
    pub(crate) font_size: Pixels,
    cached_ascii_char_widths: [Option<Pixels>; 128],
    cached_other_char_widths: HashMap<char, Pixels>,
}

impl LineWrapper {
    /// The maximum indent that can be applied to a line.
    pub const MAX_INDENT: u32 = 256;

    pub(crate) fn new(
        font_id: FontId,
        font_size: Pixels,
        text_system: Arc<dyn PlatformTextSystem>,
    ) -> Self {
        Self {
            platform_text_system: text_system,
            font_id,
            font_size,
            cached_ascii_char_widths: [None; 128],
            cached_other_char_widths: HashMap::default(),
        }
    }

    /// Wrap a line of text to the given width with this wrapper's font and font size.
    pub fn wrap_line<'a>(
        &'a mut self,
        fragments: &'a [LineFragment],
        wrap_width: Pixels,
    ) -> impl Iterator<Item = Boundary> + 'a {
        let mut width = px(0.);
        let mut first_non_whitespace_ix = None;
        let mut indent = None;
        let mut last_candidate_ix = 0;
        let mut last_candidate_width = px(0.);
        let mut last_wrap_ix = 0;
        let mut prev_c = '\0';
        // Readwyn: the character before `prev_c`, for the rule of a hyphen.
        let mut before_prev_c = '\0';
        // Readwyn: true after a space, false after any other character or an element.
        let mut prev_space = false;
        // Readwyn: the last place of a break inside a unit, and the width before it.
        let mut unit_candidate: Option<(usize, Pixels)> = None;
        let mut index = 0;
        let mut candidates = fragments
            .iter()
            .flat_map(move |fragment| fragment.wrap_boundary_candidates())
            .peekable();
        iter::from_fn(move || {
            for candidate in candidates.by_ref() {
                let ix = index;
                index += candidate.len_utf8();
                let mut new_prev_c = prev_c;
                let item_width = match candidate {
                    WrapBoundaryCandidate::Char { character: c } => {
                        if c == '\n' {
                            continue;
                        }

                        // CJK may not be space separated, e.g.: `Hello world你好世界`
                        // Readwyn: the rules of `may_break_before` (`READWYN.md`).
                        if Self::may_break_before(before_prev_c, prev_c, c)
                            && first_non_whitespace_ix.is_some()
                        {
                            last_candidate_ix = ix;
                            last_candidate_width = width;
                        }
                        // Readwyn: the place of a break inside a unit that is wider than
                        // the line (`READWYN.md`).
                        if Self::breaks_inside_a_unit(before_prev_c, prev_c, c)
                            && first_non_whitespace_ix.is_some()
                        {
                            unit_candidate = Some((ix, width));
                        }

                        if c != ' ' && first_non_whitespace_ix.is_none() {
                            first_non_whitespace_ix = Some(ix);
                        }

                        new_prev_c = c;

                        self.width_for_char(c)
                    }
                    WrapBoundaryCandidate::Element {
                        width: element_width,
                        ..
                    } => {
                        if prev_c == ' ' && first_non_whitespace_ix.is_some() {
                            last_candidate_ix = ix;
                            last_candidate_width = width;
                        }

                        if first_non_whitespace_ix.is_none() {
                            first_non_whitespace_ix = Some(ix);
                        }

                        element_width
                    }
                };

                width += item_width;
                // Readwyn: the one space after a word hangs at the end of the line, so
                // the next line starts with the next word. A further space that does
                // not fit starts the next line itself (`READWYN.md`).
                let is_space = matches!(candidate, WrapBoundaryCandidate::Char { character: ' ' });
                let hangs = is_space && !prev_space && first_non_whitespace_ix.is_some();
                prev_space = is_space;
                // Readwyn: the character before the next one, also after a break here.
                // GPUI 0.2.2 kept the character before this one when it returned a
                // boundary, so the next character saw "「" before it, not "世".
                if matches!(candidate, WrapBoundaryCandidate::Char { .. }) {
                    before_prev_c = prev_c;
                }
                prev_c = new_prev_c;
                if width > wrap_width && ix > last_wrap_ix && !hangs {
                    if let (None, Some(first_non_whitespace_ix)) = (indent, first_non_whitespace_ix)
                    {
                        indent = Some(
                            Self::MAX_INDENT.min((first_non_whitespace_ix - last_wrap_ix) as u32),
                        );
                    }

                    if last_candidate_ix > 0 && !is_space {
                        last_wrap_ix = last_candidate_ix;
                        width -= last_candidate_width;
                        // Readwyn: a place inside a unit after the break stays a place of
                        // the next line.
                        unit_candidate = unit_candidate
                            .filter(|(unit_ix, _)| *unit_ix > last_wrap_ix)
                            .map(|(unit_ix, unit_width)| {
                                (unit_ix, unit_width - last_candidate_width)
                            });
                        last_candidate_ix = 0;
                    } else if let Some((unit_ix, unit_width)) = unit_candidate
                        .take()
                        .filter(|(unit_ix, _)| *unit_ix > last_wrap_ix && !is_space)
                    {
                        // Readwyn: a unit wider than the line breaks at its last place
                        // that fits (`READWYN.md`, "The change: a unit wider than the
                        // line").
                        last_wrap_ix = unit_ix;
                        width -= unit_width;
                    } else {
                        last_wrap_ix = ix;
                        width = item_width;
                        last_candidate_ix = 0;
                    }

                    if let Some(indent) = indent {
                        width += self.width_for_char(' ') * indent as f32;
                    }

                    return Some(Boundary::new(last_wrap_ix, indent.unwrap_or(0)));
                }
            }

            None
        })
    }

    /// Truncate a line of text to the given width with this wrapper's font and font size.
    pub fn truncate_line(
        &mut self,
        line: SharedString,
        truncate_width: Pixels,
        truncation_suffix: &str,
        runs: &mut Vec<TextRun>,
    ) -> SharedString {
        let mut width = px(0.);
        let mut suffix_width = truncation_suffix
            .chars()
            .map(|c| self.width_for_char(c))
            .fold(px(0.0), |a, x| a + x);
        let mut char_indices = line.char_indices();
        let mut truncate_ix = 0;
        for (ix, c) in char_indices {
            if width + suffix_width < truncate_width {
                truncate_ix = ix;
            }

            let char_width = self.width_for_char(c);
            width += char_width;

            if width.floor() > truncate_width {
                let result =
                    SharedString::from(format!("{}{}", &line[..truncate_ix], truncation_suffix));
                update_runs_after_truncation(&result, truncation_suffix, runs);

                return result;
            }
        }

        line
    }

    /// Any character in this list should be treated as a word character,
    /// meaning it can be part of a word that should not be wrapped.
    pub(crate) fn is_word_char(c: char) -> bool {
        // ASCII alphanumeric characters, for English, numbers: `Hello123`, etc.
        c.is_ascii_alphanumeric() ||
        // Latin script in Unicode for French, German, Spanish, etc.
        // Latin-1 Supplement
        // https://en.wikipedia.org/wiki/Latin-1_Supplement
        matches!(c, '\u{00C0}'..='\u{00FF}') ||
        // Latin Extended-A
        // https://en.wikipedia.org/wiki/Latin_Extended-A
        matches!(c, '\u{0100}'..='\u{017F}') ||
        // Latin Extended-B
        // https://en.wikipedia.org/wiki/Latin_Extended-B
        matches!(c, '\u{0180}'..='\u{024F}') ||
        // Cyrillic for Russian, Ukrainian, etc.
        // https://en.wikipedia.org/wiki/Cyrillic_script_in_Unicode
        matches!(c, '\u{0400}'..='\u{04FF}') ||
        // Readwyn: the letters and marks of the other scripts that separate words
        // with spaces (`READWYN.md`).
        Self::is_space_separated_script_char(c) ||
        // Readwyn: the no-break space, the narrow no-break space, and the word joiner
        // join two words; a line never breaks at them (`READWYN.md`).
        matches!(c, '\u{00A0}' | '\u{202F}' | '\u{2060}') ||
        // Some other known special characters that should be treated as word characters,
        // e.g. `a-b`, `var_name`, `I'm`, '@mention`, `#hashtag`, `100%`, `3.1415`,
        // `2^3`, `a~b`, `a=1`, `Self::new`, etc.
        matches!(c, '-' | '_' | '.' | '\'' | '$' | '%' | '@' | '#' | '^' | '~' | ',' | '=' | ':') ||
        // `⋯` character is special used in Zed, to keep this at the end of the line.
        matches!(c, '⋯')
    }

    /// Readwyn: a character of a script that separates words with spaces, other than
    /// ASCII, Latin-1, Latin Extended-A and -B, and Cyrillic: its letters, its combining
    /// marks (the vowel signs and the virama of Tamil and Devanagari), and its
    /// punctuation, block by block. A line may break inside a word of such a script
    /// only if the word alone is wider than the line. Hangul is one of them. The scripts
    /// that break between characters (the CJK ideographs, kana, Thai, Lao, Khmer,
    /// Myanmar, and Tibetan) are not here.
    fn is_space_separated_script_char(c: char) -> bool {
        matches!(
            c,
            // IPA Extensions, Spacing Modifier Letters (the Ukrainian apostrophe
            // U+02BC), Combining Diacritical Marks, Greek and Coptic
            '\u{0250}'..='\u{03FF}'
            // Cyrillic Supplement, Armenian, Hebrew, Arabic, Syriac, Arabic
            // Supplement, Thaana, NKo, Samaritan, Mandaic, Syriac Supplement, Arabic
            // Extended-B and -A
            | '\u{0500}'..='\u{08FF}'
            // Devanagari, Bengali, Gurmukhi, Gujarati, Oriya, Tamil, Telugu, Kannada,
            // Malayalam, Sinhala
            | '\u{0900}'..='\u{0DFF}'
            // Georgian
            | '\u{10A0}'..='\u{10FF}'
            // Ethiopic and its Supplement, Cherokee, Unified Canadian Aboriginal
            // Syllabics
            | '\u{1200}'..='\u{167F}'
            // Mongolian
            | '\u{1800}'..='\u{18AF}'
            // Combining Diacritical Marks Extended
            | '\u{1AB0}'..='\u{1AFF}'
            // Cyrillic Extended-C, Georgian Extended, Vedic Extensions, Phonetic
            // Extensions and their Supplement, Combining Diacritical Marks
            // Supplement, Latin Extended Additional (Vietnamese), Greek Extended
            | '\u{1C80}'..='\u{1FFF}'
            // Zero width non-joiner and joiner, inside Persian and Indic words
            | '\u{200C}'..='\u{200D}'
            // Latin Extended-C, Georgian Supplement
            | '\u{2C60}'..='\u{2C7F}'
            | '\u{2D00}'..='\u{2D2F}'
            // Cyrillic Extended-A and -B, Latin Extended-D, Devanagari Extended,
            // Latin Extended-E
            | '\u{2DE0}'..='\u{2DFF}'
            | '\u{A640}'..='\u{A69F}'
            | '\u{A720}'..='\u{A7FF}'
            | '\u{A8E0}'..='\u{A8FF}'
            | '\u{AB30}'..='\u{AB6F}'
            // Alphabetic Presentation Forms (Latin, Armenian, and Hebrew), Arabic
            // Presentation Forms-A, Combining Half Marks, Arabic Presentation Forms-B
            | '\u{FB00}'..='\u{FDFF}'
            | '\u{FE20}'..='\u{FE2F}'
            | '\u{FE70}'..='\u{FEFC}'
            // Hangul: the jamo, the compatibility jamo, the syllables, and the
            // half-width forms. Korean separates its words with spaces.
            | '\u{1100}'..='\u{11FF}'
            | '\u{3130}'..='\u{318F}'
            | '\u{A960}'..='\u{A97F}'
            | '\u{AC00}'..='\u{D7FF}'
            | '\u{FFA0}'..='\u{FFDC}'
        )
    }

    /// Readwyn: true if a line may break before `c`, after `prev`, with `before_prev` the
    /// character before `prev`. The rule of GPUI: at a space before a word character, and
    /// before any other character that is not a space. Readwyn adds a break between a
    /// character of Japanese or Chinese and a word character after it, and a break after
    /// a hyphen before a letter ("heart-" / "beats") of the script of the character
    /// before the hyphen ("calibre-இலிருந்து" does not break), and takes away the breaks
    /// before a character that may not start a line and after a character that may not
    /// end one (`READWYN.md`). A line never breaks on either side of a word joiner
    /// (U+2060), also before a character that is not a word character: "~\u{2060}/" stays
    /// one unit. Nor on either side of a no-break space (U+00A0, U+202F), also after an
    /// ideograph: "8月\u{a0}2026" stays one unit. Nor before "(" right after a letter of a
    /// script that separates its words with spaces: "을(를)" stays one unit.
    pub(crate) fn may_break_before(before_prev: char, prev: char, c: char) -> bool {
        if c == ' ' || Self::joins(prev) || Self::joins(c) {
            return false;
        }
        // Readwyn: German and Polish close a quote with "“" or "‘" ("„Middlemarch“"). Such
        // a mark right after a word character closes the word before it: no break comes
        // before it. An English opening mark follows a space (`READWYN.md`).
        if matches!(c, '\u{201C}' | '\u{2018}') && Self::is_word_char(prev) {
            return false;
        }
        // Readwyn: "(" right after a letter of a script that separates its words with
        // spaces belongs to the word: the Korean particle pair "을(를)", the Latin plural
        // "Transcript(s)". After an ideograph or a kana, the rule of Japanese and Chinese
        // still breaks before it (`READWYN.md`, "The change: a parenthesis after a letter").
        if c == '(' && prev.is_alphabetic() && !Self::breaks_between_characters(prev) {
            return false;
        }
        let gpui = !Self::is_word_char(c) || prev == ' ';
        let after_cjk = Self::breaks_between_characters(prev);
        let after_hyphen = Self::is_hyphen(prev)
            && c.is_alphabetic()
            && Self::is_latin_text(before_prev) == Self::is_latin_text(c);
        (gpui || after_cjk || after_hyphen)
            && !Self::may_not_end_line(prev)
            && !Self::may_not_start_line(c)
    }

    /// Readwyn: true if a line may break before `c` inside a unit that is wider than the
    /// line, after `prev`, with `before_prev` the character before `prev`: after a path
    /// separator ("/" or "\"), also with a word joiner (U+2060) after it, or after a
    /// no-break space (U+00A0, U+202F). Both wraps break a unit at such a place only if no
    /// place of `may_break_before` fits the line, and before the character that overflows
    /// only if no such place fits either: "/Users/admin\" / "Calibre Library-ஐக்", not
    /// "/Users/admin\Calibre Library-ஐ" / "க்" (`READWYN.md`, "The change: a unit wider
    /// than the line").
    pub(crate) fn breaks_inside_a_unit(before_prev: char, prev: char, c: char) -> bool {
        let separator = |c: char| matches!(c, '/' | '\\');
        let after = separator(prev)
            || matches!(prev, '\u{00A0}' | '\u{202F}')
            || (prev == '\u{2060}' && separator(before_prev));
        after && c != ' ' && !Self::joins(c) && !Self::may_not_start_line(c)
    }

    /// Readwyn: a character that joins the characters on its two sides: the word joiner
    /// (U+2060) and the no-break spaces (U+00A0, U+202F). No line breaks beside it.
    fn joins(c: char) -> bool {
        matches!(c, '\u{2060}' | '\u{00A0}' | '\u{202F}')
    }

    /// Readwyn: a hyphen that a line may end with: the hyphen-minus and the hyphen
    /// U+2010. The same rule as `ryn_text::line_break::is_hyphen` of Readwyn.
    fn is_hyphen(c: char) -> bool {
        matches!(c, '-' | '\u{2010}')
    }

    /// Readwyn: a character of Latin text, for the rule of a hyphen: ASCII, Latin-1,
    /// Latin Extended-A and -B, Latin Extended Additional, and the general punctuation. A
    /// hyphen between such a character and a letter of another script joins a name to a
    /// suffix ("calibre-இலிருந்து", "5-இல்"): no line breaks after it. The same rule as
    /// `ryn_text::line_break::is_latin_text` of Readwyn.
    fn is_latin_text(c: char) -> bool {
        matches!(c, '\0'..='\u{024F}' | '\u{1E00}'..='\u{1EFF}' | '\u{2000}'..='\u{206F}')
    }

    /// Readwyn: a character of a script that writes no spaces between its words: the Han
    /// ideographs, Hiragana, Katakana, Bopomofo, Yi, the CJK punctuation and symbols, and
    /// the full-width and half-width forms other than Hangul. The same rule as
    /// `ryn_text::line_break::breaks_between_characters` of Readwyn. The text system of
    /// Linux uses it for the quotation marks of Japanese and Chinese too.
    pub(crate) fn breaks_between_characters(c: char) -> bool {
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

    /// Readwyn: a character that may not start a line: a closing bracket or quote, a full
    /// stop, a comma, a colon, a question or exclamation mark, the middle dot of
    /// Japanese, the separator dot "·", the prolonged sound mark, an iteration mark, an
    /// ellipsis, a small kana, and a mark that joins the character before it. The same
    /// rule as
    /// `ryn_text::line_break::may_not_start_line` of Readwyn.
    fn may_not_start_line(c: char) -> bool {
        matches!(c,
            '」' | '』' | '）' | '］' | '｝' | '〕' | '〉' | '》' | '】' | '〙' | '〗' | '〟'
            | '\u{2019}' | '\u{201D}' | '｠' | '»' | ')' | ']' | '}'
            | '、' | '。' | '，' | '．' | '・' | '：' | '；' | '？' | '！'
            | '.' | ',' | ':' | ';' | '?' | '!' | '·'
            | 'ー' | '々' | '〻' | 'ゝ' | 'ゞ' | 'ヽ' | 'ヾ' | '…' | '‥'
            | 'ぁ' | 'ぃ' | 'ぅ' | 'ぇ' | 'ぉ' | 'っ' | 'ゃ' | 'ゅ' | 'ょ' | 'ゎ' | 'ゕ' | 'ゖ'
            | 'ァ' | 'ィ' | 'ゥ' | 'ェ' | 'ォ' | 'ッ' | 'ャ' | 'ュ' | 'ョ' | 'ヮ' | 'ヵ' | 'ヶ'
            | '\u{31F0}'..='\u{31FF}'
            | '\u{0300}'..='\u{036F}'
            | '\u{20D0}'..='\u{20FF}'
            | '\u{3099}'..='\u{309A}'
            | '\u{200D}'
            | '\u{FE00}'..='\u{FE0F}'
            | '\u{E0100}'..='\u{E01EF}'
        )
    }

    /// Readwyn: a character that may not end a line: an opening bracket or quote, also the
    /// low quotation marks of German and Polish ("„", "‚"). The same rule as
    /// `ryn_text::line_break::may_not_end_line` of Readwyn.
    fn may_not_end_line(c: char) -> bool {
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
        )
    }

    #[inline(always)]
    fn width_for_char(&mut self, c: char) -> Pixels {
        if (c as u32) < 128 {
            if let Some(cached_width) = self.cached_ascii_char_widths[c as usize] {
                cached_width
            } else {
                let width = self.compute_width_for_char(c);
                self.cached_ascii_char_widths[c as usize] = Some(width);
                width
            }
        } else if let Some(cached_width) = self.cached_other_char_widths.get(&c) {
            *cached_width
        } else {
            let width = self.compute_width_for_char(c);
            self.cached_other_char_widths.insert(c, width);
            width
        }
    }

    fn compute_width_for_char(&self, c: char) -> Pixels {
        let mut buffer = [0; 4];
        let buffer = c.encode_utf8(&mut buffer);
        self.platform_text_system
            .layout_line(
                buffer,
                self.font_size,
                &[FontRun {
                    len: buffer.len(),
                    font_id: self.font_id,
                }],
            )
            .width
    }
}

fn update_runs_after_truncation(result: &str, ellipsis: &str, runs: &mut Vec<TextRun>) {
    let mut truncate_at = result.len() - ellipsis.len();
    for (run_index, run) in runs.iter_mut().enumerate() {
        if run.len <= truncate_at {
            truncate_at -= run.len;
        } else {
            run.len = truncate_at + ellipsis.len();
            runs.truncate(run_index + 1);
            break;
        }
    }
}

/// A fragment of a line that can be wrapped.
pub enum LineFragment<'a> {
    /// A text fragment consisting of characters.
    Text {
        /// The text content of the fragment.
        text: &'a str,
    },
    /// A non-text element with a fixed width.
    Element {
        /// The width of the element in pixels.
        width: Pixels,
        /// The UTF-8 encoded length of the element.
        len_utf8: usize,
    },
}

impl<'a> LineFragment<'a> {
    /// Creates a new text fragment from the given text.
    pub fn text(text: &'a str) -> Self {
        LineFragment::Text { text }
    }

    /// Creates a new non-text element with the given width and UTF-8 encoded length.
    pub fn element(width: Pixels, len_utf8: usize) -> Self {
        LineFragment::Element { width, len_utf8 }
    }

    fn wrap_boundary_candidates(&self) -> impl Iterator<Item = WrapBoundaryCandidate> {
        let text = match self {
            LineFragment::Text { text } => text,
            LineFragment::Element { .. } => "\0",
        };
        text.chars().map(move |character| {
            if let LineFragment::Element { width, len_utf8 } = self {
                WrapBoundaryCandidate::Element {
                    width: *width,
                    len_utf8: *len_utf8,
                }
            } else {
                WrapBoundaryCandidate::Char { character }
            }
        })
    }
}

enum WrapBoundaryCandidate {
    Char { character: char },
    Element { width: Pixels, len_utf8: usize },
}

impl WrapBoundaryCandidate {
    pub fn len_utf8(&self) -> usize {
        match self {
            WrapBoundaryCandidate::Char { character } => character.len_utf8(),
            WrapBoundaryCandidate::Element { len_utf8: len, .. } => *len,
        }
    }
}

/// A boundary between two lines of text.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Boundary {
    /// The index of the last character in a line
    pub ix: usize,
    /// The indent of the next line.
    pub next_indent: u32,
}

impl Boundary {
    fn new(ix: usize, next_indent: u32) -> Self {
        Self { ix, next_indent }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Font, FontFeatures, FontStyle, FontWeight, Hsla, TestAppContext, TestDispatcher, font,
    };
    #[cfg(target_os = "macos")]
    use crate::{TextRun, WindowTextSystem, WrapBoundary};
    use rand::prelude::*;

    fn build_wrapper() -> LineWrapper {
        let dispatcher = TestDispatcher::new(StdRng::seed_from_u64(0));
        let cx = TestAppContext::build(dispatcher, None);
        let id = cx.text_system().resolve_font(&font(".ZedMono"));
        LineWrapper::new(id, px(16.), cx.text_system().platform_text_system.clone())
    }

    fn generate_test_runs(input_run_len: &[usize]) -> Vec<TextRun> {
        input_run_len
            .iter()
            .map(|run_len| TextRun {
                len: *run_len,
                font: Font {
                    family: "Dummy".into(),
                    features: FontFeatures::default(),
                    fallbacks: None,
                    weight: FontWeight::default(),
                    style: FontStyle::Normal,
                },
                color: Hsla::default(),
                background_color: None,
                underline: None,
                strikethrough: None,
            })
            .collect()
    }

    #[test]
    fn test_wrap_line() {
        let mut wrapper = build_wrapper();

        assert_eq!(
            wrapper
                .wrap_line(&[LineFragment::text("aa bbb cccc ddddd eeee")], px(72.))
                .collect::<Vec<_>>(),
            &[
                Boundary::new(7, 0),
                Boundary::new(12, 0),
                Boundary::new(18, 0)
            ],
        );
        assert_eq!(
            wrapper
                .wrap_line(&[LineFragment::text("aaa aaaaaaaaaaaaaaaaaa")], px(72.0))
                .collect::<Vec<_>>(),
            &[
                Boundary::new(4, 0),
                Boundary::new(11, 0),
                Boundary::new(18, 0)
            ],
        );
        assert_eq!(
            wrapper
                .wrap_line(&[LineFragment::text("     aaaaaaa")], px(72.))
                .collect::<Vec<_>>(),
            &[
                Boundary::new(7, 5),
                Boundary::new(9, 5),
                Boundary::new(11, 5),
            ]
        );
        assert_eq!(
            wrapper
                .wrap_line(
                    &[LineFragment::text("                            ")],
                    px(72.)
                )
                .collect::<Vec<_>>(),
            &[
                Boundary::new(7, 0),
                Boundary::new(14, 0),
                Boundary::new(21, 0)
            ]
        );
        assert_eq!(
            wrapper
                .wrap_line(&[LineFragment::text("          aaaaaaaaaaaaaa")], px(72.))
                .collect::<Vec<_>>(),
            &[
                Boundary::new(7, 0),
                Boundary::new(14, 3),
                Boundary::new(18, 3),
                Boundary::new(22, 3),
            ]
        );

        // Test wrapping multiple text fragments
        assert_eq!(
            wrapper
                .wrap_line(
                    &[
                        LineFragment::text("aa bbb "),
                        LineFragment::text("cccc ddddd eeee")
                    ],
                    px(72.)
                )
                .collect::<Vec<_>>(),
            &[
                Boundary::new(7, 0),
                Boundary::new(12, 0),
                Boundary::new(18, 0)
            ],
        );

        // Test wrapping with a mix of text and element fragments
        assert_eq!(
            wrapper
                .wrap_line(
                    &[
                        LineFragment::text("aa "),
                        LineFragment::element(px(20.), 1),
                        LineFragment::text(" bbb "),
                        LineFragment::element(px(30.), 1),
                        LineFragment::text(" cccc")
                    ],
                    px(72.)
                )
                .collect::<Vec<_>>(),
            // Readwyn: "bbb " and the element of 30 px fit the line; the space after
            // the element hangs, so the line breaks before "cccc", not before the
            // element (GPUI 0.2.2 gave 5, 9, 11).
            &[Boundary::new(5, 0), Boundary::new(11, 0)],
        );

        // Test with element at the beginning and text afterward
        assert_eq!(
            wrapper
                .wrap_line(
                    &[
                        LineFragment::element(px(50.), 1),
                        LineFragment::text(" aaaa bbbb cccc dddd")
                    ],
                    px(72.)
                )
                .collect::<Vec<_>>(),
            &[
                Boundary::new(2, 0),
                Boundary::new(7, 0),
                Boundary::new(12, 0),
                Boundary::new(17, 0)
            ],
        );

        // Test with a large element that forces wrapping by itself
        assert_eq!(
            wrapper
                .wrap_line(
                    &[
                        LineFragment::text("short text "),
                        LineFragment::element(px(100.), 1),
                        LineFragment::text(" more text")
                    ],
                    px(72.)
                )
                .collect::<Vec<_>>(),
            // Readwyn: the space after the wide element hangs, so the next line starts
            // with "more", not with the space (GPUI 0.2.2 gave 12 for 13).
            &[
                Boundary::new(6, 0),
                Boundary::new(11, 0),
                Boundary::new(13, 0),
                Boundary::new(18, 0)
            ],
        );
    }

    // Readwyn: a line of a script that separates words with spaces wraps at
    // the space, not inside a word. The test text system gives every
    // character the same width (between 9 and 10.3 px at 16 px).
    #[test]
    fn test_wrap_line_space_separated_scripts() {
        let mut wrapper = build_wrapper();

        // Readwyn: a no-break space joins two words. "New cover · Open\u{a0}Library"
        // breaks before "Open", never inside the name.
        assert_eq!(
            wrapper
                .wrap_line(
                    &[LineFragment::text("New cover · Open\u{a0}Library")],
                    px(176.)
                )
                .collect::<Vec<_>>(),
            &[Boundary::new(13, 0)],
        );

        // Tamil: "பொன்னியின்" is 10 characters (30 bytes), then a space.
        assert_eq!(
            wrapper
                .wrap_line(&[LineFragment::text("பொன்னியின் செல்வன்")], px(144.))
                .collect::<Vec<_>>(),
            &[Boundary::new(31, 0)],
        );

        // Greek: "Καλημέρα" is 8 characters (16 bytes), then a space.
        assert_eq!(
            wrapper
                .wrap_line(&[LineFragment::text("Καλημέρα κόσμε")], px(120.))
                .collect::<Vec<_>>(),
            &[Boundary::new(17, 0)],
        );

        // A word that fills the line exactly: the space after it hangs at the end of
        // the line, and the next line starts with the next word, not with the space.
        assert_eq!(
            wrapper
                .wrap_line(&[LineFragment::text("aaaaaaa bbb")], px(72.))
                .collect::<Vec<_>>(),
            &[Boundary::new(8, 0)],
        );
        assert_eq!(
            wrapper
                .wrap_line(&[LineFragment::text("aaaaaaa   bbb")], px(72.))
                .collect::<Vec<_>>(),
            &[Boundary::new(8, 0)],
        );

        // Only the one space after the last word hangs. Further spaces wrap as
        // before, and the word stays on its line.
        assert_eq!(
            wrapper
                .wrap_line(&[LineFragment::text("aaaaaaa          ")], px(72.))
                .collect::<Vec<_>>(),
            &[Boundary::new(8, 0), Boundary::new(15, 0)],
        );
        assert_eq!(
            wrapper
                .wrap_line(&[LineFragment::text("aa aaaa  bb")], px(72.))
                .collect::<Vec<_>>(),
            &[Boundary::new(8, 0)],
        );

        // CJK still breaks between characters: 7 characters fit in 72 px.
        assert_eq!(
            wrapper
                .wrap_line(&[LineFragment::text("你好世界你好世界")], px(72.))
                .collect::<Vec<_>>(),
            &[Boundary::new(21, 0)],
        );
    }

    // Readwyn: the line breaks of Japanese, Chinese, and Korean (`READWYN.md`). Every
    // character of the test text system has the same width: 3 fit in 33 px, 4 in 43 px,
    // 5 in 52 px, and 6 in 62 px.
    #[test]
    fn test_wrap_line_keeps_the_line_rules_of_chinese_japanese_and_korean() {
        let mut wrapper = build_wrapper();
        // The rule, the text, the width of the line, and the bytes where a line starts.
        let cases: [(&str, &str, f32, &[usize]); 9] = [
            (
                "a full stop never starts a line",
                "你好世界。你好",
                43.,
                &[9],
            ),
            (
                "an opening bracket never ends a line, and a closing bracket never starts one",
                "你好「世界」",
                33.,
                &[6, 12],
            ),
            (
                "the prolonged sound mark stays with the kana before it",
                "あいうコーヒー",
                43.,
                &[9],
            ),
            (
                "a small kana stays with the kana before it",
                "あいうえきょう",
                52.,
                &[12],
            ),
            (
                "a Latin word stays whole, and a line may break on either side of it",
                "日本Hello世界",
                52.,
                &[6, 11],
            ),
            ("a number stays whole", "全部で12345冊", 52., &[9, 14]),
            (
                "Korean breaks at the space between its words",
                "한국 안녕하세요",
                52.,
                &[7],
            ),
            (
                "a Korean word wider than the line breaks inside",
                "안녕하세요반가워요",
                52.,
                &[15],
            ),
            (
                "a closing quote of Latin text never starts a line",
                "ab “cd”",
                62.,
                &[3],
            ),
        ];
        for (rule, text, width, starts) in cases {
            let lines: Vec<Boundary> = wrapper
                .wrap_line(&[LineFragment::text(text)], px(width))
                .collect();
            let expected: Vec<Boundary> = starts.iter().map(|at| Boundary::new(*at, 0)).collect();
            assert_eq!(lines, expected, "{rule}: {text}");
        }
    }

    // Readwyn: German closes a quote with "“" ("„Middlemarch“"), which opens a quote in
    // English. Right after a word character, the mark closes the word: no break comes
    // before it (`READWYN.md`). The low marks "„" and "‚" open a quote: no line ends with
    // them.
    #[test]
    fn test_wrap_line_german_quotes() {
        let mut wrapper = build_wrapper();
        let mut wrap = |text: &str, width: f32| -> Vec<Boundary> {
            wrapper
                .wrap_line(&[LineFragment::text(text)], px(width))
                .collect()
        };

        assert!(!LineWrapper::may_break_before('c', 'h', '\u{201C}'));
        assert!(!LineWrapper::may_break_before('c', 'h', '\u{2018}'));
        assert!(!LineWrapper::may_break_before('a', '\u{201E}', '('));
        assert!(!LineWrapper::may_break_before('a', '\u{201A}', '('));
        // An English opening mark after a space still starts a line.
        assert!(LineWrapper::may_break_before('b', ' ', '\u{201C}'));
        // Seven characters do not fit in 62 px: the quote goes to the next line whole,
        // with its closing mark.
        assert_eq!(wrap("ab „cd“", 62.), &[Boundary::new(3, 0)]);
        assert_eq!(wrap("ab ‚cd‘", 62.), &[Boundary::new(3, 0)]);
    }

    // Readwyn: a line breaks after a hyphen before a letter ("heart-" / "beats"), as
    // `ryn_text::line_break::breaks_after_hyphen` (`READWYN.md`). Every character of the
    // test text system has the same width, between 9 and 10.3 px: "ab cd-ef" fits in
    // 92 px, and 11 characters do not.
    #[test]
    fn test_wrap_line_after_a_hyphen() {
        let mut wrapper = build_wrapper();
        let mut wrap = |text: &str, width: f32| -> Vec<Boundary> {
            wrapper
                .wrap_line(&[LineFragment::text(text)], px(width))
                .collect()
        };

        assert!(LineWrapper::may_break_before('t', '-', 'b'));
        assert!(LineWrapper::may_break_before('t', '\u{2010}', 'b'));
        assert!(!LineWrapper::may_break_before('a', 't', '-'));
        assert!(!LineWrapper::may_break_before('t', '-', '1'));
        assert!(!LineWrapper::may_break_before('t', '-', '-'));
        // The compound breaks after its hyphen, not at the space before it.
        assert_eq!(wrap("ab cd-efghij", 92.), &[Boundary::new(6, 0)]);
        // No break before a digit: the number goes to the next line with its hyphen.
        assert_eq!(wrap("ab cd-12345", 92.), &[Boundary::new(3, 0)]);
        // A hyphen between a Latin name or a number and a suffix of another script is no
        // place of a break, as `ryn_text::line_break::breaks_after_hyphen`: the name goes
        // to the next line with its suffix. A compound of Tamil, with the pulli before its
        // hyphen, still breaks after the hyphen.
        assert!(!LineWrapper::may_break_before('e', '-', 'இ'));
        assert!(!LineWrapper::may_break_before('5', '-', 'இ'));
        assert!(!LineWrapper::may_break_before('\u{0BCD}', '-', 'b'));
        assert!(LineWrapper::may_break_before('\u{0BCD}', '-', 'ப'));
        assert_eq!(wrap("ab cd-இலிரு", 92.), &[Boundary::new(3, 0)]);
        assert_eq!(wrap("ab ல்-இலிரு", 92.), &[Boundary::new(10, 0)]);
    }

    // Readwyn: a word joiner (U+2060) joins a path into one unit, also around "/", which
    // is not a word character (`READWYN.md`): "ab ~/cd" breaks at the space, not after
    // "~".
    #[test]
    fn test_wrap_line_no_break_at_a_word_joiner() {
        let mut wrapper = build_wrapper();
        let mut wrap = |text: &str, width: f32| -> Vec<Boundary> {
            wrapper
                .wrap_line(&[LineFragment::text(text)], px(width))
                .collect()
        };

        assert!(LineWrapper::may_break_before(' ', '~', '/'));
        assert!(!LineWrapper::may_break_before('~', '\u{2060}', '/'));
        assert!(!LineWrapper::may_break_before(' ', '~', '\u{2060}'));
        // The eight characters of the joined path fit in 84 px, and eleven do not: the
        // path goes to the next line whole, not from its "/" on.
        assert_eq!(
            wrap("ab ~\u{2060}/\u{2060}cdef", 84.),
            &[Boundary::new(3, 0)]
        );
    }

    /// Readwyn: a unit that is wider than the line breaks after its last path separator
    /// or no-break space that fits, not inside a word. The joined path
    /// "/Users/admin\Calibre Library-ஐக்" of the import sheet in Tamil broke inside its
    /// case ending on Windows (`READWYN.md`, "The change: a unit wider than the line").
    #[test]
    fn test_wrap_line_a_unit_wider_than_the_line() {
        let mut wrapper = build_wrapper();
        let mut wrap = |text: &str, width: f32| -> Vec<Boundary> {
            wrapper
                .wrap_line(&[LineFragment::text(text)], px(width))
                .collect()
        };

        assert!(LineWrapper::breaks_inside_a_unit('b', '/', 'c'));
        assert!(LineWrapper::breaks_inside_a_unit('/', '\u{2060}', 'c'));
        assert!(LineWrapper::breaks_inside_a_unit('\\', '\u{2060}', 'c'));
        assert!(LineWrapper::breaks_inside_a_unit('e', '\u{a0}', 'L'));
        assert!(!LineWrapper::breaks_inside_a_unit('b', '/', '\u{2060}'));
        assert!(!LineWrapper::breaks_inside_a_unit(
            '\u{a0}', '\u{2060}', '·'
        ));
        assert!(!LineWrapper::breaks_inside_a_unit('b', 'c', 'd'));
        // The unit goes to the next line whole first. "/bc/d" fits in 50 px, and the unit
        // "/bc/defg" does not: it breaks after its second "/", not before "e".
        assert_eq!(
            wrap("a /\u{2060}bc\u{2060}/\u{2060}defg", 50.),
            &[Boundary::new(2, 0), Boundary::new(15, 0)]
        );
        // A unit that fits its line keeps its separators: the line breaks at the space.
        assert_eq!(
            wrap("abc /\u{2060}d\u{2060}/\u{2060}e", 50.),
            &[Boundary::new(4, 0)]
        );
        // Without such a place, the unit breaks before the character that overflows.
        assert_eq!(
            wrap("a bcdefgh", 50.),
            &[Boundary::new(2, 0), Boundary::new(7, 0)]
        );
    }

    // Readwyn: an opening parenthesis right after a letter of a script that separates its
    // words with spaces belongs to the word: the Korean particle pair "을(를)" and the
    // Latin plural "Transcript(s)" (`READWYN.md`, "The change: a parenthesis after a
    // letter"). On 2026-12-16 the Korean captures of Windows broke "“Middlemarch”을" /
    // "(를) 제거하겠습니까?". Every character of the test text system has the same width:
    // 6 fit in 62 px, and 7 do not.
    #[test]
    fn test_wrap_line_parenthesis_after_a_letter() {
        let mut wrapper = build_wrapper();
        let mut wrap = |text: &str, width: f32| -> Vec<Boundary> {
            wrapper
                .wrap_line(&[LineFragment::text(text)], px(width))
                .collect()
        };

        assert!(!LineWrapper::may_break_before('책', '을', '('));
        assert!(!LineWrapper::may_break_before('개', '이', '('));
        assert!(!LineWrapper::may_break_before('p', 't', '('));
        assert!(!LineWrapper::may_break_before('ç', 'ã', '('));
        // A parenthesis after a space still starts a line.
        assert!(LineWrapper::may_break_before('을', ' ', '('));
        // Japanese and Chinese still break before a parenthesis after an ideograph.
        assert!(LineWrapper::may_break_before('本', '本', '('));
        // The word goes to the next line with its pair, not "ab 책을" / "(를)".
        assert_eq!(wrap("ab 책을(를)", 62.), &[Boundary::new(3, 0)]);
        assert_eq!(wrap("ab cde(s)", 62.), &[Boundary::new(3, 0)]);
    }

    // Readwyn: a separator dot ("·") never starts a line (`READWYN.md`, "The change: CJK
    // line breaks"). The Korean genre names put it right after a syllable ("어린이·청소년"
    // of the 3D library), and GPUI broke before it, as before any character that is not a
    // word character: "ab 어린이" / "·청소년". Every character of the test text system has
    // the same width: 6 fit in 62 px, and 7 do not.
    #[test]
    fn test_wrap_line_no_line_starts_with_a_separator_dot() {
        let mut wrapper = build_wrapper();
        let mut wrap = |text: &str, width: f32| -> Vec<Boundary> {
            wrapper
                .wrap_line(&[LineFragment::text(text)], px(width))
                .collect()
        };

        assert!(!LineWrapper::may_break_before('린', '이', '·'));
        assert!(!LineWrapper::may_break_before('S', 'F', '·'));
        assert!(!LineWrapper::may_break_before('e', ' ', '·'));
        // The word goes to the next line with its dot.
        assert_eq!(wrap("ab 어린이·청소년", 62.)[0], Boundary::new(3, 0));
        assert_eq!(wrap("ab 시·희곡·만화", 62.)[0], Boundary::new(3, 0));
    }

    /// Readwyn: a no-break space joins two words, also after an ideograph. The date
    /// "3–25 8月\u{a0}2026" of the stats in Traditional Chinese broke as "3–25 8月" /
    /// "\u{a0}2026" (`READWYN.md`, "The change: no break at a no-break space").
    #[test]
    fn test_wrap_line_no_break_beside_a_no_break_space() {
        let mut wrapper = build_wrapper();
        let mut wrap = |text: &str, width: f32| -> Vec<Boundary> {
            wrapper
                .wrap_line(&[LineFragment::text(text)], px(width))
                .collect()
        };

        for space in ['\u{a0}', '\u{202f}'] {
            assert!(!LineWrapper::may_break_before('8', '月', space));
            assert!(!LineWrapper::may_break_before('月', space, '日'));
            assert!(!LineWrapper::may_break_before('a', space, '('));
        }
        // "ab 月" fits in 84 px, and the whole line does not: the line breaks at the space
        // before "月", not before the no-break space after it.
        assert_eq!(wrap("ab 月\u{a0}2026", 84.), &[Boundary::new(3, 0)]);
    }

    #[test]
    fn test_truncate_line() {
        let mut wrapper = build_wrapper();

        fn perform_test(
            wrapper: &mut LineWrapper,
            text: &'static str,
            result: &'static str,
            ellipsis: &str,
        ) {
            let dummy_run_lens = vec![text.len()];
            let mut dummy_runs = generate_test_runs(&dummy_run_lens);
            assert_eq!(
                wrapper.truncate_line(text.into(), px(220.), ellipsis, &mut dummy_runs),
                result
            );
            assert_eq!(dummy_runs.first().unwrap().len, result.len());
        }

        perform_test(
            &mut wrapper,
            "aa bbb cccc ddddd eeee ffff gggg",
            "aa bbb cccc ddddd eeee",
            "",
        );
        perform_test(
            &mut wrapper,
            "aa bbb cccc ddddd eeee ffff gggg",
            "aa bbb cccc ddddd eee…",
            "…",
        );
        perform_test(
            &mut wrapper,
            "aa bbb cccc ddddd eeee ffff gggg",
            "aa bbb cccc dddd......",
            "......",
        );
    }

    #[test]
    fn test_truncate_multiple_runs() {
        let mut wrapper = build_wrapper();

        fn perform_test(
            wrapper: &mut LineWrapper,
            text: &'static str,
            result: &str,
            run_lens: &[usize],
            result_run_len: &[usize],
            line_width: Pixels,
        ) {
            let mut dummy_runs = generate_test_runs(run_lens);
            assert_eq!(
                wrapper.truncate_line(text.into(), line_width, "…", &mut dummy_runs),
                result
            );
            for (run, result_len) in dummy_runs.iter().zip(result_run_len) {
                assert_eq!(run.len, *result_len);
            }
        }
        // Case 0: Normal
        // Text: abcdefghijkl
        // Runs: Run0 { len: 12, ... }
        //
        // Truncate res: abcd… (truncate_at = 4)
        // Run res: Run0 { string: abcd…, len: 7, ... }
        perform_test(&mut wrapper, "abcdefghijkl", "abcd…", &[12], &[7], px(50.));
        // Case 1: Drop some runs
        // Text: abcdefghijkl
        // Runs: Run0 { len: 4, ... }, Run1 { len: 4, ... }, Run2 { len: 4, ... }
        //
        // Truncate res: abcdef… (truncate_at = 6)
        // Runs res: Run0 { string: abcd, len: 4, ... }, Run1 { string: ef…, len:
        // 5, ... }
        perform_test(
            &mut wrapper,
            "abcdefghijkl",
            "abcdef…",
            &[4, 4, 4],
            &[4, 5],
            px(70.),
        );
        // Case 2: Truncate at start of some run
        // Text: abcdefghijkl
        // Runs: Run0 { len: 4, ... }, Run1 { len: 4, ... }, Run2 { len: 4, ... }
        //
        // Truncate res: abcdefgh… (truncate_at = 8)
        // Runs res: Run0 { string: abcd, len: 4, ... }, Run1 { string: efgh, len:
        // 4, ... }, Run2 { string: …, len: 3, ... }
        perform_test(
            &mut wrapper,
            "abcdefghijkl",
            "abcdefgh…",
            &[4, 4, 4],
            &[4, 4, 3],
            px(90.),
        );
    }

    #[test]
    fn test_update_run_after_truncation() {
        fn perform_test(result: &str, run_lens: &[usize], result_run_lens: &[usize]) {
            let mut dummy_runs = generate_test_runs(run_lens);
            update_runs_after_truncation(result, "…", &mut dummy_runs);
            for (run, result_len) in dummy_runs.iter().zip(result_run_lens) {
                assert_eq!(run.len, *result_len);
            }
        }
        // Case 0: Normal
        // Text: abcdefghijkl
        // Runs: Run0 { len: 12, ... }
        //
        // Truncate res: abcd… (truncate_at = 4)
        // Run res: Run0 { string: abcd…, len: 7, ... }
        perform_test("abcd…", &[12], &[7]);
        // Case 1: Drop some runs
        // Text: abcdefghijkl
        // Runs: Run0 { len: 4, ... }, Run1 { len: 4, ... }, Run2 { len: 4, ... }
        //
        // Truncate res: abcdef… (truncate_at = 6)
        // Runs res: Run0 { string: abcd, len: 4, ... }, Run1 { string: ef…, len:
        // 5, ... }
        perform_test("abcdef…", &[4, 4, 4], &[4, 5]);
        // Case 2: Truncate at start of some run
        // Text: abcdefghijkl
        // Runs: Run0 { len: 4, ... }, Run1 { len: 4, ... }, Run2 { len: 4, ... }
        //
        // Truncate res: abcdefgh… (truncate_at = 8)
        // Runs res: Run0 { string: abcd, len: 4, ... }, Run1 { string: efgh, len:
        // 4, ... }, Run2 { string: …, len: 3, ... }
        perform_test("abcdefgh…", &[4, 4, 4], &[4, 4, 3]);
    }

    #[test]
    fn test_is_word_char() {
        #[track_caller]
        fn assert_word(word: &str) {
            for c in word.chars() {
                assert!(LineWrapper::is_word_char(c), "assertion failed for '{}'", c);
            }
        }

        #[track_caller]
        fn assert_not_word(word: &str) {
            let found = word.chars().any(|c| !LineWrapper::is_word_char(c));
            assert!(found, "assertion failed for '{}'", word);
        }

        assert_word("Hello123");
        assert_word("non-English");
        assert_word("var_name");
        assert_word("123456");
        assert_word("3.1415");
        assert_word("10^2");
        assert_word("1~2");
        assert_word("100%");
        assert_word("@mention");
        assert_word("#hashtag");
        assert_word("$variable");
        assert_word("a=1");
        assert_word("Self::is_word_char");
        assert_word("more⋯");

        // Space
        assert_not_word("foo bar");

        // URL case
        assert_word("github.com");
        assert_not_word("zed-industries/zed");
        assert_not_word("zed-industries\\zed");
        assert_not_word("a=1&b=2");
        assert_not_word("foo?b=2");

        // Latin-1 Supplement
        assert_word("ÀÁÂÃÄÅÆÇÈÉÊËÌÍÎÏ");
        // Latin Extended-A
        assert_word("ĀāĂăĄąĆćĈĉĊċČčĎď");
        // Latin Extended-B
        assert_word("ƀƁƂƃƄƅƆƇƈƉƊƋƌƍƎƏ");
        // Cyrillic
        assert_word("АБВГДЕЖЗИЙКЛМНОП");

        // Readwyn: letters and marks of scripts that separate words with spaces.
        // Tamil: the vowel signs and the virama are combining marks.
        assert_word("பொன்னியின்");
        assert_word("செல்வன்");
        // Devanagari
        assert_word("हिन्दी");
        // Greek, with the monotonic accents and the final sigma
        assert_word("Καλημέρα");
        assert_word("κόσμος");
        // Greek Extended (polytonic)
        assert_word("ἀρχῇ");
        // Armenian, Georgian, Hebrew with points, Arabic
        assert_word("Հայերեն");
        assert_word("ქართული");
        assert_word("עִבְרִית");
        assert_word("العربية");
        // Persian keeps a zero width non-joiner inside a word
        assert_word("می\u{200C}خواهم");
        // Vietnamese (Latin Extended Additional) and a combining accent
        assert_word("Tiếng");
        assert_word("e\u{301}");
        // Ukrainian apostrophe (modifier letter)
        assert_word("м\u{2BC}ята");

        // Scripts that break between characters keep their behaviour.
        assert_not_word("ภาษาไทย");
        assert_not_word("ພາສາລາວ");
        assert_not_word("ភាសាខ្មែរ");
        assert_not_word("မြန်မာ");

        // non-word characters
        assert_not_word("你好");
        // Readwyn: Korean separates its words with spaces.
        assert_word("안녕하세요");
        assert_word("ㄱㄴㄷ");
        assert_not_word("こんにちは");
        assert_not_word("😀😁😂");
        assert_not_word("()[]{}<>");
    }

    // Readwyn: spaces typed at the wrap point of a shaped line: only one space hangs
    // past the wrap width, so the caret at the end stays inside it (`READWYN.md`).
    #[cfg(target_os = "macos")]
    #[crate::test]
    fn test_wrap_shaped_line_spaces_after_a_word(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let text_system = WindowTextSystem::new(cx.text_system().clone());
            let run = |len| TextRun {
                len,
                font: font("Helvetica"),
                color: Default::default(),
                underline: Default::default(),
                strikethrough: None,
                background_color: None,
            };
            let shape = |text: &str, wrap: Option<Pixels>| {
                text_system
                    .shape_text(
                        text.to_owned().into(),
                        px(16.),
                        &[run(text.len())],
                        wrap,
                        None,
                    )
                    .unwrap()
            };
            let word = shape("aaaa", None)[0].layout.unwrapped_layout.width;
            let text = format!("aaaa{}", " ".repeat(10));
            let lines = shape(&text, Some(word));
            let end = lines[0]
                .layout
                .position_for_index(text.len(), px(20.))
                .unwrap();
            assert!(end.x <= word, "the caret at {:?} is past {:?}", end.x, word);
            // The one space after the word hangs: the next word starts the next line.
            let text = "aaaa bbbb";
            let lines = shape(text, Some(word));
            let layout = &lines[0].layout;
            let breaks: Vec<usize> = layout
                .wrap_boundaries()
                .iter()
                .map(|b| layout.unwrapped_layout.runs[b.run_ix].glyphs[b.glyph_ix].index)
                .collect();
            assert_eq!(breaks, [5]);
        });
    }

    // For compatibility with the test macro
    #[cfg(target_os = "macos")]
    use crate as gpui;

    // These seem to vary wildly based on the text system.
    #[cfg(target_os = "macos")]
    #[crate::test]
    fn test_wrap_shaped_line(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let text_system = WindowTextSystem::new(cx.text_system().clone());

            let normal = TextRun {
                len: 0,
                font: font("Helvetica"),
                color: Default::default(),
                underline: Default::default(),
                strikethrough: None,
                background_color: None,
            };
            let bold = TextRun {
                len: 0,
                font: font("Helvetica").bold(),
                color: Default::default(),
                underline: Default::default(),
                strikethrough: None,
                background_color: None,
            };

            let text = "aa bbb cccc ddddd eeee".into();
            let lines = text_system
                .shape_text(
                    text,
                    px(16.),
                    &[
                        normal.with_len(4),
                        bold.with_len(5),
                        normal.with_len(6),
                        bold.with_len(1),
                        normal.with_len(7),
                    ],
                    Some(px(72.)),
                    None,
                )
                .unwrap();

            assert_eq!(
                lines[0].layout.wrap_boundaries(),
                &[
                    WrapBoundary {
                        run_ix: 0,
                        glyph_ix: 7
                    },
                    WrapBoundary {
                        run_ix: 0,
                        glyph_ix: 12
                    },
                    WrapBoundary {
                        run_ix: 0,
                        glyph_ix: 18
                    }
                ],
            );
        });
    }
}
