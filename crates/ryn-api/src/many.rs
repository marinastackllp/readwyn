//! Changes to many books at once: the edit of the edit details sheet in its form for
//! many books, and the values that the selected books share.

use serde::{Deserialize, Serialize};

use crate::details::named_authors;
use crate::{BookDetail, BookEdit, Genre, SeriesRef};

/// A change of a list of names (the authors, the genres, or the tags) in each book.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NamesChange {
    /// "Replace with": the list of each book becomes these names.
    Replace(Vec<String>),
    /// "Add": each book gets the names that it does not have, after its own names.
    Add(Vec<String>),
    /// "Remove": each book loses these names.
    Remove(Vec<String>),
}

impl NamesChange {
    /// The list of one book after the change. Names compare without regard to case.
    pub fn apply(&self, current: &[String]) -> Vec<String> {
        let same = |a: &str, b: &str| a.trim().to_lowercase() == b.trim().to_lowercase();
        match self {
            NamesChange::Replace(names) => names.clone(),
            NamesChange::Add(names) => {
                let mut list = current.to_vec();
                for name in names {
                    if !name.trim().is_empty() && !list.iter().any(|n| same(n, name)) {
                        list.push(name.trim().to_owned());
                    }
                }
                list
            }
            NamesChange::Remove(names) => current
                .iter()
                .filter(|n| !names.iter().any(|name| same(n, name)))
                .cloned()
                .collect(),
        }
    }

    /// True if the change gives no name: an "Add" or a "Remove" of nothing.
    pub fn is_noop(&self) -> bool {
        match self {
            NamesChange::Replace(_) => false,
            NamesChange::Add(names) | NamesChange::Remove(names) => {
                names.iter().all(|n| n.trim().is_empty())
            }
        }
    }
}

/// The changes of one edit of many books. Each `None` keeps the value of each book.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BooksEdit {
    pub authors: Option<NamesChange>,
    /// The name of the series of each book. `Some(None)` takes the books out of their
    /// series.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::details::present"
    )]
    pub series: Option<Option<String>>,
    /// "Number in order": the books get the numbers `from`, `from + 1`, … in the order
    /// of the call. A book without a series keeps no number.
    pub number_from: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::details::present"
    )]
    pub publisher: Option<Option<String>>,
    /// The publication date in the stored form of [`crate::details::parse_pubdate`].
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::details::present"
    )]
    pub pubdate: Option<Option<String>>,
    /// The language as an ISO 639-2 code. It becomes the first language of each book.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::details::present"
    )]
    pub language: Option<Option<String>>,
    pub genres: Option<NamesChange>,
    pub tags: Option<NamesChange>,
    /// The section in the 3D library. `Some(None)` returns the books to the automatic
    /// genre.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::details::present"
    )]
    pub section: Option<Option<Genre>>,
}

impl BooksEdit {
    pub fn is_empty(&self) -> bool {
        let names = |change: &Option<NamesChange>| change.as_ref().is_none_or(|c| c.is_noop());
        names(&self.authors)
            && self.series.is_none()
            && self.number_from.is_none()
            && self.publisher.is_none()
            && self.pubdate.is_none()
            && self.language.is_none()
            && names(&self.genres)
            && names(&self.tags)
            && self.section.is_none()
    }

    /// The edit of one book, the book at `position` in the order of the call. It is the
    /// edit that the sheet for one book would send.
    pub fn for_book(&self, detail: &BookDetail, position: usize) -> BookEdit {
        let row = &detail.row;
        let mut edit = BookEdit {
            publisher: self.publisher.clone(),
            pubdate: self.pubdate.clone(),
            language: self.language.clone(),
            section: self.section,
            ..BookEdit::default()
        };
        if let Some(change) = &self.authors
            && !change.is_noop()
        {
            edit.authors = Some(change.apply(named_authors(&row.authors)));
        }
        if let Some(change) = &self.genres
            && !change.is_noop()
        {
            edit.genres = Some(change.apply(&detail.genres));
        }
        if let Some(change) = &self.tags
            && !change.is_noop()
        {
            edit.tags = Some(change.apply(&detail.tags));
        }
        if self.series.is_some() || self.number_from.is_some() {
            let name = match &self.series {
                Some(name) => name.clone(),
                None => row.series.as_ref().map(|s| s.name.clone()),
            };
            let index = match self.number_from {
                Some(from) => from + position as f64,
                None => row.series.as_ref().map_or(1.0, |s| s.index),
            };
            edit.series = Some(name.map(|name| SeriesRef { name, index }));
        }
        edit
    }
}

impl Shared<Vec<String>> {
    /// True if "Replace with" `names` changes the books. An empty list over mixed values
    /// keeps them.
    pub fn replaced_by(&self, names: &[String]) -> bool {
        match self {
            Shared::Same(list) => names != list.as_slice(),
            Shared::Mixed => !names.is_empty(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BooksEditReport {
    pub books_changed: u32,
    /// The records that the edit wrote: one for each changed field of each book.
    pub records: u32,
}

/// A value of a field across the selected books.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Shared<T> {
    /// Every book has this value.
    Same(T),
    /// The books have different values ("Mixed values").
    Mixed,
}

impl<T: PartialEq> Shared<T> {
    fn of(mut values: impl Iterator<Item = T>) -> Shared<T>
    where
        T: Default,
    {
        let Some(first) = values.next() else {
            return Shared::Same(T::default());
        };
        for value in values {
            if value != first {
                return Shared::Mixed;
            }
        }
        Shared::Same(first)
    }

    pub fn same(&self) -> Option<&T> {
        match self {
            Shared::Same(value) => Some(value),
            Shared::Mixed => None,
        }
    }
}

/// The values of the fields of the sheet for many books.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BooksDetails {
    pub books: u32,
    pub authors: Shared<Vec<String>>,
    pub series: Shared<Option<String>>,
    pub publisher: Shared<Option<String>>,
    /// The publication date in its stored form.
    pub pubdate: Shared<Option<String>>,
    /// The first language.
    pub language: Shared<Option<String>>,
    pub genres: Shared<Vec<String>>,
    pub tags: Shared<Vec<String>>,
    /// The genre that the owner chose for the section in the 3D library; `None` is
    /// "Automatic".
    pub section: Shared<Option<Genre>>,
}

impl BooksDetails {
    pub fn of(details: &[BookDetail]) -> BooksDetails {
        let all = || details.iter();
        BooksDetails {
            books: details.len() as u32,
            authors: Shared::of(all().map(|d| named_authors(&d.row.authors).to_vec())),
            series: Shared::of(all().map(|d| d.row.series.as_ref().map(|s| s.name.clone()))),
            publisher: Shared::of(all().map(|d| d.publisher.clone())),
            pubdate: Shared::of(all().map(|d| d.pubdate.clone())),
            language: Shared::of(all().map(|d| d.row.languages.first().cloned())),
            genres: Shared::of(all().map(|d| d.genres.clone())),
            tags: Shared::of(all().map(|d| d.tags.clone())),
            section: Shared::of(all().map(|d| d.section.chosen)),
        }
    }
}

#[cfg(test)]
#[path = "many_tests.rs"]
mod tests;
