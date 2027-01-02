#![allow(dead_code)]

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use gpui::{
    AppContext as _, BackgroundExecutor, Bounds, Context, Entity, Modifiers, Pixels, Point, Render,
    ScrollDelta, ScrollWheelEvent, Size, TestAppContext, TouchPhase, VisualContext as _,
    VisualTestContext, Window, WindowBounds, WindowOptions, point, px, size,
};
use ryn_api::health::DetailField;
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::failure::{Place, Step};
use ryn_view::long_tasks::{LongTask, LongTasks};

mod a11y;
mod book_sources;
mod fixtures;
mod keys;
mod windows;

pub mod book_controls;
pub mod book_remove_device;
pub mod comic;
pub mod edit_key_in_a_sheet;
pub mod health;
pub mod health_run_of_each_library;
pub mod import_over_a_sheet;
pub mod languages;
pub mod library3d;
pub mod library_book_menu;
pub mod notebook;
pub mod pairing;
pub mod quit_over_other_views;
pub mod quit_while_a_change_of_the_library_is_open;
pub mod quit_while_a_store_is_open;
pub mod quit_while_importing;
pub mod reader_opened_file;
pub mod setting_not_stored;
pub mod smart_shelves;
pub mod speech_of_a_word;
pub mod updates;
pub mod voice_picker_closed;

pub use a11y::*;
pub use book_sources::*;
pub use fixtures::*;
pub use keys::*;
pub use windows::*;

pub type Shared<T> = Arc<Mutex<Vec<T>>>;
pub type SlowCall = Arc<Mutex<Option<BackgroundExecutor>>>;
pub type DuringCall = Arc<Mutex<Option<Box<dyn FnOnce() + Send>>>>;
pub type OnCall = Arc<Mutex<Option<Box<dyn FnOnce() + Send>>>>;
pub type OnHighlightEdit = Arc<Mutex<Option<Arc<dyn Fn(&str) + Send + Sync>>>>;
pub type OnHealthFields = Arc<Mutex<Option<Arc<dyn Fn(&[DetailField]) + Send + Sync>>>>;

pub fn app_step(line: &str) -> Step {
    Step::only(line, Place::App).with_line(line)
}

fn wait_for_others(call: &SlowCall) {
    let executor = call.lock().unwrap().take();
    if let Some(executor) = executor {
        executor.run_until_parked();
    }
}

fn call_back(call: &OnCall) {
    let run = call.lock().unwrap().take();
    if let Some(run) = run {
        run();
    }
}

fn unsupported<T>() -> ApiResult<T> {
    Err(ApiError::other("not in the layout data"))
}

pub fn row(id: u64, title: &str, authors: &[&str]) -> BookRow {
    BookRow {
        id: BookId(id),
        title: title.into(),
        authors: authors.iter().map(|a| a.to_string()).collect(),
        series: None,
        status: Some(ReadingStatus::CurrentlyReading),
        shelves: vec![],
        rating: Some(16),
        percent_read: Some(22.0),
        last_read: Some(Timestamp::parse_rfc3339("2025-09-21T10:00:00Z").unwrap()),
        date_added: Timestamp::parse_rfc3339("2024-01-15T10:00:00Z").unwrap(),
        languages: vec!["eng".into()],
        formats: vec![Format::Epub],
        readable: true,
        cover_path: None,
        thumb_path: None,
        highlights: 0,
        notes: 0,
        reviewed: false,
        series_group: None,
    }
}

pub fn detail(row: BookRow) -> BookDetail {
    BookDetail {
        spine: None,
        file_spine: false,
        narrated: false,
        guest_sees: None,
        row,
        description: Some("A short description.".into()),
        publisher: Some("Blackwood".into()),
        pubdate: Some("1871-12-01".into()),
        identifiers: BTreeMap::from([("isbn".into(), "9780141439549".into())]),
        genres: vec!["Fiction".into()],
        tags: vec![],
        page_count: Some(880),
        page_count_estimated: true,
        word_count: Some(316_000),
        time_spent_seconds: Some(28_200),
        rest_of_book_estimate_seconds: Some(97_200),
        review: None,
        reads: vec![],
        annotations: vec![],
        bookmarks: vec![],
        files: vec![],
        extra: BTreeMap::new(),
        voice: BookVoice::default(),
        review_spoilers: false,
        service_reviews: Vec::new(),
        service_progress: Vec::new(),
        word_count_at: None,
        metadata_fetched: None,
        origin: Default::default(),
        time_left_seconds: None,
        comic: None,
        section: Default::default(),
    }
}

pub fn long_detail(row: BookRow) -> BookDetail {
    let file = |format, name: &str, size| FileInfo {
        format,
        path: PathBuf::from(format!("/books/{name}")),
        content_hash: "0".repeat(64),
        size,
        original_name: Some(name.into()),
        converted_from: None,
        added: None,
    };
    let read = |number, outcome| ReadRecord {
        number,
        started: Some(Timestamp(
            1_700_000_000_000 + number as i64 * 10_000_000_000,
        )),
        finished: Some(Timestamp(
            1_700_000_000_000 + number as i64 * 11_000_000_000,
        )),
        outcome,
        rating: None,
    };
    BookDetail {
        identifiers: BTreeMap::from([
            ("isbn".into(), "9780141439549".into()),
            ("google".into(), "aBcDeFgHiJkL".into()),
            ("amazon".into(), "B00ABCDEFG".into()),
            ("goodreads".into(), "19089".into()),
            (
                "uri".into(),
                "urn:uuid:2f6c9a3e-1b2c-4d5e-8f9a-0b1c2d3e4f5a-and-a-long-tail".into(),
            ),
            ("mobi-asin".into(), "B000FC2L1Q".into()),
        ]),
        genres: vec![
            "Classics".into(),
            "Fiction / Literary".into(),
            "Historical Fiction".into(),
            "Literature".into(),
            "Novels".into(),
            "British Literature".into(),
            "Fiction / Science Fiction / Action & Adventure".into(),
        ],
        tags: vec![
            "classic".into(),
            "favourite".into(),
            "re-read".into(),
            "19th century".into(),
            "england".into(),
            "marriage".into(),
            "provincial life".into(),
            "book club 2025".into(),
        ],
        reads: vec![
            read(1, ReadOutcome::Finished),
            read(2, ReadOutcome::Abandoned),
            read(3, ReadOutcome::Finished),
            read(4, ReadOutcome::InProgress),
        ],
        files: vec![
            file(
                Format::Epub,
                "Middlemarch - George Eliot (Penguin Classics, annotated edition with notes).epub",
                412_000,
            ),
            file(
                Format::Pdf,
                "Middlemarch_scan_from_the_library_2009_second_printing_with_plates.pdf",
                12_000_000,
            ),
        ],
        ..detail(row)
    }
}

pub type SmartSave = (Option<String>, String, SmartRules);

pub type Added = (LibraryId, Vec<PathBuf>);

