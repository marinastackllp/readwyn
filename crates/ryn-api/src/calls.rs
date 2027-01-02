//! An entry of `plain` generates the `Call` variant, the `Wired` and `Client` methods, and the
//! server route. An entry of `special` generates only the trait method: write the rest by hand. The
//! answer after `=` is only for `PartialBackend`, the fake of the tests.
//!
//! No method of an area trait has a default body, so a real backend that misses a method does not
//! compile:
//!
//! ```compile_fail,E0046
//! use ryn_api::calls::OfflineCalls;
//! use ryn_api::{ApiResult, BookId, ChangedNote, LibraryId, OfflineBooks, Queued};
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
//!     fn send_queued(&self, _: &str, _: &Queued) -> ApiResult<ChangedNote> {
//!         Ok(ChangedNote::default())
//!     }
//! }
//! ```
//!
//! With the fifth method, the same backend compiles:
//!
//! ```
//! use ryn_api::calls::OfflineCalls;
//! use ryn_api::{ApiResult, BookId, ChangedNote, LibraryId, OfflineBooks, Queued};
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
//!     fn send_queued(&self, _: &str, _: &Queued) -> ApiResult<ChangedNote> {
//!         Ok(ChangedNote::default())
//!     }
//! }
//! ```

use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::server::{ChosenServer, Computer};
use crate::*;

