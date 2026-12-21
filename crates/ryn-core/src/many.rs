//! Changes to many books at once: the edit details sheet for many books, and the
//! status, shelf, and Remove of the selection bar (`docs/features.md`, row 15). Each
//! change to a book is the record that a change to one book writes. All records of one
//! call go in one write, so the cache applies them in one transaction: if one book
//! fails, no book changes, and the version of the library changes once.

use ryn_api::smart::name_key;
use ryn_api::{
    ApiError, ApiResult, BookId, BooksDetails, BooksEdit, BooksEditReport, Filter, LibraryId,
    ReadingStatus,
};
use ryn_store::Event;
use ryn_text::text;

use crate::{Core, details, reading, smart, speech, store_error};
use std::collections::HashMap;

/// The languages of a book after an edit gives it `language` as its first language;
/// `None` takes every language away. This is the rule of `details::edit_events`.
fn new_languages(current: &[String], language: Option<&str>) -> Vec<String> {
    match language.map(str::trim) {
        Some(code) if !code.is_empty() => {
            let code = ryn_api::language_code::three_letter(code);
            let mut list = vec![code.clone()];
            list.extend(current.iter().filter(|l| **l != code).cloned());
            list
        }
        _ => Vec::new(),
    }
}

/// `books` without repeats, in their order.
fn unique(books: &[BookId]) -> Vec<BookId> {
    let mut seen = std::collections::HashSet::new();
    books.iter().copied().filter(|b| seen.insert(*b)).collect()
}

impl Core {
    pub(crate) fn books_details_now(
        &self,
        library: &LibraryId,
        books: &[BookId],
    ) -> ApiResult<BooksDetails> {
        self.with_store(library, |store| {
            let details = unique(books)
                .into_iter()
                .map(|book| Core::detail(store, book))
                .collect::<ApiResult<Vec<_>>>()?;
            Ok(BooksDetails::of(&details))
        })
    }

    pub(crate) fn edit_books_now(
        &self,
        library: &LibraryId,
        books: &[BookId],
        edit: &BooksEdit,
    ) -> ApiResult<BooksEditReport> {
        let books = unique(books);
        // A new language detects the automatic voice of each book again, as an edit of
        // one book does. The detection reads the text of the book: it runs before the
        // write and without the library lock, for the language that the edit gives.
        let mut voices = match &edit.language {
            Some(language) => {
                let details = self.with_store(library, |store| {
                    books
                        .iter()
                        .map(|&book| Core::detail(store, book))
                        .collect::<ApiResult<Vec<_>>>()
                })?;
                details
                    .into_iter()
                    .filter_map(|mut detail| {
                        let languages = new_languages(&detail.row.languages, language.as_deref());
                        (languages != detail.row.languages).then(|| {
                            detail.row.languages = languages;
                            (detail.row.id, speech::detect(&detail))
                        })
                    })
                    .collect::<HashMap<_, _>>()
            }
            None => HashMap::new(),
        };
        self.with_store(library, |store| {
            let mut events = Vec::new();
            let mut report = BooksEditReport::default();
            for (position, &book) in books.iter().enumerate() {
                let mut current = Core::detail(store, book)?;
                let one = edit.for_book(&current, position);
                let (changes, fields) = details::edit_events(store, book, &current, &one)?;
                if changes.is_empty() {
                    continue;
                }
                report.books_changed += 1;
                report.records += changes.len() as u32;
                events.extend(changes);
                if fields.changed_fields.iter().any(|f| f == "language") {
                    // The voice of the new language, in the same write. A book whose
                    // language changed after the detection is detected here.
                    let voice = voices.remove(&book).unwrap_or_else(|| {
                        current.row.languages = new_languages(
                            &current.row.languages,
                            edit.language.clone().flatten().as_deref(),
                        );
                        speech::detect(&current)
                    });
                    events.push(voice);
                }
            }
            ryn_host::store::append(store, events)?;
            Ok(report)
        })
    }

