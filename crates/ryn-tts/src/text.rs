use std::collections::HashMap;
use std::sync::Arc;

use ryn_api::{BlockRole, Inline, PictureEnd, RenderBlock, RenderChapter, TextBlock};
use sha2::{Digest, Sha256};

/// In characters. Kokoro takes at most 510 phonemes, and sounds rushed near that limit.
pub const MAX_CHARS: usize = 250;

/// In lower case, without the last stop.
pub const ABBREVIATIONS: [&str; 42] = [
    "mr", "mrs", "ms", "dr", "st", "jr", "sr", "prof", "rev", "gen", "col", "capt", "lt", "sgt",
    "hon", "mt", "ft", "no", "vol", "ch", "fig", "p", "pp", "vs", "etc", "e.g", "i.e", "a.m",
    "p.m", "approx", "dept", "est", "inc", "ltd", "snr", "sra", "snra", "přel", "pozn", "stol",
    "n°", "nº",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sentence {
    pub chapter: u32,
    /// The range in the canonical text of the chapter, in characters. `end` is one after the last
    /// character.
    pub start: u32,
    pub end: u32,
    pub text: String,
    /// The canonical offset of each character of `text`. There can be gaps: `text` has no footnote
    /// marks and no readings of ruby. Each character of the words of a formula has the offset of
    /// the start of the formula.
    pub offsets: Vec<u32>,
    pub heading: bool,
    pub ends_paragraph: bool,
    pub formulas: Vec<FormulaSpan>,
    /// The primary language of a passage in another language than its chapter. `None`: the language
    /// of the chapter.
    pub lang: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormulaSpan {
    /// In characters of [`Sentence::text`].
    pub text: std::ops::Range<usize>,
    pub range: std::ops::Range<u32>,
}

impl Sentence {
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

fn text_to_offset(sentence: &Sentence, index: usize) -> u32 {
    sentence.offsets.get(index).copied().unwrap_or(sentence.end)
}

/// A word of a formula ends where the formula ends, so that the mark covers the whole formula.
pub fn word_end_offset(sentence: &Sentence, index: usize) -> u32 {
    let end = sentence
        .formulas
        .iter()
        .find(|span| span.text.start < index && index <= span.text.end)
        .map_or_else(
            || match index.checked_sub(1) {
                Some(before) => text_to_offset(sentence, before).saturating_add(1),
                None => sentence.start,
            },
            |span| span.range.end,
        );
    end.clamp(sentence.start, sentence.end.max(sentence.start))
}

pub fn audio_key(text: &str, voice: &str, revision: &str) -> String {
    let mut hash = Sha256::new();
    for part in [text, voice, revision] {
        hash.update((part.len() as u64).to_le_bytes());
        hash.update(part.as_bytes());
    }
    hex::encode(hash.finalize())
}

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

/// In characters. A space gives the word after it. Each Chinese or Japanese character is a word:
/// that text has no spaces.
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

fn is_ideograph(c: char) -> bool {
    matches!(c as u32, 0x3040..=0x30FF | 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF)
}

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

fn char_time(c: char) -> f64 {
    match c {
        ',' | ';' | ':' | '—' | '–' | '，' | '、' | '；' | '：' => 4.0,
        '.' | '!' | '?' | '…' | '。' | '！' | '？' => 6.0,
        _ => 1.0,
    }
}

fn is_mark(c: char) -> bool {
    !c.is_alphanumeric() && !c.is_whitespace() && !is_ideograph(c)
}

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

/// The range is in characters.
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

pub fn word_offset(sentence: &Sentence, index: usize) -> u32 {
    let last = sentence.end.saturating_sub(1).max(sentence.start);
    text_to_offset(sentence, index).clamp(sentence.start, last)
}

fn spaced_words(sentence: &Sentence) -> usize {
    sentence.text.split_whitespace().count()
}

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

/// Pocket TTS says nothing for a text of one word ("Ja.") and often a wrong word for two or three
/// words. 8 spaces before the text (`pad_with_spaces_for_short_inputs`) and a later end of speech
/// do not help.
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
        let comma = unit.offsets.get(kept_chars).copied().unwrap_or(unit.end);
        unit.offsets.truncate(kept_chars);
        unit.offsets.push(comma);
        unit.formulas.retain(|span| span.text.end <= kept_chars);
        unit.text = kept + ",";
    }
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

pub fn chapter_sentences(chapter: &RenderChapter) -> Vec<Sentence> {
    chapter_sentences_for(chapter, &HashMap::new())
}

/// `others` has the least words of each other voice, as in [`join_for_voices`].
pub fn chapter_sentences_for(
    chapter: &RenderChapter,
    others: &HashMap<String, usize>,
) -> Vec<Sentence> {
    let source = Source {
        chapter,
        lang: chapter.lang.as_deref().map(crate::catalog::primary),
        formulas: chapter.formulas.iter().map(formula_words).collect(),
        others,
    };
    let mut out = Vec::new();
    let mut initial = None;
    let mut last_of_paragraph: Option<usize> = None;
    let mut line = 0;
    let mut after_heading = false;
    for block in &chapter.blocks {
        match block {
            RenderBlock::Text(text) => {
                let first = out.len();
                let is_paragraph = matches!(text.role, BlockRole::Paragraph);
                let opening = is_paragraph && after_heading;
                after_heading = matches!(text.role, BlockRole::Heading(_));
                paragraph(&source, text, initial.take(), opening, &mut out);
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
                        paragraph(&source, text, None, false, &mut out);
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

/// Some books of Project Gutenberg have each printed line as a paragraph ("od razu w" / "słoneczną
/// kąpiel dnia."). A voice reads a line alone with the tune of the end of a sentence, and a lone
/// last word ("w") as a syllable.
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

/// In characters. A shorter line is a title ("《吶喊》自序").
const MIN_IDEOGRAPH_LINE: usize = 12;

/// These scripts have no capitals, so a long line goes on in the next. [`runs_on`] counts the whole
/// line, not its last sentence.
fn ideograph_lines(last: &Sentence, next: &Sentence) -> bool {
    last.text
        .chars()
        .next_back()
        .is_some_and(|c| is_ideograph(c) || matches!(c, '，' | '、' | '；' | '：'))
        && next.text.chars().next().is_some_and(is_ideograph)
}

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

/// Each with the languages in which it is a common word ("UN jour").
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

/// The first word of a chapter can be in small capitals ("IT is a truth"). A word in capitals
/// before a name ("MR. BENNET") stays for [`crate::phonemes`].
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

/// Books of Project Gutenberg have the first letter of a chapter as an image: `<img alt="M">`
/// before "R. BENNET was among", or `<img alt="Декоративная буква Б">` before "лагодаря". A letter
/// in the text of a paragraph (`Let <img alt="A"/> be`) is a word of its own.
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

#[derive(Debug, Clone, Copy)]
struct Initial {
    c: char,
    offset: u32,
    described: bool,
    own_word: bool,
}

enum Words {
    Description(String),
    Structure(ryn_api::math::Formula),
}

fn formula_words(formula: &ryn_api::Formula) -> Option<Words> {
    let description = formula
        .description
        .as_deref()
        .map(str::trim)
        .filter(|d| !d.is_empty());
    if let Some(description) = description {
        return Some(Words::Description(description.to_owned()));
    }
    let parsed = ryn_api::math::parse(&formula.mathml).ok()?;
    Some(match parsed.description() {
        Some(description) => Words::Description(description.to_owned()),
        None => Words::Structure(parsed),
    })
}

/// `None`: the book names no language.
fn words_language(run: Option<&str>, chapter: Option<&str>) -> Option<&'static str> {
    let known = |tag: &&str| !tag.trim().is_empty() && !ryn_api::language_code::is_unknown(tag);
    let languages = ryn_text::languages();
    let mut tags = [run, chapter]
        .into_iter()
        .flatten()
        .filter(known)
        .peekable();
    tags.peek()?;
    let own = tags.find_map(|tag| {
        ryn_text::language_of_system(&[tag, &crate::catalog::primary(tag)], &languages)
    });
    Some(own.unwrap_or(ryn_text::DEFAULT_LANGUAGE))
}

#[derive(Debug, Clone)]
struct Placed {
    c: char,
    offset: u32,
    formula: Option<std::ops::Range<u32>>,
    lang: Option<Arc<str>>,
}

/// A short link is a mark too: some books have no superscript (`<a><span
/// class="footnote">1</span></a>` in Project Gutenberg #30774).
fn is_footnote_mark(run: &ryn_api::StyledRun) -> bool {
    let text = run.text.trim();
    let short = (1..=3).contains(&text.chars().count())
        && text
            .chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '*' | '†' | '‡'));
    (run.style.superscript || short) && run.link.as_ref().is_some_and(|l| l.footnote.is_some())
}

struct Source<'a> {
    chapter: &'a RenderChapter,
    lang: Option<String>,
    formulas: Vec<Option<Words>>,
    others: &'a HashMap<String, usize>,
}

impl Source<'_> {
    fn passage(&self, tag: &str) -> Option<Arc<str>> {
        let lang = crate::catalog::primary(tag);
        (!lang.is_empty() && Some(&lang) != self.lang.as_ref()).then(|| lang.into())
    }

    fn speech(&self, words: &Words, run_lang: Option<&str>) -> (String, Option<Arc<str>>) {
        let formula = match words {
            Words::Description(description) => return (description.clone(), None),
            Words::Structure(formula) => formula,
        };
        let language = words_language(run_lang, self.chapter.lang.as_deref());
        let text = formula.words_in(language.unwrap_or(ryn_text::language()));
        let lang = language.and_then(|l| self.passage(l)).filter(|lang| {
            let least = self.others.get(&**lang);
            run_lang.map(crate::catalog::primary).as_deref() == Some(&**lang)
                || formula.has_words()
                    && least.is_some_and(|least| text.split_whitespace().count() >= *least)
        });
        (text, lang)
    }
}

fn paragraph(
    source: &Source<'_>,
    block: &TextBlock,
    initial: Option<Initial>,
    opening: bool,
    out: &mut Vec<Sentence>,
) {
    let chapter = source.chapter;
    let chapter_lang = source.lang.as_deref();
    let mut chars: Vec<Placed> = Vec::new();
    let mut spoken: Option<u32> = None;
    for inline in &block.inlines {
        match inline {
            Inline::Text(run) if is_footnote_mark(run) => {}
            Inline::Text(run) => {
                let words = run.formula.and_then(|index| {
                    let at = index as usize;
                    Some((
                        index,
                        source.formulas.get(at)?.as_ref()?,
                        chapter.formulas.get(at)?,
                    ))
                });
                if let Some((index, words, formula)) = words {
                    if spoken != Some(index) {
                        spoken = Some(index);
                        let (words, lang) = source.speech(words, run.lang.as_deref());
                        for c in words.chars() {
                            chars.push(Placed {
                                c,
                                offset: formula.start,
                                formula: Some(formula.start..formula.end),
                                lang: lang.clone(),
                            });
                        }
                    }
                    continue;
                }
                spoken = None;
                let lang = run.lang.as_deref().and_then(|tag| source.passage(tag));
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
                if let Some(sentence) = make(chapter.index, part, heading) {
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

/// A part ends at the first space after its last letter, so that the quote marks and the stop stay
/// with it ("«c'est la vie»,").
fn language_parts(chars: &[Placed]) -> Vec<&[Placed]> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut lang: Option<&Option<Arc<str>>> = None;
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

/// The mark of a note as plain text ("gegaan[2] liet", "atramentem.[A]"). After a space ("Plan
/// [B]") it stays.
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

/// German quotes close with "«" and "‹".
fn is_closing(c: char) -> bool {
    matches!(
        c,
        '"' | '\'' | '”' | '’' | '»' | '«' | '›' | '‹' | ')' | ']' | '}' | '」' | '』' | '）'
    )
}

fn is_wide_end(c: char) -> bool {
    matches!(c, '。' | '！' | '？')
}

fn is_wide(c: char) -> bool {
    is_ideograph(c) || matches!(c as u32, 0x3000..=0x303F | 0xFF01..=0xFF60)
}

/// The end of a printed line is a space in the text ("要到那 兒"), and the voice reads it as a pause in
/// the word.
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

fn word_before(chars: &[Placed], stop: usize) -> String {
    let start = chars[..stop]
        .iter()
        .rposition(|p| {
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

fn stop_in_word(chars: &[Placed], stop: usize) -> bool {
    let word = word_before(chars, stop);
    if ABBREVIATIONS.contains(&word.as_str()) {
        return true;
    }
    if word == "руб" {
        let rest: String = chars[stop + 1..].iter().take(16).map(|p| p.c).collect();
        let rest = rest.trim_start();
        let digits = rest.chars().take_while(char::is_ascii_digit).count();
        // Not UI text: the Russian abbreviation of "копейка".
        if digits > 0 && rest[digits..].trim_start().starts_with("коп") {
            return true;
        }
    }
    // "MM." is the French "messieurs", and "mm." is a unit of length.
    if word == "mm" && chars[stop - 1].c == 'M' {
        return true;
    }
    if word.contains('.')
        && word
            .split('.')
            .all(|part| part.chars().count() == 1 && part.chars().all(char::is_alphabetic))
    {
        return true;
    }
    let mut letters = word.chars();
    matches!((letters.next(), letters.next()), (Some(c), None) if c.is_alphabetic())
        && chars[stop - 1].c.is_uppercase()
}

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

fn sentence_ranges(chars: &[Placed]) -> Vec<(usize, usize)> {
    let mut ranges = Vec::new();
    let mut start = 0;
    let mut i = 0;
    while i < chars.len() {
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
        // The checks of the stop come last: they read back to the start of the run, which is
        // quadratic in a text without a space ("a.b.c.…").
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

/// A loop, not a recursion: a paragraph can have millions of characters without a sentence end, and
/// the threads of the narrator and of an audiobook have the default stack.
fn split_long(chars: &[Placed]) -> Vec<&[Placed]> {
    let mut parts = Vec::new();
    let mut rest = trim(chars);
    while rest.len() > MAX_CHARS {
        let window = &rest[..=MAX_CHARS];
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
    let mut offsets = Vec::new();
    let mut count = 0;
    let mut formulas: Vec<FormulaSpan> = Vec::new();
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
