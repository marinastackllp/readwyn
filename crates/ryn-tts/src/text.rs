//! The sentences of a chapter: what one call of an engine speaks, with its place in the
//! canonical text of the chapter.
//!
//! The reader, the listening, and Create audiobook take the sentences of a chapter from
//! its render tree ([`chapter_sentences`]), so the same text gives the same sentences,
//! and the same sentence has the same key in the audio cache ([`audio_key`]).
//!
//! The rules:
//!
//! - Each text block is a paragraph: a heading, a paragraph, a list item, a caption, or a
//!   cell of a table, in document order. A line break is a space.
//! - A footnote mark (a superscript run that links to a footnote) is not read.
//! - A sentence ends after `.`, `!`, `?`, or `…`, with the closing quotes and brackets
//!   that follow, before a space. It does not end after a title or an abbreviation of
//!   [`ABBREVIATIONS`], after a single capital letter (an initial), after letters with
//!   stops ("A.D.", "U.S."), after the day of a German date ("Am 12. Oktober"), after
//!   "руб." before the kopecks ("31 руб. 25 коп."), or before a word in lower case. In Chinese and Japanese it
//!   ends after `。`, `！`, or `？` without a space, and the white space between two
//!   characters (the end of a printed line) goes.
//! - A paragraph that ends without a mark of the end of a sentence, before a paragraph
//!   that starts with a letter in lower case, goes on in it: the two sentences are one
//!   ([`runs_on`]). Some books have each printed line as a paragraph. A line of Chinese
//!   or Japanese goes on in the next without a space.
//! - A sentence longer than [`MAX_CHARS`] characters splits at the last comma, semicolon,
//!   colon, or dash (or the Chinese "，", "；", "：", "、") before the limit, else at the
//!   last space.
//! - A passage that the book marks as another language than its chapter (`lang` of a
//!   run) is a sentence of its own, with its language ([`Sentence::lang`]): the voice of
//!   that language reads it. The part ends at the first space after its last letter, and
//!   no sentence joins a sentence of another language.
//! - A sentence without a letter or a digit ("* * *") is not read.

use std::collections::HashMap;

use ryn_api::{BlockRole, Inline, PictureEnd, RenderBlock, RenderChapter, TextBlock};
use sha2::{Digest, Sha256};

/// The longest sentence that one call of an engine speaks, in characters. Kokoro takes at
/// most 510 phonemes, and sounds rushed near that limit.
pub const MAX_CHARS: usize = 250;

/// The words before a full stop that do not end a sentence: titles and abbreviations, in
/// lower case, without the stop. Readwyn's own selection.
pub const ABBREVIATIONS: [&str; 42] = [
    "mr", "mrs", "ms", "dr", "st", "jr", "sr", "prof", "rev", "gen", "col", "capt", "lt", "sgt",
    "hon", "mt", "ft", "no", "vol", "ch", "fig", "p", "pp", "vs", "etc", "e.g", "i.e", "a.m",
    "p.m", "approx", "dept", "est", "inc", "ltd", "snr", "sra", "snra", "přel", "pozn", "stol",
    "n°", "nº",
];

/// One sentence of a chapter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sentence {
    /// The spine index of the chapter.
    pub chapter: u32,
    /// The canonical-text range of the sentence in the chapter: the offset of its first
    /// character, and one more than the offset of its last character.
    pub start: u32,
    pub end: u32,
    /// The text as the engine speaks it: the characters of the range, with each run of
    /// white space as one space.
    pub text: String,
    /// The canonical offset of each character of `text`, in order. The text leaves out
    /// a footnote mark, and the render tree has no run for hidden text (the readings of
    /// ruby), so the offsets can have gaps. A space of a run of white space has the offset
    /// of the first character of the run. A character of the words of a formula has the
    /// offset of the start of the formula. The separator of two sentences that
    /// [`join_short`] joins has offsets between the two sentences.
    pub offsets: Vec<u32>,
    /// True for the text of a heading: a longer pause follows it.
    pub heading: bool,
    /// True for the last sentence of a paragraph: a pause follows it.
    pub ends_paragraph: bool,
    /// The formulas of the sentence, in order: the text has their words in place of their
    /// characters.
    pub formulas: Vec<FormulaSpan>,
    /// The primary language of a passage that the book marks as another language than its
    /// chapter ("fr" for `<span lang="fr">` in a Dutch chapter): the voice of that
    /// language reads it. `None`: the language of the chapter.
    pub lang: Option<String>,
}

/// A formula in the text of a sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormulaSpan {
    /// The character range of its words in the text of the sentence.
    pub text: std::ops::Range<usize>,
    /// Its canonical-text range in the chapter.
    pub range: std::ops::Range<u32>,
}

impl Sentence {
    /// The sentence of chapter `chapter` whose canonical text is `text`, from `start` on:
    /// each run of white space is one space, and the text has no white space at its ends.
    /// It is no heading, does not end a paragraph, and has no formula.
    pub fn from_text(chapter: u32, start: u32, text: &str) -> Sentence {
        let mut spoken = String::new();
        let mut offsets = Vec::new();
        let mut space = None;
        let mut count = 0u32;
        for (offset, c) in (start..).zip(text.chars()) {
            count += 1;
            if c.is_whitespace() {
                space = space.or(Some(offset));
                continue;
            }
            if let Some(space) = space.take()
                && !spoken.is_empty()
            {
                spoken.push(' ');
                offsets.push(space);
            }
            spoken.push(c);
            offsets.push(offset);
        }
        Sentence {
            chapter,
            start,
            end: start.saturating_add(count),
            text: spoken,
            offsets,
            heading: false,
            ends_paragraph: false,
            formulas: Vec::new(),
            lang: None,
        }
    }
}