pub struct Fake {
    pub libraries: Vec<LibraryInfo>,
    pub deleted_libraries: Shared<LibraryId>,
    pub rows: Vec<BookRow>,
    pub details: Shared<BookDetail>,
    pub facets: Facets,
    pub sync: Option<SyncPreview>,
    pub syncs_read: Shared<PathBuf>,
    pub sync_report: Option<SyncReport>,
    pub known_devices: Vec<KnownDevice>,
    pub synced_rows: Option<Vec<BookRow>>,
    pub syncs_applied: Shared<(u64, SyncChoices)>,
    pub shelved: Shared<(BookId, String, bool)>,
    pub words: MyWords,
    pub removed_words: Shared<String>,
    pub voice: BookVoice,
    pub voices: Vec<String>,
    pub reader: Option<(ReaderBook, RenderChapter)>,
    pub book_matches: Vec<BookMatch>,
    pub failing_chapters: Vec<u32>,
    pub chapter_failures: Arc<Mutex<HashMap<u32, u32>>>,
    pub chapter_calls: Arc<Mutex<HashMap<u32, u32>>>,
    pub book_context: Option<MatchContext>,
    pub book_find_failures: Arc<Mutex<u32>>,
    pub context_calls: Shared<usize>,
    pub failing_sample: bool,
    pub lookup: Option<Lookup>,
    pub picked_lookup: Option<Lookup>,
    pub spoken: Shared<String>,
    pub stops: Arc<Mutex<usize>>,
    pub opens: Arc<Mutex<usize>>,
    pub closes: Arc<Mutex<usize>>,
    pub closed_books: Shared<BookId>,
    pub on_close: OnCall,
    pub on_book_voice: OnCall,
    pub on_taller_cover: OnCall,
    pub on_library_stats: OnCall,
    pub on_add_books: OnCall,
    pub on_open_reader: OnCall,
    pub on_reader_settings: OnCall,
    pub option_reads: Arc<AtomicUsize>,
    pub on_store_place: OnCall,
    /// The library then answers with the last place that it stored.
    pub keeps_places: bool,
    /// Another reader stores the place before the read of a book with this number.
    pub other_place: Arc<Mutex<Option<(usize, ReadingPosition)>>>,
    pub on_highlight_edit: OnHighlightEdit,
    pub on_rating: OnCall,
    pub device_files: Vec<DeviceFile>,
    pub removed_from_device: Arc<Mutex<Vec<(BookId, PathBuf)>>>,
    pub removals: Shared<(&'static str, Vec<BookId>)>,
    pub stored_changes: Shared<String>,
    pub progress_set: Shared<(BookId, f32)>,
    pub dictionaries: Vec<DictionaryInfo>,
    pub next_dictionaries: Arc<Mutex<Option<Vec<DictionaryInfo>>>>,
    pub script_fonts: Arc<Mutex<Vec<ScriptFont>>>,
    pub listen_state_fails: Arc<Mutex<bool>>,
    pub series_page: SeriesPage,
    pub smart_preview: SmartPreview,
    pub smart_asked: Arc<Mutex<Vec<SmartRules>>>,
    pub smart_saved: Arc<Mutex<Vec<SmartSave>>>,
    pub smart_removed: Arc<Mutex<Vec<String>>>,
    pub shelves_renamed: Arc<Mutex<Vec<(String, String)>>>,
    pub shelves_removed: Arc<Mutex<Vec<String>>>,
    pub devices: Vec<DeviceInfo>,
    pub next_devices: Arc<Mutex<Option<Vec<DeviceInfo>>>>,
    pub contents: Option<DeviceContents>,
    pub import_books: DeviceImportBooks,
    pub imports: Shared<Vec<String>>,
    pub import_report: DeviceImportReport,
    pub sent: Arc<Mutex<Vec<BookId>>>,
    pub ejected: Arc<Mutex<Vec<std::path::PathBuf>>>,
    pub counts: Option<SyncCounts>,
    pub opening: Arc<Mutex<Option<ApiResult<FileOpening>>>>,
    /// The second answer of a file is `AlreadyOpen`, as in the core.
    pub files: Arc<Mutex<HashMap<PathBuf, FileOpening>>>,
    pub add_answer: Arc<Mutex<Option<ApiResult<AddReport>>>>,
    pub added: Arc<Mutex<Vec<Added>>>,
    pub files_closed: Arc<Mutex<Vec<FileId>>>,
    pub refused_notes: Arc<Mutex<Vec<RefusedNote>>>,
    pub connection: Connection,
    pub next_connection: Arc<Mutex<Option<Connection>>>,
    pub books_3d: Vec<Library3dBook>,
    pub fail_books_3d: bool,
    pub settings_3d: Arc<Mutex<Library3dSettings>>,
    pub materials_3d: Library3dMaterials,
    pub services_error: Option<String>,
    pub services: Vec<ServiceInfo>,
    pub book_edits: Shared<(Vec<BookId>, BooksEdit)>,
    pub server: Option<ryn_api::ServerStatus>,
    pub accessibility: BookAccessibility,
    pub reader_apps: Arc<Mutex<Option<ryn_api::ReaderApps>>>,
    pub reader_app_fails: Arc<Mutex<Option<String>>>,
    pub comic: Option<ComicBook>,
    pub positions: Arc<Mutex<Vec<ReadingPosition>>>,
    pub kept_page_starts: Shared<BookId>,
    pub listening: Arc<Mutex<Option<ListenState>>>,
    pub time_left_asked: Arc<Mutex<Vec<ReadingPosition>>>,
    pub listens: Shared<ListenRequest>,
    pub listen_controls: Shared<ListenControl>,
    pub slow_listen: SlowCall,
    pub voice_packs: Shared<VoicePack>,
    pub voice_reads: Arc<Mutex<bool>>,
    pub newest_listening: Arc<Mutex<u64>>,
    pub stopped_listening: Arc<Mutex<u64>>,
    pub reader_settings: ReaderSettings,
    pub stored_reader: Arc<Mutex<Option<ReaderSettings>>>,
    pub stored_device_options: Arc<Mutex<Option<DeviceOptions>>>,
    pub new_highlights: Arc<Mutex<Vec<NewHighlight>>>,
    pub stored_highlights: bool,
    pub counted_highlights: bool,
    pub made_highlights: Shared<PlacedHighlight>,
    pub deleted_highlights: Shared<String>,
    pub places_details: bool,
    pub version: Arc<Mutex<u64>>,
    pub command_line_folders: Shared<PathBuf>,
    pub restore_fails: Arc<Mutex<bool>>,
    pub create_fails: Arc<Mutex<bool>>,
    pub delete_fails: Arc<Mutex<bool>>,
    pub book_fails: Arc<Mutex<bool>>,
    pub search_fails: Arc<Mutex<bool>>,
    pub words_fail: Arc<Mutex<bool>>,
    pub slow_delete: SlowCall,
    pub slow_restore: SlowCall,
    /// A new highlight, and a new colour or note of a highlight.
    pub slow_highlight: SlowCall,
    pub saves_fail: Arc<Mutex<bool>>,
    pub saves_asked: Arc<AtomicUsize>,
    /// The list of the app. Each call of a long task adds what runs then to `tasks_seen`.
    pub long_tasks: Arc<Mutex<Option<LongTasks>>>,
    pub tasks_seen: Shared<LongTask>,
    pub lists_fail: Arc<Mutex<bool>>,
    pub typed_details_fail: Arc<Mutex<bool>>,
    pub unreadable_library: Option<LibraryId>,
    pub update_fails: Arc<Mutex<bool>>,
    /// Runs one time in a store of a highlight, after the library took the change.
    pub during_update: DuringCall,
    pub review_fails: Arc<Mutex<bool>>,
    /// The library refuses a note with this text.
    pub refused_note: Arc<Mutex<Option<String>>>,
    pub waiting_notes: Shared<WaitingNote>,
    pub waiting_notes_fail: Arc<Mutex<bool>>,
    /// What the disk of this computer has of the sheets "Edit details".
    pub typed_details: Shared<TypedDetails>,
    pub waiting_notes_take: Arc<Mutex<Duration>>,
    /// The note that another computer writes after the library took the texts of a quit.
    pub other_note: Arc<Mutex<Option<String>>>,
    pub waiting_notes_come_first: Arc<Mutex<bool>>,
    pub bookmarks_and_words_fail: Arc<Mutex<bool>>,
    pub places_fail: Arc<Mutex<bool>>,
    pub stored_for_many: Shared<String>,
    pub page_failures: Arc<Mutex<HashMap<u32, u32>>>,
    pub page_calls: Arc<Mutex<HashMap<u32, u32>>>,
    pub stats: Option<ReadingStats>,
    pub next_stats: Arc<Mutex<Option<ReadingStats>>>,
    pub stats_fail: Arc<Mutex<bool>>,
    pub review: Option<YearReview>,
    pub card: Arc<Mutex<Option<ReviewTeaser>>>,
    pub stats_queries: Arc<Mutex<Vec<StatsQuery>>>,
    pub closed_cards: Arc<Mutex<Vec<(LibraryId, i32)>>>,
    pub card_libraries: Arc<Mutex<Vec<LibraryId>>>,
    pub story_scopes: Arc<Mutex<Vec<StatsScope>>>,
    pub updates: Arc<Mutex<Vec<UpdateNotice>>>,
    pub updates_after_the_first_ask: Arc<Mutex<Vec<UpdateNotice>>>,
    pub dismissed: Arc<Mutex<Vec<(UpdateKind, String)>>>,
    pub outline: Option<SplitOutline>,
    pub merges: Arc<Mutex<Vec<MergeRequest>>>,
    pub splits: Arc<Mutex<Vec<SplitRequest>>>,
    pub health: Option<ryn_api::health::LibraryHealth>,
    pub merge_plan: Option<ryn_api::health::MergePlan>,
    pub health_merges: Shared<ryn_api::health::BookMerge>,
    pub health_fixes: Shared<Vec<ryn_api::health::FixChange>>,
    pub health_fields: Shared<Vec<DetailField>>,
    pub on_health_fields: OnHealthFields,
    pub findings: Vec<ryn_api::health::Findings>,
    pub ignored: Arc<Mutex<Vec<(BookId, ryn_api::health::Check)>>>,
    pub shown_again: Arc<Mutex<Vec<(BookId, ryn_api::health::Check)>>>,
    pub undone_not_duplicates: Arc<Mutex<Vec<Vec<BookId>>>>,
    pub taller_cover: Option<CoverImage>,
    pub taller_cover_asked: Arc<Mutex<Vec<BookId>>>,
    pub health_loads: Arc<Mutex<usize>>,
    pub file_checks: Arc<Mutex<usize>>,
    pub edits: Arc<Mutex<Vec<(BookId, BookEdit)>>>,
    pub health_fetches: Arc<Mutex<Vec<ryn_api::health::Check>>>,
    pub selection_fetches: Arc<Mutex<Vec<Vec<BookId>>>>,
    pub found_details: Option<ryn_api::health::FoundDetails>,
    pub found_covers: Option<FoundCovers>,
    pub macs: Arc<Mutex<ryn_api::ConnectedMacs>>,
    pub levels_set: Shared<(String, Level)>,
    pub guests_see: Shared<GuestSees>,
    pub requests_answered: Shared<(String, bool, Level)>,
    pub codes_made: Arc<Mutex<usize>>,
    pub forgotten: Arc<Mutex<Vec<String>>>,
    pub call_order: Arc<Mutex<Vec<&'static str>>>,
    pub timer_calls: Arc<Mutex<Vec<&'static str>>>,
    pub jobs: Shared<Job>,
    pub unseen_imports: Arc<Mutex<UnseenImports>>,
    pub spine_preview: Option<SpinePreview>,
    pub metadata: Option<MetadataLookup>,
    pub spine_sources: Arc<Mutex<Vec<SpineSource>>>,
    pub cover_sources: Arc<Mutex<Vec<CoverSource>>>,
    pub speak_languages: BTreeMap<String, SpeakLanguage>,
    pub audiobooks_created: Shared<BookId>,
    pub cover_3d: Option<Vec<u8>>,
    pub cover_3d_fails: bool,
    pub covers_3d_asked: Arc<Mutex<Vec<BookId>>>,
    pub calibre: Option<(CalibreScan, Vec<bool>)>,
    pub calibre_matches_errors: Shared<ApiError>,
    pub imports_started: Shared<ImportInto>,
    pub jobs_stopped: Shared<JobId>,
    pub library_stats_fail: bool,
    pub sandboxed: bool,
    pub source: FakeSource,
}

impl Fake {
    fn begin_listening(&self, listening: u64) {
        let mut newest = self.newest_listening.lock().unwrap();
        *newest = listening.max(*newest);
    }

    fn listening_goes_on(&self, listening: u64) -> bool {
        *self.newest_listening.lock().unwrap() == listening
            && *self.stopped_listening.lock().unwrap() != listening
    }

    fn chapter_fails_now(&self, index: u32) -> bool {
        let mut failures = self.chapter_failures.lock().unwrap();
        let left = failures.entry(index).or_default();
        let fails = *left > 0;
        *left = left.saturating_sub(1);
        fails
    }

    fn book_find_answers(&self) -> ApiResult<()> {
        let mut left = self.book_find_failures.lock().unwrap();
        if *left == 0 {
            return Ok(());
        }
        *left -= 1;
        Err(ApiError::other("The other computer does not answer."))
    }

    pub fn new(details: Vec<BookDetail>) -> Fake {
        Fake {
            libraries: vec![library("home", "Home library")],
            deleted_libraries: Arc::default(),
            rows: details.iter().map(|d| d.row.clone()).collect(),
            details: Arc::new(Mutex::new(details)),
            facets: Facets::default(),
            sync: None,
            syncs_read: Arc::default(),
            sync_report: None,
            known_devices: Vec::new(),
            synced_rows: None,
            syncs_applied: Arc::default(),
            shelved: Arc::default(),
            words: MyWords::default(),
            removed_words: Arc::default(),
            voice: BookVoice::default(),
            voices: vec![],
            reader: None,
            book_matches: Vec::new(),
            failing_chapters: Vec::new(),
            chapter_failures: Arc::default(),
            chapter_calls: Arc::default(),
            book_context: None,
            book_find_failures: Arc::default(),
            context_calls: Arc::default(),
            failing_sample: false,
            lookup: None,
            picked_lookup: None,
            spoken: Arc::default(),
            stops: Arc::new(Mutex::new(0)),
            opens: Arc::new(Mutex::new(0)),
            closes: Arc::new(Mutex::new(0)),
            closed_books: Arc::default(),
            on_close: Arc::default(),
            on_book_voice: Arc::default(),
            on_taller_cover: Arc::default(),
            on_library_stats: Arc::default(),
            on_add_books: Arc::default(),
            on_open_reader: Arc::default(),
            on_reader_settings: Arc::default(),
            option_reads: Arc::default(),
            on_store_place: Arc::default(),
            keeps_places: false,
            other_place: Arc::default(),
            on_highlight_edit: Arc::default(),
            on_rating: Arc::default(),
            device_files: vec![],
            removed_from_device: Arc::default(),
            removals: Arc::default(),
            progress_set: Arc::default(),
            dictionaries: vec![],
            next_dictionaries: Arc::default(),
            script_fonts: Arc::default(),
            listen_state_fails: Arc::default(),
            series_page: SeriesPage::default(),
            smart_preview: SmartPreview::default(),
            smart_asked: Arc::default(),
            stored_changes: Arc::default(),
            smart_saved: Arc::default(),
            smart_removed: Arc::default(),
            shelves_renamed: Arc::default(),
            shelves_removed: Arc::default(),
            devices: vec![],
            next_devices: Arc::default(),
            contents: None,
            import_books: DeviceImportBooks::default(),
            imports: Arc::default(),
            import_report: DeviceImportReport::default(),
            sent: Arc::default(),
            ejected: Arc::default(),
            counts: None,
            connection: Connection::this_mac("This Mac"),
            next_connection: Arc::new(Mutex::new(None)),
            books_3d: vec![],
            fail_books_3d: false,
            settings_3d: Arc::new(Mutex::new(Library3dSettings::default())),
            materials_3d: Library3dMaterials::default(),
            services_error: None,
            services: vec![],
            book_edits: Arc::new(Mutex::new(Vec::new())),
            server: None,
            accessibility: BookAccessibility::default(),
            reader_apps: Arc::new(Mutex::new(None)),
            reader_app_fails: Arc::default(),
            comic: None,
            page_failures: Arc::default(),
            page_calls: Arc::default(),
            positions: Arc::new(Mutex::new(Vec::new())),
            kept_page_starts: Default::default(),
            listening: Arc::default(),
            time_left_asked: Arc::new(Mutex::new(Vec::new())),
            listens: Arc::default(),
            listen_controls: Arc::default(),
            slow_listen: Arc::default(),
            voice_packs: Arc::default(),
            voice_reads: Arc::default(),
            newest_listening: Arc::default(),
            stopped_listening: Arc::default(),
            reader_settings: ReaderSettings::default(),
            stored_reader: Arc::default(),
            stored_device_options: Arc::default(),
            new_highlights: Arc::new(Mutex::new(Vec::new())),
            stored_highlights: false,
            counted_highlights: false,
            made_highlights: Arc::default(),
            deleted_highlights: Arc::default(),
            places_details: false,
            version: Arc::default(),
            command_line_folders: Arc::default(),
            restore_fails: Arc::default(),
            create_fails: Arc::default(),
            delete_fails: Arc::default(),
            book_fails: Arc::default(),
            search_fails: Arc::default(),
            words_fail: Arc::default(),
            slow_delete: Arc::default(),
            slow_restore: Arc::default(),
            slow_highlight: Arc::default(),
            saves_fail: Arc::default(),
            saves_asked: Arc::default(),
            long_tasks: Arc::default(),
            tasks_seen: Arc::default(),
            lists_fail: Arc::default(),
            typed_details_fail: Arc::default(),
            unreadable_library: None,
            update_fails: Arc::default(),
            during_update: Arc::default(),
            review_fails: Arc::default(),
            refused_note: Arc::default(),
            waiting_notes: Shared::default(),
            waiting_notes_fail: Arc::default(),
            typed_details: Shared::default(),
            waiting_notes_take: Arc::default(),
            other_note: Arc::default(),
            waiting_notes_come_first: Arc::default(),
            bookmarks_and_words_fail: Arc::default(),
            places_fail: Arc::default(),
            stored_for_many: Arc::default(),
            stats: None,
            next_stats: Arc::new(Mutex::new(None)),
            stats_fail: Arc::new(Mutex::new(false)),
            review: None,
            card: Arc::new(Mutex::new(None)),
            stats_queries: Arc::new(Mutex::new(Vec::new())),
            closed_cards: Arc::new(Mutex::new(Vec::new())),
            card_libraries: Arc::default(),
            story_scopes: Arc::default(),
            updates: Arc::default(),
            updates_after_the_first_ask: Arc::default(),
            dismissed: Arc::default(),
            outline: None,
            merges: Arc::default(),
            splits: Arc::default(),
            health: None,
            merge_plan: None,
            health_merges: Arc::default(),
            health_fixes: Arc::default(),
            health_fields: Arc::default(),
            on_health_fields: Arc::default(),
            findings: Vec::new(),
            taller_cover: None,
            taller_cover_asked: Arc::default(),
            health_loads: Arc::default(),
            file_checks: Arc::default(),
            edits: Arc::default(),
            health_fetches: Arc::default(),
            selection_fetches: Arc::default(),
            found_details: None,
            found_covers: None,
            ignored: Arc::default(),
            shown_again: Arc::default(),
            undone_not_duplicates: Arc::default(),
            macs: Arc::default(),
            levels_set: Arc::default(),
            guests_see: Arc::default(),
            requests_answered: Arc::default(),
            codes_made: Arc::default(),
            forgotten: Arc::default(),
            call_order: Arc::default(),
            timer_calls: Arc::default(),
            jobs: Arc::default(),
            unseen_imports: Arc::default(),
            spine_preview: None,
            metadata: None,
            spine_sources: Arc::default(),
            cover_sources: Arc::default(),
            speak_languages: BTreeMap::new(),
            audiobooks_created: Arc::default(),
            cover_3d: None,
            cover_3d_fails: false,
            covers_3d_asked: Arc::default(),
            calibre: None,
            calibre_matches_errors: Arc::default(),
            imports_started: Arc::default(),
            jobs_stopped: Arc::default(),
            library_stats_fail: false,
            sandboxed: false,
            source: FakeSource::default(),
            opening: Arc::default(),
            files: Arc::default(),
            add_answer: Arc::default(),
            added: Arc::default(),
            files_closed: Arc::default(),
            refused_notes: Arc::default(),
        }
    }

