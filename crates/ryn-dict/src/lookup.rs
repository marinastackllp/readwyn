//! The lookup of the text at a position in a paragraph, for every [`Lexicon`].
//!
//! 1. The source finds the longest term at the position (`DCSGetTermRangeInString`).
//! 2. A phrase of two to four words around the position is tried as the page has it,
//!    then with each word in its base form ("gave up" → "give up"). A phrase counts
//!    only if an entry has it as its headword or as one of its phrases.
//! 3. The word at the position is the second reading, if it has an entry of its own.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

use ryn_api::{Entry, Lookup, Reading};
use ryn_parse::chars::is_invisible_in_word;

use crate::Lexicon;
use crate::parse::{self, normalize};

const PHRASE_WORDS: usize = 4;

/// The most words of a term that can have an entry. A longer term (a saved term of a device
/// or of another Mac) gets no entry, so that its lookup does not grow with the square of
/// its length. The longest headwords and phrases of a dictionary (proverbs such as "a bird
/// in the hand is worth two in the bush") have fewer than 20 words. Every
/// [`crate::Dictionary`] of the crate applies the same cap, so that each dictionary gives
/// the same answer for a long term.
pub(crate) const TERM_WORDS: usize = 32;

/// True if `term` has more than [`TERM_WORDS`] words. It reads no further than the word
/// after the cap.
pub(crate) fn too_long(term: &str) -> bool {
    term.split_whitespace().nth(TERM_WORDS).is_some()
}

pub fn look_up(lexicon: &dyn Lexicon, paragraph: &str, position: usize) -> Option<Lookup> {
    on_shown_text(paragraph, position, |shown, at| {
        look_up_shown(lexicon, shown, at)
    })
}

/// `term` without the invisible characters inside its words
/// (`ryn_parse::chars::is_invisible_in_word`): "won\u{AD}der\u{AD}ful" is "wonderful".
pub(crate) fn shown(term: &str) -> String {
    term.chars().filter(|&c| !is_invisible_in_word(c)).collect()
}

/// The lookup of `look_up` in `paragraph` as the page shows it: without the invisible
/// characters inside its words, such as the soft hyphens of a hyphenated book. A word
/// with soft hyphens is one word, and its reading has the word without them. The range
/// of each reading is given back in the characters of `paragraph`, from its first
/// character to its last, so the page marks the whole word. A position on an invisible
/// character is on the character after it.
pub(crate) fn on_shown_text(
    paragraph: &str,
    position: usize,
    look_up: impl FnOnce(&str, usize) -> Option<Lookup>,
) -> Option<Lookup> {
    if !paragraph.chars().any(is_invisible_in_word) {
        return look_up(paragraph, position);
    }
    // The index in `paragraph` of each character that the page shows.
    let mut kept = Vec::new();
    let mut text = String::new();
    let mut count = 0;
    for (index, c) in paragraph.chars().enumerate() {
        count = index + 1;
        if !is_invisible_in_word(c) {
            kept.push(index);
            text.push(c);
        }
    }
    let at = kept.partition_point(|&index| index < position);
    let mut lookup = look_up(&text, at)?;
    for reading in &mut lookup.readings {
        let start = kept.get(reading.start as usize).copied().unwrap_or(count);
        let end = match (reading.end as usize).checked_sub(1) {
            Some(last) => kept.get(last).map_or(count, |&index| index + 1),
            None => start,
        };
        reading.start = start as u32;
        reading.end = end.max(start) as u32;
    }
    Some(lookup)
}