/// The canonical offset of character `index` of the text of `sentence`: a character of
/// the words of a formula gives the start of the formula. An index after the text gives
/// the end of the sentence.
fn text_to_offset(sentence: &Sentence, index: usize) -> u32 {
    sentence.offsets.get(index).copied().unwrap_or(sentence.end)
}

/// The canonical offset after the character before `index` of the text of `sentence`:
/// the end of a word that ends at `index`. A word of a formula ends where the formula
/// ends, so that the mark of a word of a formula covers the whole formula.
pub fn word_end_offset(sentence: &Sentence, index: usize) -> u32 {
    let end = sentence
        .formulas
        .iter()
        .find(|span| span.text.start < index && index <= span.text.end)
        .map_or_else(
            || match index.checked_sub(1) {
                // The end of the character before `index`.
                Some(before) => text_to_offset(sentence, before).saturating_add(1),
                None => sentence.start,
            },
            |span| span.range.end,
        );
    end.clamp(sentence.start, sentence.end.max(sentence.start))
}

/// The key of the audio of a sentence: the SHA-256 of the text, the voice, and the
/// audio stamp of the pack (`catalog::Pack::audio_stamp`), in hex. The audio cache
/// ([`crate::cache`]) and an audiobook ([`crate::audiobook`]) use the same key.
pub fn audio_key(text: &str, voice: &str, revision: &str) -> String {
    let mut hash = Sha256::new();
    for part in [text, voice, revision] {
        hash.update((part.len() as u64).to_le_bytes());
        hash.update(part.as_bytes());
    }
    hex::encode(hash.finalize())
}

/// The character index in `sentence.text` of the start of the word that holds the
/// canonical `offset`: the first character at or after the offset
/// ([`Sentence::offsets`]), moved back to the start of its word. An offset on a space, or
/// in text that the sentence leaves out (a footnote mark), gives the word after it. An
/// offset in a formula gives its first word.
pub fn word_start(sentence: &Sentence, offset: u32) -> usize {
    if let Some(span) = sentence
        .formulas
        .iter()
        .find(|span| span.range.start <= offset && offset < span.range.end)
    {
        return span.text.start;
    }
    let index = sentence.offsets.partition_point(|&o| o < offset);
    word_start_in(&sentence.text, index)
}

/// The character index of the start of the word of `text` that holds character `index`.
/// A space gives the word after it. Each Chinese or Japanese character is a word of its
/// own: that text has no spaces.
pub fn word_start_in(text: &str, index: usize) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let mut i = index.min(chars.len());
    if chars.get(i).is_some_and(|c| c.is_whitespace()) {
        return i + 1;
    }
    while i > 0 {
        let (before, at) = (chars[i - 1], chars.get(i).copied());
        if before.is_whitespace() || is_ideograph(before) || at.is_some_and(is_ideograph) {
            break;
        }
        i -= 1;
    }
    i
}

/// True for a character of Chinese or Japanese script: kana and the unified ideographs.
fn is_ideograph(c: char) -> bool {
    matches!(c as u32, 0x3040..=0x30FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF)
}

/// The count of the words of `text`, by the rule of [`word_start_in`].
pub fn word_count(text: &str) -> usize {
    let mut count = 0;
    let mut before: Option<char> = None;
    for c in text.chars() {
        let starts = before.is_none_or(|b| b.is_whitespace() || is_ideograph(b)) || is_ideograph(c);
        if !c.is_whitespace() && starts {
            count += 1;
        }
        before = Some(c);
    }
    count
}

/// The time that the voice takes for `c`, in units of one character: a mark of a pause
/// takes longer. Readwyn's own estimate.
fn char_time(c: char) -> f64 {
    match c {
        ',' | ';' | ':' | '—' | '–' | '，' | '、' | '；' | '：' => 4.0,
        '.' | '!' | '?' | '…' | '。' | '！' | '？' => 6.0,
        _ => 1.0,
    }
}

/// True for a character that is not a letter, a digit, white space, or Chinese or
/// Japanese script: a mark that stays with the word before it.
fn is_mark(c: char) -> bool {
    !c.is_alphanumeric() && !c.is_whitespace() && !is_ideograph(c)
}

/// The end of the word that starts at character `start` of `chars`: before the white
/// space after it, with the marks that follow it.
fn word_end(chars: &[char], start: usize) -> usize {
    let mut end = start;
    if chars.get(start).is_some_and(|&c| is_ideograph(c)) {
        end += 1;
    } else {
        while chars
            .get(end)
            .is_some_and(|&c| !c.is_whitespace() && !is_ideograph(c))
        {
            end += 1;
        }
    }
    while chars.get(end).is_some_and(|&c| is_mark(c)) {
        end += 1;
    }
    end
}

