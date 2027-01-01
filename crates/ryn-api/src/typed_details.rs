//! The changes of an open sheet "Edit details" at the end of the app. The next start shows them in the sheet
//! again, and nothing of them goes into a book until the user saves.

use serde::{Deserialize, Serialize};

use crate::details::present;
use crate::edit_form::EditValues;
use crate::many::NamesChange;
use crate::{BookId, CoverImage, Genre, LibraryId, SpinePreview, SpineSource};

/// A sheet of more than one book has them in the order of the numbers in their series.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SheetOf {
    pub library: LibraryId,
    pub books: Vec<BookId>,
}

impl SheetOf {
    pub fn has_same_books(&self, other: &SheetOf) -> bool {
        let sorted = |sheet: &SheetOf| {
            let mut books = sheet.books.clone();
            books.sort_unstable();
            books
        };
        self.library == other.library && sorted(self) == sorted(other)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TypedDetails {
    pub sheet: SheetOf,
    pub changes: TypedChanges,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TypedChanges {
    One(Box<TypedOfOne>),
    Many(Box<TypedOfMany>),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TypedOfOne {
    /// The values that the user saw before the changes.
    pub stored: EditValues,
    pub values: EditValues,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "present")]
    pub cover: Option<Option<CoverImage>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover_from: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "present")]
    pub spine: Option<Option<TypedSpine>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TypedSpine {
    pub source: SpineSource,
    pub preview: SpinePreview,
}

/// `None`: the user did not change the field. The texts are as typed: a date can be one that no
/// save takes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TypedOfMany {
    /// The words for the order of the books.
    pub order: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authors: Option<NamesChange>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub genres: Option<NamesChange>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<NamesChange>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub series: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number_from: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub publisher: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub published: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "present")]
    pub language: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(deserialize_with = "present")]
    pub section: Option<Option<Genre>>,
}
