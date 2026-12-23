//! The calls of the business logic, declared once.
//!
//! [`backend_calls!`] lists every method of [`Backend`], by area. Each area is one trait of
//! this module, and [`Backend`] is the sum of the area traits. An area has two lists:
//!
//! - `plain`: the calls whose `Call` variant, level, `Wired` method, `Client` method, and
//!   server route all have the regular form. An entry of this list generates all of them.
//! - `special`: every other method, with its Rust signature. An entry generates only the
//!   trait method. Its `Wired` method, `Client` method, server route, and any `Call` variant
//!   are written by hand.
//!
//! A plain entry reads:
//!
//! ```text
//! /// The documentation of the method.
//! LEVEL PATH VARIANT
//! fn method(&self, name: MODE Type, ...) -> ApiResult<Answer> = answer_of_a_fake;
//! ```
//!
//! - `LEVEL` is the lowest [`Level`] that may make the call: `Guest`, `Reading`, or `Admin`.
//! - `PATH` is the way of the call through `Client`:
//!
//! | `PATH` | `Client` | Server route |
//! |---|---|---|
//! | `lib` | Calls the server that the app shows. | `Core` |
//! | `after_queue` | Sends the changes that wait first, else fails with the network error. | `Core` |
//! | `or_default` | As `lib`. A network error gives the default value of the answer. | `Core` |
//! | `host` | Calls the server of this Mac, also while the app shows another Mac. | `Server` |
//!
//! - `VARIANT` is the name of the `Call` variant. It is the method name in camel case.
//! - `MODE` tells how an argument changes between the trait and the owned field of the
//!   `Call` variant. The fields have the order of the arguments.
//!
//! | `MODE` | Trait argument | `Call` field |
//! |---|---|---|
//! | `copy T` | `T` (a `Copy` type) | `T` |
//! | `owned T` | `T` | `T` |
//! | `by_ref T` | `&T` | `T` |
//! | `list T` | `&[T]` | `Vec<T>` |
//! | `text` | `&str` | `String` |
//! | `opt_text` | `Option<&str>` | `Option<String>` |
//! | `opt_ref T` | `Option<&T>` | `Option<T>` |
//!
//! - `= answer_of_a_fake` is optional, also in the list `special`. It is the answer of
//!   [`PartialBackend`] (the feature `test-support`) if a fake does not state the method.
//!   Without it, the answer is an error that says that the fake does not answer this call.
//!
//! The crate that consumes the list passes its own macro: [`backend_calls!`] gives that
//! macro the whole list, and [`area_calls!`] gives it the plain entries of one area, for an
//! `impl` of the area trait. The types of an entry resolve in the crate of that macro, so
//! that crate has `use ryn_api::*`.
//!
//! No method of an area trait has a default body. A real backend that misses a method does
//! not compile: `OfflineCalls` has five methods, and this backend forgets one.
//!
//! ```compile_fail,E0046
//! use ryn_api::calls::OfflineCalls;
//! use ryn_api::{ApiResult, BookId, LibraryId, OfflineBooks, Queued};
//!
//! struct Forgetful;
//!
//! impl OfflineCalls for Forgetful {
//!     fn set_available_offline(&self, _: &LibraryId, _: BookId, _: bool) -> ApiResult<()> {
//!         Ok(())
//!     }
//!     fn offline_books(&self, _: &LibraryId) -> ApiResult<Vec<BookId>> {
//!         Ok(Vec::new())
//!     }
//!     fn offline_storage(&self) -> ApiResult<OfflineBooks> {
//!         Ok(OfflineBooks::default())
//!     }
//!     fn send_queued(&self, _: &str, _: &Queued) -> ApiResult<()> {
//!         Ok(())
//!     }
//! }
//! ```
//!
//! With the fifth method, the same backend compiles:
//!
//! ```
//! use ryn_api::calls::OfflineCalls;
//! use ryn_api::{ApiResult, BookId, LibraryId, OfflineBooks, Queued};
//!
//! struct Careful;
//!
//! impl OfflineCalls for Careful {
//!     fn set_available_offline(&self, _: &LibraryId, _: BookId, _: bool) -> ApiResult<()> {
//!         Ok(())
//!     }
//!     fn offline_books(&self, _: &LibraryId) -> ApiResult<Vec<BookId>> {
//!         Ok(Vec::new())
//!     }
//!     fn offline_storage(&self) -> ApiResult<OfflineBooks> {
//!         Ok(OfflineBooks::default())
//!     }
//!     fn remove_offline_books(&self) -> ApiResult<()> {
//!         Ok(())
//!     }
//!     fn send_queued(&self, _: &str, _: &Queued) -> ApiResult<()> {
//!         Ok(())
//!     }
//! }
//! ```
//!
//! [`Level`]: crate::Level

use std::path::{Path, PathBuf};

use crate::*;