/// The character range of the word of `text` that the voice speaks at `part` (0 to 1)
/// of its audio. Each character takes one unit of time, and a mark of a pause takes
/// more ([`char_time`]). The word has no white space, and keeps the marks after it. A
/// mark alone ("。" after a Chinese character) belongs to the word before it.
pub fn word_at(text: &str, part: f64) -> std::ops::Range<usize> {
    let chars: Vec<char> = text.chars().collect();
    let Some(last) = chars.len().checked_sub(1) else {
        return 0..0;
    };
    let target = part.clamp(0.0, 1.0) * chars.iter().map(|&c| char_time(c)).sum::<f64>();
    let mut sum = 0.0;
    let mut index = last;
    for (i, &c) in chars.iter().enumerate() {
        sum += char_time(c);
        if sum > target {
            index = i;
            break;
        }
    }
    let mut start = word_start_in(text, index);
    loop {
        let end = word_end(&chars, start);
        let has_letter = chars[start..end].iter().any(|c| c.is_alphanumeric());
        if has_letter || start == 0 {
            return start..end;
        }
        let mut before = start - 1;
        while before > 0 && chars[before].is_whitespace() {
            before -= 1;
        }
        let previous = word_start_in(text, before);
        if previous >= start {
            return start..end;
        }
        start = previous;
    }
}

/// The canonical offset of the character at `index` of `sentence.text`
/// ([`Sentence::offsets`]), inside the range of the sentence (at most `end - 1`).
pub fn word_offset(sentence: &Sentence, index: usize) -> u32 {
    let last = sentence.end.saturating_sub(1).max(sentence.start);
    text_to_offset(sentence, index).clamp(sentence.start, last)
}

fn spaced_words(sentence: &Sentence) -> usize {
    sentence.text.split_whitespace().count()
}

/// [`join_short`] with the fewest words of the voice of the book and of each other language.
/// A passage too short for its own voice loses its language: the voice of the book reads it.
/// So does a passage after text too short for the voice of the book that no other text can
/// join.
pub fn join_for_voices(
    sentences: Vec<Sentence>,
    book_words: usize,
    others: &HashMap<String, usize>,
) -> Vec<Sentence> {
    let least = |lang: &str| others.get(lang).copied();
    let mut units = join_units(sentences, |lang| lang.and_then(least).unwrap_or(0), false);
    for unit in &mut units {
        let lang = unit.lang.as_deref();
        if lang.is_some_and(|l| least(l).is_none_or(|least| spaced_words(unit) < least)) {
            unit.lang = None;
        }
    }
    join_units(units, |_| book_words, true)
}

/// Joins each sentence of fewer than `min_words` words with the sentences after it,
/// across paragraphs, until the unit has `min_words` words. The mark at the end of a
/// joined sentence, with its closing quotes, becomes a comma: "„Ja.“" and "„Komm
/// schnell!“" speak as "„Ja, „Komm schnell, …". Two parts of one sentence join with a
/// space. A sentence before a passage of another language joins the sentence before it. A
/// heading never joins, and the last sentence of the chapter stays as it is. `min_words` 0
/// joins nothing.
///
/// Readwyn's own rule for Pocket TTS, which says nothing for a text of one word ("Ja.")
/// and often a wrong word for a text of two or three words. 8 spaces before the text (the
/// option `pad_with_spaces_for_short_inputs`) and a later end of speech do not help; the
/// joined units do. In a joined unit, a voice can still leave out a first short word
/// ("Nein,").
pub fn join_short(sentences: Vec<Sentence>, min_words: usize) -> Vec<Sentence> {
    join_units(sentences, |_| min_words, false)
}

fn join_units(
    sentences: Vec<Sentence>,
    min_words: impl Fn(Option<&str>) -> usize,
    takes_passages: bool,
) -> Vec<Sentence> {
    let mut out: Vec<Sentence> = Vec::with_capacity(sentences.len());
    let mut open = false;
    for next in sentences {
        if open && unit_before_joins(&out, &next) {
            let short = out.pop();
            if let (Some(unit), Some(short)) = (out.last_mut(), short) {
                join_unit(unit, short);
            }
            out.push(next);
        } else if let Some(unit) = out.last_mut().filter(|_| open)
            && !next.heading
            && (unit.lang == next.lang || (takes_passages && unit.lang.is_none()))
        {
            join_unit(unit, next);
        } else {
            out.push(next);
        }
        open = out.last().is_some_and(|unit| {
            !unit.heading && spaced_words(unit) < min_words(unit.lang.as_deref())
        });
    }
    out
}

fn unit_before_joins(units: &[Sentence], next: &Sentence) -> bool {
    let [.., before, short] = units else {
        return false;
    };
    short.lang != next.lang && !before.heading && before.lang == short.lang
}

fn join_unit(unit: &mut Sentence, next: Sentence) {
    let closing = |c: char| "\"“”»«’)]".contains(c);
    let ended = unit.ends_paragraph || unit.text.trim_end_matches(closing).ends_with(is_end);
    if ended {
        let kept = unit
            .text
            .trim_end_matches(|c: char| ".!?…".contains(c) || closing(c))
            .to_owned();
        let kept_chars = kept.chars().count();
        // The comma takes the offset of the first mark that it replaces.
        let comma = unit.offsets.get(kept_chars).copied().unwrap_or(unit.end);
        unit.offsets.truncate(kept_chars);
        unit.offsets.push(comma);
        unit.formulas.retain(|span| span.text.end <= kept_chars);
        unit.text = kept + ",";
    }
    // The space takes the offset after the joined sentence: it is before the next sentence.
    let last = unit.offsets.last().copied().unwrap_or(unit.end);
    unit.offsets.push(unit.end.min(next.start).max(last));
    unit.text.push(' ');
    let shift = unit.offsets.len();
    unit.offsets.extend_from_slice(&next.offsets);
    unit.formulas
        .extend(next.formulas.into_iter().map(|span| FormulaSpan {
            text: span.text.start + shift..span.text.end + shift,
            range: span.range,
        }));
    unit.text.push_str(&next.text);
    unit.end = next.end;
    unit.ends_paragraph = next.ends_paragraph;
}