    pub(crate) fn set_books_status_now(
        &self,
        library: &LibraryId,
        books: &[BookId],
        status: Option<ReadingStatus>,
    ) -> ApiResult<()> {
        self.with_store(library, |store| {
            let mut events = Vec::new();
            for book in unique(books) {
                let state = ryn_host::store::reading_state(store, book)?;
                events.extend(reading::app_status_events(
                    book,
                    &state,
                    status,
                    store.now(),
                ));
            }
            ryn_host::store::append(store, events)
        })
    }

    pub(crate) fn set_books_shelf_now(
        &self,
        library: &LibraryId,
        books: &[BookId],
        shelf: &str,
        on: bool,
    ) -> ApiResult<()> {
        self.with_store(library, |store| {
            if on {
                smart::check_not_smart(store, shelf)?;
            }
            let mut events = Vec::new();
            for book in unique(books) {
                let state = ryn_host::store::reading_state(store, book)?;
                events.extend(reading::shelf_events(book, &state, shelf, on)?);
            }
            ryn_host::store::append(store, events)
        })
    }

    /// Renames the shelf by hand `shelf` to `name`: each book of the shelf goes on `name`
    /// and off `shelf`, in one write. A name that another shelf or a smart shelf has is
    /// refused; the shelf keeps its own name, also in another case.
    pub(crate) fn rename_shelf_now(
        &self,
        library: &LibraryId,
        shelf: &str,
        name: &str,
    ) -> ApiResult<()> {
        let name = reading::check_shelf_name(name)?;
        self.with_store(library, |store| {
            if name == shelf {
                return Ok(());
            }
            smart::check_not_smart(store, &name)?;
            let key = name_key(&name);
            let others = store.cache().names("shelves").map_err(store_error)?;
            if others
                .iter()
                .any(|other| other.value != shelf && name_key(&other.value) == key)
            {
                return Err(ApiError::invalid(text!("core-smart-shelf-exists")));
            }
            let mut events = Vec::new();
            for book in Core::books_on_shelf(store, shelf)? {
                let state = ryn_host::store::reading_state(store, book)?;
                events.extend(reading::shelf_events(book, &state, &name, true)?);
                events.extend(reading::shelf_change(book, shelf.to_owned(), true, false));
            }
            ryn_host::store::append(store, events)
        })
    }

    /// "Delete shelf…" of a shelf by hand: takes every book off `shelf`, in one write.
    /// The books stay.
    pub(crate) fn remove_shelf_now(&self, library: &LibraryId, shelf: &str) -> ApiResult<()> {
        self.with_store(library, |store| {
            let events = Core::books_on_shelf(store, shelf)?
                .into_iter()
                .flat_map(|book| reading::shelf_change(book, shelf.to_owned(), true, false))
                .collect();
            ryn_host::store::append(store, events)
        })
    }

    /// The books that are not removed and are on the shelf by hand `shelf`, exactly as
    /// it is written.
    fn books_on_shelf(store: &ryn_store::Store, shelf: &str) -> ApiResult<Vec<BookId>> {
        let filter = Filter {
            shelf: Some(shelf.to_owned()),
            ..Filter::default()
        };
        store.cache().book_ids(&filter).map_err(store_error)
    }

    pub(crate) fn remove_books_now(&self, library: &LibraryId, books: &[BookId]) -> ApiResult<()> {
        let hashes = self.with_store(library, |store| {
            let mut events = Vec::new();
            let mut hashes = Vec::new();
            for book in unique(books) {
                ryn_host::store::reading_state(store, book)?;
                hashes.extend(store.cache().comic_hashes(book).map_err(store_error)?);
                events.push(Event::BookRemoved { book });
            }
            ryn_host::store::append(store, events)?;
            Ok(hashes)
        })?;
        self.as_reading().forget_comics(library, &hashes);
        Ok(())
    }
}