/// Calls the macro `$callback` with the whole list of calls, after the tokens `$arg`.
#[macro_export]
#[rustfmt::skip]
macro_rules! backend_calls {
    ($callback:path $(, $arg:tt)*) => { $callback! { $($arg)*

LibraryCalls {
    /// The libraries of the server, and the jobs that work on them.
    plain {
        /// A number that changes when the list of libraries changes, and with `library`, also when
        /// that library changes. Another Mac can change the libraries of the server that the app
        /// shows; the app reloads when the number changes.
        Guest lib Version
        fn version(&self, library: opt_ref LibraryId) -> ApiResult<u64> = Ok(0);
        /// The message for each entry of the list of libraries that does not read: a newer
        /// version of the app wrote it, or the list is damaged. The library does not open, and
        /// the list keeps the entry (`docs/storage.md`, "Files of the app folder"). Settings ›
        /// Libraries shows each message under the list.
        Admin or_default UnreadLibraries
        fn unread_libraries(&self) -> ApiResult<Vec<String>> = Ok(Vec::new());
        Admin lib CreateLibrary
        fn create_library(&self, name: text) -> ApiResult<LibraryInfo>;
        /// Gives a library a new name. The data folder and the ID stay. An empty name is
        /// [`ErrorKind::Invalid`].
        Admin lib RenameLibrary
        fn rename_library(&self, library: by_ref LibraryId, name: text) -> ApiResult<LibraryInfo>;
        /// Deletes a library for good: its entry in the list, its data folder, and its caches.
        /// The last library of the server, and a library that runs a job, are
        /// [`ErrorKind::Invalid`].
        Admin lib DeleteLibrary
        fn delete_library(&self, library: by_ref LibraryId) -> ApiResult<()>;
        /// Sets the order of the libraries, which every list of libraries follows. `libraries`
        /// are the IDs of [`LibraryCalls::libraries`] in the new order. An ID that no library
        /// has, and a second copy of an ID, are left out; a library that `libraries` leaves
        /// out keeps its place after the named ones.
        Admin lib SetLibraryOrder
        fn set_library_order(&self, libraries: list LibraryId) -> ApiResult<()> = Ok(());
        Guest lib LibraryStats
        fn library_stats(&self, library: by_ref LibraryId) -> ApiResult<LibraryStats> =
            Ok(LibraryStats::default());
        /// Rewrites old log segments to remove deleted books for good. The renames, the rebuild of
        /// the cache, and the deletes of the blobs come first, then the record of the time in
        /// `libraries.json`, and the commit file goes last. If the record fails (another program
        /// holds `libraries.json`), the change of the library and the commit file stay, and the
        /// next open of the library records the time. If the job of a compaction cannot remove the
        /// commit file, it ends with the error as a warning.
        Admin lib Compact
        fn compact(&self, library: by_ref LibraryId) -> ApiResult<CompactReport>;
        Admin lib StartCompact
        fn start_compact(&self, library: by_ref LibraryId) -> ApiResult<Job>;
        /// For each book of `books` (the books of [`CalibreScan::list`]), true if the library has
        /// it: a book with its calibre UUID, or a book that it matches at the strength "Same
        /// edition" or "Same book, other edition" (`docs/library/health.md`, "Match strengths").
        /// The sheet "Import from calibre" lists the books that the library does not have first. It
        /// does not compare the books of the calibre library with each other: after the import,
        /// Clean up lists the books that match.
        Admin lib CalibreMatches
        fn calibre_matches(
            &self,
            library: by_ref LibraryId,
            books: list CalibreBook,
        ) -> ApiResult<Vec<bool>> =
            Ok(vec![false; books.len()]);
    }
    special {
        fn libraries(&self) -> ApiResult<Vec<LibraryInfo>>;
        /// The jobs since the server started, the oldest first: the running jobs, and the finished
        /// jobs with their outcome. One library runs one job at a time. The client adds the imports from an
        /// e-reader of this computer into libraries of another process or computer.
        fn jobs(&self) -> ApiResult<Vec<Job>> = Ok(Vec::new());
        /// Asks a running job to stop. An import stops after the current book, and the books that
        /// arrived stay; a compaction stops only before it changes the library.
        fn stop_job(&self, job: JobId) -> ApiResult<()> =
            // Not UI text: the answer of a fake (docs/engine/backend-calls.md).
            Err(ApiError::not_found("no such job"));
        /// The calibre library folder that the importer uses if the user selects none.
        fn default_calibre_library(&self) -> PathBuf = PathBuf::new();
        /// Imports a calibre library into a new library. If `source` is `None`, the importer uses
        /// [`LibraryCalls::default_calibre_library`]. `ryn-check` uses this call, also from another
        /// Mac. No UI of the app uses it: the import sheet starts a job
        /// ([`LibraryCalls::start_import`]). The import is a job on the thread of the call, and the
        /// caller waits for its report. It does not move to another process: a release of the
        /// libraries stops it after its current book, the call removes the new library and fails
        /// (`core-import-stopped`), and `Core::close_all` returns only after that. A release that
        /// comes before the job exists stops the call with `libraries_closed`. If the call made its
        /// new library already, the library stays with its mark: the first start of a core after
        /// the process of the call ends removes it.
        fn import_calibre(&self, source: Option<PathBuf>) -> ApiResult<ImportReport>;
        /// Reads what the calibre library at `source` holds, without an import. If `source` is
        /// `None`, it reads [`LibraryCalls::default_calibre_library`].
        fn scan_calibre(&self, source: Option<PathBuf>) -> ApiResult<CalibreScan>;
        /// Starts an import of the calibre library at `source` as a job, and returns at once. The
        /// books show in the library as they arrive. The import leaves out the books whose
        /// calibre IDs ([`CalibreBook::id`]) are in `skip`. [`ImportInto::Library`] can name any
        /// library: in a library that had books, each book gets a new ID. If `source` is
        /// `None`, the import reads [`LibraryCalls::default_calibre_library`]. A folder that is not
        /// a calibre library is `core-calibre-not-a-library`, before the call makes a library.
        fn start_import(
            &self,
            source: Option<PathBuf>,
            into: &ImportInto,
            skip: &[BookId],
        ) -> ApiResult<Job>;
        /// The libraries of the server of this Mac, also while the app shows the libraries of
        /// another Mac: for "This Mac" in "Show libraries from" ("No libraries yet").
        fn this_mac_libraries(&self) -> ApiResult<Vec<LibraryInfo>> = self.libraries();
    }
}

BookCalls {
    /// The books of a library: the lists, the files, and many books at once.
    plain {
        Guest or_default Facets
        fn facets(&self, library: by_ref LibraryId) -> ApiResult<Facets>;
        /// The facets of the books that a query shows. Each kind of value counts the books that
        /// match every filter of `filter` except the filter of its own kind: the status counts (the
        /// status tabs) follow the shelves, the authors, the text, and the other filters, but not
        /// the status. `total` counts the books that match every filter except the status (the
        /// "All" tab). Without a filter, it equals [`BookCalls::facets`].
        Guest or_default FacetsFor
        fn facets_for(
            &self,
            library: by_ref LibraryId,
            filter: by_ref Filter,
        ) -> ApiResult<Facets> =
            self.facets(library);
        /// Converts every book in an older format (PalmDOC, MOBI, AZW3, OEB, EPUB 2) that has no
        /// converted EPUB 3 yet, for example a book of a stopped conversion. Each converted EPUB 3
        /// is stored next to its original file.
        Admin lib ConvertLibrary
        fn convert_library(&self, library: by_ref LibraryId) -> ApiResult<ConversionReport> =
            Ok(ConversionReport::default());
        /// Hides a book. [`LibraryCalls::compact`] deletes it for good.
        Admin lib RemoveBook
        fn remove_book(&self, library: by_ref LibraryId, book: copy BookId) -> ApiResult<()>;
        /// The values that `books` share, for the edit details sheet in its form for many books. A
        /// field with different values is [`Shared::Mixed`].
        Guest lib BooksDetails
        fn books_details(
            &self,
            library: by_ref LibraryId,
            books: list BookId,
        ) -> ApiResult<BooksDetails> = {
            let details = books
                .iter()
                .map(|&book| self.book(library, book))
                .collect::<ApiResult<Vec<_>>>()?;
            Ok(BooksDetails::of(&details))
        };
        /// Applies one edit to `books`, in their order (for "Number in order"). Each change to a
        /// book is the record of [`DetailCalls::edit_details`]: a change to many books has no
        /// record type of its own. All records go in one append, and they share one timestamp. If
        /// the records of one book cannot be made (an unknown book, a date that does not read), the
        /// call appends nothing. A new language also detects the automatic voice of each book that
        /// changes language, in the same append.
        Admin lib EditBooks
        fn edit_books(
            &self,
            library: by_ref LibraryId,
            books: list BookId,
            edit: by_ref BooksEdit,
        ) -> ApiResult<BooksEditReport>;
        /// Removes `books`, in one write.
        Admin lib RemoveBooks
        fn remove_books(&self, library: by_ref LibraryId, books: list BookId) -> ApiResult<()> =
            books
                .iter()
                .try_for_each(|&book| self.remove_book(library, book));
    }
    special {
        fn list_books(&self, library: &LibraryId, query: &BookQuery) -> ApiResult<Vec<BookRow>>;
        /// The page of a series: its books, the numbers that the library does not have, and the
        /// book of its button. A series without books has an empty page. `docs/library/view.md`,
        /// "The page of a series".
        fn series_page(&self, library: &LibraryId, series: &str) -> ApiResult<SeriesPage> =
            Ok(SeriesPage::default());
        /// What `rules` match now, for the sheet of a smart shelf: the count and the first
        /// books. It stores nothing. The Read level, as the sheet.
        fn preview_smart_shelf(
            &self,
            library: &LibraryId,
            rules: &SmartRules,
        ) -> ApiResult<SmartPreview> = Ok(SmartPreview::default());
        fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail>;
        fn add_books(&self, library: &LibraryId, files: &[PathBuf]) -> ApiResult<AddReport>;
        /// What a run of [`BookCalls::add_books`] or [`BookCalls::add_reviewed`] in `library`
        /// does now, or `None` if no run goes on. The app asks while its run goes on, for the
        /// count and the meter of the toast. A special call: while `Wired` sends the files of
        /// its run to another Mac, it answers the progress of the upload itself.
        fn add_progress(&self, library: &LibraryId) -> ApiResult<Option<AddProgress>> = Ok(None);
        /// Applies the choices of the review of "Add books" ([`AddReport::review`]). "Add to
        /// that book" adds the file as another format of the book, with its converted EPUB 3,
        /// and the details of the book stay.
        fn add_reviewed(
            &self,
            library: &LibraryId,
            choices: &[health::AddChoice],
        ) -> ApiResult<AddReport> = Ok(AddReport::default());
        /// Checks how [`BookCalls::add_books`] reads each of `files`, in the same order. It changes
        /// nothing. A file that it reads can still fail to add, for example a broken EPUB. Without
        /// a check of the content, a file gets the format of its extension.
        fn check_files(&self, files: &[PathBuf]) -> Vec<FileCheck> = check_by_extension(files);
        /// The file to open in an external viewer. EPUB is preferred.
        fn book_file(&self, library: &LibraryId, book: BookId) -> ApiResult<PathBuf>;
    }
}

ReadingCalls {
    /// The reading data of a book: its status, shelves, rating, review, and progress.
    plain {
        Reading after_queue SetShelf
        fn set_shelf(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
            shelf: text,
            on: copy bool,
        ) -> ApiResult<()>;
        /// Sets the rating in quarter stars, 1 to 20 ([`crate::rating`]).
        // A rating goes to the read that a queued status made: after the queue.
        Reading after_queue SetRating
        fn set_rating(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
            rating: copy Option<u8>,
        ) -> ApiResult<()>;
        Reading after_queue SetReview
        fn set_review(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
            review: owned Option<String>,
        ) -> ApiResult<()>;
        /// Sets the flag "Contains spoilers" of the review of a book. A reading-service sync sends
        /// it with the review.
        Reading after_queue SetReviewSpoilers
        fn set_review_spoilers(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
            spoilers: copy bool,
        ) -> ApiResult<()>;
        /// Puts `books` on a shelf or takes them off it, in one write.
        Reading after_queue SetBooksShelf
        fn set_books_shelf(
            &self,
            library: by_ref LibraryId,
            books: list BookId,
            shelf: text,
            on: copy bool,
        ) -> ApiResult<()> =
            books
                .iter()
                .try_for_each(|&book| self.set_shelf(library, book, shelf, on));
        /// Makes a smart shelf, or with `id`, changes it: its name and its rules. A name that
        /// another shelf or smart shelf has is [`ErrorKind::Invalid`] (`docs/library/view.md`,
        /// "Smart shelves"), and so are rules without a rule or with a rule that is not complete.
        /// The core also refuses a save over the limits: `MAX_SMART_RULES` and `MAX_SMART_VALUE`,
        /// and `MAX_SMART_SHELVES` for a new shelf. The comment of each of these constants of
        /// [`crate::smart`], and of `MAX_RULE_PAGES` and `MAX_RULE_DAYS`, gives its value and its
        /// reason. A shelf by hand cannot take the name of a smart shelf, but a sync with a device
        /// or a reading service does not check this: a name from outside can match a smart shelf.
        /// The two then show as two rows, and the mark tells them apart.
        Reading after_queue SaveSmartShelf
        fn save_smart_shelf(
            &self,
            library: by_ref LibraryId,
            id: opt_text,
            name: text,
            rules: by_ref SmartRules,
        ) -> ApiResult<SmartShelf>;
        /// Deletes a smart shelf. Its books stay. A smart shelf that is gone already changes
        /// nothing.
        Reading after_queue RemoveSmartShelf
        fn remove_smart_shelf(&self, library: by_ref LibraryId, id: text) -> ApiResult<()> = Ok(());
        /// Renames the shelf by hand `shelf` to `name`, in one write: each book of the shelf
        /// goes on the shelf `name` and off `shelf` (`docs/library/view.md`, "The shelves by
        /// hand"). A name that another shelf or a smart shelf has, without regard to case and
        /// to spaces around it, is [`ErrorKind::Invalid`]; the shelf keeps its own name, also
        /// in another case. A shelf without books changes nothing. The core checks each rule of the
        /// name again (`ryn_host::reading::check_shelf_name`). A rename and a delete of a shelf
        /// change only the books that are not removed: a removed book keeps its shelves until a
        /// compaction deletes it.
        Reading after_queue RenameShelf
        fn rename_shelf(
            &self,
            library: by_ref LibraryId,
            shelf: text,
            name: text,
        ) -> ApiResult<()> = Ok(());
        /// "Delete shelf…" of a shelf by hand: takes every book off `shelf`, in one write. The
        /// books stay. A shelf without books changes nothing.
        Reading after_queue RemoveShelf
        fn remove_shelf(&self, library: by_ref LibraryId, shelf: text) -> ApiResult<()> = Ok(());
    }
    special {
        fn set_status(
            &self,
            library: &LibraryId,
            book: BookId,
            status: Option<ReadingStatus>,
        ) -> ApiResult<()>;
        fn record_progress(&self, library: &LibraryId, book: BookId, percent: f32) -> ApiResult<()>;
        /// Sets one status on `books`, in one write.
        fn set_books_status(
            &self,
            library: &LibraryId,
            books: &[BookId],
            status: Option<ReadingStatus>,
        ) -> ApiResult<()> =
            books
                .iter()
                .try_for_each(|&book| self.set_status(library, book, status));
    }
}

DetailCalls {
    /// The details of a book: metadata, word count, Edit details, and covers.
    plain {
        Admin lib FetchMetadata
        fn fetch_metadata(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
        ) -> ApiResult<FetchReport>;
        Admin lib CountWords
        fn count_words(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
        ) -> ApiResult<WordCountReport>;
        /// Asks the metadata sources about a book, for the edit details sheet. It stores nothing.
        /// The sources search with the title and the authors of `query`, which the sheet shows,
        /// else with the stored ones ([`FetchQuery`]).
        Admin lib LookupMetadata
        fn lookup_metadata(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
            query: opt_ref FetchQuery,
        ) -> ApiResult<MetadataLookup>;
        /// Starts "Find better covers" on `books` as a job ([`JobKind::FindCovers`]), and returns
        /// at once. The job fetches one cover at a time, at most 1 request per second to Open
        /// Library, and stores nothing. When it ends, also after a stop, it settles the Small cover
        /// finding of each book that it looked at whose cover is small and that ends as "No source
        /// has a taller cover." or "No source knows this book.", if no source failed for that book.
        Admin lib StartFindCovers
        fn start_find_covers(
            &self,
            library: by_ref LibraryId,
            books: list BookId,
        ) -> ApiResult<Job>;
        /// Replaces the covers of `books` with the covers that the finished run `job` found, in
        /// one write. A book whose cover changed since the run keeps it, and a book removed since
        /// the run is left out. A book whose found cover is gone from the cache folder keeps its
        /// cover, and the other covers save. Returns the number of replaced covers.
        Admin lib ApplyFoundCovers
        fn apply_found_covers(&self, job: copy JobId, books: list BookId) -> ApiResult<u32>;
        /// "Fetch a cover" of a Small cover finding: asks every metadata source about `book` and
        /// gives the tallest cover if it is taller than the current cover, with the size of the
        /// current cover. It stores no cover. For a cover that the user chose it gives `None`, asks
        /// no source, and records nothing. If every source answered and none has a taller cover,
        /// it records that for the current cover (`taller_cover_not_found`), so the finding no
        /// longer shows, and gives `None`. If a source failed, it is an error and records nothing:
        /// the failed source could have a taller cover, so the finding stays. A search without a
        /// metadata source is an error too, and records nothing. The core asks Open Library first,
        /// then Google Books (`ryn_metadata::fetch_each`). Admin level.
        Admin lib FetchTallerCover
        fn fetch_taller_cover(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
        ) -> ApiResult<Option<CoverImage>>;
        /// The accessibility metadata of the publisher's EPUB file of `book`
        /// ([`BookDetail::publisher_epub`]), read from the package file each time that the
        /// tab Accessibility shows a book. A book without such a file (MOBI, PDF, a comic)
        /// gives the default value: the display without information. It stores nothing, so it
        /// needs no migration, and the tab follows a changed file.
        Guest lib BookAccessibility
        fn book_accessibility(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
        ) -> ApiResult<BookAccessibility> = Ok(BookAccessibility::default());
    }
    special {
        /// Applies an edit of a book's details by hand. It writes only the fields whose value
        /// changes.
        fn edit_details(
            &self,
            library: &LibraryId,
            book: BookId,
            edit: &BookEdit,
        ) -> ApiResult<EditReport>;
        /// A new cover for the edit details sheet. It stores nothing.
        fn cover_image(
            &self,
            library: &LibraryId,
            book: BookId,
            source: &CoverSource,
        ) -> ApiResult<CoverImage>;
        /// A new spine image for the edit details sheet. It stores nothing. The Admin level, as the
        /// edit of the cover.
        fn spine_image(
            &self,
            library: &LibraryId,
            book: BookId,
            source: &SpineSource,
        ) -> ApiResult<SpinePreview>;
        /// What the run `job` of "Find better covers" found so far.
        fn found_covers(&self, job: JobId) -> ApiResult<FoundCovers> =
            // Not UI text: the answer of a fake (docs/engine/backend-calls.md).
            Err(ApiError::not_found("no such job"));
    }
}

SyncCalls {
    /// Devices and reading services (`docs/features.md` rows 7, 8, and 10).
    plain {
        /// The last `limit` applied syncs of `library`, newest first: with devices and with reading
        /// services.
        Guest or_default RecentSyncs
        fn recent_syncs(
            &self,
            library: by_ref LibraryId,
            limit: copy u32,
        ) -> ApiResult<Vec<SyncRecord>> = Ok(Vec::new());
        /// Gives the device with key `key` a name in every library; `None` returns to the model
        /// name.
        Reading lib RenameDevice
        fn rename_device(&self, key: text, name: opt_text) -> ApiResult<()>;
        Guest or_default Services
        fn services(&self) -> ApiResult<Vec<ServiceInfo>>;
        Admin lib BeginConnect
        fn begin_connect(&self, service: text) -> ApiResult<AuthStart>;
        Admin lib FinishConnect
        fn finish_connect(&self, service: text) -> ApiResult<()>;
        /// Disconnects the account of a reading service: its token leaves the Keychain.
        Admin lib DisconnectService
        fn disconnect_service(&self, service: text) -> ApiResult<()>;
        /// Checks the developer key of a reading service with the service, then keeps it in the
        /// secret store of the computer that holds the libraries. The core trims both values, and
        /// refuses a blank value (`core-service-key-blank`) and a value over `MAX_DEVELOPER_KEY`
        /// (`core-service-key-too-long`). For Goodreads, the check (`SyncService::check_key`) is
        /// one request-token request that the new key signs. An answer 401 or 403 is
        /// `core-service-key-refused`, and the app keeps nothing. Else
        /// `services::change_key` of `ryn-sync-services` writes the key to the secret store
        /// (`<service id>.developer-key`) and gives it to the service. A key that differs from the
        /// key in use disconnects the account.
        Admin lib SetServiceKey
        fn set_service_key(&self, service: text, key: by_ref ServiceKey) -> ApiResult<()>;
        /// Removes the developer key that the user saved. The key of `config.json` counts again,
        /// if it has one. A change of the key in use disconnects the account.
        Admin lib RemoveServiceKey
        fn remove_service_key(&self, service: text) -> ApiResult<()>;
        /// Plans a sync of the library with a reading service. It reads the shelves of the
        /// account and plans each field of each book (`sync::plan_books` of `ryn-sync-services`).
        /// It sends no change to the service and writes nothing to the library.
        Admin after_queue PreviewServiceSync
        fn preview_service_sync(
            &self,
            library: by_ref LibraryId,
            service: text,
        ) -> ApiResult<ServiceSyncPreview>;
        /// Syncs the library with a reading service. It reads the shelves again, plans each book
        /// again, and sends and takes only the changes of `changes` (the ticked changes of the
        /// review) that are still the same (`sync::exchange` of `ryn-sync-services`). A book with
        /// no change syncs without a tick. A book gets its time of sync only if the sync left out
        /// none of its changes (`ryn_sync_services::sync::Outcome::complete`).
        Admin after_queue SyncService
        fn sync_service(
            &self,
            library: by_ref LibraryId,
            service: text,
            changes: list ServiceChange,
        ) -> ApiResult<ServiceSyncReport>;
        /// Reads `export`, a library export of Goodreads (`goodreads_library_export.csv`), and
        /// plans the changes of the books of the library that its rows find. It reads no
        /// service and writes nothing. A text that is no export is [`ErrorKind::Invalid`]
        /// (`docs/library/sync-services.md`, "The library export").
        Admin after_queue PreviewGoodreadsImport
        fn preview_goodreads_import(
            &self,
            library: by_ref LibraryId,
            export: text,
        ) -> ApiResult<GoodreadsImportPreview>;
        /// Imports the export into the library: it plans each book again, and takes only the
        /// changes of `changes` (the ticked changes of the review) that are still the same.
        /// The report names each book that it changed in `done`.
        Admin after_queue ImportGoodreads
        fn import_goodreads(
            &self,
            library: by_ref LibraryId,
            export: text,
            changes: list ServiceChange,
        ) -> ApiResult<ServiceSyncReport>;
        /// Sends the progress of `book` in the library to a reading service, and keeps it as
        /// the last progress sent: the record `service_progress_sent`. The service posts it in the
        /// feed of the user. The core checks the base and the identifier of the service
        /// (`sync::progress_to_send` of `ryn-sync-services`): only a book that was on
        /// currently-reading on the service at the last sync can send it. The core sends the
        /// progress (`SyncService::send_progress`, `POST /user_status.xml`) without the library
        /// lock.
        Admin after_queue SendServiceProgress
        fn send_service_progress(
            &self,
            library: by_ref LibraryId,
            service: text,
            book: copy BookId,
        ) -> ApiResult<ServiceProgressSent>;
        /// For each book of `books` of an e-reader, true if the library has it: the match of the
        /// sync (`ryn_device::calibre::match_books`), so a book that a send put on the e-reader
        /// is the book of the library, also after its conversion. `device` is the key of the
        /// e-reader, or empty if it has none. [`SyncCalls::device_import_books`] asks it.
        Admin lib DeviceBookMatches
        fn device_book_matches(
            &self,
            library: by_ref LibraryId,
            device: text,
            books: list DeviceBookFacts,
        ) -> ApiResult<Vec<bool>> =
            Ok(vec![false; books.len()]);
    }
    special {
        fn detect_device(&self) -> ApiResult<Option<DeviceInfo>>;
        /// Sends books to the first connected device.
        fn send_to_device(&self, library: &LibraryId, books: &[BookId]) -> ApiResult<SendReport>;
        /// Sends books to the device mounted at `device`, and to no other device: without a
        /// device there, it is [`ErrorKind::NotConnected`]. A send to a device that the user
        /// chose or read the name of uses this call, because a device that connects or leaves
        /// changes which device is the first ([`SyncCalls::send_to_device`]).
        fn send_to_mounted_device(
            &self,
            library: &LibraryId,
            books: &[BookId],
            device: &std::path::Path,
        ) -> ApiResult<SendReport>;
        fn detect_devices(&self) -> ApiResult<Vec<DeviceInfo>>;
        /// Plans a sync between the library and the device mounted at `device`. It reads the device
        /// and the library and writes nothing.
        fn preview_device_sync(
            &self,
            library: &LibraryId,
            device: &std::path::Path,
            direction: SyncDirection,
        ) -> ApiResult<SyncPreview>;
        /// Applies the rows of preview `preview` that stay checked.
        fn apply_device_sync(
            &self,
            library: &LibraryId,
            preview: u64,
            choices: &SyncChoices,
        ) -> ApiResult<SyncReport>;
        /// Lists the books on the connected device and matches them to library books. It reads
        /// only.
        fn device_books(&self, library: &LibraryId) -> ApiResult<DeviceContents>;
        /// The books of the e-reader mounted at `device` that `library` does not have, with
        /// what keeps a book out as far as the list of the e-reader tells it. It only reads the
        /// e-reader and the library.
        fn device_import_books(
            &self,
            library: &LibraryId,
            device: &std::path::Path,
        ) -> ApiResult<DeviceImportBooks> = Ok(DeviceImportBooks::default());
        /// Reads the files of the books `keys` ([`DeviceImportBook::key`]) of the e-reader
        /// mounted at `device`: whether each can come in, and its cover, in the order of
        /// `keys`. The sheet asks for a few books at a time. It only reads the e-reader.
        fn device_import_looks(
            &self,
            device: &std::path::Path,
            keys: &[String],
        ) -> ApiResult<Vec<DeviceImportLook>> =
            Ok(vec![DeviceImportLook::default(); keys.len()]);
        /// Brings the books `keys` of the e-reader mounted at `device` into `library`, one at a
        /// time: it copies a file to this computer, checks it, and adds it as
        /// [`BookCalls::add_books`] does. It never writes to the e-reader. The call ends with
        /// the import; meanwhile [`LibraryCalls::jobs`] shows it as a job with
        /// [`Job::device`], and [`LibraryCalls::stop_job`] stops it. The books that are in by
        /// then stay.
        fn import_device_books(
            &self,
            library: &LibraryId,
            device: &std::path::Path,
            keys: &[String],
        ) -> ApiResult<DeviceImportReport> = Ok(DeviceImportReport::default());
        fn device_options(&self) -> ApiResult<DeviceOptions>;
        fn set_device_options(&self, options: DeviceOptions) -> ApiResult<()>;
        /// The changes of both directions of a sync with the device mounted at `device`, counted as
        /// the review would show them with the device's options. It reads the device and the
        /// library and writes nothing.
        fn sync_counts(
            &self,
            library: &LibraryId,
            device: &std::path::Path,
        ) -> ApiResult<SyncCounts>;
        /// [`SyncCalls::preview_device_sync`] with the options of the review, for example "Keep
        /// finished books" changed in the review sheet.
        fn preview_device_sync_with(
            &self,
            library: &LibraryId,
            device: &std::path::Path,
            direction: SyncDirection,
            options: &DeviceOptions,
        ) -> ApiResult<SyncPreview> = self.preview_device_sync(library, device, direction);
        /// Ejects the device mounted at `device`. It waits for a write to the device to end first,
        /// at most 30 seconds.
        fn eject_device(&self, device: &std::path::Path) -> ApiResult<()>;
        /// Every device that synced with a library of the server, in the order of their first sync,
        /// with the connected ones marked.
        fn known_devices(&self) -> ApiResult<Vec<KnownDevice>> = Ok(Vec::new());
        /// Forgets the device with key `key` in every library: its registration, its book paths,
        /// and its syncs. Its options on this Mac go too. The books, highlights, and reading data
        /// that came from it stay. Its next sync or send registers it again.
        fn forget_device(&self, key: &str) -> ApiResult<()>;
        /// The options of the device with key `key` ([`DeviceInfo::key`]). A device without its own
        /// options has the options of [`SyncCalls::device_options`].
        fn device_options_for(&self, key: &str) -> ApiResult<DeviceOptions> = self.device_options();
        fn set_device_options_for(&self, key: &str, options: DeviceOptions) -> ApiResult<()> =
            self.set_device_options(options);
        fn on_device_connect(&self) -> ApiResult<OnDeviceConnect> = Ok(OnDeviceConnect::default());
        fn set_on_device_connect(&self, action: OnDeviceConnect) -> ApiResult<()>;
        /// The files of a book on the connected devices, one for each device that holds it.
        fn device_files(&self, library: &LibraryId, book: BookId) -> ApiResult<Vec<DeviceFile>> =
            Ok(Vec::new());
        /// Deletes the file of a book from the device mounted at `device` ("Remove from device").
        /// It is the only action that deletes a book from a device. The book, its highlights, and
        /// its reading data stay in the library.
        fn remove_from_device(
            &self,
            library: &LibraryId,
            book: BookId,
            device: &std::path::Path,
        ) -> ApiResult<()>;
        /// The folder of the copies of the device database that this Mac makes before each write
        /// ("Show backups in Finder").
        fn device_backups_folder(&self) -> ApiResult<PathBuf>;
        /// The backups of the e-readers that this Mac keeps, the newest first
        /// (`docs/storage.md`, "kobo-backups/").
        fn device_backups(&self) -> ApiResult<Vec<DeviceBackup>> = Ok(Vec::new());
        /// Puts the files of the backup named `backup` ([`DeviceBackup::name`]) back on the
        /// e-reader mounted at `device`, as one step. The files that it replaces go to a new
        /// backup first, so a restore of that backup undoes it. The backup must be of the
        /// kind of the e-reader, and of the e-reader if it names one.
        fn restore_device_backup(
            &self,
            device: &std::path::Path,
            backup: &str,
        ) -> ApiResult<RestoreReport> =
            // Not UI text: the answer of a fake (docs/engine/backend-calls.md).
            Err(ApiError::other("no restore"));
    }
}

ReaderCalls {
    /// The reader: a book or a comic that is open, the find in the book, and the reading time.
    plain {
        /// The book of `library` that has the file `file`, as an original or as a converted
        /// EPUB 3, if any. `file` is the name of the blob (`<hash>.<extension>`) that the
        /// file would be: only the exact bytes match. It reads the cache of the library. The
        /// client asks the Mac in the window, at the level Guest, because a Guest Mac can read
        /// each book.
        Guest lib BookWithFile
        fn book_with_file(
            &self,
            library: by_ref LibraryId,
            file: text,
        ) -> ApiResult<Option<BookId>> = Ok(None);
        /// The place where the reader opens `book` now, as [`ReaderCalls::open_reader`] gives it,
        /// without a reading session. A copy of the book on another Mac opens there, so a page
        /// turn offline goes on from the place where the reading stopped on any Mac
        /// (`docs/engine/server.md`, "When the server cannot be reached").
        Reading lib OpenPosition
        fn open_position(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
        ) -> ApiResult<Option<ReadingPosition>> = Ok(None);
        /// The pages of the comic `book`, as [`ReaderCalls::open_comic`] gives them, without a
        /// reading session, as [`ReaderCalls::reader_book`]. [`ReaderCalls::comic_page`] gives
        /// the image of a page after it.
        Guest lib ComicBook
        fn comic_book(&self, library: by_ref LibraryId, book: copy BookId) -> ApiResult<ComicBook>;
        /// Stores `bookmark` of `book` as it is, with its ID and its time: a bookmark that a Mac
        /// made while the server could not be reached. A bookmark that goes again replaces
        /// itself.
        Reading after_queue PutBookmark
        fn put_bookmark(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
            bookmark: by_ref Bookmark,
        ) -> ApiResult<()> = Ok(());
        /// The pages of the last layout of the reader for `book`, as
        /// [`ReaderCalls::set_reader_page_starts`] kept them: the Highlights tab gives the
        /// page of a highlight from them in a later session. `None` if none are kept.
        Reading lib ReaderPageStarts
        fn reader_page_starts(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
        ) -> ApiResult<Option<PageStarts>> = Ok(None);
        /// Keeps the pages of the last layout of the reader for `book`, in place of the
        /// pages kept before. Starts that do not fit [`PageStarts::is_valid`] are
        /// [`ErrorKind::Invalid`].
        Reading lib SetReaderPageStarts
        fn set_reader_page_starts(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
            starts: by_ref PageStarts,
        ) -> ApiResult<()> = Ok(());
    }
    special {
        /// Opens the EPUB of a book for the reader.
        fn open_reader(&self, library: &LibraryId, book: BookId) -> ApiResult<ReaderBook>;
        /// The book as [`ReaderCalls::open_reader`] gives it, without a reading session: for a
        /// program that reads the text of a book beside the app. The app and each program of
        /// this Mac are one reader of the server (`docs/reading/time.md`), so an open or a close
        /// by a program would end the reading of the user in the app. It needs no close.
        fn reader_book(&self, library: &LibraryId, book: BookId) -> ApiResult<ReaderBook>;
        /// As [`ReaderCalls::open_reader`], for private reading: the reading leaves no trace on
        /// the disk of the server, also if the process that holds the libraries changes while
        /// the book is open (`docs/reading/time.md`). The core cannot tell a private reading by
        /// its missing position: a reader that opens a book at its stored place stores no
        /// position before the first page turn.
        fn open_reader_privately(
            &self,
            library: &LibraryId,
            book: BookId,
        ) -> ApiResult<ReaderBook> = PartialBackend::open_reader(self, library, book);
        /// The render tree of chapter `index` (spine order), with its highlights in place.
        fn reader_chapter(
            &self,
            library: &LibraryId,
            book: BookId,
            index: u32,
        ) -> ApiResult<RenderChapter>;
        /// Opens a comic for the page reader: its pages in reading order, the reading direction,
        /// the stored reading position, and the bookmarks. It starts a reading session like
        /// [`ReaderCalls::open_reader`]; [`ReaderCalls::set_reading_position`],
        /// [`ReaderCalls::reading_time_left`], and [`ReaderCalls::close_reader`] work on it as on
        /// an open EPUB.
        fn open_comic(&self, library: &LibraryId, book: BookId) -> ApiResult<ComicBook> =
            // Not UI text: the answer of a fake (docs/engine/backend-calls.md).
            Err(ApiError::invalid("the book is not a comic"));
        /// As [`ReaderCalls::open_comic`], for private reading
        /// ([`ReaderCalls::open_reader_privately`]).
        fn open_comic_privately(
            &self,
            library: &LibraryId,
            book: BookId,
        ) -> ApiResult<ComicBook> = PartialBackend::open_comic(self, library, book);
        /// The image file of page `index` (reading order) of a comic, extracted from the archive.
        /// The UI only draws it. A page that does not extract is an error: the reader shows a
        /// placeholder with its file name.
        fn comic_page(&self, library: &LibraryId, book: BookId, index: u32) -> ApiResult<PathBuf> =
            // Not UI text: the answer of a fake (docs/engine/backend-calls.md).
            Err(ApiError::invalid("the book is not a comic"));
        /// Releases the book that the reader opened. Call it when the reader closes, after the last
        /// [`ReaderCalls::set_reading_position`]. A close for a book that is not open does nothing.
        fn close_reader(&self, library: &LibraryId, book: BookId) -> ApiResult<()> = Ok(());
        /// Opens the book file at `path` of this Mac: a double click in Finder or in the file
        /// manager (`docs/reading/reader.md`, "A book file from the desktop"). The answer is the library
        /// that has that exact file, else the file itself, open for the reader. `current` is
        /// the library that the window shows: it wins if it has the file. The file stays on
        /// this Mac, also while the app shows another Mac: a call of the app, not of a server.
        fn open_file(&self, path: &Path, current: Option<&LibraryId>) -> ApiResult<FileOpening> =
            // Not UI text: the answer of a fake (docs/engine/backend-calls.md).
            Err(ApiError::invalid("this backend opens no file"));
        fn file_chapter(&self, file: FileId, index: u32) -> ApiResult<RenderChapter> =
            // Not UI text: the answer of a fake (docs/engine/backend-calls.md).
            Err(ApiError::invalid("this backend opens no file"));
        /// The image file of page `index` of a comic that [`ReaderCalls::open_file`] opened.
        fn file_page(&self, file: FileId, index: u32) -> ApiResult<PathBuf> =
            // Not UI text: the answer of a fake (docs/engine/backend-calls.md).
            Err(ApiError::invalid("this backend opens no file"));
        fn search_file(&self, file: FileId, query: &str) -> ApiResult<BookSearch> =
            // Not UI text: the answer of a fake (docs/engine/backend-calls.md).
            Err(ApiError::invalid("this backend opens no file"));
        /// The context of each of `matches` of [`ReaderCalls::search_file`].
        fn file_contexts(&self, file: FileId, matches: &[BookMatch]) -> ApiResult<Vec<MatchContext>> =
            // Not UI text: the answer of a fake (docs/engine/backend-calls.md).
            Err(ApiError::invalid("this backend opens no file"));
        /// Closes a file that [`ReaderCalls::open_file`] opened. Its copy and everything made
        /// from it go. A close of a file that is not open does nothing.
        fn close_file(&self, file: FileId) -> ApiResult<()> = Ok(());
        /// Stores the reading position. A position equal to the stored one writes nothing.
        fn set_reading_position(
            &self,
            library: &LibraryId,
            book: BookId,
            position: &ReadingPosition,
        ) -> ApiResult<()>;
        /// Marks `position` of a book that is open in the reader. The server reads the chapter
        /// title and the start of the text at the place from the book. A comic has neither: its
        /// `position` names a page.
        fn add_bookmark(
            &self,
            library: &LibraryId,
            book: BookId,
            position: &ReadingPosition,
        ) -> ApiResult<Bookmark> =
            Ok(Bookmark {
                id: format!("{}:{}", position.chapter, position.offset),
                position: position.clone(),
                title: None,
                text: String::new(),
                created: Timestamp::now(),
            });
        /// Removes a bookmark. A bookmark that is gone already changes nothing.
        fn remove_bookmark(&self, library: &LibraryId, book: BookId, id: &str) -> ApiResult<()> =
            Ok(());
        /// The time to read the rest of the chapter and of the book from `position`, at the reading
        /// speed of the user. The reader shows it under the pages. The book must be open in the
        /// reader.
        fn reading_time_left(
            &self,
            library: &LibraryId,
            book: BookId,
            position: &ReadingPosition,
        ) -> ApiResult<TimeLeft> = Ok(TimeLeft::default());
        /// The matches of `query` in a book, in reading order. It reads the text that the reader
        /// holds.
        fn search_book(
            &self,
            library: &LibraryId,
            book: BookId,
            query: &str,
        ) -> ApiResult<BookSearch> =
            Ok(BookSearch {
                query: query.to_owned(),
                matches: Vec::new(),
            });
        /// The context of each of `matches` (matches of [`ReaderCalls::search_book`] in `book`), in
        /// the same order. The find bar asks for the rows that it shows.
        fn match_contexts(
            &self,
            library: &LibraryId,
            book: BookId,
            matches: &[BookMatch],
        ) -> ApiResult<Vec<MatchContext>> = Ok(Vec::new());
    }
}

NotebookCalls {
    /// The Notebook: highlights, notes, and My Words.
    plain {
        /// The Notebook search: the highlights and notes of `library` whose text or note holds
        /// `query`, by book in title order. A query matches as in the find in the book
        /// (`docs/reading/search.md`, "Matching rules"): anywhere, without regard to case. An empty query
        /// finds nothing.
        Guest lib SearchHighlights
        fn search_highlights(
            &self,
            library: by_ref LibraryId,
            query: text,
        ) -> ApiResult<Vec<HighlightHits>> = Ok(Vec::new());
        Guest or_default NotebookCounts
        fn notebook_counts(&self, library: by_ref LibraryId) -> ApiResult<NotebookCounts> =
            Ok(NotebookCounts::default());
        /// Removes terms from My Words, in any case.
        Reading after_queue RemoveWords
        fn remove_words(&self, terms: list String) -> ApiResult<()>;
    }
    special {
        fn create_highlight(
            &self,
            library: &LibraryId,
            book: BookId,
            highlight: &NewHighlight,
        ) -> ApiResult<Annotation>;
        /// Changes the fields of a highlight that `change` names. The other fields keep their
        /// stored values.
        fn update_highlight(
            &self,
            library: &LibraryId,
            book: BookId,
            id: &str,
            change: &HighlightChange,
        ) -> ApiResult<()>;
        fn delete_highlight(&self, library: &LibraryId, book: BookId, id: &str) -> ApiResult<()>;
        /// Stores `annotation` of `book` again as it was, with its ID: the Undo of a delete, and a
        /// highlight that a Mac made offline. If the book has a highlight with that ID, nothing
        /// changes. The device's own position of a synced highlight does not come back; the
        /// anchor and the ID place it.
        fn restore_highlight(
            &self,
            library: &LibraryId,
            book: BookId,
            annotation: &Annotation,
        ) -> ApiResult<()>;
        fn export_highlights(
            &self,
            library: &LibraryId,
            book: BookId,
            format: ExportFormat,
        ) -> ApiResult<HighlightExport> = Ok(export_highlights(&self.book(library, book)?, format));
        /// Saves `term` (the text that the user looked up) to My Words, with its book. A term that
        /// My Words has in any case stays as it is.
        fn save_word(&self, term: &str, library: &LibraryId, book: BookId) -> ApiResult<()>;
        /// The Words view: every saved term grouped by headword, or the terms of one book.
        fn my_words(&self, book: Option<&WordBook>) -> ApiResult<MyWords> = Ok(MyWords::default());
        /// The Words view of [`NotebookCalls::my_words`], narrowed to the terms that hold `query`,
        /// and the whole group of a headword that holds it. The books and the total stay.
        fn search_words(&self, book: Option<&WordBook>, query: &str) -> ApiResult<MyWords> =
            Ok(self.my_words(book)?.matching(query));
    }
}

DictionaryCalls {
    /// The dictionaries of this Mac (`docs/reading/dictionaries.md`), and speech.
    plain {
        /// The voice of a book for Edit details. If the book has no automatic voice yet, or one
        /// from older rules, it detects it first: it reads the text of the book.
        Guest lib BookVoice
        fn book_voice(&self, library: by_ref LibraryId, book: copy BookId) -> ApiResult<BookVoice> =
            Ok(BookVoice::default());
    }
    special {
        /// Looks up the text at character `position` of `paragraph` in the dictionary. It returns
        /// `None` if the position is not on a word, for example on white space.
        fn look_up(&self, paragraph: &str, position: u32) -> ApiResult<Option<Lookup>> = Ok(None);
        /// Looks up the text in dictionary `source`, which the user picked in the lookup. The pick
        /// is for this lookup only: it does not change the order of the dictionaries.
        fn look_up_in(
            &self,
            paragraph: &str,
            position: u32,
            source: &str,
        ) -> ApiResult<Option<Lookup>> = self.look_up(paragraph, position);
        /// Every dictionary of this Mac, in the order of the lookup: a lookup opens on the first
        /// ready dictionary in this order that has an entry. A dictionary that the app downloads is
        /// in the list also before the download.
        fn dictionaries(&self) -> ApiResult<Vec<DictionaryInfo>> = Ok(Vec::new());
        /// Sets the order of the lookup (Settings › Reading › Look up). `names` are the names
        /// of [`DictionaryCalls::dictionaries`] in the new order. A name that no dictionary has is
        /// left out; a dictionary that `names` leaves out keeps its place after the named ones. The
        /// order is a setting of this Mac.
        fn set_dictionary_order(&self, names: &[String]) -> ApiResult<()>;
        /// Starts the download of dictionary `name` and returns at once. The download goes on in
        /// the background; [`DictionaryCalls::dictionaries`] gives its progress. It goes on from
        /// the bytes that this Mac kept of an earlier download. A dictionary that is ready or that
        /// downloads already does nothing.
        fn download_dictionary(&self, name: &str) -> ApiResult<()>;
        /// Stops the download of dictionary `name`. This Mac keeps the bytes so far, and the
        /// dictionary is not downloaded. Without a download, it does nothing.
        fn stop_dictionary_download(&self, name: &str) -> ApiResult<()> = Ok(());
        /// Removes the data of dictionary `name` from this Mac: the index and the kept bytes of a
        /// download. It stops a download that goes on.
        fn remove_dictionary(&self, name: &str) -> ApiResult<()>;
        /// Speaks `text` aloud with the system speech, on this computer. The voice speaks the
        /// language of `book`. If the system has no voice for that language, or `book` is `None`,
        /// the system default voice speaks. It returns when the speech ends or
        /// [`DictionaryCalls::stop_speaking`] stops it. A new call stops the speech that goes on.
        fn speak(&self, text: &str, book: Option<&WordBook>) -> ApiResult<()>;
        /// Stops the speech of [`DictionaryCalls::speak`]. Without speech, it does nothing.
        fn stop_speaking(&self) -> ApiResult<()> = Ok(());
        /// The varieties of `language` (an ISO 639-2 code such as `eng`, or a BCP 47 tag) that this
        /// computer has a voice for, as BCP 47 tags sorted by tag: "en-AU", "en-GB", "en-US". Edit
        /// details lists them in its Voice menu.
        fn voices(&self, language: &str) -> ApiResult<Vec<String>> = Ok(Vec::new());
        /// Settings › Reading › Listen (`docs/reading/listening.md`): a row for each of `languages`
        /// (the languages of the books of the library, as the books store them) and for each
        /// language that the user added, the downloads, and the credits of the ready voices.
        fn speak_settings(&self, languages: &[String]) -> ApiResult<SpeakSettings> =
            Ok(SpeakSettings::default());
        /// "Another language…": adds a row for `language` (a BCP 47 tag). A setting of this
        /// computer.
        fn add_speak_language(&self, language: &str) -> ApiResult<()> = Ok(());
        /// "Change…": the voice of `language` (a BCP 47 primary tag), or `None` for Automatic.
        fn set_language_voice(&self, language: &str, voice: Option<&str>) -> ApiResult<()> =
            Ok(());
        /// Starts the download of the voices `pack` and returns at once.
        /// [`DictionaryCalls::speak_settings`] gives its progress.
        fn download_voice_pack(&self, pack: &str) -> ApiResult<()> = Ok(());
        /// Stops the download of `pack`. This computer keeps the bytes so far.
        fn stop_voice_pack_download(&self, pack: &str) -> ApiResult<()> = Ok(());
        /// Removes the voices `pack` from this computer, with the audio cache of its voices.
        fn remove_voice_pack(&self, pack: &str) -> ApiResult<()> = Ok(());
        /// Plays a sample of `voice`. It returns when the sample ends or
        /// [`DictionaryCalls::stop_speaking`] stops it.
        fn play_voice_sample(&self, voice: &str) -> ApiResult<()> = Ok(());
        /// The voices of `language` (a BCP 47 tag or an ISO 639-2 code) that are ready on
        /// this computer, Natural first: the Voice field of Edit details and the voice chip of
        /// the reader.
        fn ready_voices(&self, language: &str) -> ApiResult<Vec<VoiceOption>> = Ok(Vec::new());
        /// Starts to read a book aloud from a place, on this computer. It stops the listening
        /// that goes on.
        fn listen(&self, request: &ListenRequest) -> ApiResult<ListenStart>;
        /// The state of listening, for the player bar and the highlight of the reader.
        fn listen_state(&self) -> ApiResult<ListenState> = Ok(ListenState::default());
        /// A button of the player bar.
        fn listen_control(&self, control: &ListenControl) -> ApiResult<()> = Ok(());
        /// The audiobook of `book` on this computer.
        fn audiobook(&self, library: &LibraryId, book: BookId) -> ApiResult<AudiobookState> =
            Ok(AudiobookState::None {
                voice: None,
                voices: Vec::new(),
                automatic: false,
                kept: None,
            });
        /// "Create audiobook": speaks the whole book into its audiobook, in the background.
        /// [`DictionaryCalls::audiobook`] gives its progress.
        fn create_audiobook(&self, library: &LibraryId, book: BookId) -> ApiResult<()>;
        /// Stops the creation of the audiobook of `book`. The audio so far stays: a new
        /// "Create audiobook" goes on from it.
        fn stop_audiobook(&self, library: &LibraryId, book: BookId) -> ApiResult<()> = Ok(());
        /// Removes the audiobook of `book` from this computer.
        fn remove_audiobook(&self, library: &LibraryId, book: BookId) -> ApiResult<()> = Ok(());
    }
}

ServerCalls {
    /// Readwyn server (`docs/engine/server.md`): the server of this Mac, its OPDS catalogue, and the
    /// connection to another Mac.
    plain {
        /// Sets where the server of this Mac accepts connections. It applies at once.
        Admin host SetListen
        fn set_listen(&self, address: copy ListenAddress, port: copy u16) -> ApiResult<()>;
        Admin host SetMenuBarIcon
        fn set_menu_bar_icon(&self, on: copy bool) -> ApiResult<()>;
        /// A new pairing code for another Mac. The Mac that enters it gets `level`.
        Admin host NewPairingCode
        fn new_pairing_code(&self, level: copy Level) -> ApiResult<PairingCode>;
        Admin host SetMacLevel
        fn set_mac_level(&self, id: text, level: copy Level) -> ApiResult<()>;
        /// Removes a paired Mac. It cannot connect until it pairs again.
        Admin host RemoveMac
        fn remove_mac(&self, id: text) -> ApiResult<()>;
        /// Turns "Share with reader apps (OPDS)" on or off. The catalogue listens while it and
        /// Readwyn server are on.
        Admin host SetReaderAppSharing
        fn set_reader_app_sharing(&self, on: copy bool) -> ApiResult<()>;
        /// Sets the port of the catalogue. It applies at once.
        Admin host SetReaderAppPort
        fn set_reader_app_port(&self, port: copy u16) -> ApiResult<()>;
        /// Sets the other names of this Mac that the catalogue answers. It applies at once.
        Admin host SetReaderAppNames
        fn set_reader_app_names(&self, names: list String) -> ApiResult<()>;
        /// Adds a reader app with a new user name and password. The password is in the answer only.
        Admin host AddReaderApp
        fn add_reader_app(
            &self,
            name: text,
            currently_reading: copy bool,
        ) -> ApiResult<NewReaderApp>;
        Admin host SetReaderAppCurrentlyReading
        fn set_reader_app_currently_reading(&self, id: text, on: copy bool) -> ApiResult<()>;
        /// Removes reader app `id`. Its next request gets HTTP 401.
        Admin host RemoveReaderApp
        fn remove_reader_app(&self, id: text) -> ApiResult<()>;
    }
    special {
        /// The server that the app shows, and the level of this Mac on it. Without Readwyn server
        /// support, the server of this Mac.
        fn connection(&self) -> ApiResult<Connection> =
            // Not UI text: the answer of a fake (docs/engine/backend-calls.md).
            Ok(Connection::this_mac(system::words("This Mac")));
        /// The state of the server of this Mac.
        fn server_status(&self) -> ApiResult<ServerStatus>;
        /// Turns the setting "Readwyn server" on or off: the server of this Mac keeps running after
        /// the app quits, and starts when the user logs in.
        fn set_server_enabled(&self, on: bool) -> ApiResult<()>;
        /// "Reset…" of `file` of this computer, which reads but does not parse: the file goes
        /// aside under a new name, byte for byte, and the app starts that part again with the
        /// defaults (`docs/storage.md`, "A reset of a file that does not parse"). A file that
        /// parses, or that does not read for another reason, is an error, and nothing changes.
        /// The server of this computer resets its settings and its key, also while the app
        /// shows another device; the app resets `access.json`. No other device makes the call
        /// (`Call::local_only`).
        fn reset_damaged_file(&self, file: DamagedFile) -> ApiResult<()> = Ok(());
        /// The paired Macs and the requests to pair of the server of this Mac.
        fn connected_macs(&self) -> ApiResult<ConnectedMacs> = Ok(ConnectedMacs::default());
        /// Allows or denies the request to pair of Mac `id` that the owner saw: the request whose
        /// `at` is `at` (`PairRequest::at`). An allowed Mac gets `level`. If another request of the
        /// same Mac ID replaced it, the answer is an `ErrorKind::Invalid` error, and nothing
        /// changes: the UI loads the requests again.
        fn answer_request(
            &self,
            id: &str,
            at: Timestamp,
            allow: bool,
            level: Level,
        ) -> ApiResult<()>;
        fn reader_apps(&self) -> ApiResult<ReaderApps> = Ok(ReaderApps::default());
        /// Shows the libraries of the server at `address` (`host:port`). If this Mac must pair
        /// first, the connection says so.
        fn connect_to(&self, address: &str) -> ApiResult<Connection>;
        /// Pairs with the server of the connection with the code that it shows.
        fn pair_with_code(&self, code: &str) -> ApiResult<Connection>;
        /// Asks the server of the connection to allow this Mac.
        fn ask_to_pair(&self) -> ApiResult<Connection>;
        /// Shows the libraries of this Mac again. The connection to the other Mac ends.
        fn use_this_mac(&self) -> ApiResult<Connection>;
        /// Forgets the server `server_id` after its pinned key refused the device at its address:
        /// deletes the key of this Mac for that server and the pinned key of the server (the
        /// Keychain item `server-key:<server_id>`). The connection then needs a pairing
        /// (`LinkState::NeedsPairing`), and the next pairing pins the key that the server shows
        /// then. Only for the server of [`Connection::refused_pin`]: in any other state, or for
        /// another server, the answer is an `ErrorKind::Invalid` error, and nothing changes
        /// (`docs/engine/server.md`, "The pinned server key").
        fn forget_server(&self, server_id: &str) -> ApiResult<Connection>;
        /// Checks the connection again: an unreachable server, or a request that waits. It also
        /// reads the level of this Mac on the other Mac, and the state of its access request. The
        /// window calls it every 30 s ([`server::RETRY_SECONDS`]).
        fn check_connection(&self) -> ApiResult<Connection> = self.connection();
        /// A paired Mac asks the other Mac for `level`, a higher level than it has: an access
        /// request. The owner answers it on the other Mac. While it waits,
        /// [`Connection::asked_for`] holds `level`. A second request replaces the first.
        fn ask_for_level(&self, level: Level) -> ApiResult<Connection>;
        /// Allows or denies the access request of paired Mac `id` that the owner saw: the request
        /// for `level` whose `at` is `at` (`AccessRequest::level`, `AccessRequest::at`). Allow
        /// gives it `level`. If the Mac asked again since, the answer is an `ErrorKind::Invalid`
        /// error, and nothing changes: the UI loads the requests again.
        fn answer_access_request(
            &self,
            id: &str,
            allow: bool,
            level: Level,
            at: Timestamp,
        ) -> ApiResult<()>;
        /// The changes that wait for the server of another Mac while it cannot be reached. Empty
        /// while the app shows the libraries of this Mac.
        fn pending_changes(&self) -> ApiResult<PendingChanges> = Ok(PendingChanges::default());
        /// Takes the books whose queued changes the server of another Mac refused for good
        /// since the last call ([`RefusedBook`]). Each book comes once, in the order of its
        /// first refused change. A second call gives only what was refused after the first.
        /// Empty while the app shows the libraries of this Mac. The call never goes over the
        /// wire.
        fn take_refused_books(&self) -> ApiResult<Vec<RefusedBook>> = Ok(Vec::new());
    }
}

OfflineCalls {
    /// The books that this Mac keeps available offline.
    plain {
    }
    special {
        /// Keeps a copy of a book on this Mac, so it opens while the server of another Mac cannot
        /// be reached; `false` removes the copy.
        fn set_available_offline(
            &self,
            library: &LibraryId,
            book: BookId,
            on: bool,
        ) -> ApiResult<()>;
        fn offline_books(&self, library: &LibraryId) -> ApiResult<Vec<BookId>> = Ok(Vec::new());
        /// The count and the size of the books that this Mac keeps available offline from the
        /// server that the app shows, in all its libraries ("12 books kept on this Mac ·
        /// 1.1 GB"). The copy for the reader does not count.
        fn offline_storage(&self) -> ApiResult<OfflineBooks> = Ok(OfflineBooks::default());
        /// "Remove all…": removes every copy of [`OfflineCalls::offline_storage`]. The changes
        /// that wait for the other Mac stay.
        fn remove_offline_books(&self) -> ApiResult<()> = Ok(());
        /// Sends one change of the offline queue of this Mac to the server. `mark` is the unique
        /// ID of the change in the queue. The server keeps the mark of the last queued change of
        /// each Mac that it applied: a change whose answer was lost goes again with the same
        /// mark, and the server then answers `Ok` and changes nothing (`docs/engine/server.md`, "When
        /// the server cannot be reached").
        fn send_queued(&self, mark: &str, change: &Queued) -> ApiResult<()>;
    }
}

StatsCalls {
    /// Reading stats and year in review. Stats are reading data: the Read level and up
    /// (`Level::Reading`).
    plain {
    }
    special {
        fn reading_stats(&self, query: &StatsQuery) -> ApiResult<ReadingStats> =
            // Not UI text: the answer of a fake (docs/engine/backend-calls.md).
            Err(ApiError::not_found("no reading stats"));
        /// The cards of year in review of `year`. `query.range` and `query.day` are not used.
        fn year_review(&self, query: &StatsQuery, year: i32) -> ApiResult<YearReview> =
            // Not UI text: the answer of a fake (docs/engine/backend-calls.md).
            Err(ApiError::not_found("no year in review"));
        /// The card "Your 2026 in books" of `library`, from the story of that library: `Some`
        /// from 1 December to 7 January by the clock of this Mac, for a year with a review of
        /// the library. After the user opens or dismisses it, `ReviewTeaser::closed` is set.
        fn year_review_card(&self, library: &LibraryId) -> ApiResult<Option<ReviewTeaser>> =
            Ok(None);
        /// Closes the card of `year` of `library` for the season: the user opened or dismissed
        /// it. The cards of the other libraries stay.
        fn close_year_review_card(&self, library: &LibraryId, year: i32) -> ApiResult<()> = Ok(());
    }
}

Library3dCalls {
    /// The 3D library (`docs/library/3d.md`).
    plain {
        /// The encoded bytes of the book-screen thumbnail of the cover of `book` (the box of
        /// 580 × 870 pixels), for the book that the user takes out in the 3D library. It
        /// makes a missing thumbnail, as
        /// [`BookCalls::book`] does. `None`: the book has no cover. The level of
        /// [`Library3dCalls::library_3d_books`].
        Guest lib Library3dCover
        fn library_3d_cover(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
        ) -> ApiResult<Option<Vec<u8>>> = Ok(None);
        /// The spine image of each of `books`, in the same order (the module doc of `spines` of
        /// `ryn-spines`): the chosen spine, else the spine of the book file (printed), else
        /// an image made from the cover (a ground), else `None`. The level of
        /// [`Library3dCalls::library_3d_books`].
        Guest lib Library3dSpines
        fn library_3d_spines(
            &self,
            library: by_ref LibraryId,
            books: list BookId,
        ) -> ApiResult<Vec<Option<Library3dSpine>>> = Ok(vec![None; books.len()]);
    }
    special {
        /// The settings and the state of the 3D library on this Mac: the look speed, whether the
        /// card of the controls was shown, and the tiers of each library (`docs/library/3d.md`). A
        /// call of this Mac, also for the libraries of another Mac.
        fn library_3d_settings(&self) -> ApiResult<Library3dSettings> =
            Ok(Library3dSettings::default());
        fn set_library_3d_settings(&self, settings: &Library3dSettings) -> ApiResult<()> = Ok(());
        /// Every book of a library as the 3D library draws it (`docs/library/3d.md`), in the order
        /// of the book IDs. The status tabs, the filters, and the search of the library screen do
        /// not apply. At the Guest level, the books have no status and no progress. The first load
        /// of a library samples the spine colour of each cover (`spine_colors` of `ryn-spines`);
        /// the cache keeps the colours, so a later load samples only the new covers.
        fn library_3d_books(&self, library: &LibraryId) -> ApiResult<Vec<Library3dBook>> =
            Ok(Vec::new());
        /// The materials of the 3D library on this computer (`docs/library/3d.md`, "Assets"): the
        /// folder, the kept bytes, the download, and with `tier` (`ryn_library3d::Tier::id`) the bytes
        /// that the scenes of that tier still need. A call of this computer.
        fn library_3d_materials(&self, tier: Option<&str>) -> ApiResult<Library3dMaterials> =
            Ok(Library3dMaterials::default());
        /// Starts the download of the files of `tier` that this computer does not have, and returns
        /// at once. It sets [`Library3dSettings::materials`]. [`Library3dCalls::library_3d_materials`]
        /// gives the progress.
        fn download_library_3d_materials(&self, tier: &str) -> ApiResult<()> = Ok(());
        /// Stops the download of the materials. This computer keeps the bytes so far.
        fn stop_library_3d_materials_download(&self) -> ApiResult<()> = Ok(());
        /// Removes the materials from this computer, and sets [`Library3dSettings::materials`] back
        /// to false. It stops a download that goes on.
        fn remove_library_3d_materials(&self) -> ApiResult<()> = Ok(());
    }
}

HealthCalls {
    /// Library health (`docs/library/health.md`), and EPUB merge and split
    /// (`docs/conversion/epub-merge-split.md`). Seeing the findings needs the level Read; a change needs
    /// Admin.
    plain {
        /// Starts the bulk fetch of a check as a job, and returns at once: "Find better covers" on
        /// the books of Small cover ([`JobKind::FindCovers`]), or "Fetch missing details" on the
        /// books of Missing details ([`JobKind::FetchDetails`]). It takes every finding that is not
        /// ignored, also those past [`health::MAX_FINDINGS`], without the covers that a search for
        /// a taller cover settled. A check without findings is an error, and another check is an
        /// error. Admin level.
        Admin lib StartHealthFetch
        fn start_health_fetch(
            &self,
            library: by_ref LibraryId,
            check: copy health::Check,
        ) -> ApiResult<Job>;
        /// "Fetch missing details…" of the selection bar: starts "Fetch missing details"
        /// ([`JobKind::FetchDetails`]) on `books` as a job, and returns at once. Each book
        /// gets only the fields that count ([`HealthCalls::set_health_fields`]) and that it
        /// has no value in, also if its finding is ignored. A book without such a field is
        /// left out. If no book is left, the call is [`ErrorKind::Invalid`] with a message
        /// for the user. Admin level.
        ///
        /// The run asks the sources as "Fetch details" does (`ryn_metadata::fetch_each`). The
        /// fields come from the start of the run: a book that misses its description and its ISBN
        /// gets only those two, never a new title or publisher. The cover counts only if the book
        /// has no cover; Small cover handles a small cover. The sources give a cover, a description
        /// (as plain text), an ISBN, genres, and a page count. They give no publisher, no published
        /// date, and no language: a book that misses only these stays. A found cover goes into the
        /// cache folder `found-covers`, as the covers of "Find better covers". A stopped run keeps
        /// what it found. The runs live in the memory of the core of the Mac of the library, as the
        /// runs of "Find better covers".
        Admin lib StartFetchDetails
        fn start_fetch_details(
            &self,
            library: by_ref LibraryId,
            books: list BookId,
        ) -> ApiResult<Job>;
        /// Stores the ticked fields of the finished run `job` of "Fetch missing details", in one
        /// write: for each book, the records that a save of Edit details writes
        /// (`details::edit_events` of `ryn-details`), and `metadata_fetched` with the sources of
        /// the saved values. A field that got a value since the run keeps it; a book removed since
        /// the run is left out, and so is a found cover whose file is gone from the cache folder. The
        /// other ticked fields save. Returns the number of stored fields.
        /// Admin level.
        Admin lib ApplyFoundDetails
        fn apply_found_details(
            &self,
            job: copy JobId,
            picks: list health::FieldPick,
        ) -> ApiResult<u32>;
        /// Reads each book file that the file checks and the text fingerprint did not read yet, and
        /// keeps the results in the cache. It returns the number of files that it read. It runs
        /// long in a large library: the window calls it in the background.
        Admin lib CheckLibraryFiles
        fn check_library_files(&self, library: by_ref LibraryId) -> ApiResult<u32> = Ok(0);
        /// "Not duplicates": the books never match each other again (the record
        /// `not_duplicates`).
        Admin lib SetNotDuplicates
        fn set_not_duplicates(
            &self,
            library: by_ref LibraryId,
            books: list BookId,
        ) -> ApiResult<()>;
        /// The Undo of "Not duplicates" (the record `not_duplicates_undone`): the mark of
        /// exactly the books `books`, in any order, goes, so the books can match again. Fewer
        /// than two books is [`ErrorKind::Invalid`].
        Admin lib UndoNotDuplicates
        fn undo_not_duplicates(
            &self,
            library: by_ref LibraryId,
            books: list BookId,
        ) -> ApiResult<()> = Ok(());
        /// What a merge into `keep` does: the formats, and the data that the kept book gets.
        Reading lib MergePlan
        fn merge_plan(
            &self,
            library: by_ref LibraryId,
            keep: copy BookId,
            others: list BookId,
        ) -> ApiResult<health::MergePlan>;
        /// Merges books into one book and removes the others.
        Admin lib MergeDuplicates
        fn merge_duplicates(
            &self,
            library: by_ref LibraryId,
            merge: by_ref health::BookMerge,
        ) -> ApiResult<()>;
        /// "Ignore for this book": the finding of `check` no longer shows for `book`; `false` shows
        /// it again.
        Admin lib IgnoreFinding
        fn ignore_finding(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
            check: copy health::Check,
            ignored: copy bool,
        ) -> ApiResult<()>;
        /// A fix never applies without a preview: each change of the fix (the book, the field,
        /// the value now, and the new value).
        Reading lib PreviewFix
        fn preview_fix(
            &self,
            library: by_ref LibraryId,
            request: by_ref health::FixRequest,
        ) -> ApiResult<health::FixPreview> = Ok(health::FixPreview::default());
        /// Saves the ticked changes of a fix in one append. A change whose field changed since the
        /// preview is an error, and nothing is saved.
        Admin lib ApplyFix
        fn apply_fix(
            &self,
            library: by_ref LibraryId,
            changes: list health::FixChange,
        ) -> ApiResult<()>;
        /// The fields that "Missing details" counts.
        Admin lib SetHealthFields
        fn set_health_fields(&self, fields: list health::DetailField) -> ApiResult<()>;
        /// "Merge into one book…": adds a new book whose original is one EPUB 3 made from the
        /// EPUBs of the books of `request`, in their order. With `remove_books`, the merged books
        /// go in the same write. The entry of each book in the table of contents takes the title of
        /// the book in the library, and its cover page takes the cover of the book in the library.
        /// A merge or a split has no record type of its own: its new books are the records of an
        /// added book (`book_added`, `format_added` with the new EPUB 3, and the details), and a
        /// removed source book is `book_removed`. A new book records no link to its source books.
        Admin lib MergeBooks
        fn merge_books(
            &self,
            library: by_ref LibraryId,
            request: by_ref MergeRequest,
        ) -> ApiResult<MergeReport>;
        /// The table of contents of the EPUB of `book`, for the split sheet.
        Admin lib SplitOutline
        fn split_outline(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
        ) -> ApiResult<SplitOutline>;
        /// "Split into books…": adds a new book for each part of `request`, with the authors of
        /// the book. With `remove_book`, the book goes in the same write.
        Admin lib SplitBook
        fn split_book(
            &self,
            library: by_ref LibraryId,
            request: by_ref SplitRequest,
        ) -> ApiResult<SplitReport>;
    }
    special {
        fn library_health(&self, library: &LibraryId) -> ApiResult<health::LibraryHealth> =
            Ok(health::LibraryHealth::default());
        /// The findings of one check, by title.
        fn health_findings(
            &self,
            library: &LibraryId,
            check: health::Check,
        ) -> ApiResult<health::Findings> =
            Ok(health::Findings {
                check,
                findings: Vec::new(),
                total: 0,
                ignored: 0,
                settled: 0,
                ignored_findings: Vec::new(),
            });
        /// What the run `job` of "Fetch missing details" found so far.
        fn found_details(&self, job: JobId) -> ApiResult<health::FoundDetails> =
            // Not UI text: the answer of a fake (docs/engine/backend-calls.md).
            Err(ApiError::not_found("no such job"));
    }
}

AppCalls {
    /// The app on this computer: its settings, the App Sandbox, and updates on Linux. These calls
    /// never go over the wire.
    plain {
    }
    special {
        /// True in the App Sandbox (the Mac App Store build). The app then reads a calibre library
        /// or a device only after the user selects it in a Finder dialog, and the Finder dialog
        /// opens at the default location.
        fn sandboxed(&self) -> bool = false;
        /// Remembers a folder that the user just selected in a Finder dialog, for example a calibre
        /// library or a Kobo, so the app can open it again later, with the access of `with`.
        /// Outside the App Sandbox, it does nothing.
        fn remember_folder(&self, folder: &std::path::Path, with: FolderUse) -> ApiResult<()> = Ok(());
        fn reader_settings(&self) -> ApiResult<ReaderSettings>;
        fn set_reader_settings(&self, settings: ReaderSettings) -> ApiResult<()>;
        /// The fonts that the reader added on this Mac, by family name.
        fn reader_fonts(&self) -> ApiResult<Vec<AddedFont>> = Ok(Vec::new());
        /// Keeps a copy of the font file at `file`, and gives the font with all its faces. A file
        /// that is no font the reader can use fails with a message for the reader, and changes
        /// nothing.
        fn add_reader_font(&self, file: &std::path::Path) -> ApiResult<AddedFont>;
        fn remove_reader_font(&self, id: u64) -> ApiResult<()> = Ok(());
        fn appearance(&self) -> ApiResult<Appearance>;
        fn set_appearance(&self, appearance: Appearance) -> ApiResult<()>;
        /// The accent icon helper of `accent` on this computer, if it is ready
        /// (`docs/storage.md`, "Accent icons"): a small app whose bundle icon is the icon of the
        /// accent, which macOS 26 draws in the current icon style. `program` is
        /// `Contents/Helpers/readwyn-icon` of the app, the program of each helper. The call makes
        /// the Info.plist of the helper and its link to `program` again if they are not right.
        /// It downloads nothing. None for Cobalt: its icon is the bundle icon.
        fn accent_icon(&self, accent: Accent, program: &std::path::Path)
            -> ApiResult<Option<std::path::PathBuf>> = Ok(None);
        /// Downloads the icon of `accent` if this computer does not have it, makes the helper of
        /// [`AppCalls::accent_icon`], and gives its path. The call returns when the download
        /// ends. Cobalt is [`ErrorKind::Invalid`].
        fn download_accent_icon(&self, accent: Accent, program: &std::path::Path)
            -> ApiResult<std::path::PathBuf>;
        /// The new versions that are out: of the app on Linux first, then of the Linux server that
        /// the app is connected to. The check of readwyn.com runs at most once a day and sends no
        /// library data. Empty on macOS, and while a check fails.
        fn update_notices(&self) -> ApiResult<Vec<UpdateNotice>> = Ok(Vec::new());
        /// "Later": hides the notice of `kind` until a version after `version` is out.
        fn dismiss_update(&self, kind: UpdateKind, version: &str) -> ApiResult<()> = Ok(());
        /// The report of the last time that Readwyn closed unexpectedly on this computer, if
        /// the user did not dismiss it (`ryn_platform::crash::pending`).
        fn crash_report(&self) -> ApiResult<Option<CrashReport>> = Ok(None);
        /// "Dismiss": `report` and every earlier report do not show again.
        fn dismiss_crash_report(&self, report: &CrashReport) -> ApiResult<()> = Ok(());
        /// The command-line program `readwyn-cli` of this app and its link on the `PATH`
        /// (`docs/engine/cli.md`, "On the PATH of a Mac"). None outside a macOS app bundle: the
        /// packages of Linux and Windows put the program on the `PATH` themselves.
        fn command_line(&self) -> ApiResult<Option<CommandLine>> = Ok(None);
        /// "Install…": makes the link [`command_line::LINK`] to the program of this app. macOS
        /// asks for the password of an administrator. If the user cancels, nothing changes and
        /// the call gives the state as it is.
        fn install_command_line(&self) -> ApiResult<CommandLine>;
        /// The folders that the user allowed for the command-line program in the App Sandbox,
        /// in the order of the user (`docs/engine/cli.md`, "In the App Sandbox"). Empty outside
        /// the sandbox.
        fn command_line_folders(&self) -> ApiResult<Vec<std::path::PathBuf>> = Ok(Vec::new());
        /// "Add Folder…": allows `folder`, which the user just selected in a Finder dialog,
        /// for the command-line program, and gives the folders. Outside the App Sandbox, it
        /// does nothing.
        fn allow_command_line_folder(&self, folder: &std::path::Path)
            -> ApiResult<Vec<std::path::PathBuf>> = Ok(Vec::new());
        /// "Remove": takes `folder` from the folders of the command-line program, and gives
        /// the folders. The files of the folder stay.
        fn remove_command_line_folder(&self, folder: &std::path::Path)
            -> ApiResult<Vec<std::path::PathBuf>> = Ok(Vec::new());
        /// The choice of Settings › Language, the preferred languages of the system, and the
        /// offers that the user closed (`docs/ui/text.md`, "The language of the app").
        fn language_setting(&self) -> ApiResult<LanguageSetting> = Ok(LanguageSetting::default());
        /// Chooses the language of the app for its next start: a folder of `locales/`, or
        /// `None` for the language of the system. On macOS the choice is also the language of
        /// the app in the settings of the system.
        fn set_language(&self, language: Option<&str>) -> ApiResult<()> = Ok(());
        /// "Not now" on the offer of `language` at the top of the library: the offer does not
        /// come back by itself.
        fn close_language_offer(&self, language: &str) -> ApiResult<()> = Ok(());
        /// The Readwyn font of each script on this computer (`docs/storage.md`, "Script
        /// fonts"), in the order of [`Script::ALL`].
        fn script_fonts(&self) -> ApiResult<Vec<ScriptFont>> = Ok(Vec::new());
        /// Starts the download of the Readwyn font of `script`, and returns at once.
        /// [`AppCalls::script_fonts`] gives the progress. At the end, the font is the font of
        /// the script.
        fn download_script_font(&self, script: Script) -> ApiResult<()> = Ok(());
        /// Stops the download of the font of `script`. This computer keeps the bytes so far.
        fn stop_script_font_download(&self, script: Script) -> ApiResult<()> = Ok(());
        /// Removes the Readwyn font of `script` from this computer. It stops a download.
        fn remove_script_font(&self, script: Script) -> ApiResult<()> = Ok(());
        /// Chooses the font of `script` when this computer has a font of the system and the
        /// Readwyn font.
        fn set_script_font_use(&self, script: Script, used: ScriptFontUse) -> ApiResult<()> =
            Ok(());
        /// The faces of the Readwyn font of `script`, if it is ready: the bytes of each file,
        /// checked by its hash. Empty if the font is not ready.
        fn script_font_faces(&self, script: Script) -> ApiResult<Vec<Vec<u8>>> = Ok(Vec::new());
    }
}

    } };
}

