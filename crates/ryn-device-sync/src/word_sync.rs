//! My Words in the directed sync with a device.
//!
//! - Scope: a sync covers only the words of the books that are on the device and in the
//!   library (the synced books). It never changes a word outside the scope, also when it
//!   replaces. The preview names each word of the source that it leaves out, with the
//!   reason.
//! - Words match without regard to case (`ryn_api::word_key`), across books. If the
//!   target has a word in another case, the sync writes no second word.
//! - A word of the source that the target does not have is added. If both sides have a
//!   word, the earlier date wins: the target takes the source's date and book if the
//!   source saved the word earlier.
//! - A word of a synced book that only the target has is kept (merge) or deleted
//!   (replace).

use ryn_text::text;
use std::collections::{HashMap, HashSet};

use ryn_api::{BookId, LeftOutWord, LibraryId, SyncDirection, SyncItem, Timestamp, word_key};
use ryn_device::words::DeviceWord;
use ryn_kobo::words::dict_suffix;
use ryn_kobo::write::{NewWord, WordChange};
use ryn_store::{StoredWord, shown_name};

/// A library book that is on the device: a synced book.
pub(crate) struct SyncedBook {
    /// The device key of the book ([`ryn_device::DeviceBook::key`]).
    pub key: String,
    pub book: BookId,
    pub title: String,
    /// The book's `ContentID` on the device.
    pub content_id: String,
    /// The first language of the library book.
    pub language: Option<String>,
}

pub(crate) struct WordScope<'a> {
    pub library: &'a LibraryId,
    pub synced: Vec<SyncedBook>,
    /// The title of each library book that is not removed.
    pub titles: HashMap<BookId, String>,
    /// The title of each book in the device database, by device key.
    pub device_titles: HashMap<String, String>,
    /// The translation dictionaries on the device (`dicthtml-<lang>-en.zip`).
    pub dict_languages: Vec<String>,
    pub now: Timestamp,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum WordAction {
    /// Saves the word in My Words. A save of a word that My Words has with a later date
    /// takes this term, book, and date.
    Save {
        term: String,
        book: BookId,
        saved_at: Timestamp,
    },
    Remove {
        term: String,
    },
    Insert(NewWord),
    Update(WordChange),
    Delete(String),
}

pub(crate) struct WordRow {
    pub book: BookId,
    pub title: String,
    pub item: SyncItem,
    pub action: WordAction,
}

#[derive(Default)]
pub(crate) struct WordPlan {
    pub rows: Vec<WordRow>,
    pub left_out: Vec<LeftOutWord>,
}

/// The term that My Words keeps for `word`. The device knows the word only by its own text.
fn term(word: &DeviceWord) -> String {
    shown_name(&word.text).unwrap_or_default()
}

/// The earliest row of each key of the device's words: the table can hold one word in
/// two cases.
fn earliest_by_key<'a>(
    words: impl Iterator<Item = &'a DeviceWord>,
) -> HashMap<String, &'a DeviceWord> {
    let mut map: HashMap<String, &DeviceWord> = HashMap::new();
    for word in words {
        let entry = map.entry(word_key(&term(word))).or_insert(word);
        let earlier = match (word.created, entry.created) {
            (Some(a), Some(b)) => a < b,
            (Some(_), None) => true,
            _ => false,
        };
        if earlier {
            *entry = word;
        }
    }
    map
}