#[macro_export]
#[rustfmt::skip]
macro_rules! backend_calls {
    ($callback:path $(, $arg:tt)*) => { $callback! { $($arg)*

LibraryCalls {
    plain {
        Guest lib Version
        fn version(&self, library: opt_ref LibraryId) -> ApiResult<u64> = Ok(0);
        Admin or_default UnreadLibraries
        fn unread_libraries(&self) -> ApiResult<Vec<String>> = Ok(Vec::new());
        Admin lib CreateLibrary
        fn create_library(&self, name: text) -> ApiResult<LibraryInfo>;
        Admin lib RenameLibrary
        fn rename_library(&self, library: by_ref LibraryId, name: text) -> ApiResult<LibraryInfo>;
        Admin removes DeleteLibrary
        fn delete_library(&self, library: by_ref LibraryId) -> ApiResult<()>;
        Admin lib SetLibraryOrder
        fn set_library_order(&self, libraries: list LibraryId) -> ApiResult<()> = Ok(());
        Guest lib LibraryStats
        fn library_stats(&self, library: by_ref LibraryId) -> ApiResult<LibraryStats> =
            Ok(LibraryStats::default());
        Admin frees Compact
        fn compact(&self, library: by_ref LibraryId) -> ApiResult<CompactReport>;
        Admin frees StartCompact
        fn start_compact(&self, library: by_ref LibraryId) -> ApiResult<Job>;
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
        fn jobs(&self) -> ApiResult<Vec<Job>> = Ok(Vec::new());
        fn app_jobs(&self) -> ApiResult<Vec<Job>> = self.jobs();
        fn unseen_imports(&self) -> ApiResult<UnseenImports> = Ok(UnseenImports::new());
        /// A running import becomes unseen, and an ended one is seen.
        fn note_import(&self, job: &Job) -> ApiResult<()> = Ok(());
        fn stop_job(&self, job: JobId) -> ApiResult<()> =
            // Not UI text: the answer of a fake.
            Err(ApiError::not_found("no such job"));
        fn default_calibre_library(&self) -> PathBuf = PathBuf::new();
        fn import_calibre(&self, source: Option<PathBuf>) -> ApiResult<ImportReport>;
        fn scan_calibre(&self, source: Option<PathBuf>) -> ApiResult<CalibreScan>;
        fn start_import(
            &self,
            source: Option<PathBuf>,
            into: &ImportInto,
            skip: &[BookId],
        ) -> ApiResult<Job>;
        fn this_mac_libraries(&self) -> ApiResult<Vec<LibraryInfo>> = self.libraries();
    }
}

BookCalls {
    plain {
        Guest or_kept Facets
        fn facets(&self, library: by_ref LibraryId) -> ApiResult<Facets>;
        Guest or_kept FacetsFor
        fn facets_for(
            &self,
            library: by_ref LibraryId,
            filter: by_ref Filter,
        ) -> ApiResult<Facets> =
            self.facets(library);
        Admin lib ConvertLibrary
        fn convert_library(&self, library: by_ref LibraryId) -> ApiResult<ConversionReport> =
            Ok(ConversionReport::default());
        Admin removes RemoveBook
        fn remove_book(&self, library: by_ref LibraryId, book: copy BookId) -> ApiResult<()>;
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
        Admin lib EditBooks
        fn edit_books(
            &self,
            library: by_ref LibraryId,
            books: list BookId,
            edit: by_ref BooksEdit,
        ) -> ApiResult<BooksEditReport>;
        Admin removes RemoveBooks
        fn remove_books(&self, library: by_ref LibraryId, books: list BookId) -> ApiResult<()> =
            books
                .iter()
                .try_for_each(|&book| self.remove_book(library, book));
    }
    special {
        fn list_books(&self, library: &LibraryId, query: &BookQuery) -> ApiResult<Vec<BookRow>>;
        fn series_page(&self, library: &LibraryId, series: &str) -> ApiResult<SeriesPage> =
            Ok(SeriesPage::default());
        fn preview_smart_shelf(
            &self,
            library: &LibraryId,
            rules: &SmartRules,
        ) -> ApiResult<SmartPreview> = Ok(SmartPreview::default());
        fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail>;
        fn add_books(&self, library: &LibraryId, files: &[PathBuf]) -> ApiResult<AddReport>;
        fn add_progress(&self, library: &LibraryId) -> ApiResult<Option<AddProgress>> = Ok(None);
        fn add_reviewed(
            &self,
            library: &LibraryId,
            choices: &[health::AddChoice],
        ) -> ApiResult<AddReport> = Ok(AddReport::default());
        fn check_files(&self, files: &[PathBuf]) -> Vec<FileCheck> = check_by_extension(files);
        fn book_file(&self, library: &LibraryId, book: BookId) -> ApiResult<PathBuf>;
    }
}

ReadingCalls {
    plain {
        Reading saves_field SetShelf
        fn set_shelf(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
            shelf: text,
            on: copy bool,
        ) -> ApiResult<()>;
        // A rating goes to the read that a queued status made: after the queue.
        Reading saves_field SetRating
        fn set_rating(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
            rating: copy Option<u8>,
        ) -> ApiResult<()>;
        Reading saves_review SetReview
        fn set_review(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
            review: owned Option<String>,
        ) -> ApiResult<()>;
        Reading changes_review ChangeReview
        fn change_review(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
            change: by_ref ReviewChange,
        ) -> ApiResult<ReviewAnswer> =
            match self.book(library, book) {
                Ok(detail) if !change.may_replace(detail.review.as_deref()) => {
                    Ok(ReviewAnswer::Other(detail.review))
                }
                _ => self
                    .set_review(library, book, change.review.clone())
                    .map(|()| ReviewAnswer::Stored),
            };
        Reading saves_field SetReviewSpoilers
        fn set_review_spoilers(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
            spoilers: copy bool,
        ) -> ApiResult<()>;
        Reading saves_shelf SetBooksShelf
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
        Reading after_queue SaveSmartShelf
        fn save_smart_shelf(
            &self,
            library: by_ref LibraryId,
            id: opt_text,
            name: text,
            rules: by_ref SmartRules,
        ) -> ApiResult<SmartShelf>;
        Reading after_queue RemoveSmartShelf
        fn remove_smart_shelf(&self, library: by_ref LibraryId, id: text) -> ApiResult<()> = Ok(());
        Reading after_queue RenameShelf
        fn rename_shelf(
            &self,
            library: by_ref LibraryId,
            shelf: text,
            name: text,
        ) -> ApiResult<()> = Ok(());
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
        Admin lib LookupMetadata
        fn lookup_metadata(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
            query: opt_ref FetchQuery,
        ) -> ApiResult<MetadataLookup>;
        Admin lib StartFindCovers
        fn start_find_covers(
            &self,
            library: by_ref LibraryId,
            books: list BookId,
        ) -> ApiResult<Job>;
        Admin lib ApplyFoundCovers
        fn apply_found_covers(
            &self,
            job: copy JobId,
            books: list BookId,
        ) -> ApiResult<AppliedFound>;
        Admin lib FetchTallerCover
        fn fetch_taller_cover(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
        ) -> ApiResult<Option<CoverImage>>;
        Guest lib BookAccessibility
        fn book_accessibility(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
        ) -> ApiResult<BookAccessibility> = Ok(BookAccessibility::default());
    }
    special {
        fn edit_details(
            &self,
            library: &LibraryId,
            book: BookId,
            edit: &BookEdit,
        ) -> ApiResult<EditReport>;
        fn cover_image(
            &self,
            library: &LibraryId,
            book: BookId,
            source: &CoverSource,
        ) -> ApiResult<CoverImage>;
        fn spine_image(
            &self,
            library: &LibraryId,
            book: BookId,
            source: &SpineSource,
        ) -> ApiResult<SpinePreview>;
        fn found_covers(&self, job: JobId) -> ApiResult<FoundCovers> =
            // Not UI text: the answer of a fake.
            Err(ApiError::not_found("no such job"));
        /// Writes the changes of an open sheet "Edit details" to the disk of this computer, in the place
        /// of the ones that the disk has for the same books. `None` takes those off it.
        fn keep_typed_details(&self, sheet: &SheetOf, typed: Option<&TypedDetails>) -> ApiResult<()> =
            Ok(());
        /// The newest changes are last.
        fn typed_details(&self) -> ApiResult<Vec<TypedDetails>> = Ok(Vec::new());
    }
}

SyncCalls {
    plain {
        Guest or_default RecentSyncs
        fn recent_syncs(
            &self,
            library: by_ref LibraryId,
            limit: copy u32,
        ) -> ApiResult<Vec<SyncRecord>> = Ok(Vec::new());
        Reading lib RenameDevice
        fn rename_device(&self, key: text, name: opt_text) -> ApiResult<()>;
        Guest or_default Services
        fn services(&self) -> ApiResult<Vec<ServiceInfo>>;
        Admin lib BeginConnect
        fn begin_connect(&self, service: text) -> ApiResult<AuthStart>;
        Admin lib FinishConnect
        fn finish_connect(&self, service: text) -> ApiResult<()>;
        Admin lib DisconnectService
        fn disconnect_service(&self, service: text) -> ApiResult<()>;
        Admin lib SetServiceKey
        fn set_service_key(&self, service: text, key: by_ref ServiceKey) -> ApiResult<()>;
        Admin lib RemoveServiceKey
        fn remove_service_key(&self, service: text) -> ApiResult<()>;
        Admin after_queue PreviewServiceSync
        fn preview_service_sync(
            &self,
            library: by_ref LibraryId,
            service: text,
        ) -> ApiResult<ServiceSyncPreview>;
        Admin after_queue SyncService
        fn sync_service(
            &self,
            library: by_ref LibraryId,
            service: text,
            changes: list ServiceChange,
        ) -> ApiResult<ServiceSyncReport>;
        Admin after_queue PreviewGoodreadsImport
        fn preview_goodreads_import(
            &self,
            library: by_ref LibraryId,
            export: text,
        ) -> ApiResult<GoodreadsImportPreview>;
        Admin after_queue ImportGoodreads
        fn import_goodreads(
            &self,
            library: by_ref LibraryId,
            export: text,
            changes: list ServiceChange,
        ) -> ApiResult<ServiceSyncReport>;
        Admin after_queue SendServiceProgress
        fn send_service_progress(
            &self,
            library: by_ref LibraryId,
            service: text,
            book: copy BookId,
        ) -> ApiResult<ServiceProgressSent>;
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
        fn send_to_device(&self, library: &LibraryId, books: &[BookId]) -> ApiResult<SendReport>;
        /// `replace_other`: the user agreed to lose what [`DeviceFile::other_program`] names.
        /// Without it, the new file goes beside the old one.
        fn send_to_mounted_device(
            &self,
            library: &LibraryId,
            books: &[BookId],
            device: &std::path::Path,
            replace_other: bool,
        ) -> ApiResult<SendReport>;
        fn detect_devices(&self) -> ApiResult<Vec<DeviceInfo>>;
        fn preview_device_sync(
            &self,
            library: &LibraryId,
            device: &std::path::Path,
            direction: SyncDirection,
        ) -> ApiResult<SyncPreview>;
        fn apply_device_sync(
            &self,
            library: &LibraryId,
            preview: u64,
            choices: &SyncChoices,
        ) -> ApiResult<SyncReport>;
        fn device_books(&self, library: &LibraryId) -> ApiResult<DeviceContents>;
        fn mounted_device_books(
            &self,
            library: &LibraryId,
            device: &std::path::Path,
        ) -> ApiResult<DeviceContents>;
        fn device_import_books(
            &self,
            library: &LibraryId,
            device: &std::path::Path,
        ) -> ApiResult<DeviceImportBooks> = Ok(DeviceImportBooks::default());
        fn device_import_looks(
            &self,
            device: &std::path::Path,
            keys: &[String],
        ) -> ApiResult<Vec<DeviceImportLook>> =
            Ok(vec![DeviceImportLook::default(); keys.len()]);
        fn import_device_books(
            &self,
            library: &LibraryId,
            device: &std::path::Path,
            keys: &[String],
        ) -> ApiResult<DeviceImportReport> = Ok(DeviceImportReport::default());
        fn device_options(&self) -> ApiResult<DeviceOptions>;
        fn set_device_options(&self, options: DeviceOptions) -> ApiResult<()>;
        fn sync_counts(
            &self,
            library: &LibraryId,
            device: &std::path::Path,
        ) -> ApiResult<SyncCounts>;
        fn preview_device_sync_with(
            &self,
            library: &LibraryId,
            device: &std::path::Path,
            direction: SyncDirection,
            options: &DeviceOptions,
        ) -> ApiResult<SyncPreview> = self.preview_device_sync(library, device, direction);
        fn eject_device(&self, device: &std::path::Path) -> ApiResult<()>;
        fn known_devices(&self) -> ApiResult<Vec<KnownDevice>> = Ok(Vec::new());
        fn forget_device(&self, key: &str) -> ApiResult<()>;
        fn device_options_for(&self, key: &str) -> ApiResult<DeviceOptions> = self.device_options();
        fn set_device_options_for(&self, key: &str, options: DeviceOptions) -> ApiResult<()> =
            self.set_device_options(options);
        fn on_device_connect(&self) -> ApiResult<OnDeviceConnect> = Ok(OnDeviceConnect::default());
        fn set_on_device_connect(&self, action: OnDeviceConnect) -> ApiResult<()>;
        fn device_files(&self, library: &LibraryId, book: BookId) -> ApiResult<Vec<DeviceFile>> =
            Ok(Vec::new());
        fn remove_from_device(
            &self,
            library: &LibraryId,
            book: BookId,
            device: &std::path::Path,
        ) -> ApiResult<()>;
        fn device_backups_folder(&self) -> ApiResult<PathBuf>;
        fn device_backups(&self) -> ApiResult<Vec<DeviceBackup>> = Ok(Vec::new());
        fn restore_device_backup(
            &self,
            device: &std::path::Path,
            backup: &str,
        ) -> ApiResult<RestoreReport> =
            // Not UI text: the answer of a fake.
            Err(ApiError::other("no restore"));
    }
}

ReaderCalls {
    plain {
        /// `file` is the name of the blob, `<hash>.<extension>`.
        Guest lib BookWithFile
        fn book_with_file(
            &self,
            library: by_ref LibraryId,
            file: text,
        ) -> ApiResult<Option<BookId>> = Ok(None);
        Reading lib OpenPosition
        fn open_position(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
        ) -> ApiResult<Option<ReadingPosition>> = Ok(None);
        Guest with_queued_place ComicBook
        fn comic_book(&self, library: by_ref LibraryId, book: copy BookId) -> ApiResult<ComicBook>;
        Reading after_queue PutBookmark
        fn put_bookmark(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
            bookmark: by_ref Bookmark,
        ) -> ApiResult<()> = Ok(());
        Reading lib ReaderPageStarts
        fn reader_page_starts(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
        ) -> ApiResult<Option<PageStarts>> = Ok(None);
        Reading lib SetReaderPageStarts
        fn set_reader_page_starts(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
            starts: by_ref PageStarts,
        ) -> ApiResult<()> = Ok(());
    }
    special {
        fn open_reader(&self, library: &LibraryId, book: BookId) -> ApiResult<ReaderBook>;
        /// For a program beside the app: both are one reader of the server, so an open or a close
        /// by the program would end the reading of the user in the app.
        fn reader_book(&self, library: &LibraryId, book: BookId) -> ApiResult<ReaderBook>;
        /// The core cannot tell a private reading by its missing position: a normal reader stores
        /// no position before the first page turn.
        fn open_reader_privately(
            &self,
            library: &LibraryId,
            book: BookId,
        ) -> ApiResult<ReaderBook> = PartialBackend::open_reader(self, library, book);
        fn reader_chapter(
            &self,
            library: &LibraryId,
            book: BookId,
            index: u32,
        ) -> ApiResult<RenderChapter>;
        fn open_comic(&self, library: &LibraryId, book: BookId) -> ApiResult<ComicBook> =
            // Not UI text: the answer of a fake.
            Err(ApiError::invalid("the book is not a comic"));
        fn open_comic_privately(
            &self,
            library: &LibraryId,
            book: BookId,
        ) -> ApiResult<ComicBook> = PartialBackend::open_comic(self, library, book);
        fn comic_page(&self, library: &LibraryId, book: BookId, index: u32) -> ApiResult<PathBuf> =
            // Not UI text: the answer of a fake.
            Err(ApiError::invalid("the book is not a comic"));
        /// Call it after the last [`ReaderCalls::set_reading_position`].
        fn close_reader(&self, library: &LibraryId, book: BookId) -> ApiResult<()> = Ok(());
        fn open_file(&self, path: &Path, current: Option<&LibraryId>) -> ApiResult<FileOpening> =
            // Not UI text: the answer of a fake.
            Err(ApiError::invalid("this backend opens no file"));
        fn file_chapter(&self, file: FileId, index: u32) -> ApiResult<RenderChapter> =
            // Not UI text: the answer of a fake.
            Err(ApiError::invalid("this backend opens no file"));
        fn file_page(&self, file: FileId, index: u32) -> ApiResult<PathBuf> =
            // Not UI text: the answer of a fake.
            Err(ApiError::invalid("this backend opens no file"));
        fn search_file(&self, file: FileId, query: &str) -> ApiResult<BookSearch> =
            // Not UI text: the answer of a fake.
            Err(ApiError::invalid("this backend opens no file"));
        fn file_contexts(&self, file: FileId, matches: &[BookMatch]) -> ApiResult<Vec<MatchContext>> =
            // Not UI text: the answer of a fake.
            Err(ApiError::invalid("this backend opens no file"));
        fn close_file(&self, file: FileId) -> ApiResult<()> = Ok(());
        fn set_reading_position(
            &self,
            library: &LibraryId,
            book: BookId,
            position: &ReadingPosition,
        ) -> ApiResult<()>;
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
        fn remove_bookmark(&self, library: &LibraryId, book: BookId, id: &str) -> ApiResult<()> =
            Ok(());
        fn reading_time_left(
            &self,
            library: &LibraryId,
            book: BookId,
            position: &ReadingPosition,
        ) -> ApiResult<TimeLeft> = Ok(TimeLeft::default());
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
        fn match_contexts(
            &self,
            library: &LibraryId,
            book: BookId,
            matches: &[BookMatch],
        ) -> ApiResult<Vec<MatchContext>> = Ok(Vec::new());
    }
}

NotebookCalls {
    plain {
        Guest lib SearchHighlights
        fn search_highlights(
            &self,
            library: by_ref LibraryId,
            query: text,
        ) -> ApiResult<Vec<HighlightHits>> = Ok(Vec::new());
        Guest or_default NotebookCounts
        fn notebook_counts(&self, library: by_ref LibraryId) -> ApiResult<NotebookCounts> =
            Ok(NotebookCounts::default());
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
        fn update_highlight(
            &self,
            library: &LibraryId,
            book: BookId,
            id: &str,
            change: &HighlightChange,
        ) -> ApiResult<ChangedNote>;
        fn highlight_to_delete(
            &self,
            library: &LibraryId,
            book: BookId,
            shown: &Annotation,
        ) -> ApiResult<Option<Annotation>> = Ok(self.book(library, book)?.into_highlight(&shown.id));
        fn delete_highlight(&self, library: &LibraryId, book: BookId, id: &str) -> ApiResult<()>;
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
        fn save_word(&self, term: &str, library: &LibraryId, book: BookId) -> ApiResult<()>;
        fn my_words(&self, book: Option<&WordBook>) -> ApiResult<MyWords> = Ok(MyWords::default());
        fn search_words(&self, book: Option<&WordBook>, query: &str) -> ApiResult<MyWords> =
            Ok(self.my_words(book)?.matching(query));
        /// Writes the notes to the disk of this computer, and takes one text for each `old` one off it in
        /// the same step. Without `store_waiting_notes`, their libraries get them after the next start.
        fn keep_waiting_notes(&self, notes: &[WaitingNote], old: &[WaitingNote]) -> ApiResult<()> =
            Ok(());
        /// Gives the notes that neither the library nor the disk of this computer took.
        fn store_waiting_notes(&self, notes: &[WaitingNote]) -> Vec<WaitingNote> = Vec::new();
        /// Gives the end of each note. No note goes to the disk of this computer.
        fn store_notes_in_libraries(&self, notes: &[WaitingNote]) -> Vec<NoteEnd> =
            NoteEnd::of_each(notes, &self.store_waiting_notes(notes));
        /// From then on, a library gets its waiting notes before its first book. Only the app calls it:
        /// `readwyn-cli` does not know the pages that the app shows.
        fn waiting_notes_come_first(&self) -> ApiResult<()> = Ok(());
        fn keep_undecided_review(&self, review: &WaitingNote, over: &[WaitingNote]) -> ApiResult<()> =
            self.keep_waiting_notes(std::slice::from_ref(review), over);
        /// The last one can be a review that the library did not take yet: the page shows it instead of
        /// `stored`.
        fn waiting_reviews(
            &self,
            library: &LibraryId,
            book: BookId,
            stored: Option<&str>,
        ) -> Vec<WaitingNote> = Vec::new();
        /// Does nothing for a library of which the app already shows a book.
        fn store_notes_of_last_run(&self) -> ApiResult<()> = Ok(());
    }
}

DictionaryCalls {
    plain {
        Guest lib BookVoice
        fn book_voice(&self, library: by_ref LibraryId, book: copy BookId) -> ApiResult<BookVoice> =
            Ok(BookVoice::default());
    }
    special {
        /// `position` counts characters.
        fn look_up(&self, paragraph: &str, position: u32) -> ApiResult<Option<Lookup>> = Ok(None);
        fn look_up_in(
            &self,
            paragraph: &str,
            position: u32,
            source: &str,
        ) -> ApiResult<Option<Lookup>> = self.look_up(paragraph, position);
        fn dictionaries(&self) -> ApiResult<Vec<DictionaryInfo>> = Ok(Vec::new());
        fn set_dictionary_order(&self, names: &[String]) -> ApiResult<()>;
        fn download_dictionary(&self, name: &str) -> ApiResult<()>;
        fn stop_dictionary_download(&self, name: &str) -> ApiResult<()> = Ok(());
        fn remove_dictionary(&self, name: &str) -> ApiResult<()>;
        /// It returns when the speech ends or [`DictionaryCalls::stop_speaking`] stops it.
        fn speak(&self, text: &str, book: Option<&WordBook>) -> ApiResult<()>;
        fn stop_speaking(&self) -> ApiResult<()> = Ok(());
        /// `language` is an ISO 639-2 code such as `eng`, or a BCP 47 tag.
        fn voices(&self, language: &str) -> ApiResult<Vec<String>> = Ok(Vec::new());
        fn speak_settings(&self, languages: &[String]) -> ApiResult<SpeakSettings> =
            Ok(SpeakSettings::default());
        fn add_speak_language(&self, language: &str) -> ApiResult<()> = Ok(());
        /// `language` is a BCP 47 primary tag. `None` is Automatic.
        fn set_language_voice(&self, language: &str, voice: Option<&str>) -> ApiResult<()> =
            Ok(());
        fn download_voice_pack(&self, pack: &str) -> ApiResult<()> = Ok(());
        fn stop_voice_pack_download(&self, pack: &str) -> ApiResult<()> = Ok(());
        fn remove_voice_pack(&self, pack: &str) -> ApiResult<()> = Ok(());
        fn play_voice_sample(&self, voice: &str) -> ApiResult<()> = Ok(());
        fn ready_voices(&self, language: &str) -> ApiResult<Vec<VoiceOption>> = Ok(Vec::new());
        fn listen(&self, request: &ListenRequest) -> ApiResult<ListenStart>;
        fn listen_state(&self) -> ApiResult<ListenState> = Ok(ListenState::default());
        fn listen_control(&self, turn: ListenTurn, control: &ListenControl) -> ApiResult<()> =
            Ok(());
        fn audiobook(&self, library: &LibraryId, book: BookId) -> ApiResult<AudiobookState> =
            Ok(AudiobookState::None {
                voice: None,
                voices: Vec::new(),
                automatic: false,
                kept: None,
            });
        fn create_audiobook(&self, library: &LibraryId, book: BookId) -> ApiResult<()>;
        fn stop_audiobook(&self, library: &LibraryId, book: BookId) -> ApiResult<()> = Ok(());
        fn remove_audiobook(&self, library: &LibraryId, book: BookId) -> ApiResult<()> = Ok(());
    }
}

ServerCalls {
    plain {
        Admin host SetListen
        fn set_listen(&self, address: copy ListenAddress, port: copy u16) -> ApiResult<()>;
        Admin host SetMenuBarIcon
        fn set_menu_bar_icon(&self, on: copy bool) -> ApiResult<()>;
        Admin host NewPairingCode
        fn new_pairing_code(&self, level: copy Level) -> ApiResult<PairingCode>;
        Admin host SetMacLevel
        fn set_mac_level(&self, id: text, level: copy Level) -> ApiResult<()>;
        Admin host SetGuestSees
        fn set_guest_sees(&self, sees: copy GuestSees) -> ApiResult<()>;
        Admin host RemoveMac
        fn remove_mac(&self, id: text) -> ApiResult<()>;
        Admin host SetReaderAppSharing
        fn set_reader_app_sharing(&self, on: copy bool) -> ApiResult<()>;
        Admin host SetReaderAppPort
        fn set_reader_app_port(&self, port: copy u16) -> ApiResult<()>;
        Admin host SetReaderAppNames
        fn set_reader_app_names(&self, names: list String) -> ApiResult<()>;
        Admin host AddReaderApp
        fn add_reader_app(
            &self,
            name: text,
            currently_reading: copy bool,
        ) -> ApiResult<NewReaderApp>;
        Admin host SetReaderAppCurrentlyReading
        fn set_reader_app_currently_reading(&self, id: text, on: copy bool) -> ApiResult<()>;
        Admin host RemoveReaderApp
        fn remove_reader_app(&self, id: text) -> ApiResult<()>;
    }
    special {
        fn connection(&self) -> ApiResult<Connection> =
            // Not UI text: the answer of a fake.
            Ok(Connection::this_mac(system::words("This Mac")));
        fn server_status(&self) -> ApiResult<ServerStatus>;
        fn set_server_enabled(&self, on: bool) -> ApiResult<()>;
        fn reset_damaged_file(&self, file: DamagedFile) -> ApiResult<()> = Ok(());
        fn connected_macs(&self) -> ApiResult<ConnectedMacs> = Ok(ConnectedMacs::default());
        /// `at` is the [`PairRequest::at`] of the request that the owner saw: another request of
        /// the same Mac can have replaced it.
        fn answer_request(
            &self,
            id: &str,
            at: Timestamp,
            allow: bool,
            level: Level,
        ) -> ApiResult<()>;
        fn reader_apps(&self) -> ApiResult<ReaderApps> = Ok(ReaderApps::default());
        fn connect_to(&self, address: &str) -> ApiResult<Connection>;
        fn pair_with_code(&self, code: &str) -> ApiResult<Connection>;
        fn ask_to_pair(&self) -> ApiResult<Connection>;
        fn use_this_mac(&self) -> ApiResult<Connection>;
        fn forget_server(&self, server_id: &str) -> ApiResult<Connection>;
        fn check_connection(&self) -> ApiResult<Connection> = self.connection();
        /// `None`: the libraries never move to another server.
        fn chosen_server(&self) -> Option<Arc<dyn ChosenServer>> = None;
        /// The computer that gets the calls of this thread. `None`: it is not known.
        fn computer_of_calls(&self) -> Option<Computer> = None;
        fn ask_for_level(&self, level: Level) -> ApiResult<Connection>;
        fn answer_access_request(
            &self,
            id: &str,
            allow: bool,
            level: Level,
            at: Timestamp,
        ) -> ApiResult<()>;
        fn pending_changes(&self) -> ApiResult<PendingChanges> = Ok(PendingChanges::default());
        fn take_refused_books(&self) -> ApiResult<Vec<RefusedBook>> = Ok(Vec::new());
        /// The notes stay after the call.
        fn refused_notes(&self) -> ApiResult<Vec<RefusedNote>> = Ok(Vec::new());
        fn end_refused_notes(&self, ids: &[String]) -> ApiResult<()> = Ok(());
    }
}

OfflineCalls {
    plain {
    }
    special {
        fn set_available_offline(
            &self,
            library: &LibraryId,
            book: BookId,
            on: bool,
        ) -> ApiResult<()>;
        fn offline_books(&self, library: &LibraryId) -> ApiResult<Vec<BookId>> = Ok(Vec::new());
        fn offline_storage(&self) -> ApiResult<OfflineBooks> = Ok(OfflineBooks::default());
        fn remove_offline_books(&self) -> ApiResult<()> = Ok(());
        /// A change whose answer was lost goes again with the same `mark`, and the server then
        /// changes nothing. Only [`Queued::Update`] gives a note.
        fn send_queued(&self, mark: &str, change: &Queued) -> ApiResult<ChangedNote>;
    }
}

StatsCalls {
    plain {
    }
    special {
        fn reading_stats(&self, query: &StatsQuery) -> ApiResult<ReadingStats> =
            // Not UI text: the answer of a fake.
            Err(ApiError::not_found("no reading stats"));
        fn year_review(&self, query: &StatsQuery, year: i32) -> ApiResult<YearReview> =
            // Not UI text: the answer of a fake.
            Err(ApiError::not_found("no year in review"));
        fn year_review_card(&self, library: &LibraryId) -> ApiResult<Option<ReviewTeaser>> =
            Ok(None);
        fn close_year_review_card(&self, library: &LibraryId, year: i32) -> ApiResult<()> = Ok(());
    }
}

Library3dCalls {
    plain {
        Guest lib Library3dCover
        fn library_3d_cover(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
        ) -> ApiResult<Option<Vec<u8>>> = Ok(None);
        Guest lib Library3dSpines
        fn library_3d_spines(
            &self,
            library: by_ref LibraryId,
            books: list BookId,
        ) -> ApiResult<Vec<Option<Library3dSpine>>> = Ok(vec![None; books.len()]);
    }
    special {
        fn library_3d_settings(&self) -> ApiResult<Library3dSettings> =
            Ok(Library3dSettings::default());
        fn set_library_3d_settings(&self, settings: &Library3dSettings) -> ApiResult<()> = Ok(());
        fn library_3d_books(&self, library: &LibraryId) -> ApiResult<Vec<Library3dBook>> =
            Ok(Vec::new());
        fn library_3d_materials(&self, tier: Option<&str>) -> ApiResult<Library3dMaterials> =
            Ok(Library3dMaterials::default());
        fn download_library_3d_materials(&self, tier: &str) -> ApiResult<()> = Ok(());
        fn stop_library_3d_materials_download(&self) -> ApiResult<()> = Ok(());
        fn remove_library_3d_materials(&self) -> ApiResult<()> = Ok(());
    }
}

BookSourceCalls {
    plain {
        Admin lib BooksWithFiles
        fn books_with_files(
            &self,
            library: by_ref LibraryId,
            files: list FileHash,
        ) -> ApiResult<std::collections::BTreeMap<FileHash, BookId>> = Ok(std::collections::BTreeMap::new());
    }
    // The queue and the cache of the lists are on the computer of the user, also if the library is
    // on another computer.
    special {
        fn book_sources(&self) -> ApiResult<Vec<BookSource>> = Ok(Vec::new());
        /// Asks the server of the source at each call: only its page calls it. A lost connection is
        /// a state of the list, not an error.
        fn book_list(&self, source: &str) -> ApiResult<BookList>;
        /// The entries of the last good list on this computer. It asks no server, so the page shows
        /// them while [`Self::book_list`] waits for the answer.
        fn kept_book_list(&self, source: &str) -> ApiResult<Option<Vec<BookEntry>>> = Ok(None);
        /// `None`: there is no cover now, and a later call can find it.
        fn book_source_cover(
            &self,
            source: &str,
            cover: &SourceFile,
        ) -> ApiResult<Option<BookSourceCover>> = Ok(None);
        /// Continues also a stopped queue. A book that the queue already holds for this library
        /// stays there once, and a failed one gets a new try.
        fn start_book_downloads(
            &self,
            source: &str,
            books: &[BookEntry],
            library: &LibraryId,
        ) -> ApiResult<()>;
        fn book_queue(&self) -> ApiResult<BookQueue> = Ok(BookQueue::default());
        fn control_book_queue(&self, control: &BookQueueControl) -> ApiResult<()> = Ok(());
    }
}

HealthCalls {
    plain {
        Admin lib StartHealthFetch
        fn start_health_fetch(
            &self,
            library: by_ref LibraryId,
            check: copy health::Check,
        ) -> ApiResult<Job>;
        Admin lib StartFetchDetails
        fn start_fetch_details(
            &self,
            library: by_ref LibraryId,
            books: list BookId,
        ) -> ApiResult<Job>;
        Admin lib ApplyFoundDetails
        fn apply_found_details(
            &self,
            job: copy JobId,
            picks: list health::FieldPick,
        ) -> ApiResult<AppliedFound>;
        Admin lib CheckLibraryFiles
        fn check_library_files(&self, library: by_ref LibraryId) -> ApiResult<u32> = Ok(0);
        Admin lib SetNotDuplicates
        fn set_not_duplicates(
            &self,
            library: by_ref LibraryId,
            books: list BookId,
        ) -> ApiResult<()>;
        Admin lib UndoNotDuplicates
        fn undo_not_duplicates(
            &self,
            library: by_ref LibraryId,
            books: list BookId,
        ) -> ApiResult<()> = Ok(());
        Reading lib DuplicateGroups
        fn duplicate_groups(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
        ) -> ApiResult<Vec<Vec<BookId>>> = Ok(Vec::new());
        Reading lib MergePlan
        fn merge_plan(
            &self,
            library: by_ref LibraryId,
            keep: copy BookId,
            others: list BookId,
        ) -> ApiResult<health::MergePlan>;
        Admin removes MergeDuplicates
        fn merge_duplicates(
            &self,
            library: by_ref LibraryId,
            merge: by_ref health::BookMerge,
        ) -> ApiResult<()>;
        Admin lib IgnoreFinding
        fn ignore_finding(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
            check: copy health::Check,
            ignored: copy bool,
        ) -> ApiResult<()>;
        Reading lib PreviewFix
        fn preview_fix(
            &self,
            library: by_ref LibraryId,
            request: by_ref health::FixRequest,
        ) -> ApiResult<health::FixPreview> = Ok(health::FixPreview::default());
        Admin lib ApplyFix
        fn apply_fix(
            &self,
            library: by_ref LibraryId,
            changes: list health::FixChange,
        ) -> ApiResult<()>;
        Admin lib SetHealthFields
        fn set_health_fields(&self, fields: list health::DetailField) -> ApiResult<()>;
        Admin removes MergeBooks
        fn merge_books(
            &self,
            library: by_ref LibraryId,
            request: by_ref MergeRequest,
        ) -> ApiResult<MergeReport>;
        Admin lib SplitOutline
        fn split_outline(
            &self,
            library: by_ref LibraryId,
            book: copy BookId,
        ) -> ApiResult<SplitOutline>;
        Admin removes SplitBook
        fn split_book(
            &self,
            library: by_ref LibraryId,
            request: by_ref SplitRequest,
        ) -> ApiResult<SplitReport>;
    }
    special {
        fn library_health(&self, library: &LibraryId) -> ApiResult<health::LibraryHealth> =
            Ok(health::LibraryHealth::default());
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
        fn found_details(&self, job: JobId) -> ApiResult<health::FoundDetails> =
            // Not UI text: the answer of a fake.
            Err(ApiError::not_found("no such job"));
    }
}

AppCalls {
    plain {
    }
    special {
        fn sandboxed(&self) -> bool = false;
        fn remember_folder(&self, folder: &std::path::Path, with: FolderUse) -> ApiResult<()> = Ok(());
        fn reader_settings(&self) -> ApiResult<ReaderSettings>;
        fn set_reader_settings(&self, settings: ReaderSettings) -> ApiResult<()>;
        fn reader_fonts(&self) -> ApiResult<StoredFonts> = Ok(StoredFonts::default());
        fn add_reader_font(&self, file: &std::path::Path) -> ApiResult<FontAdd>;
        /// `only`: `None` removes each face file of the font.
        fn remove_reader_font(&self, id: u64, only: Option<&[std::path::PathBuf]>)
            -> ApiResult<()> = Ok(());
        fn appearance(&self) -> ApiResult<Appearance>;
        fn set_appearance(&self, appearance: Appearance) -> ApiResult<()>;
        fn accent_icon(&self, accent: Accent, program: &std::path::Path)
            -> ApiResult<Option<std::path::PathBuf>> = Ok(None);
        fn download_accent_icon(&self, accent: Accent, program: &std::path::Path)
            -> ApiResult<std::path::PathBuf>;
        fn update_notices(&self) -> ApiResult<Vec<UpdateNotice>> = Ok(Vec::new());
        fn dismiss_update(&self, kind: UpdateKind, version: &str) -> ApiResult<()> = Ok(());
        fn crash_report(&self) -> ApiResult<Option<CrashReport>> = Ok(None);
        fn dismiss_crash_report(&self, report: &CrashReport) -> ApiResult<()> = Ok(());
        fn command_line(&self) -> ApiResult<Option<CommandLine>> = Ok(None);
        fn install_command_line(&self) -> ApiResult<CommandLine>;
        fn command_line_folders(&self) -> ApiResult<Vec<std::path::PathBuf>> = Ok(Vec::new());
        fn allow_command_line_folder(&self, folder: &std::path::Path)
            -> ApiResult<Vec<std::path::PathBuf>> = Ok(Vec::new());
        fn remove_command_line_folder(&self, folder: &std::path::Path)
            -> ApiResult<Vec<std::path::PathBuf>> = Ok(Vec::new());
        fn language_setting(&self) -> ApiResult<LanguageSetting> = Ok(LanguageSetting::default());
        fn set_language(&self, language: Option<&str>) -> ApiResult<()> = Ok(());
        fn close_language_offer(&self, language: &str) -> ApiResult<()> = Ok(());
        fn script_fonts(&self) -> ApiResult<Vec<ScriptFont>> = Ok(Vec::new());
        fn download_script_font(&self, script: Script) -> ApiResult<()> = Ok(());
        fn stop_script_font_download(&self, script: Script) -> ApiResult<()> = Ok(());
        fn remove_script_font(&self, script: Script) -> ApiResult<()> = Ok(());
        fn set_script_font_use(&self, script: Script, used: ScriptFontUse) -> ApiResult<()> =
            Ok(());
        fn script_font_faces(&self, script: Script) -> ApiResult<Vec<Vec<u8>>> = Ok(Vec::new());
    }
}

    } };
}

#[macro_export]
macro_rules! area_calls {
    ($area:ident, $callback:ident) => {
        $crate::backend_calls!($crate::select_area, $area, $callback);
    };
}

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
    (BookSourceCalls $cb:ident BookSourceCalls $body:tt $($rest:tt)*) => {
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

        /// Calls can block: the UI calls them off its main thread.
        pub trait Backend: Send + Sync $(+ $area)* {}

        impl<T: Send + Sync $(+ $area)*> Backend for T {}

        /// A real backend never implements this trait: a method that it misses would be no compile
        /// error.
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
