//! My Words: the terms that the user saved from a lookup. My Words belongs to the app,
//! not to one library.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{BookId, Entry, LibraryId, Timestamp};

/// The key of a saved term: the term without regard to case. "Perfunctory" and
/// "perfunctory" have one key. White space collapses to one space, a curly apostrophe
/// counts as a straight one, and an invisible character inside a word (a soft hyphen,
/// `ryn_parse::chars::is_invisible_in_word`) is left out.
pub fn word_key(term: &str) -> String {
    term.replace(ryn_parse::chars::is_invisible_in_word, "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace(['’', '‘'], "'")
        .to_lowercase()
}

/// The book of a saved term: a book of one library.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WordBook {
    pub library: LibraryId,
    pub book: BookId,
}

/// A saved term, as the Words view shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedWord {
    /// The term as the user looked it up, in the case of its first save.
    pub term: String,
    /// The book of the first save. `None` if the term has no book, or if its book or its
    /// library was deleted.
    pub book: Option<WordBook>,
    pub book_title: Option<String>,
    /// The date of the first save.
    pub saved_at: Timestamp,
}

/// The saved terms of one headword. A term that no dictionary has an entry for is a group
/// of its own, under the term.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WordGroup {
    /// The headword of the entry, or the term if no dictionary has an entry.
    pub headword: String,
    /// The entry of the dictionary that the lookup uses: the default dictionary, else the
    /// first dictionary in the order that has an entry.
    pub entry: Option<Entry>,
    /// The terms, newest first.
    pub terms: Vec<SavedWord>,
}

/// A book with saved terms, for the book picker of the Words view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WordBookInfo {
    pub book: WordBook,
    pub title: String,
    pub thumb_path: Option<PathBuf>,
    /// The number of saved terms of the book.
    pub words: u32,
}

/// The Words view of the Notebook.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MyWords {
    /// The groups, newest first: a group sorts by its newest term.
    pub groups: Vec<WordGroup>,
    /// The books with saved terms, by title.
    pub books: Vec<WordBookInfo>,
    /// The number of saved terms in My Words, of every book.
    pub total: u32,
}

impl MyWords {
    /// The view narrowed to `query`: a group whose headword holds the query keeps all its
    /// terms; another group keeps the terms that hold it, and goes if none does. A query
    /// matches as in the find in the book (`docs/reading/search.md`, "Matching rules"). A query of
    /// spaces only keeps everything. The books and the total stay.
    pub fn matching(&self, query: &str) -> MyWords {
        if query.trim().is_empty() {
            return self.clone();
        }
        let groups = self
            .groups
            .iter()
            .filter_map(|group| {
                if crate::notebook::matches_query(&group.headword, query) {
                    return Some(group.clone());
                }
                let terms: Vec<SavedWord> = group
                    .terms
                    .iter()
                    .filter(|t| crate::notebook::matches_query(&t.term, query))
                    .cloned()
                    .collect();
                (!terms.is_empty()).then(|| WordGroup {
                    terms,
                    ..group.clone()
                })
            })
            .collect();
        MyWords {
            groups,
            books: self.books.clone(),
            total: self.total,
        }
    }
}

/// The first part of speech of an entry and its first sense, for a word group at rest.
pub fn first_sense(entry: &Entry) -> Option<(String, String)> {
    let part = entry.parts.iter().find(|p| !p.senses.is_empty())?;
    let sense = &part.senses[0];
    let text = if sense.text.ends_with(['.', '!', '?']) {
        sense.text.clone()
    } else {
        format!("{}.", sense.text)
    };
    Some((part.name.clone(), text))
}

/// "Copy all" of the Words view: each headword with its first sense, then each term
/// with its book, one group after the other.
pub fn words_copy_text(groups: &[WordGroup]) -> String {
    let mut text = String::new();
    for (index, group) in groups.iter().enumerate() {
        if index > 0 {
            text.push('\n');
        }
        text.push_str(&group.headword);
        if let Some((pos, sense)) = group.entry.as_ref().and_then(first_sense) {
            text.push_str(" — ");
            if !pos.is_empty() {
                text.push_str(&format!("{pos}. "));
            }
            text.push_str(&sense);
        }
        text.push('\n');
        for term in &group.terms {
            text.push_str("  ");
            text.push_str(&term.term);
            if let Some(title) = &term.book_title {
                text.push_str(&ryn_text::text!(
                    "notebook-word-in-book",
                    title = title.as_str()
                ));
            }
            text.push('\n');
        }
    }
    text
}

impl WordGroup {
    /// The book that the speech of the group reads in: the first term with a book, the
    /// newest first.
    pub fn speech_book(&self) -> Option<WordBook> {
        self.terms.iter().find_map(|term| term.book.clone())
    }
}

#[cfg(test)]
#[path = "words_tests.rs"]
mod tests;
