use serde::{Deserialize, Serialize};

use crate::details::named_authors;
use crate::{BookDetail, BookEdit, Genre, SeriesRef};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum NamesChange {
    Replace(Vec<String>),
    Add(Vec<String>),
    Remove(Vec<String>),
}

impl NamesChange {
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

    pub fn is_noop(&self) -> bool {
        match self {
            NamesChange::Replace(_) => false,
            NamesChange::Add(names) | NamesChange::Remove(names) => {
                names.iter().all(|n| n.trim().is_empty())
            }
        }
    }
}

/// `None` keeps the value of each book. `Some(None)` removes it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct BooksEdit {
    pub authors: Option<NamesChange>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::details::present"
    )]
    pub series: Option<Option<String>>,
    pub number_from: Option<f64>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::details::present"
    )]
    pub publisher: Option<Option<String>>,
    /// In the stored form of [`crate::details::parse_pubdate`].
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::details::present"
    )]
    pub pubdate: Option<Option<String>>,
    /// An ISO 639-2 code.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::details::present"
    )]
    pub language: Option<Option<String>>,
    pub genres: Option<NamesChange>,
    pub tags: Option<NamesChange>,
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
    pub records: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Shared<T> {
    Same(T),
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BooksDetails {
    pub books: u32,
    pub authors: Shared<Vec<String>>,
    pub series: Shared<Option<String>>,
    pub publisher: Shared<Option<String>>,
    pub pubdate: Shared<Option<String>>,
    pub language: Shared<Option<String>>,
    pub genres: Shared<Vec<String>>,
    pub tags: Shared<Vec<String>>,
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
