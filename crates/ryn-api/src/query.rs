//! The query of the library view: the sort keys, the filters, the facets, and the marks
//! of a search (`docs/library/view.md`).

use std::ops::Range;

use serde::{Deserialize, Serialize};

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
    /// The later of the date added and the last read, the sort of a new window
    /// (`ryn_view::library::LibraryState`). A book that was never read counts from its date
    /// added, so a new book and the book of today both come first ("Newest first"). Reason:
    /// under [`SortKey::LastRead`], a new EPUB that was never opened goes to the end.
    ///
    /// - `ryn_store` sorts by `MAX(b.added_at, COALESCE(b.last_read, b.added_at))`. Every
    ///   book has a value, so no book comes last for a missing value.
    /// - The books in progress do not come first, as they do under "Last read": a new book
    ///   comes before them.
    /// - The list has no column of its own for this sort, so no column head has the arrow.
    Recent,
    /// The last name of the first author (`docs/library/view.md`, "Sort by author").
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

    /// True if the key first sorts descending: newest, highest, or most read first.
    /// Titles and authors sort A to Z.
    pub fn starts_descending(self) -> bool {
        !matches!(self, SortKey::Title | SortKey::Author)
    }
}

/// A status filter. `None` in [`Filter::status`] means "any status".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StatusFilter {
    Is(ReadingStatus),
    NoStatus,
}

/// A filter for the library view. Each `Some` field and each non-empty list narrows the
/// result.
///
/// Shelves, authors, and tags take more than one value: a book matches if it has any of
/// the chosen values. The chosen shelves are `shelves` and `shelf`; the chosen authors are
/// `authors` and `author`.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Filter {
    pub status: Option<StatusFilter>,
    /// One chosen shelf. It joins the values of `shelves`.
    pub shelf: Option<String>,
    /// One chosen author. It joins the values of `authors`.
    pub author: Option<String>,
    pub series: Option<String>,
    pub language: Option<String>,
    /// A case-insensitive substring of the title, an author, or the series.
    pub text: Option<String>,
    /// Only books that have at least one highlight or note.
    #[serde(default)]
    pub highlighted: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shelves: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub authors: Vec<String>,
    /// Only ebooks, or only comics (the "Format" section of the Filter menu).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<BookKind>,
    /// One primary genre (`docs/library/3d.md`, "Genres"), by its ID (`Genre::id`): the
    /// Genre section of the Filter menu sets it, and a top genre of the stats opens the
    /// library with it (`docs/reading/stats.md`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub genre: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// The chosen smart shelves, by their IDs. The Shelf section chooses them with the shelves:
    /// a book matches if it is on any chosen shelf or smart shelf, and the other sections
    /// narrow that, as they narrow a shelf. The chip reads "Shelf: Short unread books". An ID
    /// that the library does not have matches no book, and it leaves the filter at the next
    /// list (`LibraryState::drop_gone_smart_shelves` of `ryn-view`), for example after a
    /// delete on another Mac.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub smart_shelves: Vec<String>,
}

impl Filter {
    /// The chosen shelves: `shelf` and `shelves`, each once.
    pub fn chosen_shelves(&self) -> Vec<&str> {
        chosen(self.shelf.as_deref(), &self.shelves)
    }

    /// The chosen authors: `author` and `authors`, each once.
    pub fn chosen_authors(&self) -> Vec<&str> {
        chosen(self.author.as_deref(), &self.authors)
    }

    /// The chosen tags, each once.
    pub fn chosen_tags(&self) -> Vec<&str> {
        chosen(None, &self.tags)
    }

    /// Turns the status on, or off if it is on: a status is one choice.
    pub fn toggle_status(&mut self, status: StatusFilter) {
        self.status = (self.status != Some(status)).then_some(status);
    }

    /// Turns a value on or off. Shelves, smart shelves, authors, and tags take several
    /// values (a book matches any of them); a series, a language, a genre, and a format
    /// are one choice.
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

