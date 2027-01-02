use ryn_text::text;
use std::collections::{BTreeMap, HashMap};

use parking_lot::Mutex;
use ryn_api::fault::Fault;
use ryn_api::{
    ApiError, ApiResult, BookId, Entry, ErrorKind, LibraryId, Lookup, MyWords, SavedWord,
    Timestamp, WordBook, WordBookInfo, WordGroup, word_key,
};
use ryn_store::{Event, Store, StoredWord};

use ryn_host::store::{damaged_library, lock_slot, open_error, store_error};

use crate::{WordsHost, config};

type EntryKey = (String, String);

#[derive(Default)]
pub(crate) struct KnownEntries(Mutex<HashMap<EntryKey, Option<Entry>>>);

struct BookInfo {
    title: String,
    thumb_path: Option<std::path::PathBuf>,
}

impl dyn WordsHost + '_ {
    pub fn with_words<T>(&self, f: impl FnOnce(&mut Store) -> ApiResult<T>) -> ApiResult<T> {
        let mut slot = lock_slot(&self.words_fields().words)?;
        self.refuse_if_released()?;
        if slot.is_none() {
            // The open makes missing folders: a new app folder in place of one that went away would
            // split the data.
            if !self.paths().app_support.is_dir() {
                return Err(Fault::FolderGone.error());
            }
            let store = Store::open(
                &self.paths().words_folder(),
                &self.paths().words_cache(),
                self.clock(),
                self.owner(),
            )
            .map_err(|e| self.words_error(open_error(e)))?;
            *slot = Some(store);
        }
        let Some(store) = slot.as_mut() else {
            // Not UI text: an error for developers: the slot is filled above.
            return Err(ApiError::other("My Words did not open"));
        };
        store
            .mend_cache()
            .map_err(|e| self.words_error(open_error(e)))?;
        f(store).map_err(|e| self.words_error(e))
    }

    /// `None` before the first use of My Words: this call opens no store, because the window asks for
    /// the version every 2 s.
    pub fn words_version(&self) -> Option<u64> {
        let slot = lock_slot(&self.words_fields().words).ok()?;
        slot.as_ref().map(Store::version)
    }

    fn words_error(&self, error: ApiError) -> ApiError {
        // My Words is no library: the user has no other one to open.
        let error = if error == damaged_library() {
            ApiError::other(Fault::FileFailed.message())
        } else {
            error
        };
        let folder = self.paths().words_folder();
        let cache = self.paths().words_cache();
        let cache_folder = cache.parent().unwrap_or(folder.as_path());
        let cache_folder = if cache_folder.is_dir() {
            cache_folder
        } else {
            self.paths().cache_root.as_path()
        };
        let files = ryn_store::cache::cache_files(&cache);
        let files: Vec<&std::path::Path> = files.iter().map(std::path::PathBuf::as_path).collect();
        crate::fault_probe::refine_with_files(error, &[folder.as_path(), cache_folder], &files)
    }

    pub(crate) fn ordered_dictionaries(&self) -> ryn_dict::Dictionaries {
        let order = config::Settings::load(self.paths()).dictionary_order;
        self.dictionaries().in_order(&order)
    }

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

    /// Does not say which readings My Words has: the libraries can be on another Mac.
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

    /// `changed` is the time of a save that another computer queued offline: it wins over a later
    /// save.
    pub fn save_term(
        &self,
        term: &str,
        library: &LibraryId,
        book: BookId,
        changed: Option<Timestamp>,
    ) -> ApiResult<()> {
        let term = term.split_whitespace().collect::<Vec<_>>().join(" ");
        if term.is_empty() {
            return Err(ApiError::invalid(text!("core-word-none")));
        }
        // A save that another Mac queued can name a book that is gone since: the term stays,
        // without a book.
        let book = match self.with_store(library, |store| ryn_host::store::live_book(store, book)) {
            Ok(live) => live,
            Err(error) if error.kind == ErrorKind::NotFound => book,
            Err(error) => return Err(error),
        };
        self.with_words(|store| {
            let known = store.cache().word(&term).map_err(store_error)?;
            if known.is_some_and(|word| changed.is_none_or(|changed| word.saved_at <= changed)) {
                return Ok(());
            }
            let now = store.now();
            let saved_at = changed.map_or(now, |changed| changed.min(now));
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

    pub fn word_count(&self) -> ApiResult<u32> {
        self.with_words(|store| Ok(store.cache().words().map_err(store_error)?.len() as u32))
    }

    /// Gives the words of every library, but opens only `of` (`None`: each library) to follow the
    /// merges of its books.
    pub fn stored_words(&self, of: Option<&LibraryId>) -> ApiResult<Vec<StoredWord>> {
        let mut words = self.with_words(|store| store.cache().words().map_err(store_error))?;
        let mut live: BTreeMap<LibraryId, HashMap<BookId, BookId>> = BTreeMap::new();
        for word in &words {
            if let (Some(library), Some(book)) = (&word.library, word.book)
                && of.is_none_or(|of| of == library)
            {
                live.entry(library.clone()).or_default().insert(book, book);
            }
        }
        for (library, books) in &mut live {
            if self.library(library).is_err() {
                continue;
            }
            let _ = self.with_store(library, |store| {
                for (book, kept) in books.iter_mut() {
                    if let Ok(found) = ryn_host::store::live_book(store, *book) {
                        *kept = found;
                    }
                }
                Ok(())
            });
        }
        for word in &mut words {
            let books = word.library.as_ref().and_then(|library| live.get(library));
            if let (Some(books), Some(book)) = (books, &mut word.book) {
                *book = books[book];
            }
        }
        Ok(words)
    }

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

    pub fn words_view(&self, only: Option<&WordBook>) -> ApiResult<MyWords> {
        let words = self.stored_words(None)?;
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

#[cfg(test)]
#[path = "words_error_probe_tests.rs"]
mod error_probe_tests;