    fn stores(&self, change: impl Into<String>) -> ApiResult<()> {
        self.stored_changes.lock().unwrap().push(change.into());
        Ok(())
    }
    fn sees_tasks(&self) {
        if let Some(tasks) = self.long_tasks.lock().unwrap().as_ref() {
            let running = tasks.stopped_by_quit(true);
            let mut seen = self.tasks_seen.lock().unwrap();
            seen.extend(running.iter().map(|one| one.task));
        }
    }
    fn saves(&self) -> ApiResult<()> {
        self.sees_tasks();
        self.saves_asked.fetch_add(1, Ordering::Relaxed);
        if *self.saves_fail.lock().unwrap() {
            return Err(ApiError::other("The disk is full."));
        }
        Ok(())
    }

    fn stores_bookmark_or_word(&self) -> ApiResult<()> {
        if *self.bookmarks_and_words_fail.lock().unwrap() {
            return Err(ApiError::other("The other computer is offline."));
        }
        Ok(())
    }
}

pub fn library(id: &str, name: &str) -> LibraryInfo {
    LibraryInfo {
        id: LibraryId(id.into()),
        name: name.into(),
        data_folder: PathBuf::from(format!("/libraries/{id}")),
    }
}

impl Fake {
    pub fn placed_details(&self) -> Vec<PlacedHighlight> {
        let details = self.details.lock().unwrap();
        let annotations = details.iter().flat_map(|detail| &detail.annotations);
        annotations
            .filter_map(|a| {
                let anchor = a.anchor.as_ref()?;
                Some(PlacedHighlight {
                    id: a.id.clone(),
                    start: anchor.start,
                    end: anchor.end,
                    color: a.color,
                    note: a.note.clone(),
                })
            })
            .collect()
    }

    fn change_bookmarks(&self, book: BookId, change: impl FnOnce(&mut Vec<Bookmark>)) {
        let mut details = self.details.lock().unwrap();
        if let Some(detail) = details.iter_mut().find(|d| d.row.id == book) {
            change(&mut detail.bookmarks);
        }
    }
}

impl Fake {
    fn can_read(&self, library: &LibraryId) -> ApiResult<()> {
        match &self.unreadable_library {
            Some(unreadable) if unreadable == library => {
                Err(ApiError::other(ryn_text::text!("core-library-damaged")))
            }
            _ => Ok(()),
        }
    }

    fn before_read(&self) {
        let mut other = self.other_place.lock().unwrap();
        *other = match other.take() {
            Some((0, place)) => {
                self.positions.lock().unwrap().push(place);
                None
            }
            later => later.map(|(reads, place)| (reads - 1, place)),
        };
    }

