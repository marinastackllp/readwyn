use serde::{Deserialize, Serialize};

use crate::Timestamp;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "kind")]
pub enum BookOrigin {
    #[default]
    Added,
    /// `book` is the calibre book ID. It can differ from the ID of the book in the library.
    Calibre { book: i64 },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MetadataFetch {
    pub sources: Vec<String>,
    pub at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceReview {
    pub service: String,
    pub name: String,
    pub updated: Timestamp,
    /// After the last sync, the review and its spoiler flag did not change here.
    #[serde(default)]
    pub same: bool,
}

pub fn identifier_link(scheme: &str, value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty()
        || !value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return None;
    }
    match scheme {
        "goodreads" => Some(format!("https://www.goodreads.com/book/show/{value}")),
        "google" => Some(format!("https://books.google.com/books?id={value}")),
        "amazon" => Some(format!("https://www.amazon.com/dp/{value}")),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FetchReport {
    pub sources_used: Vec<String>,
    pub changed_fields: Vec<String>,
}

#[cfg(test)]
#[path = "facts_tests.rs"]
mod tests;
