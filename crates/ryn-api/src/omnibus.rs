//! EPUB merge and split (`docs/conversion/epub-merge-split.md`): the requests of the merge sheet
//! and the split sheet, the table of contents that the split sheet shows, and the
//! defaults of the merge sheet.

use serde::{Deserialize, Serialize};

use crate::{BookId, BookRow, SeriesRef};

/// "Merge into one book…": a new book with one EPUB 3 made from the EPUBs of `books`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MergeRequest {
    /// The books in the order of the new book.
    pub books: Vec<BookId>,
    pub title: String,
    pub authors: Vec<String>,
    pub series: Option<SeriesRef>,
    /// The book whose cover the new book takes. `None`: no cover.
    pub cover: Option<BookId>,
    /// "Start each book with its cover".
    pub cover_pages: bool,
    pub remove_books: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergeReport {
    pub book: BookId,
}

/// One new book of a split: the entry of [`SplitOutline::entries`] where it starts, and
/// its title.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SplitPart {
    pub entry: u32,
    pub title: String,
}

/// "Split into books…": a new book for each part, with the authors of `book`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SplitRequest {
    pub book: BookId,
    pub parts: Vec<SplitPart>,
    pub remove_book: bool,
}

/// The new books of a split, in the order of the parts.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SplitReport {
    pub books: Vec<BookId>,
}

/// One entry of the table of contents of a book, for the split sheet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SplitEntry {
    pub label: String,
    /// 0 for a top-level entry.
    pub depth: u32,
    /// The words of the book before the place of the entry.
    pub words_before: u64,
    /// A new book can start at the entry: it points to a document of the reading order.
    pub splittable: bool,
    /// The entry points to a front page: the cover, the title page, or the dedication, as
    /// the guide of the package or the landmarks of the navigation document name them.
    /// The split sheet never checks it when it opens. A peer that does not send it sends
    /// no front page.
    #[serde(default)]
    pub front_page: bool,
}

/// The table of contents of a book, flat in its order, for the split sheet.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SplitOutline {
    pub entries: Vec<SplitEntry>,
    pub words: u64,
    /// The words of one estimated page (`docs/features.md` row 6).
    pub words_per_page: u64,
}

impl SplitOutline {
    /// The words of the new book that starts at `entry` when the entries of `checked`
    /// start new books: from the entry to the next checked entry that comes after it in
    /// the book, or to the end.
    pub fn words_of(&self, entry: usize, checked: &[usize]) -> u64 {
        let Some(start) = self.entries.get(entry).map(|e| e.words_before) else {
            return 0;
        };
        let end = checked
            .iter()
            .filter_map(|&c| self.entries.get(c))
            .map(|e| e.words_before)
            .filter(|&w| w > start)
            .min()
            .unwrap_or(self.words);
        end.saturating_sub(start)
    }

    /// The estimated pages of `words`, as the page count of a book: the words divided by
    /// the words of a page, rounded up.
    pub fn pages(&self, words: u64) -> u64 {
        words.div_ceil(self.words_per_page.max(1))
    }
}

/// The first values of the merge sheet.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MergeDefaults {
    pub title: String,
    pub authors: Vec<String>,
}

fn format_index(index: f64) -> String {
    if index.fract() == 0.0 {
        format!("{}", index as i64)
    } else {
        format!("{index}")
    }
}

/// The first values of the merge sheet for `books` in their order. The title is the
/// series and the range of the numbers if every book is in the same series ("The
/// Expanse 1–3"; one number if the lowest and the highest number are the same; the
/// series names compare without ASCII case), else the titles ("Persuasion & Emma", "A, B
/// & C"). The authors are the authors of every book, in order, each once (compared
/// without ASCII case).
pub fn merge_defaults(books: &[BookRow]) -> MergeDefaults {
    let series: Option<(&str, Vec<f64>)> = books.first().and_then(|first| {
        let name = first.series.as_ref()?.name.as_str();
        let indexes = books
            .iter()
            .map(|b| {
                b.series
                    .as_ref()
                    .filter(|s| s.name.trim().eq_ignore_ascii_case(name.trim()))
                    .map(|s| s.index)
            })
            .collect::<Option<Vec<f64>>>()?;
        Some((name, indexes))
    });
    let title = match series {
        Some((name, indexes)) if !name.trim().is_empty() && books.len() > 1 => {
            let low = indexes.iter().copied().fold(f64::INFINITY, f64::min);
            let high = indexes.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            if low == high {
                format!("{} {}", name.trim(), format_index(low))
            } else {
                format!(
                    "{} {}\u{2013}{}",
                    name.trim(),
                    format_index(low),
                    format_index(high)
                )
            }
        }
        _ => {
            let titles: Vec<&str> = books.iter().map(|b| b.title.trim()).collect();
            match titles.split_last() {
                Some((last, rest)) if !rest.is_empty() => {
                    format!("{} & {last}", rest.join(", "))
                }
                Some((last, _)) => (*last).to_owned(),
                None => String::new(),
            }
        }
    };
    let mut authors: Vec<String> = Vec::new();
    for author in books.iter().flat_map(|b| &b.authors) {
        let a = author.trim();
        if !a.is_empty() && !authors.iter().any(|x| x.eq_ignore_ascii_case(a)) {
            authors.push(a.to_owned());
        }
    }
    MergeDefaults { title, authors }
}

#[cfg(test)]
#[path = "omnibus_tests.rs"]
mod tests;