    fn kept_place(&self) -> Option<ReadingPosition> {
        let last = self.positions.lock().unwrap().last().cloned();
        last.filter(|_| self.keeps_places)
    }
}

impl ryn_api::PartialBackend for Fake {
    fn version(&self, _: Option<&LibraryId>) -> ApiResult<u64> {
        Ok(*self.version.lock().unwrap())
    }
    fn remove_from_device(
        &self,
        _: &LibraryId,
        book: BookId,
        device: &std::path::Path,
    ) -> ApiResult<()> {
        self.saves()?;
        self.removed_from_device
            .lock()
            .unwrap()
            .push((book, device.to_path_buf()));
        Ok(())
    }
    fn refused_notes(&self) -> ApiResult<Vec<RefusedNote>> {
        Ok(self.refused_notes.lock().unwrap().clone())
    }
    fn end_refused_notes(&self, ids: &[String]) -> ApiResult<()> {
        self.saves()?;
        let mut notes = self.refused_notes.lock().unwrap();
        notes.retain(|note| !ids.contains(&note.id));
        Ok(())
    }
    fn set_available_offline(&self, _: &LibraryId, book: BookId, on: bool) -> ApiResult<()> {
        self.saves()?;
        self.stores(format!("offline {}: {on}", book.0))
    }
    fn answer_access_request(
        &self,
        id: &str,
        allow: bool,
        level: Level,
        _: Timestamp,
    ) -> ApiResult<()> {
        self.saves()?;
        self.stores(format!("access {id}: {allow} {level:?}"))
    }
    fn remember_folder(&self, folder: &std::path::Path, with: FolderUse) -> ApiResult<()> {
        self.saves()?;
        self.stores(format!("folder {}: {with:?}", folder.display()))
    }
    fn close_language_offer(&self, language: &str) -> ApiResult<()> {
        self.saves()?;
        self.stores(format!("no offer of {language}"))
    }
    fn dismiss_crash_report(&self, report: &CrashReport) -> ApiResult<()> {
        self.saves()?;
        self.stores(format!("no {}", report.path.display()))
    }
    fn remove_audiobook(&self, _: &LibraryId, book: BookId) -> ApiResult<()> {
        self.saves()?;
        self.stores(format!("no audiobook {}", book.0))
    }
    fn download_library_3d_materials(&self, tier: &str) -> ApiResult<()> {
        self.saves()?;
        self.stores(format!("materials {tier}"))
    }
    fn preview_smart_shelf(&self, _: &LibraryId, rules: &SmartRules) -> ApiResult<SmartPreview> {
        self.smart_asked.lock().unwrap().push(rules.clone());
        Ok(self.smart_preview.clone())
    }
    fn save_smart_shelf(
        &self,
        _: &LibraryId,
        id: Option<&str>,
        name: &str,
        rules: &SmartRules,
    ) -> ApiResult<SmartShelf> {
        self.saves()?;
        let saved = (id.map(str::to_owned), name.to_owned(), rules.clone());
        self.smart_saved.lock().unwrap().push(saved);
        Ok(SmartShelf {
            id: id.unwrap_or("a").to_owned(),
            name: name.to_owned(),
            rules: rules.clone(),
            count: 0,
        })
    }
    fn remove_smart_shelf(&self, _: &LibraryId, id: &str) -> ApiResult<()> {
        self.saves()?;
        self.smart_removed.lock().unwrap().push(id.to_owned());
        Ok(())
    }
    fn rename_shelf(&self, _: &LibraryId, shelf: &str, name: &str) -> ApiResult<()> {
        self.saves()?;
        let renamed = (shelf.to_owned(), name.to_owned());
        self.shelves_renamed.lock().unwrap().push(renamed);
        Ok(())
    }
    fn remove_shelf(&self, _: &LibraryId, shelf: &str) -> ApiResult<()> {
        self.saves()?;
        self.shelves_removed.lock().unwrap().push(shelf.to_owned());
        Ok(())
    }
    fn reading_stats(&self, query: &StatsQuery) -> ApiResult<ReadingStats> {
        self.stats_queries.lock().unwrap().push(query.clone());
        if *self.stats_fail.lock().unwrap() {
            return Err(ApiError::other("no answer"));
        }
        let next = self.next_stats.lock().unwrap().clone();
        next.or_else(|| self.stats.clone())
            .ok_or_else(|| ApiError::other("no stats"))
    }
    fn year_review(&self, query: &StatsQuery, _: i32) -> ApiResult<YearReview> {
        self.story_scopes.lock().unwrap().push(query.scope.clone());
        self.review
            .clone()
            .ok_or_else(|| ApiError::other("no review"))
    }
    fn year_review_card(&self, library: &LibraryId) -> ApiResult<Option<ReviewTeaser>> {
        self.card_libraries.lock().unwrap().push(library.clone());
        Ok(self.card.lock().unwrap().clone())
    }
    fn close_year_review_card(&self, library: &LibraryId, year: i32) -> ApiResult<()> {
        self.saves()?;
        self.closed_cards
            .lock()
            .unwrap()
            .push((library.clone(), year));
        if let Some(card) = self.card.lock().unwrap().as_mut() {
            card.closed = true;
        }
        Ok(())
    }
    fn update_notices(&self) -> ApiResult<Vec<UpdateNotice>> {
        let mut updates = self.updates.lock().unwrap();
        let now = updates.clone();
        updates.append(&mut self.updates_after_the_first_ask.lock().unwrap());
        Ok(now)
    }
    fn dismiss_update(&self, kind: UpdateKind, version: &str) -> ApiResult<()> {
        self.saves()?;
        self.dismissed
            .lock()
            .unwrap()
            .push((kind, version.to_owned()));
        self.updates
            .lock()
            .unwrap()
            .retain(|n| n.kind != kind || n.version != version);
        Ok(())
    }
    fn connection(&self) -> ApiResult<Connection> {
        let next = self.next_connection.lock().unwrap().clone();
        Ok(next.unwrap_or_else(|| self.connection.clone()))
    }
    fn connected_macs(&self) -> ApiResult<ryn_api::ConnectedMacs> {
        Ok(self.macs.lock().unwrap().clone())
    }
    fn set_mac_level(&self, id: &str, level: Level) -> ApiResult<()> {
        self.levels_set.lock().unwrap().push((id.to_owned(), level));
        Ok(())
    }
    fn set_guest_sees(&self, sees: GuestSees) -> ApiResult<()> {
        self.guests_see.lock().unwrap().push(sees);
        Ok(())
    }
    fn answer_request(&self, id: &str, _: Timestamp, allow: bool, level: Level) -> ApiResult<()> {
        self.saves()?;
        self.requests_answered
            .lock()
            .unwrap()
            .push((id.to_owned(), allow, level));
        Ok(())
    }
    fn connect_to(&self, _: &str) -> ApiResult<Connection> {
        self.connection()
    }
    fn pair_with_code(&self, _: &str) -> ApiResult<Connection> {
        self.connection()
    }
    fn use_this_mac(&self) -> ApiResult<Connection> {
        self.saves()?;
        self.connection()
    }
    fn forget_server(&self, server_id: &str) -> ApiResult<Connection> {
        let refused = self.connection()?;
        if refused.refused_pin.as_deref() != Some(server_id) {
            return Err(ryn_api::ApiError::invalid("no refused pin"));
        }
        self.forgotten.lock().unwrap().push(server_id.to_owned());
        let connection = Connection {
            state: ryn_api::LinkState::NeedsPairing,
            message: None,
            sent_nothing: false,
            refused_pin: None,
            ..refused
        };
        *self.next_connection.lock().unwrap() = Some(connection.clone());
        Ok(connection)
    }
    fn new_pairing_code(&self, level: Level) -> ApiResult<ryn_api::PairingCode> {
        *self.codes_made.lock().unwrap() += 1;
        self.macs.lock().unwrap().codes_closed = false;
        Ok(ryn_api::PairingCode {
            code: "482913".into(),
            level,
            expires: Timestamp(Timestamp::now().0 + 600_000),
            name: "Sid’s iMac".into(),
            addresses: vec!["192.168.1.20:7313".into()],
        })
    }
    fn server_status(&self) -> ApiResult<ryn_api::ServerStatus> {
        self.timer_calls.lock().unwrap().push("server_status");
        self.server
            .clone()
            .ok_or_else(|| ApiError::other("no server"))
    }
    fn reader_apps(&self) -> ApiResult<ryn_api::ReaderApps> {
        Ok(self.reader_apps.lock().unwrap().clone().unwrap_or_default())
    }
    fn add_reader_app(
        &self,
        name: &str,
        currently_reading: bool,
    ) -> ApiResult<ryn_api::NewReaderApp> {
        if let Some(why) = self.reader_app_fails.lock().unwrap().clone() {
            return Err(ApiError::other(why));
        }
        let mut apps = self.reader_apps.lock().unwrap();
        let apps = apps.get_or_insert_with(Default::default);
        let app = ryn_api::ReaderApp {
            id: format!("app{}", apps.apps.len()),
            name: name.to_owned(),
            user: name.to_lowercase().replace(' ', "-"),
            added_at: Timestamp(0),
            last_connected: None,
            currently_reading,
        };
        apps.apps.push(app.clone());
        Ok(ryn_api::NewReaderApp {
            app,
            address: apps.address().map(str::to_owned),
            password: "k7mq-2xfp-9rtw-hb3n".into(),
        })
    }
    fn set_reader_app_currently_reading(&self, id: &str, on: bool) -> ApiResult<()> {
        let mut apps = self.reader_apps.lock().unwrap();
        for app in apps.iter_mut().flat_map(|a| a.apps.iter_mut()) {
            if app.id == id {
                app.currently_reading = on;
            }
        }
        Ok(())
    }
    fn set_reader_app_names(&self, names: &[String]) -> ApiResult<()> {
        if let Some(apps) = self.reader_apps.lock().unwrap().as_mut() {
            apps.names = names.iter().map(|n| n.to_lowercase()).collect();
        }
        Ok(())
    }
    fn remove_reader_app(&self, id: &str) -> ApiResult<()> {
        let mut apps = self.reader_apps.lock().unwrap();
        if let Some(apps) = apps.as_mut() {
            apps.apps.retain(|a| a.id != id);
        }
        Ok(())
    }
    fn library_3d_books(&self, _: &LibraryId) -> ApiResult<Vec<Library3dBook>> {
        self.call_order.lock().unwrap().push("library_3d_books");
        if self.fail_books_3d {
            return Err(ApiError::other("the books of the 3D library"));
        }
        Ok(self.books_3d.clone())
    }
    fn library_3d_cover(&self, _: &LibraryId, book: BookId) -> ApiResult<Option<Vec<u8>>> {
        self.covers_3d_asked.lock().unwrap().push(book);
        if self.cover_3d_fails {
            return Err(ApiError::other("offline"));
        }
        Ok(self.cover_3d.clone())
    }
    fn spine_image(
        &self,
        _: &LibraryId,
        _: BookId,
        source: &SpineSource,
    ) -> ApiResult<SpinePreview> {
        self.spine_sources.lock().unwrap().push(source.clone());
        self.spine_preview
            .clone()
            .ok_or_else(|| ApiError::other("no spine image"))
    }
    fn cover_image(&self, _: &LibraryId, _: BookId, source: &CoverSource) -> ApiResult<CoverImage> {
        self.cover_sources.lock().unwrap().push(source.clone());
        Ok(CoverImage {
            bytes: Vec::new(),
            extension: "png".into(),
            width: 882,
            height: 1200,
            origin: CoverOrigin::Chosen,
            replaces: None,
        })
    }
    fn lookup_metadata(
        &self,
        _: &LibraryId,
        _: BookId,
        _: Option<&FetchQuery>,
    ) -> ApiResult<MetadataLookup> {
        self.metadata
            .clone()
            .ok_or_else(|| ApiError::other("no details"))
    }
    fn speak_settings(&self, languages: &[String]) -> ApiResult<SpeakSettings> {
        Ok(SpeakSettings {
            languages: languages
                .iter()
                .filter_map(|language| self.speak_languages.get(language).cloned())
                .collect(),
            packs: self.voice_packs.lock().unwrap().clone(),
            ..SpeakSettings::default()
        })
    }
    fn set_language_voice(&self, _: &str, _: Option<&str>) -> ApiResult<()> {
        self.saves()
    }
    fn remove_voice_pack(&self, _: &str) -> ApiResult<()> {
        self.saves()
    }
    fn download_voice_pack(&self, id: &str) -> ApiResult<()> {
        self.saves()?;
        let mut packs = self.voice_packs.lock().unwrap();
        for pack in packs.iter_mut().filter(|pack| pack.id == id) {
            pack.state = DictionaryState::Downloading {
                done: 1,
                total: Some(pack.size),
                seconds_left: None,
            };
        }
        Ok(())
    }
    fn library_3d_materials(&self, _: Option<&str>) -> ApiResult<Library3dMaterials> {
        Ok(self.materials_3d.clone())
    }
    fn library_3d_settings(&self) -> ApiResult<Library3dSettings> {
        Ok(self.settings_3d.lock().unwrap().clone())
    }
    fn set_library_3d_settings(&self, settings: &Library3dSettings) -> ApiResult<()> {
        self.saves()?;
        *self.settings_3d.lock().unwrap() = settings.clone();
        Ok(())
    }
    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        let deleted = self.deleted_libraries.lock().unwrap();
        let stays = |library: &&LibraryInfo| !deleted.contains(&library.id);
        Ok(self.libraries.iter().filter(stays).cloned().collect())
    }
    fn create_library(&self, _: &str) -> ApiResult<LibraryInfo> {
        unsupported()
    }
    fn default_calibre_library(&self) -> PathBuf {
        PathBuf::from("/calibre")
    }
    fn sandboxed(&self) -> bool {
        self.sandboxed
    }
    fn scan_calibre(&self, _: Option<PathBuf>) -> ApiResult<CalibreScan> {
        match &self.calibre {
            Some((scan, _)) => Ok(scan.clone()),
            None => unsupported(),
        }
    }
    fn calibre_matches(&self, _: &LibraryId, books: &[CalibreBook]) -> ApiResult<Vec<bool>> {
        if let Some(error) = self.calibre_matches_errors.lock().unwrap().pop() {
            return Err(error);
        }
        Ok(match &self.calibre {
            Some((_, matches)) => matches.clone(),
            None => vec![false; books.len()],
        })
    }
    fn start_import(&self, _: Option<PathBuf>, into: &ImportInto, _: &[BookId]) -> ApiResult<Job> {
        self.imports_started.lock().unwrap().push(into.clone());
        let (Some((scan, _)), ImportInto::Library(library)) = (&self.calibre, into) else {
            return unsupported();
        };
        let job = Job {
            id: JobId(1),
            kind: JobKind::Import,
            library: library.clone(),
            state: JobState::Running,
            done: 0,
            total: scan.books,
            percent: 0,
            current: None,
            step: None,
            seconds_left: None,
            message: None,
            warnings: Vec::new(),
            problem_books: 0,
            device: None,
        };
        self.jobs.lock().unwrap().push(job.clone());
        Ok(job)
    }
    fn stop_job(&self, job: JobId) -> ApiResult<()> {
        self.jobs_stopped.lock().unwrap().push(job);
        let mut jobs = self.jobs.lock().unwrap();
        for stopped in jobs.iter_mut().filter(|j| j.id == job) {
            stopped.state = JobState::Stopped;
        }
        Ok(())
    }
    fn library_stats(&self, _: &LibraryId) -> ApiResult<LibraryStats> {
        call_back(&self.on_library_stats);
        if self.library_stats_fail {
            return unsupported();
        }
        let books = if self.calibre.is_some() { 412 } else { 0 };
        Ok(LibraryStats {
            books,
            ..LibraryStats::default()
        })
    }
    fn import_calibre(&self, _: Option<PathBuf>) -> ApiResult<ImportReport> {
        unsupported()
    }
    fn compact(&self, _: &LibraryId) -> ApiResult<CompactReport> {
        unsupported()
    }
    fn list_books(&self, library: &LibraryId, query: &BookQuery) -> ApiResult<Vec<BookRow>> {
        self.call_order.lock().unwrap().push("list_books");
        self.can_read(library)?;
        if *self.lists_fail.lock().unwrap() {
            return Err(ApiError::other("The disk is full."));
        }
        if self.counted_highlights && *query == BookQuery::highlighted() {
            let details = self.details.lock().unwrap();
            let rows = details.iter().filter(|d| !d.annotations.is_empty());
            return Ok(rows
                .map(|d| BookRow {
                    highlights: d.annotations.len() as u32,
                    notes: d.annotations.iter().filter(|a| a.note.is_some()).count() as u32,
                    ..d.row.clone()
                })
                .collect());
        }
        if let Some(rows) = &self.synced_rows
            && !self.syncs_applied.lock().unwrap().is_empty()
        {
            return Ok(rows.clone());
        }
        Ok(self.rows.clone())
    }
    fn book_sources(&self) -> ApiResult<Vec<BookSource>> {
        Ok(self.source.change(|a| a.sources.clone()))
    }
    fn book_list(&self, _: &str) -> ApiResult<BookList> {
        self.source.list()
    }
    fn kept_book_list(&self, _: &str) -> ApiResult<Option<Vec<BookEntry>>> {
        Ok(self.source.change(|a| a.kept.clone()))
    }
    fn books_with_files(
        &self,
        _: &LibraryId,
        files: &[FileHash],
    ) -> ApiResult<BTreeMap<FileHash, BookId>> {
        self.source.files(files)
    }
    fn book_source_cover(&self, _: &str, cover: &SourceFile) -> ApiResult<Option<BookSourceCover>> {
        self.source.cover(cover);
        Ok(None)
    }
    fn start_book_downloads(
        &self,
        source: &str,
        books: &[BookEntry],
        library: &LibraryId,
    ) -> ApiResult<()> {
        self.saves()?;
        self.source.start(source, books, library);
        Ok(())
    }
    fn book_queue(&self) -> ApiResult<BookQueue> {
        Ok(self.source.change(|a| a.queue.clone()))
    }
    fn control_book_queue(&self, control: &BookQueueControl) -> ApiResult<()> {
        self.saves()?;
        self.source.control(control);
        Ok(())
    }
    fn convert_library(&self, _: &LibraryId) -> ApiResult<ConversionReport> {
        self.sees_tasks();
        self.call_order.lock().unwrap().push("convert_library");
        Ok(ConversionReport::default())
    }
    fn series_page(&self, _: &LibraryId, _: &str) -> ApiResult<SeriesPage> {
        Ok(self.series_page.clone())
    }
    fn facets(&self, _: &LibraryId) -> ApiResult<Facets> {
        self.call_order.lock().unwrap().push("facets");
        Ok(self.facets.clone())
    }
    fn book_accessibility(&self, _: &LibraryId, _: BookId) -> ApiResult<BookAccessibility> {
        Ok(self.accessibility.clone())
    }
    fn book(&self, library: &LibraryId, book: BookId) -> ApiResult<BookDetail> {
        self.before_read();
        self.can_read(library)?;
        if *self.book_fails.lock().unwrap() {
            return Err(ApiError::other("The other computer is offline."));
        }
        self.details
            .lock()
            .unwrap()
            .iter()
            .find(|d| d.row.id == book)
            .cloned()
            .map(|mut detail| {
                if self.kept_place().is_some() {
                    detail.row.percent_read = Some(50.);
                }
                detail
            })
            .ok_or_else(|| ApiError::not_found("no book"))
    }
    fn search_highlights(&self, _: &LibraryId, query: &str) -> ApiResult<Vec<HighlightHits>> {
        if *self.search_fails.lock().unwrap() {
            return Err(ApiError::other("The other computer cannot be reached."));
        }
        let details = self.details.lock().unwrap();
        let hits = details.iter().map(|detail| HighlightHits {
            book: detail.row.id,
            title: detail.row.title.clone(),
            authors: detail.row.authors.clone(),
            annotations: detail
                .annotations
                .iter()
                .filter(|a| a.text.contains(query))
                .cloned()
                .collect(),
        });
        Ok(hits.filter(|h| !h.annotations.is_empty()).collect())
    }
    fn add_books(&self, library: &LibraryId, files: &[PathBuf]) -> ApiResult<AddReport> {
        self.saves()?;
        call_back(&self.on_add_books);
        self.call_order.lock().unwrap().push("add_books");
        self.added
            .lock()
            .unwrap()
            .push((library.clone(), files.to_vec()));
        self.add_answer
            .lock()
            .unwrap()
            .clone()
            .unwrap_or_else(unsupported)
    }
    fn add_reviewed(
        &self,
        _: &LibraryId,
        _: &[ryn_api::health::AddChoice],
    ) -> ApiResult<AddReport> {
        self.sees_tasks();
        self.add_answer
            .lock()
            .unwrap()
            .clone()
            .unwrap_or_else(unsupported)
    }
    fn open_file(&self, path: &std::path::Path, _: Option<&LibraryId>) -> ApiResult<FileOpening> {
        if let Some(answer) = self.files.lock().unwrap().get_mut(path) {
            let next = match &*answer {
                FileOpening::Outside(file) => FileOpening::AlreadyOpen(file.id),
                other => other.clone(),
            };
            return Ok(std::mem::replace(answer, next));
        }
        self.opening
            .lock()
            .unwrap()
            .clone()
            .unwrap_or_else(unsupported)
    }
    fn file_chapter(&self, _: FileId, _: u32) -> ApiResult<RenderChapter> {
        self.reader
            .as_ref()
            .map(|(_, chapter)| chapter.clone())
            .ok_or_else(|| ApiError::other("no reader book"))
    }
    fn close_file(&self, file: FileId) -> ApiResult<()> {
        self.files_closed.lock().unwrap().push(file);
        Ok(())
    }
    fn edit_books(
        &self,
        _: &LibraryId,
        books: &[BookId],
        edit: &BooksEdit,
    ) -> ApiResult<BooksEditReport> {
        self.saves()?;
        self.book_edits
            .lock()
            .unwrap()
            .push((books.to_vec(), edit.clone()));
        Ok(BooksEditReport {
            books_changed: books.len() as u32,
            records: books.len() as u32,
        })
    }
    fn remove_book(&self, _: &LibraryId, book: BookId) -> ApiResult<()> {
        self.saves()?;
        self.call_order.lock().unwrap().push("remove_book");
        self.removals
            .lock()
            .unwrap()
            .push(("remove_book", vec![book]));
        Ok(())
    }
    fn remove_books(&self, _: &LibraryId, books: &[BookId]) -> ApiResult<()> {
        self.saves()?;
        self.removals
            .lock()
            .unwrap()
            .push(("remove_books", books.to_vec()));
        Ok(())
    }
    fn book_file(&self, _: &LibraryId, _: BookId) -> ApiResult<PathBuf> {
        unsupported()
    }
    fn set_status(&self, _: &LibraryId, _: BookId, _: Option<ReadingStatus>) -> ApiResult<()> {
        Ok(())
    }
    fn set_shelf(&self, _: &LibraryId, book: BookId, shelf: &str, on: bool) -> ApiResult<()> {
        self.saves()?;
        let change = (book, shelf.to_owned(), on);
        self.shelved.lock().unwrap().push(change);
        Ok(())
    }
    fn set_rating(&self, _: &LibraryId, book: BookId, rating: Option<u8>) -> ApiResult<()> {
        call_back(&self.on_rating);
        self.saves()?;
        let mut details = self.details.lock().unwrap();
        for detail in details.iter_mut().filter(|d| d.row.id == book) {
            detail.row.rating = rating;
        }
        Ok(())
    }
    fn set_books_status(
        &self,
        library: &LibraryId,
        books: &[BookId],
        status: Option<ReadingStatus>,
    ) -> ApiResult<()> {
        for &book in books {
            self.set_status(library, book, status)?;
        }
        let mut stored = self.stored_for_many.lock().unwrap();
        stored.push(format!("{} books: {status:?}", books.len()));
        Ok(())
    }
    fn set_books_shelf(
        &self,
        library: &LibraryId,
        books: &[BookId],
        shelf: &str,
        on: bool,
    ) -> ApiResult<()> {
        for &book in books {
            self.set_shelf(library, book, shelf, on)?;
        }
        let mut stored = self.stored_for_many.lock().unwrap();
        stored.push(format!("{} books: {shelf} {on}", books.len()));
        Ok(())
    }
    fn set_review(&self, _: &LibraryId, book: BookId, review: Option<String>) -> ApiResult<()> {
        if *self.update_fails.lock().unwrap() || *self.review_fails.lock().unwrap() {
            return Err(ApiError::other("The other computer is offline."));
        }
        let mut details = self.details.lock().unwrap();
        for detail in details.iter_mut().filter(|d| d.row.id == book) {
            detail.review.clone_from(&review);
        }
        Ok(())
    }
    fn record_progress(&self, _: &LibraryId, book: BookId, percent: f32) -> ApiResult<()> {
        self.progress_set.lock().unwrap().push((book, percent));
        Ok(())
    }
    fn fetch_metadata(&self, _: &LibraryId, _: BookId) -> ApiResult<FetchReport> {
        self.sees_tasks();
        unsupported()
    }
    fn count_words(&self, _: &LibraryId, _: BookId) -> ApiResult<WordCountReport> {
        self.sees_tasks();
        unsupported()
    }
    fn detect_device(&self) -> ApiResult<Option<DeviceInfo>> {
        Ok(None)
    }
    fn send_to_device(&self, _: &LibraryId, books: &[BookId]) -> ApiResult<SendReport> {
        self.saves()?;
        self.sent.lock().unwrap().extend_from_slice(books);
        Ok(SendReport {
            copied: books.to_vec(),
            already_on_device: vec![],
            skipped: vec![],
        })
    }
    fn send_to_mounted_device(
        &self,
        library: &LibraryId,
        books: &[BookId],
        device: &std::path::Path,
        _: bool,
    ) -> ApiResult<SendReport> {
        assert!(self.devices.iter().any(|d| d.mount_point == device));
        PartialBackend::send_to_device(self, library, books)
    }
    fn eject_device(&self, device: &std::path::Path) -> ApiResult<()> {
        self.saves()?;
        self.ejected.lock().unwrap().push(device.to_path_buf());
        Ok(())
    }
    fn detect_devices(&self) -> ApiResult<Vec<DeviceInfo>> {
        self.timer_calls.lock().unwrap().push("detect_devices");
        let next = self.next_devices.lock().unwrap().clone();
        Ok(next.unwrap_or_else(|| self.devices.clone()))
    }
    fn jobs(&self) -> ApiResult<Vec<Job>> {
        self.timer_calls.lock().unwrap().push("jobs");
        Ok(self.jobs.lock().unwrap().clone())
    }
    fn unseen_imports(&self) -> ApiResult<UnseenImports> {
        Ok(self.unseen_imports.lock().unwrap().clone())
    }
    fn note_import(&self, job: &Job) -> ApiResult<()> {
        let mut unseen = self.unseen_imports.lock().unwrap();
        if job.state == JobState::Running {
            unseen.insert(job.library.clone(), job.id);
        } else {
            unseen.remove(&job.library);
        }
        Ok(())
    }
    fn app_jobs(&self) -> ApiResult<Vec<Job>> {
        Ok(self.jobs.lock().unwrap().clone())
    }
    fn sync_counts(&self, _: &LibraryId, _: &std::path::Path) -> ApiResult<SyncCounts> {
        self.counts.ok_or_else(|| ApiError::other("no counts"))
    }
    fn preview_device_sync(
        &self,
        _: &LibraryId,
        device: &std::path::Path,
        _: SyncDirection,
    ) -> ApiResult<SyncPreview> {
        self.saves()?;
        self.syncs_read.lock().unwrap().push(device.to_owned());
        self.sync.clone().ok_or_else(|| ApiError::other("no sync"))
    }
    fn apply_device_sync(
        &self,
        _: &LibraryId,
        preview: u64,
        choices: &SyncChoices,
    ) -> ApiResult<SyncReport> {
        self.saves()?;
        self.call_order.lock().unwrap().push("apply_device_sync");
        self.syncs_applied
            .lock()
            .unwrap()
            .push((preview, choices.clone()));
        self.sync_report.clone().map_or_else(unsupported, Ok)
    }
    fn device_books(&self, _: &LibraryId) -> ApiResult<DeviceContents> {
        self.call_order.lock().unwrap().push("device_books");
        self.contents.clone().map_or_else(unsupported, Ok)
    }
    fn device_import_books(
        &self,
        _: &LibraryId,
        _: &std::path::Path,
    ) -> ApiResult<DeviceImportBooks> {
        Ok(self.import_books.clone())
    }
    fn import_device_books(
        &self,
        _: &LibraryId,
        _: &std::path::Path,
        keys: &[String],
    ) -> ApiResult<DeviceImportReport> {
        self.imports.lock().unwrap().push(keys.to_vec());
        Ok(self.import_report.clone())
    }
    fn device_options(&self) -> ApiResult<DeviceOptions> {
        let stored = *self.stored_device_options.lock().unwrap();
        self.option_reads.fetch_add(1, Ordering::SeqCst);
        Ok(stored.unwrap_or(DeviceOptions {
            skip_finished_when_reopened: true,
            convert_to_kepub: true,
            merge: true,
            kindle_content_type: ryn_api::KindleContentType::Ebok,
        }))
    }
    fn set_device_options(&self, options: DeviceOptions) -> ApiResult<()> {
        self.saves()?;
        *self.stored_device_options.lock().unwrap() = Some(options);
        self.stores(format!(
            "keep finished: {}",
            options.skip_finished_when_reopened
        ))
    }
    fn known_devices(&self) -> ApiResult<Vec<KnownDevice>> {
        Ok(self.known_devices.clone())
    }
    fn rename_device(&self, _: &str, _: Option<&str>) -> ApiResult<()> {
        self.saves()
    }
    fn ask_for_level(&self, _: Level) -> ApiResult<Connection> {
        self.saves()?;
        self.connection()
    }
    fn disconnect_service(&self, service: &str) -> ApiResult<()> {
        self.saves()?;
        self.stores(format!("no {service}"))
    }
    fn services(&self) -> ApiResult<Vec<ServiceInfo>> {
        match &self.services_error {
            Some(message) => Err(ApiError::other(message.clone())),
            None => Ok(self.services.clone()),
        }
    }
    fn begin_connect(&self, _: &str) -> ApiResult<AuthStart> {
        unsupported()
    }
    fn finish_connect(&self, service: &str) -> ApiResult<()> {
        self.saves()?;
        self.stores(format!("connected {service}"))
    }
    fn import_goodreads(
        &self,
        _: &LibraryId,
        _: &str,
        _: &[ServiceChange],
    ) -> ApiResult<ServiceSyncReport> {
        self.sees_tasks();
        unsupported()
    }
    fn restore_device_backup(
        &self,
        _: &std::path::Path,
        _: &str,
    ) -> ApiResult<ryn_api::RestoreReport> {
        self.sees_tasks();
        unsupported()
    }
    fn sync_service(
        &self,
        _: &LibraryId,
        _: &str,
        _: &[ServiceChange],
    ) -> ApiResult<ServiceSyncReport> {
        self.sees_tasks();
        unsupported()
    }
    fn send_service_progress(
        &self,
        _: &LibraryId,
        service: &str,
        book: BookId,
    ) -> ApiResult<ServiceProgressSent> {
        self.stores(format!("progress of {} to {service}", book.0))?;
        unsupported()
    }
    fn open_reader(&self, library: &LibraryId, book: BookId) -> ApiResult<ReaderBook> {
        call_back(&self.on_open_reader);
        *self.opens.lock().unwrap() += 1;
        ryn_api::PartialBackend::reader_book(self, library, book)
    }
    fn reader_book(&self, _: &LibraryId, book: BookId) -> ApiResult<ReaderBook> {
        self.before_read();
        let (reader, _) = self
            .reader
            .as_ref()
            .ok_or_else(|| ApiError::other("no reader book"))?;
        Ok(ReaderBook {
            book,
            position: self.kept_place().or(reader.position.clone()),
            ..reader.clone()
        })
    }
    fn comic_book(&self, _: &LibraryId, _: BookId) -> ApiResult<ComicBook> {
        self.before_read();
        let comic = self.comic.clone();
        let comic = comic.ok_or_else(|| ApiError::other("no comic"))?;
        Ok(ComicBook {
            position: self.kept_place().or(comic.position.clone()),
            ..comic
        })
    }
    fn set_reader_page_starts(&self, _: &LibraryId, book: BookId, _: &PageStarts) -> ApiResult<()> {
        self.kept_page_starts.lock().unwrap().push(book);
        Ok(())
    }
    fn open_comic(&self, library: &LibraryId, book: BookId) -> ApiResult<ComicBook> {
        ryn_api::PartialBackend::comic_book(self, library, book)
    }
    fn comic_page(&self, _: &LibraryId, _: BookId, index: u32) -> ApiResult<PathBuf> {
        *self.page_calls.lock().unwrap().entry(index).or_default() += 1;
        if let Some(left) = self.page_failures.lock().unwrap().get_mut(&index)
            && *left > 0
        {
            *left -= 1;
            return Err(ApiError::other("the comic is not open"));
        }
        Ok(PathBuf::from(format!("/nonexistent/page-{index}.jpg")))
    }
    fn close_reader(&self, _: &LibraryId, book: BookId) -> ApiResult<()> {
        *self.closes.lock().unwrap() += 1;
        self.closed_books.lock().unwrap().push(book);
        let on_close = self.on_close.lock().unwrap().take();
        if let Some(on_close) = on_close {
            on_close();
        }
        Ok(())
    }
    fn reader_chapter(&self, _: &LibraryId, _: BookId, index: u32) -> ApiResult<RenderChapter> {
        *self.chapter_calls.lock().unwrap().entry(index).or_default() += 1;
        if self.failing_chapters.contains(&index) || self.chapter_fails_now(index) {
            return Err(ApiError::other("The chapter could not be read."));
        }
        let (book, chapter) = self
            .reader
            .as_ref()
            .ok_or_else(|| ApiError::other("no reader book"))?;
        let mut chapter = chapter.clone();
        if self.places_details {
            chapter.highlights = match book.chapters.get(index as usize) {
                Some(path) if *path == chapter.path => self.placed_details(),
                _ => Vec::new(),
            };
            return Ok(chapter);
        }
        chapter
            .highlights
            .extend(self.made_highlights.lock().unwrap().iter().cloned());
        let deleted = self.deleted_highlights.lock().unwrap();
        chapter.highlights.retain(|h| !deleted.contains(&h.id));
        Ok(chapter)
    }
    fn search_book(&self, _: &LibraryId, _: BookId, query: &str) -> ApiResult<BookSearch> {
        self.book_find_answers()?;
        Ok(BookSearch {
            query: query.to_owned(),
            matches: self.book_matches.clone(),
        })
    }
    fn match_contexts(
        &self,
        _: &LibraryId,
        _: BookId,
        matches: &[BookMatch],
    ) -> ApiResult<Vec<MatchContext>> {
        self.context_calls.lock().unwrap().push(matches.len());
        self.book_find_answers()?;
        Ok(self
            .book_context
            .iter()
            .flat_map(|context| vec![context.clone(); matches.len()])
            .collect())
    }
    fn look_up(&self, _: &str, _: u32) -> ApiResult<Option<Lookup>> {
        Ok(self.lookup.clone())
    }
    fn look_up_in(&self, _: &str, _: u32, _: &str) -> ApiResult<Option<Lookup>> {
        Ok(self.picked_lookup.clone().or_else(|| self.lookup.clone()))
    }
    fn dictionaries(&self) -> ApiResult<Vec<DictionaryInfo>> {
        let next = self.next_dictionaries.lock().unwrap().clone();
        Ok(next.unwrap_or_else(|| self.dictionaries.clone()))
    }
    fn download_dictionary(&self, _: &str) -> ApiResult<()> {
        self.saves()
    }
    fn download_script_font(&self, _: Script) -> ApiResult<()> {
        self.saves()
    }
    fn script_fonts(&self) -> ApiResult<Vec<ScriptFont>> {
        Ok(self.script_fonts.lock().unwrap().clone())
    }
    fn speak(&self, text: &str, _: Option<&WordBook>) -> ApiResult<()> {
        self.spoken.lock().unwrap().push(text.to_owned());
        Ok(())
    }
    fn ready_voices(&self, language: &str) -> ApiResult<Vec<VoiceOption>> {
        let language = self.speak_languages.get(language);
        Ok(language
            .map(SpeakLanguage::ready_voices)
            .unwrap_or_default())
    }
    fn listen(&self, request: &ListenRequest) -> ApiResult<ListenStart> {
        self.listens.lock().unwrap().push(request.clone());
        self.begin_listening(request.listening);
        wait_for_others(&self.slow_listen);
        if !self.listening_goes_on(request.listening) {
            return Ok(ListenStart::Stopped);
        }
        let packs = self.voice_packs.lock().unwrap();
        if !packs.is_empty() && packs.iter().all(|p| p.state != DictionaryState::Ready) {
            return Ok(ListenStart::NoVoice {
                language: "en".into(),
                offer: packs.first().cloned(),
            });
        }
        match &*self.listening.lock().unwrap() {
            Some(_) => {
                *self.voice_reads.lock().unwrap() = true;
                Ok(ListenStart::Narration)
            }
            None => unsupported(),
        }
    }
    fn listen_control(&self, turn: ListenTurn, control: &ListenControl) -> ApiResult<()> {
        if matches!(control, ListenControl::Speed(_)) {
            self.saves()?;
        }
        self.listen_controls.lock().unwrap().push(control.clone());
        if *control == ListenControl::Stop {
            self.begin_listening(turn.listening);
            if self.listening_goes_on(turn.listening) {
                *self.stopped_listening.lock().unwrap() = turn.listening;
                *self.voice_reads.lock().unwrap() = false;
            }
        }
        if let ListenControl::Seek(place) = control {
            let executor = self.slow_listen.lock().unwrap().take();
            if let Some(executor) = executor {
                executor.advance_clock(Duration::from_millis(500));
                executor.run_until_parked();
            }
            let (book, _) = self.reader.as_ref().expect("the reader is open");
            let chapter = book.chapter_index(&place.chapter).unwrap() as u32;
            if self.chapter_fails_now(chapter) {
                return Err(ApiError::other("The chapter could not be read."));
            }
            if let Some(state) = self.listening.lock().unwrap().as_mut() {
                (state.chapter, state.start) = (chapter, place.offset);
                (state.end, state.word) = (place.offset + 10, None);
            }
        }
        Ok(())
    }
    fn stop_speaking(&self) -> ApiResult<()> {
        *self.stops.lock().unwrap() += 1;
        Ok(())
    }
    fn listen_state(&self) -> ApiResult<ListenState> {
        if *self.listen_state_fails.lock().unwrap() {
            return Err(ApiError::other("The voice did not answer."));
        }
        Ok(ListenState {
            listening: *self.newest_listening.lock().unwrap(),
            ..self.listening.lock().unwrap().clone().unwrap_or_default()
        })
    }
    fn create_audiobook(&self, _: &LibraryId, book: BookId) -> ApiResult<()> {
        self.saves()?;
        self.audiobooks_created.lock().unwrap().push(book);
        Ok(())
    }
    fn play_voice_sample(&self, _: &str) -> ApiResult<()> {
        if self.failing_sample {
            return Err(ApiError::other("the voice is gone"));
        }
        Ok(())
    }
    fn set_reading_position(
        &self,
        _: &LibraryId,
        _: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<()> {
        self.call_order.lock().unwrap().push("set_reading_position");
        if *self.places_fail.lock().unwrap() {
            return Err(ApiError::other("The drive is away."));
        }
        self.positions.lock().unwrap().push(position.clone());
        call_back(&self.on_store_place);
        Ok(())
    }
    fn reader_settings(&self) -> ApiResult<ReaderSettings> {
        let stored = *self.stored_reader.lock().unwrap();
        call_back(&self.on_reader_settings);
        Ok(stored.unwrap_or(self.reader_settings))
    }
    fn reading_time_left(
        &self,
        _: &LibraryId,
        _: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<TimeLeft> {
        self.time_left_asked.lock().unwrap().push(position.clone());
        Ok(TimeLeft::default())
    }
    fn add_reader_font(&self, file: &std::path::Path) -> ApiResult<FontAdd> {
        self.saves()?;
        self.stores(format!("font {}", file.display()))?;
        for (name, id, family, system_family) in [
            ("booker.ttf", 77, "Booker", None),
            ("georgia.ttf", 78, "Georgia", Some("Georgia")),
        ] {
            if file.ends_with(name) {
                return Ok(FontAdd {
                    font: AddedFont {
                        id,
                        family: family.into(),
                        faces: vec![vec![0]],
                    },
                    other_faces: vec![],
                    new_files: vec![],
                    system_family,
                });
            }
        }
        Err(ApiError::invalid("This file is not a font."))
    }
    fn remove_reader_font(&self, font: u64, _: Option<&[PathBuf]>) -> ApiResult<()> {
        self.saves()?;
        self.stores(format!("no font {font}"))
    }
    fn set_reader_settings(&self, settings: ReaderSettings) -> ApiResult<()> {
        self.saves()?;
        *self.stored_reader.lock().unwrap() = Some(settings);
        Ok(())
    }
    fn appearance(&self) -> ApiResult<Appearance> {
        Ok(Appearance::default())
    }
    fn set_appearance(&self, appearance: Appearance) -> ApiResult<()> {
        self.saves()?;
        let text = appearance.accessibility.larger_text;
        self.stores(format!("{:?} {text:?}", appearance.scheme))
    }
    fn create_highlight(
        &self,
        _: &LibraryId,
        book: BookId,
        new: &NewHighlight,
    ) -> ApiResult<Annotation> {
        wait_for_others(&self.slow_highlight);
        if *self.create_fails.lock().unwrap() {
            return Err(ApiError::other("The other computer is offline."));
        }
        let mut all = self.new_highlights.lock().unwrap();
        all.push(new.clone());
        let id = match all.len() {
            1 => "made".to_owned(),
            count => format!("made {count}"),
        };
        self.made_highlights.lock().unwrap().push(PlacedHighlight {
            id: id.clone(),
            start: new.start,
            end: new.end,
            color: new.color,
            note: new.note.clone(),
        });
        let made = anchored(&id, new.start, new.end, new.color);
        for detail in self.details.lock().unwrap().iter_mut() {
            if detail.row.id == book {
                detail.annotations.push(made.clone());
            }
        }
        Ok(made)
    }
    fn update_highlight(
        &self,
        _: &LibraryId,
        book: BookId,
        id: &str,
        change: &HighlightChange,
    ) -> ApiResult<ryn_api::ChangedNote> {
        if !self.stored_highlights {
            return unsupported();
        }
        wait_for_others(&self.slow_highlight);
        self.saves()?;
        let on_edit = self.on_highlight_edit.lock().unwrap().clone();
        if let Some(on_edit) = on_edit {
            on_edit(id);
        }
        let refused = self.refused_note.lock().unwrap().clone();
        let note = change.note.clone().flatten().unwrap_or_default();
        if *self.update_fails.lock().unwrap() || refused.is_some_and(|text| note.contains(&text)) {
            return Err(ApiError::other("The other computer is offline."));
        }
        let mut before = None;
        let mut details = self.details.lock().unwrap();
        for detail in details.iter_mut().filter(|d| d.row.id == book) {
            for annotation in detail.annotations.iter_mut().filter(|a| a.id == id) {
                before = annotation.note.clone();
                ryn_api::queue::apply_change(annotation, change);
            }
        }
        drop(details);
        let during = self.during_update.lock().unwrap().take();
        if let Some(during) = during {
            during();
        }
        Ok(change.changed(before))
    }
    fn keep_waiting_notes(&self, notes: &[WaitingNote], old: &[WaitingNote]) -> ApiResult<()> {
        let takes = *self.waiting_notes_take.lock().unwrap();
        std::thread::sleep(takes);
        let mut waiting = self.waiting_notes.lock().unwrap();
        let mut now = waiting.clone();
        for old in old {
            let equal = now.iter().rposition(|note| note == old);
            let changed = || now.iter().rposition(|note| note.is_same_entry(old));
            if let Some(at) = equal.or_else(changed) {
                now.remove(at);
            }
        }
        now.extend_from_slice(notes);
        // A full disk can still remove the file.
        if now != *waiting && !now.is_empty() && *self.waiting_notes_fail.lock().unwrap() {
            return Err(ApiError::other("The disk is full."));
        }
        *waiting = now;
        Ok(())
    }
    fn keep_typed_details(&self, sheet: &SheetOf, typed: Option<&TypedDetails>) -> ApiResult<()> {
        if *self.typed_details_fail.lock().unwrap() {
            return Err(ApiError::other("The disk is full."));
        }
        let mut kept = self.typed_details.lock().unwrap();
        kept.retain(|older| !older.sheet.has_same_books(sheet));
        kept.extend(typed.cloned());
        Ok(())
    }
    fn typed_details(&self) -> ApiResult<Vec<TypedDetails>> {
        Ok(self.typed_details.lock().unwrap().clone())
    }
    fn store_waiting_notes(&self, notes: &[WaitingNote]) -> Vec<WaitingNote> {
        let ends = PartialBackend::store_notes_in_libraries(self, notes);
        let left = left_of(notes, &ends);
        let mut waiting = self.waiting_notes.lock().unwrap();
        waiting.retain(|old| {
            let is_decided = notes.iter().any(|note| note == old || note.is_over(old));
            left.contains(old) || !is_decided
        });
        waiting.dedup();
        left.into_iter().filter(|n| !waiting.contains(n)).collect()
    }
    fn store_notes_in_libraries(&self, notes: &[WaitingNote]) -> Vec<NoteEnd> {
        let ends = store_each(self, notes);
        if let Some(note) = self.other_note.lock().unwrap().take() {
            self.details.lock().unwrap()[0].annotations[0].note = Some(note);
        }
        ends
    }
    fn waiting_reviews(
        &self,
        library: &LibraryId,
        book: BookId,
        stored: Option<&str>,
    ) -> Vec<WaitingNote> {
        let mut waiting = self.waiting_notes.lock().unwrap().clone();
        waiting.retain(|note| {
            note.is_of(library, book, None) && note.review_step(stored) != ReviewStep::Done
        });
        waiting
    }
    fn waiting_notes_come_first(&self) -> ApiResult<()> {
        *self.waiting_notes_come_first.lock().unwrap() = true;
        Ok(())
    }
    fn store_notes_of_last_run(&self) -> ApiResult<()> {
        assert!(*self.waiting_notes_come_first.lock().unwrap());
        let waiting = self.waiting_notes.lock().unwrap().clone();
        PartialBackend::store_waiting_notes(self, &waiting);
        Ok(())
    }
    fn delete_highlight(&self, _: &LibraryId, book: BookId, id: &str) -> ApiResult<()> {
        wait_for_others(&self.slow_delete);
        self.saves()?;
        if *self.delete_fails.lock().unwrap() {
            return Err(ApiError::other("The other computer is offline."));
        }
        let mut details = self.details.lock().unwrap();
        let detail = details
            .iter_mut()
            .find(|d| d.row.id == book)
            .ok_or_else(|| ApiError::not_found("no book"))?;
        detail.annotations.retain(|a| a.id != id);
        self.deleted_highlights.lock().unwrap().push(id.to_owned());
        Ok(())
    }
    fn restore_highlight(
        &self,
        _: &LibraryId,
        book: BookId,
        annotation: &Annotation,
    ) -> ApiResult<()> {
        wait_for_others(&self.slow_restore);
        self.saves()?;
        if *self.restore_fails.lock().unwrap() {
            return Err(ApiError::other("The other computer is offline."));
        }
        let mut details = self.details.lock().unwrap();
        let detail = details
            .iter_mut()
            .find(|d| d.row.id == book)
            .ok_or_else(|| ApiError::not_found("no book"))?;
        detail.annotations.push(annotation.clone());
        self.deleted_highlights
            .lock()
            .unwrap()
            .retain(|id| *id != annotation.id);
        Ok(())
    }
    fn remove_command_line_folder(&self, folder: &std::path::Path) -> ApiResult<Vec<PathBuf>> {
        let mut folders = self.command_line_folders.lock().unwrap();
        folders.retain(|f| f != folder);
        Ok(folders.clone())
    }
    fn my_words(&self, _: Option<&WordBook>) -> ApiResult<MyWords> {
        self.call_order.lock().unwrap().push("my_words");
        if *self.words_fail.lock().unwrap() {
            return Err(ApiError::other("The other computer cannot be reached."));
        }
        let removed = self.removed_words.lock().unwrap();
        let mut words = self.words.clone();
        let count = |words: &MyWords| words.groups.iter().map(|g| g.terms.len()).sum::<usize>();
        let before = count(&words);
        words
            .groups
            .retain(|g| !g.terms.iter().any(|t| removed.contains(&t.term)));
        let gone = u32::try_from(before - count(&words)).unwrap_or(u32::MAX);
        words.total = words.total.saturating_sub(gone);
        Ok(words)
    }
    fn add_bookmark(
        &self,
        _: &LibraryId,
        book: BookId,
        position: &ReadingPosition,
    ) -> ApiResult<Bookmark> {
        self.stores_bookmark_or_word()?;
        let made = Bookmark {
            id: format!("{}:{}", position.chapter, position.offset),
            position: position.clone(),
            title: None,
            text: String::new(),
            created: Timestamp::now(),
        };
        self.change_bookmarks(book, |marks| marks.push(made.clone()));
        Ok(made)
    }
    fn remove_bookmark(&self, _: &LibraryId, book: BookId, id: &str) -> ApiResult<()> {
        self.stores_bookmark_or_word()?;
        self.change_bookmarks(book, |marks| marks.retain(|b| b.id != id));
        Ok(())
    }
    fn remove_words(&self, terms: &[String]) -> ApiResult<()> {
        self.saves()?;
        self.stores_bookmark_or_word()?;
        self.removed_words
            .lock()
            .unwrap()
            .extend(terms.iter().cloned());
        Ok(())
    }
    fn save_word(&self, term: &str, _: &LibraryId, _: BookId) -> ApiResult<()> {
        self.stores_bookmark_or_word()?;
        self.stores(term)
    }
    fn book_voice(&self, _: &LibraryId, _: BookId) -> ApiResult<BookVoice> {
        let on_book_voice = self.on_book_voice.lock().unwrap().take();
        if let Some(on_book_voice) = on_book_voice {
            on_book_voice();
        }
        Ok(self.voice.clone())
    }
    fn voices(&self, _: &str) -> ApiResult<Vec<String>> {
        Ok(self.voices.clone())
    }
    fn device_files(&self, _: &LibraryId, _: BookId) -> ApiResult<Vec<DeviceFile>> {
        if self.connection.is_unreachable() {
            return Err(ApiError::new(
                ErrorKind::Network,
                "Can't reach 192.168.1.20:7313. Check that both devices are on the same network and that Readwyn server is on there.",
            ));
        }
        let connected = self.next_devices.lock().unwrap();
        if connected.as_ref().is_some_and(|devices| devices.is_empty()) {
            return Ok(Vec::new());
        }
        Ok(self.device_files.clone())
    }

    fn merge_books(&self, _: &LibraryId, request: &MergeRequest) -> ApiResult<MergeReport> {
        self.saves()?;
        self.merges.lock().unwrap().push(request.clone());
        Ok(MergeReport { book: BookId(900) })
    }
    fn split_outline(&self, _: &LibraryId, _: BookId) -> ApiResult<SplitOutline> {
        Ok(self.outline.clone().unwrap_or_default())
    }
    fn split_book(&self, _: &LibraryId, request: &SplitRequest) -> ApiResult<SplitReport> {
        self.saves()?;
        self.splits.lock().unwrap().push(request.clone());
        Ok(SplitReport {
            books: (0..request.parts.len() as u64)
                .map(|i| BookId(901 + i))
                .collect(),
        })
    }

    fn library_health(&self, _: &LibraryId) -> ApiResult<ryn_api::health::LibraryHealth> {
        *self.health_loads.lock().unwrap() += 1;
        Ok(self.health.clone().unwrap_or_default())
    }
    fn merge_plan(
        &self,
        _: &LibraryId,
        keep: BookId,
        _: &[BookId],
    ) -> ApiResult<ryn_api::health::MergePlan> {
        Ok(self
            .merge_plan
            .clone()
            .unwrap_or(ryn_api::health::MergePlan {
                keep,
                formats: Vec::new(),
                shelves: Vec::new(),
                reads: 0,
                highlights: 0,
                identifiers: Vec::new(),
                reading: Vec::new(),
                progress: None,
            }))
    }
    fn merge_duplicates(&self, _: &LibraryId, merge: &ryn_api::health::BookMerge) -> ApiResult<()> {
        self.health_merges.lock().unwrap().push(merge.clone());
        self.saves()
    }
    fn apply_fix(&self, _: &LibraryId, changes: &[ryn_api::health::FixChange]) -> ApiResult<()> {
        self.health_fixes.lock().unwrap().push(changes.to_vec());
        self.saves()
    }
    fn edit_details(&self, _: &LibraryId, book: BookId, edit: &BookEdit) -> ApiResult<EditReport> {
        self.saves()?;
        self.edits.lock().unwrap().push((book, edit.clone()));
        let title = edit.title.is_some().then(|| "title".into());
        let series = edit.series.is_some().then(|| "series".into());
        Ok(EditReport {
            changed_fields: title.into_iter().chain(series).collect(),
        })
    }
    fn start_health_fetch(
        &self,
        library: &LibraryId,
        check: ryn_api::health::Check,
    ) -> ApiResult<Job> {
        self.health_fetches.lock().unwrap().push(check);
        let kind = match check {
            ryn_api::health::Check::SmallCover => JobKind::FindCovers,
            _ => JobKind::FetchDetails,
        };
        Ok(Job {
            id: JobId(7),
            kind,
            library: library.clone(),
            state: JobState::Running,
            done: 0,
            total: 6,
            percent: 0,
            current: None,
            step: None,
            seconds_left: None,
            message: None,
            warnings: Vec::new(),
            problem_books: 0,
            device: None,
        })
    }
    fn found_details(&self, _: JobId) -> ApiResult<ryn_api::health::FoundDetails> {
        self.found_details
            .clone()
            .ok_or_else(|| ApiError::not_found("no such job"))
    }
    fn start_fetch_details(&self, library: &LibraryId, books: &[BookId]) -> ApiResult<Job> {
        self.saves()?;
        self.selection_fetches.lock().unwrap().push(books.to_vec());
        Ok(Job {
            id: JobId(8),
            kind: JobKind::FetchDetails,
            library: library.clone(),
            state: JobState::Running,
            done: 0,
            total: books.len() as u32,
            percent: 0,
            current: None,
            step: None,
            seconds_left: None,
            message: None,
            warnings: Vec::new(),
            problem_books: 0,
            device: None,
        })
    }
    fn start_find_covers(&self, library: &LibraryId, books: &[BookId]) -> ApiResult<Job> {
        let job = self.start_fetch_details(library, books)?;
        Ok(Job {
            kind: JobKind::FindCovers,
            ..job
        })
    }
    fn health_findings(
        &self,
        _: &LibraryId,
        check: ryn_api::health::Check,
    ) -> ApiResult<ryn_api::health::Findings> {
        Ok(self
            .findings
            .iter()
            .find(|f| f.check == check)
            .cloned()
            .unwrap_or(ryn_api::health::Findings {
                check,
                findings: Vec::new(),
                total: 0,
                ignored: 0,
                settled: 0,
                ignored_findings: Vec::new(),
            }))
    }
    fn ignore_finding(
        &self,
        _: &LibraryId,
        book: BookId,
        check: ryn_api::health::Check,
        ignored: bool,
    ) -> ApiResult<()> {
        self.saves()?;
        let list = if ignored {
            &self.ignored
        } else {
            &self.shown_again
        };
        list.lock().unwrap().push((book, check));
        Ok(())
    }
    fn check_library_files(&self, _: &LibraryId) -> ApiResult<u32> {
        *self.file_checks.lock().unwrap() += 1;
        self.saves().map(|()| 0)
    }
    fn set_health_fields(&self, fields: &[DetailField]) -> ApiResult<()> {
        let on_health_fields = self.on_health_fields.lock().unwrap().clone();
        if let Some(on_health_fields) = on_health_fields {
            on_health_fields(fields);
        }
        self.health_fields.lock().unwrap().push(fields.to_vec());
        self.saves()
    }
    fn set_not_duplicates(&self, _: &LibraryId, books: &[BookId]) -> ApiResult<()> {
        self.saves()?;
        self.stores(format!("not duplicates: {}", books.len()))
    }
    fn apply_found_covers(&self, _: JobId, books: &[BookId]) -> ApiResult<AppliedFound> {
        self.saves()?;
        self.stores(format!("covers: {}", books.len()))
            .map(|()| AppliedFound {
                saved: 1,
                ..AppliedFound::default()
            })
    }
    fn apply_found_details(
        &self,
        _: JobId,
        picks: &[ryn_api::health::FieldPick],
    ) -> ApiResult<AppliedFound> {
        self.saves()?;
        self.stores(format!("details: {}", picks.len()))
            .map(|()| AppliedFound {
                saved: 1,
                ..AppliedFound::default()
            })
    }
    fn undo_not_duplicates(&self, _: &LibraryId, books: &[BookId]) -> ApiResult<()> {
        self.undone_not_duplicates
            .lock()
            .unwrap()
            .push(books.to_vec());
        self.saves()
    }
    fn found_covers(&self, _: JobId) -> ApiResult<FoundCovers> {
        self.found_covers
            .clone()
            .ok_or_else(|| ApiError::not_found("no such job"))
    }
    fn fetch_taller_cover(&self, _: &LibraryId, book: BookId) -> ApiResult<Option<CoverImage>> {
        self.taller_cover_asked.lock().unwrap().push(book);
        call_back(&self.on_taller_cover);
        Ok(self.taller_cover.clone())
    }
}

/// Gives the notes that `backend` did not take.
pub fn store_waiting(backend: &impl PartialBackend, notes: &[WaitingNote]) -> Vec<WaitingNote> {
    left_of(notes, &store_each(backend, notes))
}

fn left_of(notes: &[WaitingNote], ends: &[NoteEnd]) -> Vec<WaitingNote> {
    let left = notes
        .iter()
        .zip(ends)
        .filter(|(_, end)| **end == NoteEnd::Left);
    left.map(|(note, _)| note.clone()).collect()
}

fn store_each(backend: &impl PartialBackend, notes: &[WaitingNote]) -> Vec<NoteEnd> {
    let mut notes = notes.to_vec();
    let mut ends = vec![NoteEnd::Left; notes.len()];
    let (highlights, reviews): (Vec<_>, Vec<_>) =
        (0..notes.len()).partition(|at| notes[*at].highlight.is_some());
    let mut newer_waits = HashSet::new();
    for at in highlights.into_iter().chain(reviews.into_iter().rev()) {
        let note = notes[at].clone();
        let of_book = (note.library.clone(), note.book);
        if ends[at] != NoteEnd::Left || newer_waits.contains(&of_book) {
            continue;
        }
        let is_taken = store_one(backend, &note);
        let mut of_older = NoteEnd::BehindNewer;
        if is_taken {
            ends[at] = NoteEnd::InLibrary;
            of_older = NoteEnd::InLibrary;
        }
        if note.highlight.is_some() || is_taken && note.text.is_none() {
            continue;
        }
        for (older, end) in notes[..at].iter_mut().zip(&mut ends) {
            if *end == NoteEnd::Left && note.is_over(older) {
                *end = of_older;
            }
            if is_taken && older.is_of(&note.library, note.book, None) {
                older.keep_later_save(note.text.as_deref());
            }
        }
        if !is_taken {
            newer_waits.insert(of_book);
        }
    }
    ends
}

fn store_one(backend: &impl PartialBackend, note: &WaitingNote) -> bool {
    let (library, book) = (&note.library, note.book);
    let Ok(detail) = PartialBackend::book(backend, library, book) else {
        return false;
    };
    let Some(id) = &note.highlight else {
        return match note.review_step(detail.review.as_deref()) {
            ReviewStep::Done => true,
            ReviewStep::KeepBoth => false,
            ReviewStep::Store => {
                PartialBackend::set_review(backend, library, book, note.text.clone()).is_ok()
            }
        };
    };
    let Some(highlight) = detail.annotations.iter().find(|a| a.id == *id) else {
        return false;
    };
    let change = note.change_of(highlight.note.as_deref());
    change.is_none_or(|change| {
        PartialBackend::update_highlight(backend, library, book, id, &change).is_ok()
    })
}

pub fn open(
    cx: &mut TestAppContext,
    backend: Fake,
    appearance: Appearance,
    width: f32,
    height: f32,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    open_as(cx, backend, appearance, size(px(width), px(height)), false)
}

pub fn open_a11y(
    cx: &mut TestAppContext,
    backend: Fake,
    appearance: Appearance,
    width: f32,
    height: f32,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    open_as(cx, backend, appearance, size(px(width), px(height)), true)
}

fn open_as(
    cx: &mut TestAppContext,
    backend: Fake,
    appearance: Appearance,
    size: Size<Pixels>,
    a11y: bool,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    // Without a scene, the 3D library shows the same with a GPU and without one.
    ryn_ui::library3d::draw_no_scene();
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(appearance, cx);
    });
    let marks = match (&backend.reader, &backend.comic) {
        (Some((book, _)), _) => Some((book.book, book.bookmarks.clone())),
        (None, Some(comic)) => Some((comic.book, comic.bookmarks.clone())),
        (None, None) => None,
    };
    if let Some((book, marks)) = marks {
        backend.change_bookmarks(book, |kept| kept.extend(marks));
    }
    let backend = Arc::new(backend);
    open_view(cx, size, a11y, move |window, cx| {
        LibraryWindow::new(backend, window, cx)
    })
}