/// [`look_up`] in a paragraph without invisible characters inside its words.
fn look_up_shown(lexicon: &dyn Lexicon, paragraph: &str, position: usize) -> Option<Lookup> {
    let chars: Vec<char> = paragraph.chars().collect();
    let words = words(&chars);
    let at = words.iter().position(|w| w.contains(&position))?;
    let session = Session::new(lexicon);
    let text = |range: &Range<usize>| chars[range.clone()].iter().collect::<String>();

    let found = lexicon
        .term_at(paragraph, position)
        .filter(|r| r.contains(&position) && r.end <= chars.len());

    let mut phrase: Option<(Range<usize>, Entry)> = None;
    if let Some(range) = &found
        && text(range).contains(char::is_whitespace)
        && let Some(entry) = session.phrase(&text(range))
    {
        phrase = Some((range.clone(), entry));
    }
    for span in spans(&chars, &words, at) {
        let range = words[span.start].start..words[span.end - 1].end;
        if phrase.as_ref().is_some_and(|(r, _)| r.len() >= range.len()) {
            continue;
        }
        let words_of_span: Vec<String> = words[span.clone()].iter().map(&text).collect();
        let as_written = words_of_span.join(" ");
        let base = words_of_span
            .iter()
            .map(|w| session.base(w))
            .collect::<Vec<_>>()
            .join(" ");
        let entry = session.phrase(&as_written).or_else(|| {
            (normalize(&base) != normalize(&as_written))
                .then(|| session.phrase(&base))
                .flatten()
        });
        if let Some(entry) = entry {
            phrase = Some((range, entry));
        }
    }

    let word = match &found {
        Some(range) if !text(range).contains(char::is_whitespace) => {
            Some((range.clone(), session.entry(&text(range))))
        }
        _ => {
            let range = words[at].clone();
            let token = text(&range);
            lexicon
                .term_at(&token, position - range.start)
                .filter(|r| r.end <= range.len())
                .map(|r| {
                    let term: String = token.chars().skip(r.start).take(r.len()).collect();
                    (
                        range.start + r.start..range.start + r.end,
                        session.entry(&term),
                    )
                })
                .or(Some((range, None)))
        }
    };

    let mut readings = Vec::new();
    let reading = |range: Range<usize>, entry: Option<Entry>| Reading {
        text: text(&range),
        start: range.start as u32,
        end: range.end as u32,
        entry,
        saved: false,
    };
    let phrase_headword = phrase.as_ref().map(|(_, e)| normalize(&e.headword));
    if let Some((range, entry)) = phrase {
        readings.push(reading(range, Some(entry)));
    }
    if let Some((range, entry)) = word {
        let distinct = match (&entry, &phrase_headword) {
            (_, None) => true,
            (Some(entry), Some(phrase)) => normalize(&entry.headword) != *phrase,
            (None, Some(_)) => false,
        };
        if distinct {
            readings.push(reading(range, entry));
        }
    }
    Some(Lookup {
        source: lexicon.name().to_owned(),
        sources: Vec::new(),
        readings,
    })
}

/// The entry of a whole term, as My Words keeps it: a word gives the entry of its
/// headword ("forlornness" → "forlorn"), and a phrase is tried as written, then with each
/// word in its base form ("gave up" → "give up").
pub fn entry(lexicon: &dyn Lexicon, term: &str) -> Option<Entry> {
    if too_long(term) {
        return None;
    }
    let term = shown(term);
    let term = term.split_whitespace().collect::<Vec<_>>().join(" ");
    if term.is_empty() {
        return None;
    }
    let session = Session::new(lexicon);
    if !term.contains(' ') {
        return session.entry(&term);
    }
    let base = term
        .split(' ')
        .map(|w| session.base(w))
        .collect::<Vec<_>>()
        .join(" ");
    session.phrase(&term).or_else(|| {
        (normalize(&base) != normalize(&term))
            .then(|| session.phrase(&base))
            .flatten()
    })
}

/// The words of a paragraph, as character ranges: letters and digits, with apostrophes
/// and hyphens inside a word.
pub(crate) fn words(chars: &[char]) -> Vec<Range<usize>> {
    let mut words = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].is_alphanumeric() {
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len()
            && (chars[i].is_alphanumeric()
                || (matches!(chars[i], '\'' | '’' | '-')
                    && chars.get(i + 1).is_some_and(|c| c.is_alphanumeric())))
        {
            i += 1;
        }
        words.push(start..i);
    }
    words
}

/// The character of `paragraph` to look `word` up at. A match inside a longer word counts only
/// if there is no other: a script without spaces, such as Chinese, has only such matches.
pub fn position_of(paragraph: &str, word: &str) -> Option<u32> {
    let (kept, chars): (Vec<usize>, Vec<char>) = paragraph
        .chars()
        .enumerate()
        .filter(|&(_, c)| !is_invisible_in_word(c))
        .unzip();
    let words = words(&chars);
    let whole = |range: &Range<usize>| {
        words
            .binary_search_by_key(&range.start, |w| w.start)
            .is_ok()
            && words.binary_search_by_key(&range.end, |w| w.end).is_ok()
    };
    let alone = |range: &Range<usize>| {
        let letter = |at: usize| chars.get(at).is_some_and(|c| c.is_alphanumeric());
        !range.start.checked_sub(1).is_some_and(letter) && !letter(range.end)
    };
    ryn_search::find(&[&chars], &ryn_search::query_chars(word))
        .into_iter()
        .map(|m| m.start as usize..m.end as usize)
        .min_by_key(|range| (!whole(range), !alone(range)))
        .map(|range| kept[range.start] as u32)
}

