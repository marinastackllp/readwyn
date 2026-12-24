use ryn_text::text;
use std::collections::{HashMap, HashSet};

use ryn_api::{BookId, LeftOutWord, LibraryId, SyncDirection, SyncItem, Timestamp, word_key};
use ryn_device::plan::second;
use ryn_device::words::DeviceWord;
use ryn_kobo::words::dict_suffix;
use ryn_kobo::write::{NewWord, WordChange};
use ryn_store::{StoredWord, shown_name};

pub(crate) struct SyncedBook {
    pub key: String,
    pub book: BookId,
    pub title: String,
    pub content_id: String,
    pub language: Option<String>,
}

pub(crate) struct WordScope<'a> {
    pub library: &'a LibraryId,
    pub synced: Vec<SyncedBook>,
    pub titles: HashMap<BookId, String>,
    pub device_titles: HashMap<String, String>,
    pub dict_languages: Vec<String>,
    pub now: Timestamp,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum WordAction {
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

fn term(word: &DeviceWord) -> String {
    shown_name(&word.text).unwrap_or_default()
}

/// The table of the device can hold one word in two cases.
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
                            && word.created.is_some()
                            && second(word.created) < second(Some(current.saved_at)) =>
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
                            && second(Some(word.saved_at)) < second(current.created) =>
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

fn device_reason(scope: &WordScope, word: &DeviceWord) -> String {
    let in_file = word
        .book_key()
        .and_then(|key| scope.device_titles.get(&key));
    let named = word.book_title.as_deref().filter(|t| !t.trim().is_empty());
    match (in_file, named) {
        (Some(title), _) => text!("core-word-not-in-library", title = title.as_str()),
        (None, Some(title)) => text!("core-word-book-no-readable-file", title = title),
        (None, None) => text!("core-word-book-not-on-device").to_owned(),
    }
}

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