/// The window has its size and its accessibility tree from its first frame: a change of one of them
/// draws the window again.
pub fn open_view<V: Render>(
    cx: &mut TestAppContext,
    size: Size<Pixels>,
    a11y: bool,
    build: impl FnOnce(&mut Window, &mut Context<V>) -> V,
) -> (Entity<V>, &mut VisualTestContext) {
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::new(Point::default(), size))),
        ..Default::default()
    };
    let window = cx.before_frame(|cx| {
        cx.update(|cx| {
            cx.open_window(options, |window, cx| {
                window.set_a11y_forced(a11y);
                cx.new(|cx| build(window, cx))
            })
        })
    });
    let window = window.expect("a window");
    let view = window.root(cx).expect("the view of the window");
    let vcx = VisualTestContext::from_window(*window, cx).into_mut();
    settle(vcx);
    (view, vcx)
}

/// Does not end the animation of a turn back by one spread that a screen reader asks for.
pub fn settle(vcx: &mut VisualTestContext) {
    vcx.run_until_parked();
    vcx.simulate_next_frame();
    vcx.run_until_parked();
}

/// After a change that the test makes itself, without a `notify`, for example a scroll.
pub fn redraw(vcx: &mut VisualTestContext) {
    vcx.update(|window, _| window.refresh());
    settle(vcx);
}