/// The sentences of `chapter`, in reading order.
pub fn chapter_sentences(chapter: &RenderChapter) -> Vec<Sentence> {
    let formulas: Vec<Option<Words>> = chapter.formulas.iter().map(formula_words).collect();
    let chapter_lang = chapter.lang.as_deref().map(crate::catalog::primary);
    let mut out = Vec::new();
    let mut initial = None;
    // The index in `out` of the last sentence of the paragraph before, if the block
    // before was a paragraph, and the count of characters of that paragraph.
    let mut last_of_paragraph: Option<usize> = None;
    let mut line = 0;
    // True after a heading, until a paragraph: the next paragraph opens the chapter.
    let mut after_heading = false;
    for block in &chapter.blocks {
        match block {
            RenderBlock::Text(text) => {
                let first = out.len();
                let is_paragraph = matches!(text.role, BlockRole::Paragraph);
                let opening = is_paragraph && after_heading;
                after_heading = matches!(text.role, BlockRole::Heading(_));
                paragraph(
                    chapter.index,
                    chapter_lang.as_deref(),
                    text,
                    &formulas,
                    initial.take(),
                    opening,
                    &mut out,
                );
                let chars = out[first..].iter().map(|s| s.text.chars().count()).sum();
                if is_paragraph
                    && let Some(last) = last_of_paragraph
                    && out.len() > first
                    && runs_on(&out[last], &out[first], line)
                {
                    let next = out.remove(first);
                    join_line(&mut out[last], next);
                }
                last_of_paragraph = (is_paragraph && !out.is_empty()).then(|| out.len() - 1);
                line = chars;
            }
            RenderBlock::Table { rows, .. } => {
                initial = None;
                after_heading = false;
                for cell in rows.iter().flatten() {
                    for text in cell {
                        paragraph(
                            chapter.index,
                            chapter_lang.as_deref(),
                            text,
                            &formulas,
                            None,
                            false,
                            &mut out,
                        );
                    }
                }
            }
            RenderBlock::Image(image) => {
                initial = drop_cap(image);
                last_of_paragraph = None;
            }
            RenderBlock::Rule { .. } => {
                initial = None;
                after_heading = false;
                last_of_paragraph = None;
            }
        }
        if !matches!(block, RenderBlock::Text(_)) {
            last_of_paragraph = None;
        }
    }
    out
}

/// True if the sentence `next`, the first of a paragraph, goes on the sentence `last`, the
/// last of the paragraph before: `last` ends without a mark of the end of a sentence and
/// `next` starts with a letter in lower case, or both are lines of Chinese or Japanese
/// ([`ideograph_lines`]). Some books of Project Gutenberg have each line of the printed
/// page as a paragraph ("od razu w" / "słoneczną kąpiel dnia."), and a voice reads a line
/// alone with the tune of the end of a sentence, and a lone last word ("w") as a
/// syllable. The joined sentence is at most [`MAX_CHARS`] long.
fn runs_on(last: &Sentence, next: &Sentence, line: usize) -> bool {
    let end = last.text.chars().next_back();
    !last.heading
        && !next.heading
        && last.lang == next.lang
        && (ideograph_lines(last, next) && line >= MIN_IDEOGRAPH_LINE
            || end.is_some_and(|c| c.is_alphanumeric() || matches!(c, ',' | '-' | '–'))
                && next.text.chars().next().is_some_and(char::is_lowercase))
        && last.text.chars().count() + 1 + next.text.chars().count() <= MAX_CHARS
}

/// The least count of characters of a printed line of Chinese or Japanese that goes on
/// in the next paragraph. A shorter line is a title ("《吶喊》自序"). Readwyn's own value.
const MIN_IDEOGRAPH_LINE: usize = 12;

/// True if `last` ends a line of Chinese or Japanese in a sentence (with a character or
/// a comma) and `next` starts with a character. These scripts have no capitals, so a
/// line of at least [`MIN_IDEOGRAPH_LINE`] characters goes on in the next ([`runs_on`]
/// counts the whole line, not its last sentence: "…鈔古碑。客" goes on in "中少有人來").
/// The two join without a space.
fn ideograph_lines(last: &Sentence, next: &Sentence) -> bool {
    last.text
        .chars()
        .next_back()
        .is_some_and(|c| is_ideograph(c) || matches!(c, '，' | '、' | '；' | '：'))
        && next.text.chars().next().is_some_and(is_ideograph)
}