    /// True if a filter of the Filter panel is on: the search does not count.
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

/// A filter dimension of the library.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FacetKind {
    Shelf,
    /// A smart shelf, by its ID.
    SmartShelf,
    Author,
    Series,
    Language,
    /// Ebooks or comics: the value is [`BookKind::value`].
    Format,
    /// A primary genre, by its ID (`docs/library/3d.md`, "Genres"): the Genre section of
    /// the Filter panel and a top genre of Stats set the same filter.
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
    /// Each series of two or more books that match is one row (`docs/library/view.md`,
    /// "Group series").
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub group_series: bool,
}

impl BookQuery {
    /// The books of the Notebook: the books with a highlight or a note, the last read
    /// first.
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

/// The values that the library view can filter by.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Facets {
    /// The number of books in the library.
    #[serde(default)]
    pub total: u32,
    pub statuses: Vec<(ReadingStatus, u32)>,
    pub shelves: Vec<FacetValue>,
    pub authors: Vec<FacetValue>,
    pub series: Vec<FacetValue>,
    pub languages: Vec<FacetValue>,
    /// The ebooks and the comics, each with its count. A kind without books is not in
    /// the list.
    #[serde(default)]
    pub kinds: Vec<(BookKind, u32)>,
    /// The primary genres (`docs/library/3d.md`, "Genres"), by their IDs (`Genre::id`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub genres: Vec<FacetValue>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<FacetValue>,
    /// The smart shelves of the library by name, each with the books that match it now in
    /// the whole library, as the other counts of the Filter menu.
    /// [`crate::calls::BookCalls::facets`] gives them; a facet list of a query leaves them
    /// out. A smart shelf is never a place where a book goes by hand: the book screen and the
    /// shelf menu of many books list [`Facets::shelves`], which has no smart shelf, and a book
    /// has no record of a smart shelf, so `BookRow::shelves` names none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub smart_shelves: Vec<SmartShelf>,
}

/// The byte ranges of `text` that match the words of `query` (`ryn_search::loose::words`),
/// without regard to case and accents, as the library search folds them: "bronte" marks
/// "Brontë". Each word marks its first place in `text`, and a word that is not in `text`
/// marks nothing. The ranges are in the order of the text. Ranges that overlap, or that only
/// white space of the text separates, are one range: "kazuo ishi" marks "Kazuo Ishi".
pub fn search_marks(text: &str, query: &str) -> Vec<Range<usize>> {
    marks_of_words(text, &ryn_search::loose::words(query))
}

/// The marks of [`search_marks`] for the folded `words`.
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

/// The byte range of the first place in `text` that matches the folded `word`. Each
/// character of `text` folds on its own (`ryn_search::loose::fold_char`), so the range is
/// in the original text: "bronte" marks "Brontë" with its accent, and "strasse" marks
/// "Straße".
fn first_mark(text: &str, word: &str) -> Option<Range<usize>> {
    let word: Vec<char> = word.chars().collect();
    if word.is_empty() {
        return None;
    }
    let mut folded = String::new();
    'start: for (start, _) in text.char_indices() {
        let mut matched = 0;
        for (offset, ch) in text[start..].char_indices() {
            folded.clear();
            ryn_search::loose::fold_char(ch, &mut folded);
            // A character that folds to nothing (an accent of its own) does not start a
            // mark.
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
                // The accents that follow the last letter belong to it.
                let mut end = start + offset + ch.len_utf8();
                for next in text[end..].chars() {
                    folded.clear();
                    ryn_search::loose::fold_char(next, &mut folded);
                    if !folded.is_empty() {
                        break;
                    }
                    end += next.len_utf8();
                }
                return Some(start..end);
            }
        }
        // The text ends before the word does.
        return None;
    }
    None
}

/// The values of a facet that match `query`, each with its marks ([`search_marks`]): at
/// most `limit`, the values with the most books first. A value matches if each word of
/// the query is in it (`ryn_search::loose::has_words`). The sort keeps the order of the
/// facet for the same count.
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
