use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use unicode_normalization::{IsNormalized, UnicodeNormalization, is_nfc_quick};

use crate::{BookId, Entry, LibraryId, Timestamp};

pub fn word_key(term: &str) -> String {
    let key = term
        .replace(ryn_parse::chars::is_invisible_in_word, "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace(['’', '‘'], "'")
        .to_lowercase();
    if is_nfc_quick(key.chars()) == IsNormalized::Yes {
        return key;
    }
    key.nfc().collect()
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct WordBook {
    pub library: LibraryId,
    pub book: BookId,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedWord {
    pub term: String,
    pub book: Option<WordBook>,
    pub book_title: Option<String>,
    pub saved_at: Timestamp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WordGroup {
    pub headword: String,
    pub entry: Option<Entry>,
    pub terms: Vec<SavedWord>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WordBookInfo {
    pub book: WordBook,
    pub title: String,
    pub thumb_path: Option<PathBuf>,
    pub words: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MyWords {
    pub groups: Vec<WordGroup>,
    pub books: Vec<WordBookInfo>,
    pub total: u32,
}

impl MyWords {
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
    pub fn speech_book(&self) -> Option<WordBook> {
        self.terms.iter().find_map(|term| term.book.clone())
    }
}

#[cfg(test)]
#[path = "words_tests.rs"]
mod tests;
