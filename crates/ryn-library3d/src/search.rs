//! The search of the 3D library: titles, authors, and series, without regard to case and
//! accents, with each word of the query on its own ([`SearchIndex::search`]).

use std::ops::Range;

use ryn_api::{Genre, Library3dBook};

use crate::fold::{fold, fold_char};
use crate::order::Shelved;

/// The most matches that the list of the search shows. The search still counts every
/// book that matches (`Results::total`).
pub const MAX_RESULTS: usize = 8;

/// The text of a book that matched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Title,
    /// The author with this index in [`Library3dBook::authors`].
    Author(usize),
    Series,
}

/// How well a text matched. A better match comes first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Rank {
    /// The text starts with the query.
    Start,
    /// A word of the text starts with the query.
    Word,
    /// The query is inside a word.
    Inside,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Match {
    /// The position of the book in the shelf order.
    pub position: usize,
    /// The index of the book in the list of books.
    pub book: usize,
    /// The genre of the section that holds the book; [`Genre::path`] gives the line of
    /// the list ("Speculative › Science fiction").
    pub genre: Genre,
    pub field: Field,
    pub rank: Rank,
    /// The bytes of the field text that matched the query, for the highlight.
    pub range: Range<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Results {
    /// The first 8 matches.
    pub matches: Vec<Match>,
    /// The number of books that match.
    pub total: usize,
}

struct Entry {
    book: usize,
    genre: Genre,
    title: String,
    authors: Vec<String>,
    series: Option<String>,
}

/// The folded texts of every book, made once when the 3D library opens.
pub struct SearchIndex {
    entries: Vec<Entry>,
}

impl SearchIndex {
    /// The index of `books` in the shelf order `order` ([`crate::order::shelf_order`]).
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

    /// The books that match `query`. A book matches if each word of the query
    /// ([`ryn_search::loose::words`]) is in its title, one of its authors, or its series,
    /// in any order, without regard to case and accents: "herbert dune" finds "Dune" by
    /// Frank Herbert. The best match of any word counts
    /// for the book: the start of a text, then the start of a word, then inside a word; the
    /// title before the authors and the authors before the series. The matches are ordered
    /// by rank, then by shelf order.
    pub fn search(&self, books: &[Library3dBook], query: &str) -> Results {
        let words = ryn_search::loose::words(query);
        if words.is_empty() {
            return Results::default();
        }
        // The position, the field, the rank, the start, and the length of the best match,
        // in the folded text.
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

/// The best rank of `word` in the folded `text`, and the byte where that match starts.
/// The position of a book in the shelf order, the field, the rank, and the start and the
/// length of its best match in the folded text.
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

/// The bytes of `text` whose folded form is the bytes `folded` of `fold(text)`. A
/// character that folds to more than one character is in the range as a whole.
fn original_range(text: &str, folded: Range<usize>) -> Range<usize> {
    let mut out = String::new();
    let mut start = None;
    for (i, c) in text.char_indices() {
        let before = out.len();
        fold_char(c, &mut out);
        let after = out.len();
        if start.is_none() && after > folded.start {
            start = Some(i);
        }
        if before < folded.end && after >= folded.end {
            return start.unwrap_or(i)..i + c.len_utf8();
        }
    }
    start.unwrap_or(text.len())..text.len()
}

#[cfg(test)]
#[path = "search_tests.rs"]
mod tests;