pub(crate) fn plan_words(
    direction: SyncDirection,
    scope: &WordScope,
    app: &[StoredWord],
    device: &[DeviceWord],
) -> WordPlan {
    let by_key: HashMap<&str, &SyncedBook> =
        scope.synced.iter().map(|b| (b.key.as_str(), b)).collect();
    let by_book: HashMap<BookId, &SyncedBook> = scope.synced.iter().map(|b| (b.book, b)).collect();
    let device_synced = |w: &DeviceWord| w.book_key().and_then(|k| by_key.get(k.as_str()).copied());
    let app_synced = |w: &StoredWord| {
        (w.library.as_ref() == Some(scope.library))
            .then_some(w.book)
            .flatten()
            .and_then(|b| by_book.get(&b).copied())
    };
    let device: Vec<&DeviceWord> = device
        .iter()
        .filter(|w| shown_name(&w.text).is_some())
        .collect();
    let mut plan = WordPlan::default();
    match direction {
        SyncDirection::FromDevice => {
            let app_by_key: HashMap<String, &StoredWord> =
                app.iter().map(|w| (word_key(&w.term), w)).collect();
            let device_keys: HashSet<String> = device.iter().map(|w| word_key(&term(w))).collect();
            let earliest = earliest_by_key(
                device
                    .iter()
                    .copied()
                    .filter(|w| device_synced(w).is_some()),
            );
            for &word in &device {
                let Some(book) = device_synced(word) else {
                    plan.left_out.push(LeftOutWord {
                        word: word.text.clone(),
                        reason: device_reason(scope, word),
                    });
                    continue;
                };
                let term = term(word);
                let key = word_key(&term);
                // One word in two cases on the device is one word: the earliest row.
                if !std::ptr::eq(earliest[&key], word) {
                    continue;
                }
                let saved_at = word.created.unwrap_or(scope.now);
                match app_by_key.get(&key) {
                    None => plan.rows.push(WordRow {
                        book: book.book,
                        title: book.title.clone(),
                        item: SyncItem::AddWord { word: term.clone() },
                        action: WordAction::Save {
                            term,
                            book: book.book,
                            saved_at,
                        },
                    }),
                    Some(current)
                        if app_synced(current).is_some()
                            && word.created.is_some_and(|d| d < current.saved_at) =>
                    {
                        plan.rows.push(WordRow {
                            book: book.book,
                            title: book.title.clone(),
                            item: SyncItem::UpdateWord {
                                word: term.clone(),
                                from: current.saved_at,
                                to: saved_at,
                            },
                            action: WordAction::Save {
                                term,
                                book: book.book,
                                saved_at,
                            },
                        });
                    }
                    Some(_) => {}
                }
            }
            for word in app {
                let Some(book) = app_synced(word) else {
                    continue;
                };
                if !device_keys.contains(&word_key(&word.term)) {
                    plan.rows.push(WordRow {
                        book: book.book,
                        title: book.title.clone(),
                        item: SyncItem::TargetOnlyWord {
                            word: word.term.clone(),
                        },
                        action: WordAction::Remove {
                            term: word.term.clone(),
                        },
                    });
                }
            }
        }
        SyncDirection::ToDevice => {
            let earliest = earliest_by_key(device.iter().copied());
            let app_keys: HashSet<String> = app.iter().map(|w| word_key(&w.term)).collect();
            for word in app {
                let Some(book) = app_synced(word) else {
                    plan.left_out.push(LeftOutWord {
                        word: word.term.clone(),
                        reason: app_reason(scope, word),
                    });
                    continue;
                };
                match earliest.get(&word_key(&word.term)) {
                    None => plan.rows.push(WordRow {
                        book: book.book,
                        title: book.title.clone(),
                        item: SyncItem::AddWord {
                            word: word.term.clone(),
                        },
                        action: WordAction::Insert(NewWord {
                            text: word.term.clone(),
                            volume_id: book.content_id.clone(),
                            dict_suffix: dict_suffix(
                                book.language.as_deref(),
                                &scope.dict_languages,
                            ),
                            created: word.saved_at,
                        }),
                    }),
                    Some(current)
                        if device_synced(current).is_some()
                            && current.created.is_some_and(|d| word.saved_at < d) =>
                    {
                        plan.rows.push(WordRow {
                            book: book.book,
                            title: book.title.clone(),
                            item: SyncItem::UpdateWord {
                                word: current.text.clone(),
                                from: current.created.unwrap_or(scope.now),
                                to: word.saved_at,
                            },
                            action: WordAction::Update(WordChange {
                                text: current.text.clone(),
                                volume_id: book.content_id.clone(),
                                created: word.saved_at,
                            }),
                        });
                    }
                    Some(_) => {}
                }
            }
            for &word in &device {
                let Some(book) = device_synced(word) else {
                    continue;
                };
                if !app_keys.contains(&word_key(&term(word))) {
                    plan.rows.push(WordRow {
                        book: book.book,
                        title: book.title.clone(),
                        item: SyncItem::TargetOnlyWord {
                            word: word.text.clone(),
                        },
                        action: WordAction::Delete(word.text.clone()),
                    });
                }
            }
        }
    }
    plan
}

/// Why Device → Readwyn leaves out a word of the device.
fn device_reason(scope: &WordScope, word: &DeviceWord) -> String {
    match word
        .book_key()
        .and_then(|key| scope.device_titles.get(&key))
    {
        Some(title) => text!("core-word-not-in-library", title = title.as_str()),
        None => text!("core-word-book-not-on-device").to_owned(),
    }
}

/// Why Readwyn → Device leaves out a word of the app.
fn app_reason(scope: &WordScope, word: &StoredWord) -> String {
    if word.library.is_some() && word.library.as_ref() != Some(scope.library) {
        return text!("core-word-other-library").to_owned();
    }
    match word.book.and_then(|b| scope.titles.get(&b)) {
        Some(title) => text!("core-word-title-not-on-device", title = title.as_str()),
        None => text!("core-word-no-book").to_owned(),
    }
}

#[cfg(test)]
#[path = "word_sync_earliest_row_tests.rs"]
mod word_sync_earliest_row_tests;

#[cfg(test)]
#[path = "word_sync_shown_term_tests.rs"]
mod word_sync_shown_term_tests;