/// Joins the sentence `next` to `last`. A space, with the offset of the last character
/// of `last`, goes between them, except between two lines of Chinese or Japanese.
fn join_line(last: &mut Sentence, next: Sentence) {
    let space = !ideograph_lines(last, &next);
    let shift = last.text.chars().count() + usize::from(space);
    if space {
        let at = last.offsets.last().copied().unwrap_or(last.end);
        last.text.push(' ');
        last.offsets.push(at);
    }
    last.text.push_str(&next.text);
    last.offsets.extend(next.offsets);
    last.end = next.end;
    last.ends_paragraph = next.ends_paragraph;
    last.formulas
        .extend(next.formulas.into_iter().map(|f| FormulaSpan {
            text: f.text.start + shift..f.text.end + shift,
            range: f.range,
        }));
}

/// Abbreviations with a vowel, each with the languages in which it is a common word ("UN
/// jour"). Readwyn's own selection.
const VOWEL_ABBREVIATIONS: [(&str, &[&str]); 17] = [
    ("AI", &["fi", "fr", "it", "pt"]),
    ("CIA", &[]),
    ("EEUU", &[]),
    ("EU", &["pt"]),
    ("EUA", &[]),
    ("FBI", &[]),
    ("IA", &["pt"]),
    ("KI", &[]),
    ("NASA", &[]),
    ("NATO", &[]),
    ("ONU", &[]),
    ("OTAN", &[]),
    ("UE", &[]),
    ("UK", &[]),
    ("UN", &["es", "fr", "it"]),
    ("US", &[]),
    ("USA", &["es", "it", "pt"]),
];

/// The first word of a paragraph after a drop cap or of the first paragraph after a
/// heading, in small capitals before a word in lower case ("IT is a truth", from
/// `<span class="letra">I</span>T is`), in lower case after its first letter: "It is a
/// truth". A word in capitals before a name ("MR. BENNET") stays for [`crate::phonemes`],
/// and so does an abbreviation: a word without a vowel ("BBC is"), or one of
/// [`VOWEL_ABBREVIATIONS`].
fn small_capitals(chars: &mut [Placed], chapter_lang: Option<&str>) {
    let end = chars
        .iter()
        .position(|p| !p.c.is_alphabetic())
        .unwrap_or(chars.len());
    let next = chars[end..]
        .iter()
        .skip_while(|p| p.c == ' ')
        .find(|p| p.c.is_alphabetic());
    if end < 2
        || chars.get(end).is_none_or(|p| p.c != ' ')
        || !next.is_some_and(|p| p.c.is_lowercase())
        || !chars[..end].iter().all(|p| p.c.is_uppercase())
        || !chars[..end].iter().any(|p| {
            p.c.to_lowercase()
                .any(|c| "aeiouyàáâäãåæèéêëìíîïòóôöõøùúûüýœаеёиоуыэюяії".contains(c))
        })
    {
        return;
    }
    let word: String = chars[..end].iter().map(|p| p.c).collect();
    let lang = chars[0].lang.as_deref().or(chapter_lang);
    if VOWEL_ABBREVIATIONS.iter().any(|(abbreviation, words)| {
        *abbreviation == word && lang.is_none_or(|l| !words.contains(&l))
    }) {
        return;
    }
    for p in &mut chars[1..end] {
        p.c = p.c.to_lowercase().next().unwrap_or(p.c);
    }
}

/// The letter of a drop cap: an image whose description is one capital letter, as the
/// books of Project Gutenberg have at the start of a chapter (`<img alt="M">` before
/// "R. BENNET was among"), or a few words that end in one capital letter
/// (`<img alt="Декоративная буква Б">` before "лагодаря"). The paragraph after it starts
/// with the letter: after a description of words, only if the paragraph starts with a
/// letter in lower case, the rest of the word ([`Initial::described`]). A letter in the text
/// of a paragraph (`Let <img alt="A"/> be`) is a word of its own, and a letter at its end is
/// not read.
fn drop_cap(image: &ryn_api::ImageBlock) -> Option<Initial> {
    let alt = image.alt.as_deref()?.trim();
    let mut words = alt.split_whitespace().rev();
    let last = words.next()?;
    let mut chars = last.chars();
    let c = chars.next()?;
    let described = words.count();
    let own_word = match image.after_text {
        Some(PictureEnd::Nothing) => return None,
        Some(PictureEnd::Space) => true,
        Some(PictureEnd::Letter) | None => false,
    };
    let most = if own_word { 0 } else { 3 };
    (chars.next().is_none() && c.is_alphabetic() && c.is_uppercase() && described <= most)
        .then_some(Initial {
            c,
            offset: image.offset,
            described: described > 0,
            own_word,
        })
}

/// The letter of a drop cap ([`drop_cap`]).
#[derive(Debug, Clone, Copy)]
struct Initial {
    c: char,
    offset: u32,
    /// The description of the image has words before the letter.
    described: bool,
    own_word: bool,
}

/// The words of a formula and its canonical-text range.
type Words = (String, std::ops::Range<u32>);

/// The words that the voice speaks for `formula`: the description of the publisher, else
/// the words of its structure. `None` for a formula without a
/// description that does not parse: the voice reads its text.
fn formula_words(formula: &ryn_api::Formula) -> Option<Words> {
    let description = formula
        .description
        .as_deref()
        .map(str::trim)
        .filter(|d| !d.is_empty());
    let words = match description {
        Some(description) => description.to_owned(),
        None => ryn_api::math::parse(&formula.mathml).ok()?.words(),
    };
    Some((words, formula.start..formula.end))
}

