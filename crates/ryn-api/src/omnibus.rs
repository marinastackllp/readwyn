use serde::{Deserialize, Serialize};

use crate::details::named_authors;
use crate::{BookId, BookRow, SeriesRef};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MergeRequest {
    pub books: Vec<BookId>,
    pub title: String,
    pub authors: Vec<String>,
    pub series: Option<SeriesRef>,
    pub cover: Option<BookId>,
    pub cover_pages: bool,
    pub remove_books: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergeReport {
    pub book: BookId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SplitPart {
    pub entry: u32,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SplitRequest {
    pub book: BookId,
    pub parts: Vec<SplitPart>,
    pub remove_book: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SplitReport {
    pub books: Vec<BookId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SplitEntry {
    pub label: String,
    pub depth: u32,
    pub words_before: u64,
    pub splittable: bool,
    #[serde(default)]
    pub front_page: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SplitOutline {
    pub entries: Vec<SplitEntry>,
    pub words: u64,
    pub words_per_page: u64,
}

impl SplitOutline {
    pub fn words_of(&self, entry: usize, checked: &[usize]) -> u64 {
        let Some(start) = self.entries.get(entry).map(|e| e.words_before) else {
            return 0;
        };
        let end = checked
            .iter()
            .filter_map(|&c| Some((self.entries.get(c)?.words_before, c)))
            .filter(|&place| place > (start, entry))
            .min()
            .map_or(self.words, |(words, _)| words);
        end.saturating_sub(start)
    }

    pub fn pages(&self, words: u64) -> u64 {
        words.div_ceil(self.words_per_page.max(1))
    }
}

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
    for author in books.iter().flat_map(|b| named_authors(&b.authors)) {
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