pub fn rest(vcx: &mut VisualTestContext) {
    for _ in 0..300 {
        vcx.executor().advance_clock(Duration::from_millis(10));
        vcx.run_until_parked();
    }
    settle(vcx);
}

/// The reader that listens asks for the voice each 100 ms, and the voice picker each 500 ms: a
/// `rest` draws the window for each answer.
pub fn let_the_voice_go_on(vcx: &mut VisualTestContext) {
    for _ in 0..6 {
        vcx.executor().advance_clock(Duration::from_millis(100));
        vcx.run_until_parked();
    }
    settle(vcx);
}

pub fn swipe(vcx: &mut VisualTestContext, dy: f32) {
    vcx.simulate_event(ScrollWheelEvent {
        position: point(px(WIDTH / 2.), px(HEIGHT / 2.)),
        delta: ScrollDelta::Pixels(point(px(0.), px(dy))),
        modifiers: Modifiers::none(),
        touch_phase: TouchPhase::Moved,
    });
    settle(vcx);
}

/// On Windows the three caption buttons are Tab stops after the top bar: add this number to a count
/// of Tab presses.
pub fn window_controls_drawn(vcx: &mut VisualTestContext) -> usize {
    ["window-minimize", "window-maximize", "window-close"]
        .into_iter()
        .filter(|selector| vcx.debug_bounds(selector).is_some())
        .count()
}