/// A character of a paragraph with its canonical offset. A space of a line break has
/// the offset of the character before it. A character of the words of a formula has the
/// offset of the start of the formula, and the range of the formula.
#[derive(Debug, Clone)]
struct Placed {
    c: char,
    offset: u32,
    formula: Option<std::ops::Range<u32>>,
    /// The primary language of its run, if the book marks the run as another language
    /// than the chapter ([`Sentence::lang`]).
    lang: Option<std::sync::Arc<str>>,
}

/// A run that links to a footnote and is superscript, or is a short mark: one to three
/// digits, or "*" and "†" (`<a><span class="footnote">1</span></a>` after
/// "Adventures.", in Project Gutenberg #30774).
fn is_footnote_mark(run: &ryn_api::StyledRun) -> bool {
    let text = run.text.trim();
    let short = (1..=3).contains(&text.chars().count())
        && text
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '*' | '†' | '‡'));
    (run.style.superscript || short) && run.link.as_ref().is_some_and(|l| l.footnote.is_some())
}

fn paragraph(
    chapter: u32,
    chapter_lang: Option<&str>,
    block: &TextBlock,
    formulas: &[Option<Words>],
    initial: Option<Initial>,
    opening: bool,
    out: &mut Vec<Sentence>,
) {
    let mut chars: Vec<Placed> = Vec::new();
    // The formula whose words are in `chars` already: its other runs add nothing.
    let mut spoken: Option<u32> = None;
    for inline in &block.inlines {
        match inline {
            Inline::Text(run) if is_footnote_mark(run) => {}
            Inline::Text(run) => {
                let words = run
                    .formula
                    .and_then(|index| Some((index, formulas.get(index as usize)?.as_ref()?)));
                if let Some((index, (words, range))) = words {
                    if spoken != Some(index) {
                        spoken = Some(index);
                        for c in words.chars() {
                            chars.push(Placed {
                                c,
                                offset: range.start,
                                formula: Some(range.clone()),
                                lang: None,
                            });
                        }
                    }
                    continue;
                }
                spoken = None;
                let lang = run
                    .lang
                    .as_deref()
                    .map(crate::catalog::primary)
                    .filter(|l| !l.is_empty() && Some(l.as_str()) != chapter_lang)
                    .map(std::sync::Arc::<str>::from);
                for (i, c) in run.text.chars().enumerate() {
                    chars.push(Placed {
                        c,
                        offset: run.start + i as u32,
                        formula: None,
                        lang: lang.clone(),
                    });
                }
            }
            Inline::LineBreak => {
                spoken = None;
                let offset = chars.last().map_or(0, |p| p.offset);
                chars.push(Placed {
                    c: ' ',
                    offset,
                    formula: None,
                    lang: None,
                });
            }
        }
    }
    drop_note_marks(&mut chars);
    drop_wide_spaces(&mut chars);
    // The letter of a drop cap goes before a paragraph that starts with a letter.
    if let Some(Initial {
        c,
        offset,
        described,
        own_word,
    }) = initial
        && chars
            .iter()
            .find(|p| !p.c.is_whitespace())
            .is_some_and(|p| p.c.is_alphabetic() && (!described || p.c.is_lowercase()))
    {
        let lang = chars
            .iter()
            .find(|p| p.c.is_alphabetic())
            .and_then(|p| p.lang.clone());
        let placed = |c| Placed {
            c,
            offset,
            formula: None,
            lang: lang.clone(),
        };
        let space = own_word.then(|| placed(' '));
        chars.splice(0..0, std::iter::once(placed(c)).chain(space));
        small_capitals(&mut chars, chapter_lang);
    } else if opening {
        small_capitals(&mut chars, chapter_lang);
    }
    let heading = matches!(block.role, BlockRole::Heading(_));
    let first = out.len();
    for range in sentence_ranges(&chars) {
        for passage in language_parts(&chars[range.0..range.1]) {
            for part in split_long(passage) {
                if let Some(sentence) = make(chapter, part, heading) {
                    out.push(sentence);
                }
            }
        }
    }
    if out.len() > first
        && let Some(last) = out.last_mut()
    {
        last.ends_paragraph = true;
    }
}

/// The parts of a sentence in one language each ([`Placed::lang`]). The language of a
/// letter or a digit decides; a part ends at the first space after its last letter, so
/// the quote marks and the stop of a passage stay with it ("«c'est la vie»,").
fn language_parts(chars: &[Placed]) -> Vec<&[Placed]> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut lang: Option<&Option<std::sync::Arc<str>>> = None;
    let mut last_letter: Option<usize> = None;
    for (i, p) in chars.iter().enumerate() {
        if !p.c.is_alphanumeric() {
            continue;
        }
        match lang {
            Some(current) if *current != p.lang => {
                let from = last_letter.map_or(start, |l| l + 1);
                let cut = (from..i).find(|&k| chars[k].c.is_whitespace()).unwrap_or(i);
                parts.push(&chars[start..cut]);
                start = cut;
                lang = Some(&p.lang);
            }
            Some(_) => {}
            None => lang = Some(&p.lang),
        }
        last_letter = Some(i);
    }
    parts.push(&chars[start..]);
    parts
}

