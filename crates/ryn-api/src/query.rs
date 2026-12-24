use std::ops::Range;

use serde::{Deserialize, Serialize};

use ryn_search::loose::{fold_letter, letters};

use crate::{BookKind, ReadingStatus, SmartShelf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SortKey {
    #[default]
    DateAdded,
    Rating,
    LastRead,
    PercentRead,
    Title,
    /// The later of the date added and the last read. Under [`SortKey::LastRead`], a new book that
    /// was never opened goes to the end.
    Recent,
    Author,
}

impl SortKey {
    pub const ALL: [SortKey; 7] = [
        SortKey::Recent,
        SortKey::DateAdded,
        SortKey::Rating,
        SortKey::LastRead,
        SortKey::PercentRead,
        SortKey::Title,
        SortKey::Author,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SortKey::DateAdded => ryn_text::text!("query-sort-date-added"),
            SortKey::Rating => ryn_text::text!("query-sort-rating"),
            SortKey::LastRead => ryn_text::text!("query-sort-last-read"),
            SortKey::PercentRead => ryn_text::text!("query-sort-percent-read"),
            SortKey::Title => ryn_text::text!("query-sort-title"),
            SortKey::Recent => ryn_text::text!("query-sort-recent"),
            SortKey::Author => ryn_text::text!("query-sort-author"),
        }
    }

    pub fn starts_descending(self) -> bool {
        !matches!(self, SortKey::Title | SortKey::Author)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StatusFilter {
    Is(ReadingStatus),
    NoStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Filter {
    pub status: Option<StatusFilter>,
    pub shelf: Option<String>,
    pub author: Option<String>,
    pub series: Option<String>,
    pub language: Option<String>,
    pub text: Option<String>,
    #[serde(default)]
    pub highlighted: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shelves: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub authors: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<BookKind>,
    /// The ID of a primary genre (`Genre::id`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub genre: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// The IDs. A book matches if it is on any chosen shelf or smart shelf.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub smart_shelves: Vec<String>,
}

impl Filter {
    pub fn chosen_shelves(&self) -> Vec<&str> {
        chosen(self.shelf.as_deref(), &self.shelves)
    }

    pub fn chosen_authors(&self) -> Vec<&str> {
        chosen(self.author.as_deref(), &self.authors)
    }

    pub fn chosen_tags(&self) -> Vec<&str> {
        chosen(None, &self.tags)
    }

    pub fn toggle_status(&mut self, status: StatusFilter) {
        self.status = (self.status != Some(status)).then_some(status);
    }

    pub fn toggle_facet(&mut self, kind: FacetKind, value: &str) {
        match kind {
            FacetKind::Format => {
                let chosen = BookKind::from_value(value);
                self.kind = if self.kind == chosen { None } else { chosen };
            }
            FacetKind::Shelf => toggle_many(&mut self.shelf, &mut self.shelves, value),
            FacetKind::SmartShelf => toggle_in(&mut self.smart_shelves, value),
            FacetKind::Author => toggle_many(&mut self.author, &mut self.authors, value),
            FacetKind::Series => toggle_one(&mut self.series, value),
            FacetKind::Genre => toggle_one(&mut self.genre, value),
            FacetKind::Language => toggle_one(&mut self.language, value),
            FacetKind::Tag => toggle_in(&mut self.tags, value),
        }
    }

    pub fn has_panel_filters(&self) -> bool {
        self.status.is_some()
            || !self.chosen_shelves().is_empty()
            || !self.smart_shelves.is_empty()
            || !self.chosen_authors().is_empty()
            || self.series.is_some()
            || self.language.is_some()
            || self.kind.is_some()
            || self.genre.is_some()
            || !self.tags.is_empty()
    }

    pub fn facet_active(&self, kind: FacetKind, value: &str) -> bool {
        match kind {
            FacetKind::Shelf => self.chosen_shelves().contains(&value),
            FacetKind::SmartShelf => self.smart_shelves.iter().any(|s| s == value),
            FacetKind::Author => self.chosen_authors().contains(&value),
            FacetKind::Series => self.series.as_deref() == Some(value),
            FacetKind::Language => self.language.as_deref() == Some(value),
            FacetKind::Format => self.kind.is_some_and(|k| k.value() == value),
            FacetKind::Genre => self.genre.as_deref() == Some(value),
            FacetKind::Tag => self.tags.iter().any(|t| t == value),
        }
    }
}

fn toggle_many(one: &mut Option<String>, values: &mut Vec<String>, value: &str) {
    if let Some(single) = one.take() {
        values.insert(0, single);
    }
    toggle_in(values, value);
}

fn toggle_in(values: &mut Vec<String>, value: &str) {
    if let Some(at) = values.iter().position(|v| v == value) {
        values.remove(at);
    } else {
        values.push(value.to_owned());
    }
}

fn toggle_one(slot: &mut Option<String>, value: &str) {
    *slot = if slot.as_deref() == Some(value) {
        None
    } else {
        Some(value.to_owned())
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FacetKind {
    Shelf,
    SmartShelf,
    Author,
    Series,
    Language,
    Format,
    Genre,
    Tag,
}

fn chosen<'a>(one: Option<&'a str>, many: &'a [String]) -> Vec<&'a str> {
    let mut out: Vec<&str> = Vec::new();
    for value in one.into_iter().chain(many.iter().map(String::as_str)) {
        if !out.contains(&value) {
            out.push(value);
        }
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BookQuery {
    pub filter: Filter,
    pub sort: SortKey,
    pub descending: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub group_series: bool,
}

impl BookQuery {
    pub fn highlighted() -> BookQuery {
        BookQuery {
            filter: Filter {
                highlighted: true,
                ..Filter::default()
            },
            sort: SortKey::LastRead,
            descending: true,
            group_series: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FacetValue {
    pub value: String,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Facets {
    #[serde(default)]
    pub total: u32,
    pub statuses: Vec<(ReadingStatus, u32)>,
    pub shelves: Vec<FacetValue>,
    pub authors: Vec<FacetValue>,
    pub series: Vec<FacetValue>,
    pub languages: Vec<FacetValue>,
    #[serde(default)]
    pub kinds: Vec<(BookKind, u32)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub genres: Vec<FacetValue>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<FacetValue>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub smart_shelves: Vec<SmartShelf>,
}

pub fn search_marks(text: &str, query: &str) -> Vec<Range<usize>> {
    marks_of_words(text, &ryn_search::loose::words(query))
}

fn marks_of_words(text: &str, words: &[String]) -> Vec<Range<usize>> {
    let mut marks: Vec<Range<usize>> = words
        .iter()
        .filter_map(|word| first_mark(text, word))
        .collect();
    marks.sort_by_key(|mark| mark.start);
    let mut merged: Vec<Range<usize>> = Vec::with_capacity(marks.len());
    for mark in marks {
        let joins = merged.last().is_some_and(|last| {
            mark.start <= last.end
                || text
                    .get(last.end..mark.start)
                    .is_some_and(|gap| gap.chars().all(char::is_whitespace))
        });
        match merged.last_mut() {
            Some(last) if joins => last.end = last.end.max(mark.end),
            _ => merged.push(mark),
        }
    }
    merged
}

/// Each letter folds on its own, so the range is in the original text: "strasse" marks "Straße".
fn first_mark(text: &str, word: &str) -> Option<Range<usize>> {
    let word: Vec<char> = word.chars().collect();
    if word.is_empty() {
        return None;
    }
    let mut folded = String::new();
    'start: for (start, _) in letters(text) {
        let mut matched = 0;
        for (offset, letter) in letters(&text[start..]) {
            folded.clear();
            fold_letter(letter, &mut folded);
            if offset == 0 && folded.is_empty() {
                continue 'start;
            }
            for lower in folded.chars() {
                if matched == word.len() {
                    break;
                }
                if word[matched] != lower {
                    continue 'start;
                }
                matched += 1;
            }
            if matched == word.len() {
                let mut end = start + offset + letter.len();
                for (_, next) in letters(&text[end..]) {
                    folded.clear();
                    fold_letter(next, &mut folded);
                    if !folded.is_empty() {
                        break;
                    }
                    end += next.len();
                }
                return Some(start..end);
            }
        }
        return None;
    }
    None
}

pub fn matching_values<'a>(
    values: &'a [FacetValue],
    query: &str,
    limit: usize,
) -> Vec<(&'a FacetValue, Vec<Range<usize>>)> {
    let words = ryn_search::loose::words(query);
    if words.is_empty() {
        return Vec::new();
    }
    let mut found: Vec<(&FacetValue, Vec<Range<usize>>)> = values
        .iter()
        .filter(|v| ryn_search::loose::has_words(&ryn_search::loose::fold(&v.value), &words))
        .map(|v| (v, marks_of_words(&v.value, &words)))
        .collect();
    found.sort_by_key(|(v, _)| std::cmp::Reverse(v.count));
    found.truncate(limit);
    found
}
