use std::ops::Range;

use ryn_api::{Genre, Library3dBook};
use ryn_search::loose::{fold_letter, letters};

use crate::fold::fold;
use crate::order::Shelved;

/// The most matches that the list shows. `Results::total` still counts every match.
pub const MAX_RESULTS: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Title,
    Author(usize),
    Series,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rank {
    Start,
    Word,
    Inside,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match {
    /// The position in the shelf order.
    pub position: usize,
    pub book: usize,
    pub genre: Genre,
    pub field: Field,
    pub rank: Rank,
    pub range: Range<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Results {
    pub matches: Vec<Match>,
    pub total: usize,
}

struct Entry {
    book: usize,
    genre: Genre,
    title: String,
    authors: Vec<String>,
    series: Option<String>,
}

pub struct SearchIndex {
    entries: Vec<Entry>,
}

impl SearchIndex {
    pub fn new(books: &[Library3dBook], order: &[Shelved]) -> SearchIndex {
        let entries = order
            .iter()
            .map(|s| {
                let book = &books[s.book];
                Entry {
                    book: s.book,
                    genre: s.genre,
                    title: fold(&book.title),
                    authors: book.authors.iter().map(|a| fold(a)).collect(),
                    series: book.series.as_ref().map(|s| fold(&s.name)),
                }
            })
            .collect();
        SearchIndex { entries }
    }

    pub fn search(&self, books: &[Library3dBook], query: &str) -> Results {
        let words = ryn_search::loose::words(query);
        if words.is_empty() {
            return Results::default();
        }
        let mut buckets: [Vec<Best>; 3] = Default::default();
        let mut total = 0;
        let mut found = vec![false; words.len()];
        for (position, entry) in self.entries.iter().enumerate() {
            let mut best: Option<(Field, Rank, usize, usize)> = None;
            found.fill(false);
            let fields = std::iter::once((Field::Title, &entry.title))
                .chain(
                    entry
                        .authors
                        .iter()
                        .enumerate()
                        .map(|(i, a)| (Field::Author(i), a)),
                )
                .chain(entry.series.iter().map(|s| (Field::Series, s)));
            for (field, text) in fields {
                for (word, seen) in words.iter().zip(found.iter_mut()) {
                    let Some((rank, at)) = rank_in(text, word) else {
                        continue;
                    };
                    *seen = true;
                    if best.is_none_or(|(_, r, _, _)| rank < r) {
                        best = Some((field, rank, at, word.len()));
                    }
                }
            }
            if !found.iter().all(|f| *f) {
                continue;
            }
            let Some((field, rank, at, len)) = best else {
                continue;
            };
            total += 1;
            let bucket = &mut buckets[rank as usize];
            if bucket.len() < MAX_RESULTS {
                bucket.push((position, field, rank, at, len));
            }
        }
        let matches = buckets
            .into_iter()
            .flatten()
            .take(MAX_RESULTS)
            .map(|(position, field, rank, at, len)| {
                let entry = &self.entries[position];
                let book = &books[entry.book];
                let text = match field {
                    Field::Title => book.title.as_str(),
                    Field::Author(i) => book.authors[i].as_str(),
                    Field::Series => book.series.as_ref().map_or("", |s| s.name.as_str()),
                };
                Match {
                    position,
                    book: entry.book,
                    genre: entry.genre,
                    field,
                    rank,
                    range: original_range(text, at..at + len),
                }
            })
            .collect();
        Results { matches, total }
    }
}

type Best = (usize, Field, Rank, usize, usize);

fn rank_in(text: &str, word: &str) -> Option<(Rank, usize)> {
    let mut best: Option<(Rank, usize)> = None;
    for (at, _) in text.match_indices(word) {
        let rank = if at == 0 {
            Rank::Start
        } else if !text[..at]
            .chars()
            .next_back()
            .is_some_and(char::is_alphanumeric)
        {
            Rank::Word
        } else {
            Rank::Inside
        };
        if best.is_none_or(|(r, _)| rank < r) {
            best = Some((rank, at));
        }
        if rank == Rank::Start {
            break;
        }
    }
    best
}

fn original_range(text: &str, folded: Range<usize>) -> Range<usize> {
    let mut out = String::new();
    let mut start = None;
    for (i, letter) in letters(text) {
        let before = out.len();
        fold_letter(letter, &mut out);
        let after = out.len();
        if start.is_none() && after > folded.start {
            start = Some(i);
        }
        if before < folded.end && after >= folded.end {
            return start.unwrap_or(i)..i + letter.len();
        }
    }
    start.unwrap_or(text.len())..text.len()
}

#[cfg(test)]
#[path = "search_tests.rs"]
mod tests;