/// Takes out the mark of a note that is plain text: one to three digits, or one capital
/// letter, in brackets right after a word or a mark ("SAN MARTINO[1]", "gegaan[2] liet",
/// "atramentem.[A]"). A mark in brackets after a space ("see [3]", "Plan [B]") stays.
fn drop_note_marks(chars: &mut Vec<Placed>) {
    let mut out: Vec<Placed> = Vec::with_capacity(chars.len());
    let mut i = 0;
    while i < chars.len() {
        let close = chars[i + 1..]
            .iter()
            .take(4)
            .position(|p| p.c == ']')
            .map(|n| i + 1 + n);
        let mark = chars[i].c == '['
            && out.last().is_some_and(|p| !p.c.is_whitespace())
            && close.is_some_and(|end| {
                let inside = &chars[i + 1..end];
                (!inside.is_empty() && inside.iter().all(|p| p.c.is_ascii_digit()))
                    || matches!(inside, [p] if p.c.is_ascii_uppercase())
            });
        match close {
            Some(end) if mark => i = end + 1,
            _ => {
                out.push(chars[i].clone());
                i += 1;
            }
        }
    }
    *chars = out;
}

/// A closing quote or bracket, which stays with the sentence before it. German quotes
/// close with "«" and "‹" ("»Was ist mit mir geschehen?«").
fn is_closing(c: char) -> bool {
    matches!(
        c,
        '"' | '\'' | '”' | '’' | '»' | '«' | '›' | '‹' | ')' | ']' | '}' | '」' | '』' | '）'
    )
}

/// True for a mark of the end of a sentence of Chinese or Japanese: it ends the sentence
/// without a space after it.
fn is_wide_end(c: char) -> bool {
    matches!(c, '。' | '！' | '？')
}

/// True for a character or a wide mark of Chinese or Japanese ("，", "。", "「").
fn is_wide(c: char) -> bool {
    is_ideograph(c) || matches!(c as u32, 0x3000..=0x303F | 0xFF01..=0xFF60)
}

/// Takes out the white space between two characters or wide marks of Chinese or
/// Japanese: the end of a printed line in a paragraph ("要到那 兒"). These scripts have
/// no space between words, and the voice reads the space as a pause in the word.
fn drop_wide_spaces(chars: &mut Vec<Placed>) {
    let mut out: Vec<Placed> = Vec::with_capacity(chars.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i].c.is_whitespace() {
            let end = chars[i..]
                .iter()
                .position(|p| !p.c.is_whitespace())
                .map_or(chars.len(), |n| i + n);
            let wide_before = out.last().is_some_and(|p| is_wide(p.c));
            let wide_after = chars.get(end).is_some_and(|p| is_wide(p.c));
            if !(wide_before && wide_after) {
                out.extend(chars[i..end].iter().cloned());
            }
            i = end;
            continue;
        }
        out.push(chars[i].clone());
        i += 1;
    }
    *chars = out;
}

fn is_end(c: char) -> bool {
    matches!(c, '.' | '!' | '?' | '…' | '。' | '！' | '？')
}

/// The word that ends just before the full stop at `stop`, in lower case: "mr" in
/// "Mr.", "e.g" in "e.g.".
fn word_before(chars: &[Placed], stop: usize) -> String {
    let start = chars[..stop]
        .iter()
        .rposition(|p| {
            // A dash of dialogue ("—D. Gloria") and an opening mark of a quote start a word.
            p.c.is_whitespace()
                || matches!(
                    p.c,
                    '(' | '"' | '“' | '‘' | '[' | '—' | '–' | '«' | '„' | '¿' | '¡'
                )
        })
        .map_or(0, |i| i + 1);
    chars[start..stop]
        .iter()
        .map(|p| p.c)
        .collect::<String>()
        .to_lowercase()
}

/// True if the full stop at `stop` belongs to a word and does not end the sentence.
fn stop_in_word(chars: &[Placed], stop: usize) -> bool {
    let word = word_before(chars, stop);
    if ABBREVIATIONS.contains(&word.as_str()) {
        return true;
    }
    // "31 руб. 25 коп.": the rubles and the kopecks are one sum.
    if word == "руб" {
        let rest: String = chars[stop + 1..].iter().take(16).map(|p| p.c).collect();
        let rest = rest.trim_start();
        let digits = rest.chars().take_while(char::is_ascii_digit).count();
        // Not UI text: the Russian abbreviation of "копейка".
        if digits > 0 && rest[digits..].trim_start().starts_with("коп") {
            return true;
        }
    }
    // "MM." in capitals: the French "messieurs" before names. "mm." is a unit of length.
    if word == "mm" && chars[stop - 1].c == 'M' {
        return true;
    }
    // Letters with stops ("A.D.", "U.S."): one abbreviation.
    if word.contains('.')
        && word
            .split('.')
            .all(|part| part.chars().count() == 1 && part.chars().all(char::is_alphabetic))
    {
        return true;
    }
    // An initial: one capital letter ("J.").
    let mut letters = word.chars();
    matches!((letters.next(), letters.next()), (Some(c), None) if c.is_alphabetic())
        && chars[stop - 1].c.is_uppercase()
}

/// True if the full stop at `stop` follows the day of a German date ("Am 12. Oktober").
fn day_of_a_date(chars: &[Placed], stop: usize) -> bool {
    let digits = chars[..stop]
        .iter()
        .rev()
        .take_while(|p| p.c.is_ascii_digit())
        .count();
    let start = stop - digits;
    if digits == 0 || (start > 0 && chars[start - 1].c.is_alphanumeric()) {
        return false;
    }
    let rest: Vec<char> = chars[start..].iter().take(16).map(|p| p.c).collect();
    crate::numbers::de_day(&rest).is_some()
}

