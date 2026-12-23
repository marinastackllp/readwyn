use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

use ryn_api::{Entry, Lookup, Reading, word_key};
use ryn_parse::chars::is_invisible_in_word;
use unicode_normalization::char::is_combining_mark;

use crate::Lexicon;
use crate::parse;

const PHRASE_WORDS: usize = 4;

/// The time of a lookup grows with the square of the number of words. The longest headwords and
/// phrases of a dictionary have fewer than 20 words.
pub(crate) const TERM_WORDS: usize = 32;

pub(crate) fn too_long(term: &str) -> bool {
    term.split_whitespace().nth(TERM_WORDS).is_some()
}

pub fn look_up(lexicon: &dyn Lexicon, paragraph: &str, position: usize) -> Option<Lookup> {
    on_shown_text(paragraph, position, |shown, at| {
        look_up_shown(lexicon, shown, at)
    })
}

pub(crate) fn shown(term: &str) -> String {
    term.chars().filter(|&c| !is_invisible_in_word(c)).collect()
}

pub(crate) fn on_shown_text(
    paragraph: &str,
    position: usize,
    look_up: impl FnOnce(&str, usize) -> Option<Lookup>,
) -> Option<Lookup> {
    if !paragraph.chars().any(is_invisible_in_word) {
        return look_up(paragraph, position);
    }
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
            (word_key(&base) != word_key(&as_written))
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
    let phrase_headword = phrase.as_ref().map(|(_, e)| word_key(&e.headword));
    if let Some((range, entry)) = phrase {
        readings.push(reading(range, Some(entry)));
    }
    if let Some((range, entry)) = word {
        let distinct = match (&entry, &phrase_headword) {
            (_, None) => true,
            (Some(entry), Some(phrase)) => word_key(&entry.headword) != *phrase,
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
        (word_key(&base) != word_key(&term))
            .then(|| session.phrase(&base))
            .flatten()
    })
}

fn in_word(c: char) -> bool {
    c.is_alphanumeric() || is_combining_mark(c)
}

fn joins(rest: &[char]) -> bool {
    match rest {
        ['\'' | '’', '-', next, ..]
        | ['-', '\'' | '’', next, ..]
        | ['\'' | '’' | '-', next, ..] => next.is_alphanumeric(),
        _ => false,
    }
}

pub(crate) fn words(chars: &[char]) -> Vec<Range<usize>> {
    let mut words = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if !chars[i].is_alphanumeric() {
            i += 1;
            continue;
        }
        let start = i;
        while i < chars.len() && (in_word(chars[i]) || joins(&chars[i..])) {
            i += 1;
        }
        words.push(start..i);
    }
    words
}

/// A match inside a longer word counts only if there is no other: a script without spaces, such as
/// Chinese, has only such matches.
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
        let letter = |at: usize| chars.get(at).is_some_and(|&c| in_word(c));
        !range.start.checked_sub(1).is_some_and(letter) && !letter(range.end)
    };
    ryn_search::find(&[&chars], &ryn_search::query_chars(word))
        .into_iter()
        .map(|m| m.start as usize..m.end as usize)
        .min_by_key(|range| (!whole(range), !alone(range)))
        .map(|range| kept[range.start] as u32)
}

pub(crate) fn spans(chars: &[char], words: &[Range<usize>], at: usize) -> Vec<Range<usize>> {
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

    fn base(&self, word: &str) -> String {
        let lower = word.to_lowercase();
        let terms = self.terms();
        self.definition(&lower)
            .and_then(|text| parse::headword(&text, &terms))
            .unwrap_or(lower)
    }

    fn phrase(&self, phrase: &str) -> Option<Entry> {
        if too_long(phrase) {
            return None;
        }
        let wanted = word_key(phrase);
        let length = phrase.chars().count();
        let known = self
            .lexicon
            .term_at(phrase, 0)
            .is_some_and(|r| r.start == 0 && r.end == length);
        if known && let Some(entry) = self.parsed(phrase) {
            if word_key(&entry.headword) == wanted {
                return Some((*entry).clone());
            }
            if let Some(found) = parse::phrase_entry(&entry, phrase) {
                return Some(found);
            }
        }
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