/// The status tabs and Sort are 573 px and 169 px here (0.6 em a letter), and 551 px and 141 px
/// with the real faces.
pub const FAKE_TEXT_EXCESS: f32 = (573. - 551.) + (169. - 141.);

pub fn bounds(vcx: &mut VisualTestContext, name: &'static str) -> Bounds<Pixels> {
    vcx.debug_bounds(name)
        .unwrap_or_else(|| panic!("no element `{name}` was drawn"))
}

pub fn f(p: Pixels) -> f32 {
    f32::from(p)
}

pub fn update<R>(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    f: impl FnOnce(&mut LibraryWindow, &mut gpui::Window, &mut gpui::Context<LibraryWindow>) -> R,
) -> R {
    let window = vcx.window_handle();
    let r = vcx.before_frame(|cx| {
        window.update(cx, |_, window, cx| {
            view.update(cx, |v, cx| f(v, window, cx))
        })
    });
    settle(vcx);
    r.expect("the window is open")
}

pub fn highlight(id: &str, chapter: &str) -> Annotation {
    Annotation {
        id: id.into(),
        source: "kobo".into(),
        kind: AnnotationKind::Highlight,
        color: HighlightColor::Yellow,
        text: "If we had a keen vision and feeling of all ordinary human life.".into(),
        note: None,
        chapter_title: Some(chapter.into()),
        chapter_index: Some(0),
        chapter_progress: 0.0,
        created: None,
        modified: None,
        context: None,
        anchor: None,
        location: None,
        page: None,
    }
}