/// The ranges of the sentences of a paragraph, as indexes into `chars`.
fn sentence_ranges(chars: &[Placed]) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < chars.len() {
        // A mark in the words of a formula does not end a sentence.
        if !is_end(chars[i].c) || chars[i].formula.is_some() {
            i += 1;
            continue;
        }
        let mut end = i + 1;
        while end < chars.len() && (is_end(chars[end].c) || is_closing(chars[end].c)) {
            end += 1;
        }
        let at_space =
            end == chars.len() || chars[end].c.is_whitespace() || is_wide_end(chars[i].c);
        let next = chars[end..]
            .iter()
            .find(|p| !p.c.is_whitespace())
            .map(|p| p.c);
        let lower_next = next.is_some_and(|c| c.is_lowercase());
        // The check of the word before a full stop runs only for a stop that could end
        // the sentence: in a long run of text without a space ("a.b.c.…"), each check
        // would read the run back to its start, in quadratic time.
        let ends = at_space
            && !lower_next
            && !(chars[i].c == '.' && end == i + 1 && stop_in_word(chars, i))
            && !(chars[i].c == '.' && end == i + 1 && day_of_a_date(chars, i));
        if ends {
            ranges.push((start, end));
            start = end;
        }
        i = end;
    }
    if start < chars.len() {
        ranges.push((start, chars.len()));
    }
    ranges
}

/// Splits a sentence longer than [`MAX_CHARS`] into parts. A loop, not a recursion: a
/// paragraph of a book can have millions of characters without a sentence end, and the
/// threads of the narrator and of an audiobook have the default stack.
fn split_long(chars: &[Placed]) -> Vec<&[Placed]> {
    let mut parts = Vec::new();
    let mut rest = trim(chars);
    while rest.len() > MAX_CHARS {
        let window = &rest[..=MAX_CHARS];
        // A mark between two digits is a part of a number ("30,000", "3:15").
        let digit = |i: usize| rest.get(i).is_some_and(|p| p.c.is_ascii_digit());
        let at_mark = (0..window.len())
            .rev()
            .find(|&i| {
                matches!(
                    window[i].c,
                    ',' | ';' | ':' | '—' | '–' | '，' | '；' | '：' | '、'
                ) && !(i > 0 && digit(i - 1) && digit(i + 1))
            })
            .filter(|&i| i >= MAX_CHARS / 3)
            .map(|i| i + 1);
        let at_space = || window.iter().rposition(|p| p.c.is_whitespace());
        let cut = at_mark
            .or_else(at_space)
            .filter(|&i| i > 0)
            .unwrap_or(MAX_CHARS);
        parts.push(trim(&rest[..cut]));
        rest = trim(&rest[cut..]);
    }
    parts.push(rest);
    parts
}

fn trim(chars: &[Placed]) -> &[Placed] {
    let start = chars
        .iter()
        .position(|p| !p.c.is_whitespace())
        .unwrap_or(chars.len());
    let end = chars
        .iter()
        .rposition(|p| !p.c.is_whitespace())
        .map_or(start, |i| i + 1);
    &chars[start..end.max(start)]
}

fn make(chapter: u32, chars: &[Placed], heading: bool) -> Option<Sentence> {
    let chars = trim(chars);
    if !chars.iter().any(|p| p.c.is_alphanumeric()) {
        return None;
    }
    let mut text = String::new();
    // The offset of each character of `text`.
    let mut offsets = Vec::new();
    // The count of the characters of `text`, and the formulas with their words in it.
    let mut count = 0;
    let mut formulas: Vec<FormulaSpan> = Vec::new();
    // The offset of the first character of the run of white space before `p`.
    let mut space: Option<u32> = None;
    for p in chars {
        if p.c.is_whitespace() {
            space = space.or(Some(p.offset));
            continue;
        }
        if let Some(offset) = space.take()
            && !text.is_empty()
        {
            text.push(' ');
            offsets.push(offset);
            count += 1;
        }
        if let Some(range) = &p.formula
            && formulas.last().is_none_or(|span| span.range != *range)
        {
            formulas.push(FormulaSpan {
                text: count..count,
                range: range.clone(),
            });
        }
        text.push(p.c);
        offsets.push(p.offset);
        count += 1;
        if p.formula.is_some()
            && let Some(span) = formulas.last_mut()
        {
            span.text.end = count;
        }
    }
    let first = chars.first()?;
    let last = chars.last()?;
    Some(Sentence {
        chapter,
        start: first.offset,
        end: last.formula.as_ref().map_or(last.offset + 1, |r| r.end),
        text,
        offsets,
        heading,
        ends_paragraph: false,
        formulas,
        lang: chars
            .iter()
            .find(|p| p.c.is_alphanumeric())
            .and_then(|p| p.lang.as_deref().map(str::to_owned)),
    })
}

#[cfg(test)]
#[path = "text_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "text_long_dotted_run_tests.rs"]
mod long_dotted_run_tests;

#[cfg(test)]
#[path = "text_offsets_after_hidden_text_tests.rs"]
mod offsets_after_hidden_text_tests;