/// Calls the macro `$callback` with the plain entries of area `$area`: for the `impl` of the
/// area trait in a crate that generates its plain methods.
#[macro_export]
macro_rules! area_calls {
    ($area:ident, $callback:ident) => {
        $crate::backend_calls!($crate::select_area, $area, $callback);
    };
}

/// The plain entries of one area of [`backend_calls!`]. A macro cannot compare two names, so
/// each area has a rule.
#[doc(hidden)]
#[macro_export]
macro_rules! select_area {
    (LibraryCalls $cb:ident LibraryCalls $body:tt $($rest:tt)*) => {
        $crate::plain_of!($cb $body);
    };
    (BookCalls $cb:ident BookCalls $body:tt $($rest:tt)*) => {
        $crate::plain_of!($cb $body);
    };
    (ReadingCalls $cb:ident ReadingCalls $body:tt $($rest:tt)*) => {
        $crate::plain_of!($cb $body);
    };
    (DetailCalls $cb:ident DetailCalls $body:tt $($rest:tt)*) => {
        $crate::plain_of!($cb $body);
    };
    (SyncCalls $cb:ident SyncCalls $body:tt $($rest:tt)*) => {
        $crate::plain_of!($cb $body);
    };
    (ReaderCalls $cb:ident ReaderCalls $body:tt $($rest:tt)*) => {
        $crate::plain_of!($cb $body);
    };
    (NotebookCalls $cb:ident NotebookCalls $body:tt $($rest:tt)*) => {
        $crate::plain_of!($cb $body);
    };
    (DictionaryCalls $cb:ident DictionaryCalls $body:tt $($rest:tt)*) => {
        $crate::plain_of!($cb $body);
    };
    (ServerCalls $cb:ident ServerCalls $body:tt $($rest:tt)*) => {
        $crate::plain_of!($cb $body);
    };
    (OfflineCalls $cb:ident OfflineCalls $body:tt $($rest:tt)*) => {
        $crate::plain_of!($cb $body);
    };
    (StatsCalls $cb:ident StatsCalls $body:tt $($rest:tt)*) => {
        $crate::plain_of!($cb $body);
    };
    (Library3dCalls $cb:ident Library3dCalls $body:tt $($rest:tt)*) => {
        $crate::plain_of!($cb $body);
    };
    (HealthCalls $cb:ident HealthCalls $body:tt $($rest:tt)*) => {
        $crate::plain_of!($cb $body);
    };
    (AppCalls $cb:ident AppCalls $body:tt $($rest:tt)*) => {
        $crate::plain_of!($cb $body);
    };
    ($want:ident $cb:ident $other:ident $body:tt $($rest:tt)*) => {
        $crate::select_area! { $want $cb $($rest)* }
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! plain_of {
    ($cb:ident { $(#[$doc:meta])* plain $plain:tt special $special:tt }) => {
        $cb! $plain
    };
}

/// One argument of a plain entry, in a form that the code around it needs:
///
/// - `signature`: the type of the trait argument.
/// - `field`: the type of the field of the `Call` variant.
/// - `send`: the value of the field, from the trait argument.
/// - `receive`: the trait argument, from the value of the field.
/// - `forward`: the trait argument, from the trait argument, in a closure that can run twice.
#[doc(hidden)]
#[macro_export]
macro_rules! call_arg {
    (signature copy $t:ty) => { $t };
    (signature owned $t:ty) => { $t };
    (signature by_ref $t:ty) => { &$t };
    (signature list $t:ty) => { &[$t] };
    (signature text) => { &str };
    (signature opt_text) => { Option<&str> };
    (signature opt_ref $t:ty) => { Option<&$t> };

    (field copy $t:ty) => { $t };
    (field owned $t:ty) => { $t };
    (field by_ref $t:ty) => { $t };
    (field list $t:ty) => { Vec<$t> };
    (field text) => { String };
    (field opt_text) => { Option<String> };
    (field opt_ref $t:ty) => { Option<$t> };

    (send copy $x:ident) => { $x };
    (send owned $x:ident) => { $x };
    (send by_ref $x:ident) => { $x.clone() };
    (send list $x:ident) => { $x.to_vec() };
    (send text $x:ident) => { $x.to_owned() };
    (send opt_text $x:ident) => { $x.map(str::to_owned) };
    (send opt_ref $x:ident) => { $x.cloned() };

    (receive copy $x:ident) => { $x };
    (receive owned $x:ident) => { $x };
    (receive by_ref $x:ident) => { &$x };
    (receive list $x:ident) => { &$x };
    (receive text $x:ident) => { &$x };
    (receive opt_text $x:ident) => { $x.as_deref() };
    (receive opt_ref $x:ident) => { $x.as_ref() };

    (forward owned $x:ident) => { $x.clone() };
    (forward $mode:ident $x:ident) => { $x };
}

#[cfg(feature = "test-support")]
macro_rules! fake_answer {
    ($method:ident) => {
        Err(ApiError::other(concat!(
            "The test fake does not answer ",
            stringify!($method),
            "."
        )))
    };
    ($method:ident $answer:expr) => {
        $answer
    };
}

macro_rules! define_backend {
    ($(
        $area:ident {
            $(#[$area_doc:meta])*
            plain {$(
                $(#[$plain_doc:meta])*
                $level:ident $path:ident $variant:ident
                fn $plain:ident(
                    &$plain_self:ident $(, $($arg:ident: $mode:ident $($ty:ty)?),+ $(,)?)?
                ) -> $plain_ret:ty $(= $plain_fake:expr)?;
            )*}
            special {$(
                $(#[$special_doc:meta])*
                fn $special:ident(
                    &$special_self:ident $(, $param:ident: $param_ty:ty)* $(,)?
                ) -> $special_ret:ty $(= $special_fake:expr)?;
            )*}
        }
    )*) => {
        $(
            $(#[$area_doc])*
            pub trait $area {
                $(
                    $(#[$plain_doc])*
                    fn $plain(
                        &self $(, $($arg: $crate::call_arg!(signature $mode $($ty)?)),+)?
                    ) -> $plain_ret;
                )*
                $(
                    $(#[$special_doc])*
                    fn $special(&self $(, $param: $param_ty)*) -> $special_ret;
                )*
            }
        )*

        /// The operations that the UI can call: the sum of the area traits of this module.
        /// `ryn-core` implements them.
        ///
        /// Calls can block. The UI calls them off its main thread.
        pub trait Backend: Send + Sync $(+ $area)* {}

        impl<T: Send + Sync $(+ $area)*> Backend for T {}

        /// A [`Backend`] for the fakes of the tests: a fake states only the methods that its
        /// test needs. A method that it does not state gives the answer of its entry in
        /// [`backend_calls!`], else an error that says that the fake does not answer this
        /// call. A real backend never implements this trait: it implements the area traits,
        /// and a method that it misses is a compile error.
        #[cfg(feature = "test-support")]
        #[allow(unused_variables)]
        pub trait PartialBackend: Send + Sync {
            $(
                $(
                    fn $plain(
                        &$plain_self $(, $($arg: $crate::call_arg!(signature $mode $($ty)?)),+)?
                    ) -> $plain_ret {
                        fake_answer!($plain $($plain_fake)?)
                    }
                )*
                $(
                    fn $special(&$special_self $(, $param: $param_ty)*) -> $special_ret {
                        fake_answer!($special $($special_fake)?)
                    }
                )*
            )*
        }

        $(
            #[cfg(feature = "test-support")]
            impl<T: PartialBackend> $area for T {
                $(
                    fn $plain(
                        &$plain_self $(, $($arg: $crate::call_arg!(signature $mode $($ty)?)),+)?
                    ) -> $plain_ret {
                        PartialBackend::$plain($plain_self $(, $($arg),+)?)
                    }
                )*
                $(
                    fn $special(&$special_self $(, $param: $param_ty)*) -> $special_ret {
                        PartialBackend::$special($special_self $(, $param)*)
                    }
                )*
            }
        )*
    };
}

backend_calls!(define_backend);

#[cfg(all(test, feature = "test-support"))]
#[path = "calls_tests.rs"]
mod tests;