pub fn paragraph(text: &str, start: u32) -> RenderBlock {
    RenderBlock::Text(TextBlock {
        align: TextAlignment::Justify,
        scale: 1.0,
        inlines: vec![Inline::Text(StyledRun {
            text: text.into(),
            start,
            style: RunStyle {
                scale: 1.0,
                ..RunStyle::default()
            },
            link: None,
            ..Default::default()
        })],
        ..TextBlock::default()
    })
}

pub fn chapter(text: &str, count: usize, highlights: Vec<PlacedHighlight>) -> RenderChapter {
    let length = text.chars().count() as u32 + 1;
    RenderChapter {
        index: 0,
        path: "c.xhtml".into(),
        blocks: (0..count as u32)
            .map(|i| paragraph(text, i * length))
            .collect(),
        highlights,
        length: length * count as u32,
        ..Default::default()
    }
}

pub fn reader_book(title: &str, chapter: &RenderChapter, toc: usize) -> ReaderBook {
    ReaderBook {
        opened_from_device: None,
        book: BookId(1),
        title: title.into(),
        chapters: vec![chapter.path.clone()],
        chapter_lengths: vec![chapter.length],
        toc: (0..toc)
            .map(|i| TocEntry {
                title: format!("Chapter {}", i + 1),
                depth: 0,
                chapter: 0,
                offset: 0,
            })
            .collect(),
        position: None,
        language: None,
        bookmarks: Vec::new(),
    }
}

pub const PROSE: &str = "Some discouragement, some faintness of heart at the new real future which replaces the imaginary, is not unusual, and we do not expect people to be deeply moved by what is not unusual. If we had a keen vision and feeling of all ordinary human life, it would be like hearing the grass grow and the squirrel's heart beat.";

pub fn open_reader(
    cx: &mut TestAppContext,
    fake: Fake,
    book: ReaderBook,
    chapter: RenderChapter,
    width: f32,
    height: f32,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    open_reader_as(
        cx,
        fake,
        (book, chapter),
        size(px(width), px(height)),
        false,
    )
}

pub fn open_reader_a11y(
    cx: &mut TestAppContext,
    fake: Fake,
    book: ReaderBook,
    chapter: RenderChapter,
    width: f32,
    height: f32,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    open_reader_as(cx, fake, (book, chapter), size(px(width), px(height)), true)
}

fn open_reader_as(
    cx: &mut TestAppContext,
    mut fake: Fake,
    book: (ReaderBook, RenderChapter),
    size: Size<Pixels>,
    a11y: bool,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    fake.reader = Some(book);
    let (view, vcx) = open_as(cx, fake, Appearance::default(), size, false);
    update(&view, vcx, |v, w, cx| {
        w.set_a11y_forced(a11y);
        v.select_book(BookId(1), cx);
        v.open_reader(w, cx);
    });
    assert!(
        view.read_with(vcx, |v, cx| v
            .reader
            .as_ref()
            .is_some_and(|r| r.read(cx).layout(0).is_some())),
        "the reader shows the chapter"
    );
    (view, vcx)
}

pub fn update_reader<R>(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    f: impl FnOnce(
        &mut ryn_ui::reader::ReaderView,
        &mut gpui::Window,
        &mut gpui::Context<ryn_ui::reader::ReaderView>,
    ) -> R,
) -> R {
    let reader = view.read_with(vcx, |v, _| v.reader.clone().expect("the reader is open"));
    let window = vcx.window_handle();
    let r = vcx.before_frame(|cx| {
        window.update(cx, |_, window, cx| {
            reader.update(cx, |r, cx| f(r, window, cx))
        })
    });
    settle(vcx);
    r.expect("the window is open")
}

pub fn read_reader<R>(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
    f: impl FnOnce(&ryn_ui::reader::ReaderView) -> R,
) -> R {
    let reader = view.read_with(vcx, |v, _| v.reader.clone().expect("the reader is open"));
    reader.read_with(vcx, |r, _| f(r))
}

pub fn shortcut(mac: &str) -> String {
    ryn_ui::keys::keystroke(mac).unwrap_or_else(|| mac.to_owned())
}