/// The spans of words (as ranges of word indices) that hold word `at`, of two words or
/// more, inside one clause: longest first, then the spans that start at `at`.
pub(crate) fn spans(chars: &[char], words: &[Range<usize>], at: usize) -> Vec<Range<usize>> {
    // Only white space may separate the words of a phrase.
    let joined = |a: usize| {
        chars[words[a].end..words[a + 1].start]
            .iter()
            .all(|c| c.is_whitespace())
    };
    let mut first = at;
    while first > 0 && at - first + 1 < PHRASE_WORDS && joined(first - 1) {
        first -= 1;
    }
    let mut last = at;
    while last + 1 < words.len() && last - at + 1 < PHRASE_WORDS && joined(last) {
        last += 1;
    }
    let mut spans = Vec::new();
    for start in first..=at {
        for end in at + 1..=last + 1 {
            if end - start >= 2 && end - start <= PHRASE_WORDS {
                spans.push(start..end);
            }
        }
    }
    spans.sort_by_key(|s| (std::cmp::Reverse(s.len()), s.start != at, s.start));
    spans
}

/// The definitions and the parsed entries of one lookup, so each is fetched and parsed
/// once.
struct Session<'a> {
    lexicon: &'a dyn Lexicon,
    definitions: RefCell<HashMap<String, Option<Rc<String>>>>,
    entries: RefCell<HashMap<Rc<String>, Option<Rc<Entry>>>>,
}

impl<'a> Session<'a> {
    fn new(lexicon: &'a dyn Lexicon) -> Session<'a> {
        Session {
            lexicon,
            definitions: RefCell::default(),
            entries: RefCell::default(),
        }
    }

    fn terms(&self) -> impl Fn(&str) -> Option<usize> + '_ {
        |text: &str| {
            let range = self.lexicon.term_at(text, 0)?;
            (range.start == 0).then(|| text.chars().take(range.end).map(char::len_utf8).sum())
        }
    }

    fn definition(&self, term: &str) -> Option<Rc<String>> {
        if let Some(found) = self.definitions.borrow().get(term) {
            return found.clone();
        }
        let found = self.lexicon.definition(term).map(Rc::new);
        self.definitions
            .borrow_mut()
            .insert(term.to_owned(), found.clone());
        found
    }

    fn parsed(&self, term: &str) -> Option<Rc<Entry>> {
        let text = self.definition(term)?;
        if let Some(found) = self.entries.borrow().get(&text) {
            return found.clone();
        }
        let terms = self.terms();
        let entry = parse::parse(&text, self.lexicon.name(), &terms).map(Rc::new);
        self.entries.borrow_mut().insert(text, entry.clone());
        entry
    }

    fn entry(&self, term: &str) -> Option<Entry> {
        self.parsed(term).map(|e| (*e).clone())
    }

    /// The base form of a word: the headword of its entry ("give" for "gave").
    fn base(&self, word: &str) -> String {
        let lower = word.to_lowercase();
        let terms = self.terms();
        self.definition(&lower)
            .and_then(|text| parse::headword(&text, &terms))
            .unwrap_or(lower)
    }

    /// The entry of a phrase: an entry with the phrase as its headword, or a phrase of
    /// the entry that the source gives for it, or a phrase of the entry of one of its
    /// words.
    fn phrase(&self, phrase: &str) -> Option<Entry> {
        if too_long(phrase) {
            return None;
        }
        let wanted = normalize(phrase);
        let length = phrase.chars().count();
        let known = self
            .lexicon
            .term_at(phrase, 0)
            .is_some_and(|r| r.start == 0 && r.end == length);
        if known && let Some(entry) = self.parsed(phrase) {
            if normalize(&entry.headword) == wanted {
                return Some((*entry).clone());
            }
            if let Some(found) = parse::phrase_entry(&entry, phrase) {
                return Some(found);
            }
        }
        // Each entry is tried once: words with one base ("run run") share it.
        let mut tried: Vec<Rc<Entry>> = Vec::new();
        phrase.split_whitespace().find_map(|word| {
            let entry = self.parsed(&self.base(word))?;
            if tried.iter().any(|t| Rc::ptr_eq(t, &entry)) {
                return None;
            }
            let found = parse::phrase_entry(&entry, phrase);
            tried.push(entry);
            found
        })
    }
}

#[cfg(test)]
#[path = "lookup_tests.rs"]
mod tests;
