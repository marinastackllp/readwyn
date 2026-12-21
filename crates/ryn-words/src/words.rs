//! My Words: the terms that the user saved from a lookup.
//!
//! My Words belongs to the app, not to one library. It has its own log and cache of the
//! design of `docs/storage.md`, in `<app support>/My Words`. A term points to its book with
//! the library ID and the book ID. The key of a term ignores case (`ryn_api::word_key`):
//! a term is saved once, and the save with the earlier date keeps its term, book, and
//! date. The app stores no definitions; it looks each term up again when it shows.

use ryn_text::text;
use std::collections::{BTreeMap, HashMap};

use parking_lot::Mutex;
use ryn_api::fault::Fault;
use ryn_api::{
    ApiError, ApiResult, BookId, Entry, ErrorKind, LibraryId, Lookup, MyWords, SavedWord, WordBook,
    WordBookInfo, WordGroup, word_key,
};
use ryn_store::{Event, Store, StoredWord};

use ryn_host::store::{lock_slot, store_error};

use crate::{WordsHost, config};

/// The names of the available dictionaries in their order, and the key of a term.
type EntryKey = (String, String);

/// The entries of saved terms, by the available dictionaries in their order and the key
/// of the term, so the Words view looks each term up once.
#[derive(Default)]
pub(crate) struct KnownEntries(Mutex<HashMap<EntryKey, Option<Entry>>>);

struct BookInfo {
    title: String,
    thumb_path: Option<std::path::PathBuf>,
}

