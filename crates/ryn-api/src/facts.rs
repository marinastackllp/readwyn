//! Where the details of a book come from: the origin of the book, the last metadata
//! fetch, and the review on each reading service. The Details tab of the book screen
//! shows them (`docs/features.md` row 15).

use serde::{Deserialize, Serialize};

use crate::Timestamp;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", tag = "kind")]
pub enum BookOrigin {
    /// The user added the book file.
    #[default]
    Added,
    /// The calibre importer brought the book. `book` is its calibre book ID, which is also
    /// its book ID in the library.
    Calibre { book: u64 },
}

/// The last metadata fetch that changed a book: "Details from Goodreads · fetched
/// 3 Oct 2026".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MetadataFetch {
    /// The names of the sources whose values the book took, for example "Goodreads".
    pub sources: Vec<String>,
    pub at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceReview {
    /// The ID of the service, for example `goodreads`.
    pub service: String,
    /// The name that the UI shows, for example "Goodreads".
    pub name: String,
    /// The last change of the book's review on the service, as the last sync saw it. A
    /// sync that sends the review sets it to the time of the sync.
    pub updated: Timestamp,
}

/// The web page of a book on the site that an identifier names, for "Open in Goodreads".
/// `None` for a scheme without a page, for example `isbn`.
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