impl dyn WordsHost + '_ {
    /// Runs `f` with the store of My Words. The store opens at its first use. An error gives
    /// the message of its fault (`words_error`).
    pub fn with_words<T>(&self, f: impl FnOnce(&mut Store) -> ApiResult<T>) -> ApiResult<T> {
        let mut slot = lock_slot(&self.words_fields().words)?;
        // While another process holds the libraries, My Words stays closed here.
        self.refuse_if_released()?;
        if slot.is_none() {
            // The open makes the folder of My Words, but never the app folder above it: a
            // missing app folder went away, and a new one would split the data
            // (`docs/storage.md`, "A folder that is gone").
            if !self.paths().app_support.is_dir() {
                return Err(Fault::FolderGone.error());
            }
            let store = Store::open(
                &self.paths().words_folder(),
                &self.paths().words_cache(),
                self.clock(),
                self.owner(),
            )
            .map_err(|e| self.words_error(store_error(e)))?;
            *slot = Some(store);
        }
        let Some(store) = slot.as_mut() else {
            // Not UI text: an error for developers: the slot is filled above.
            return Err(ApiError::other("My Words did not open"));
        };
        f(store).map_err(|e| self.words_error(e))
    }

    /// The error of a step of My Words, with the fault that a probe of the folder of My
    /// Words, of its cache folder, then of the files of its cache finds if the words of
    /// `error` do not tell it (`fault_probe`): SQLite gives "disk I/O error" for a full disk
    /// and a missing permission alike, and "unable to open database file" for a cache file
    /// that another program holds (Windows).
    fn words_error(&self, error: ApiError) -> ApiError {
        let folder = self.paths().words_folder();
        let cache = self.paths().words_cache();
        let cache_folder = cache.parent().unwrap_or(folder.as_path());
        // The open of the store makes the cache folder of My Words: a cache folder that is not
        // there yet (My Words never opened) is no folder that is gone. The probe then takes the
        // cache root: a cache root that is gone is a fault.
        let cache_folder = if cache_folder.is_dir() {
            cache_folder
        } else {
            self.paths().cache_root.as_path()
        };
        let files = ryn_store::cache::cache_files(&cache);
        let files: Vec<&std::path::Path> = files.iter().map(std::path::PathBuf::as_path).collect();
        crate::fault_probe::refine_with_files(error, &[folder.as_path(), cache_folder], &files)
    }

    /// The dictionaries of this Mac in the order of the user.
    pub(crate) fn ordered_dictionaries(&self) -> ryn_dict::Dictionaries {
        let order = config::Settings::load(self.paths()).dictionary_order;
        self.dictionaries().in_order(&order)
    }

    /// Looks up the text at `position`: in `source` if the user picked it (for this
    /// lookup only), else in the first dictionary in the order that has an entry. Each
    /// reading says if My Words has its term.
    pub fn look_up_text(
        &self,
        paragraph: &str,
        position: usize,
        source: Option<&str>,
    ) -> ApiResult<Option<Lookup>> {
        let Some(mut lookup) = self.look_up_plain(paragraph, position, source)? else {
            return Ok(None);
        };
        let terms: Vec<String> = lookup.readings.iter().map(|r| r.text.clone()).collect();
        for (reading, saved) in lookup.readings.iter_mut().zip(self.words_saved(&terms)?) {
            reading.saved = saved;
        }
        Ok(Some(lookup))
    }

    /// Looks up the text at `position` in the dictionaries of this Mac. It does not say
    /// which readings My Words has: the libraries can be on another Mac.
    pub fn look_up_plain(
        &self,
        paragraph: &str,
        position: usize,
        source: Option<&str>,
    ) -> ApiResult<Option<Lookup>> {
        let dictionaries = self.ordered_dictionaries();
        Ok(match source {
            Some(source) => dictionaries.look_up_in(paragraph, position, source),
            None => dictionaries.look_up(paragraph, position),
        })
    }

    /// For each of `terms`, true if My Words has it in any case.
    pub fn words_saved(&self, terms: &[String]) -> ApiResult<Vec<bool>> {
        self.with_words(|store| {
            terms
                .iter()
                .map(|term| {
                    store
                        .cache()
                        .word(term)
                        .map(|w| w.is_some())
                        .map_err(store_error)
                })
                .collect()
        })
    }

    /// The Words view `words` of another Mac's server, grouped again with the
    /// dictionaries of this Mac: the headwords and the entries are this Mac's.
    pub fn regroup_words(&self, words: MyWords) -> MyWords {
        let dictionaries = self.ordered_dictionaries();
        let mut terms: Vec<SavedWord> = words.groups.into_iter().flat_map(|g| g.terms).collect();
        terms.sort_by_key(|t| std::cmp::Reverse(t.saved_at));
        let mut groups: Vec<WordGroup> = Vec::new();
        let mut group_of: HashMap<String, usize> = HashMap::new();
        for saved in terms {
            let entry = self.term_entry(&saved.term, &dictionaries);
            let key = match &entry {
                // Not UI text: the key of a group of My Words.
                Some(entry) => format!("entry:{}", word_key(&entry.headword)),
                // Not UI text: the key of a group of My Words.
                None => format!("term:{}", word_key(&saved.term)),
            };
            match group_of.get(&key) {
                Some(&index) => groups[index].terms.push(saved),
                None => {
                    group_of.insert(key, groups.len());
                    groups.push(WordGroup {
                        headword: entry
                            .as_ref()
                            .map_or(saved.term.clone(), |e| e.headword.clone()),
                        entry,
                        terms: vec![saved],
                    });
                }
            }
        }
        MyWords {
            groups,
            books: words.books,
            total: words.total,
        }
    }

    /// Saves a term with its book. A term that My Words has in any case stays as it is.
    ///
    /// A save that another Mac queued while the server could not be reached can name a
    /// book that is gone since. The term then goes to the book that a merge kept, or, if
    /// the book or its library was deleted, it stays without a book, as the terms of a
    /// deleted book do (`docs/storage.md`, "My Words").
    pub fn save_term(&self, term: &str, library: &LibraryId, book: BookId) -> ApiResult<()> {
        let term = term.split_whitespace().collect::<Vec<_>>().join(" ");
        if term.is_empty() {
            return Err(ApiError::invalid(text!("core-word-none")));
        }
        // A fault of the computer stops the save with its message; only a book or a
        // library that is gone keeps the term without a book.
        let book = match self.with_store(library, |store| ryn_host::store::live_book(store, book)) {
            Ok(live) => live,
            Err(error) if error.kind == ErrorKind::NotFound => book,
            Err(error) => return Err(error),
        };
        self.with_words(|store| {
            if store.cache().word(&term).map_err(store_error)?.is_some() {
                return Ok(());
            }
            let saved_at = store.now();
            ryn_host::store::append(
                store,
                vec![Event::WordSaved {
                    term,
                    library: library.clone(),
                    book,
                    saved_at,
                }],
            )
        })
    }

    /// Removes terms in any case. A term that My Words does not have writes nothing.
    pub fn remove_terms(&self, terms: &[String]) -> ApiResult<()> {
        self.with_words(|store| {
            let mut events = Vec::new();
            for term in terms {
                if let Some(word) = store.cache().word(term).map_err(store_error)? {
                    events.push(Event::WordRemoved { term: word.term });
                }
            }
            ryn_host::store::append(store, events)
        })
    }

    /// Every term of My Words, newest first.
    pub fn stored_words(&self) -> ApiResult<Vec<StoredWord>> {
        self.with_words(|store| store.cache().words().map_err(store_error))
    }

    /// The entry of a saved term, from the dictionary that the lookup uses.
    fn term_entry(&self, term: &str, dictionaries: &ryn_dict::Dictionaries) -> Option<Entry> {
        let key = (dictionaries.names().join("\n"), word_key(term));
        if let Some(found) = self.words_fields().known_entries.0.lock().get(&key) {
            return found.clone();
        }
        let entry = dictionaries.entry(term);
        self.words_fields()
            .known_entries
            .0
            .lock()
            .insert(key, entry.clone());
        entry
    }

    /// The title and the cover of each book of `words` that still exists. A book that was
    /// removed, or whose library was deleted, is missing.
    fn word_books(&self, words: &[StoredWord]) -> HashMap<WordBook, BookInfo> {
        let mut wanted: BTreeMap<LibraryId, Vec<BookId>> = BTreeMap::new();
        for word in words {
            if let (Some(library), Some(book)) = (&word.library, word.book) {
                let books = wanted.entry(library.clone()).or_default();
                if !books.contains(&book) {
                    books.push(book);
                }
            }
        }
        let mut found = HashMap::new();
        for (library, books) in wanted {
            if self.library(&library).is_err() {
                continue;
            }
            let rows = self.with_store(&library, |store| {
                let mut rows = Vec::new();
                for book in books {
                    if let Some(row) = store
                        .cache()
                        .book_row(book, store.blobs())
                        .map_err(store_error)?
                    {
                        rows.push(row);
                    }
                }
                Ok(rows)
            });
            let Ok(mut rows) = rows else {
                continue;
            };
            ryn_covers::add_thumbnails(
                &self.paths().cover_thumbs(&library, ryn_covers::GRID),
                &mut rows,
                self.known_thumbs(),
            );
            for row in rows {
                found.insert(
                    WordBook {
                        library: library.clone(),
                        book: row.id,
                    },
                    BookInfo {
                        title: row.title,
                        thumb_path: row.thumb_path,
                    },
                );
            }
        }
        found
    }

    /// The Words view: the terms grouped by headword, newest first, or the terms of one
    /// book.
    pub fn words_view(&self, only: Option<&WordBook>) -> ApiResult<MyWords> {
        let words = self.stored_words()?;
        let books = self.word_books(&words);
        let dictionaries = self.ordered_dictionaries();
        let mut counts: HashMap<WordBook, u32> = HashMap::new();
        let mut groups: Vec<WordGroup> = Vec::new();
        let mut group_of: HashMap<String, usize> = HashMap::new();
        for word in &words {
            let book = match (&word.library, word.book) {
                (Some(library), Some(book)) => Some(WordBook {
                    library: library.clone(),
                    book,
                }),
                _ => None,
            }
            .filter(|b| books.contains_key(b));
            if let Some(book) = &book {
                *counts.entry(book.clone()).or_default() += 1;
            }
            if only.is_some() && book.as_ref() != only {
                continue;
            }
            let saved = SavedWord {
                term: word.term.clone(),
                book_title: book.as_ref().map(|b| books[b].title.clone()),
                book,
                saved_at: word.saved_at,
            };
            let entry = self.term_entry(&word.term, &dictionaries);
            // A term without an entry is a group of its own.
            let key = match &entry {
                // Not UI text: the key of a group of My Words.
                Some(entry) => format!("entry:{}", word_key(&entry.headword)),
                // Not UI text: the key of a group of My Words.
                None => format!("term:{}", word_key(&word.term)),
            };
            match group_of.get(&key) {
                Some(&index) => groups[index].terms.push(saved),
                None => {
                    group_of.insert(key, groups.len());
                    groups.push(WordGroup {
                        headword: entry
                            .as_ref()
                            .map_or(word.term.clone(), |e| e.headword.clone()),
                        entry,
                        terms: vec![saved],
                    });
                }
            }
        }
        let mut infos: Vec<WordBookInfo> = counts
            .into_iter()
            .map(|(book, words)| {
                let info = &books[&book];
                WordBookInfo {
                    title: info.title.clone(),
                    thumb_path: info.thumb_path.clone(),
                    book,
                    words,
                }
            })
            .collect();
        infos.sort_by(|a, b| {
            a.title
                .to_lowercase()
                .cmp(&b.title.to_lowercase())
                .then(a.book.library.cmp(&b.book.library))
                .then(a.book.book.cmp(&b.book.book))
        });
        Ok(MyWords {
            groups,
            books: infos,
            total: words.len() as u32,
        })
    }
}

/// The probe of an error of My Words before its first open.
#[cfg(test)]
#[path = "words_error_probe_tests.rs"]
mod error_probe_tests;
