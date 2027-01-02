use std::path::Path;
use std::sync::Arc;

use ryn_api::health::{BookMerge, DetailField, FieldPick, FixChange, FixField};
use ryn_api::{ApiResult, EditReport, ImportInto, Job, JobKind, SyncChoices};
use ryn_api::{Backend, BookEdit, BookId, BooksEdit, JobId, LibraryId, PartialBackend};

use super::WatchedBackend;
use crate::edit::writes::DetailWrites;

const BOOK: BookId = BookId(1);
const OTHER: BookId = BookId(2);

/// Each call that a server gives only to an admin, and each call that a server gives in its own
/// way: the other levels change no details.
macro_rules! calls_that_can_write {
    ($(
        $area:ident {
            $(#[$area_doc:meta])*
            plain {$(
                $(#[$plain_doc:meta])*
                $level:ident $path:ident $variant:ident
                fn $plain:ident($($plain_args:tt)*) -> $plain_ret:ty $(= $plain_fake:expr)?;
            )*}
            special {$(
                $(#[$special_doc:meta])*
                fn $special:ident($($special_args:tt)*) -> $special_ret:ty $(= $special_fake:expr)?;
            )*}
        }
    )*) => {
        const CALLS: &[(&str, &str)] = &[
            $($((stringify!($level), stringify!($plain)),)*)*
            $($(("Admin", stringify!($special)),)*)*
        ];
    };
}

ryn_api::backend_calls!(calls_that_can_write);

/// These calls write no field that the sheet "Edit details" sends.
const NO_DETAILS: &str = "
    unread_libraries create_library rename_library delete_library set_library_order compact
    start_compact calibre_matches libraries jobs app_jobs unseen_imports note_import stop_job
    default_calibre_library scan_calibre this_mac_libraries convert_library remove_book
    remove_books list_books series_page preview_smart_shelf book add_progress check_files
    book_file set_status record_progress set_books_status lookup_metadata start_find_covers
    fetch_taller_cover cover_image spine_image found_covers keep_typed_details typed_details begin_connect finish_connect
    disconnect_service set_service_key remove_service_key preview_service_sync
    preview_goodreads_import send_service_progress device_book_matches detect_device
    send_to_device send_to_mounted_device detect_devices preview_device_sync device_books
    mounted_device_books device_import_books device_import_looks device_options
    set_device_options sync_counts preview_device_sync_with eject_device known_devices
    forget_device device_options_for set_device_options_for on_device_connect
    set_on_device_connect device_files remove_from_device device_backups_folder device_backups
    restore_device_backup open_reader reader_book open_reader_privately reader_chapter
    open_comic open_comic_privately comic_page close_reader open_file file_chapter file_page
    search_file file_contexts close_file set_reading_position add_bookmark remove_bookmark
    reading_time_left search_book match_contexts create_highlight update_highlight
    highlight_to_delete delete_highlight restore_highlight export_highlights save_word my_words
    search_words keep_undecided_review keep_waiting_notes store_waiting_notes store_notes_in_libraries
    waiting_notes_come_first waiting_reviews store_notes_of_last_run look_up look_up_in dictionaries
    set_dictionary_order download_dictionary stop_dictionary_download remove_dictionary speak
    stop_speaking voices speak_settings add_speak_language set_language_voice
    download_voice_pack stop_voice_pack_download remove_voice_pack play_voice_sample
    ready_voices listen listen_state listen_control audiobook create_audiobook stop_audiobook
    remove_audiobook set_listen set_menu_bar_icon new_pairing_code set_mac_level set_guest_sees
    remove_mac set_reader_app_sharing set_reader_app_port set_reader_app_names add_reader_app
    set_reader_app_currently_reading remove_reader_app connection server_status
    set_server_enabled reset_damaged_file connected_macs answer_request reader_apps connect_to
    pair_with_code ask_to_pair use_this_mac forget_server check_connection chosen_server computer_of_calls
    ask_for_level answer_access_request pending_changes take_refused_books refused_notes
    end_refused_notes set_available_offline
    offline_books offline_storage remove_offline_books send_queued reading_stats year_review
    year_review_card close_year_review_card library_3d_settings set_library_3d_settings
    books_with_files book_sources kept_book_list book_list book_source_cover start_book_downloads book_queue
    control_book_queue library_3d_books library_3d_materials download_library_3d_materials
    stop_library_3d_materials_download remove_library_3d_materials start_health_fetch
    start_fetch_details check_library_files set_not_duplicates undo_not_duplicates
    ignore_finding set_health_fields merge_books split_outline split_book library_health
    health_findings found_details sandboxed remember_folder reader_settings set_reader_settings
    reader_fonts add_reader_font remove_reader_font appearance set_appearance accent_icon
    download_accent_icon update_notices dismiss_update crash_report dismiss_crash_report
    command_line install_command_line command_line_folders allow_command_line_folder
    remove_command_line_folder language_setting set_language close_language_offer script_fonts
    download_script_font stop_script_font_download remove_script_font set_script_font_use
    script_font_faces
";

struct Quiet;

impl PartialBackend for Quiet {}

fn watched(inner: impl PartialBackend + 'static) -> (WatchedBackend, DetailWrites) {
    let writes = DetailWrites::default();
    let backend = WatchedBackend::new(Arc::new(inner), writes.clone());
    (backend, writes)
}

type Call = fn(&dyn Backend, &LibraryId);

const OF_ONE_BOOK: [(&str, Call); 8] = [
    ("edit_details", |b, library| {
        let _ = b.edit_details(library, BOOK, &BookEdit::default());
    }),
    ("fetch_metadata", |b, library| {
        let _ = b.fetch_metadata(library, BOOK);
    }),
    ("count_words", |b, library| {
        let _ = b.count_words(library, BOOK);
    }),
    ("edit_books", |b, library| {
        let _ = b.edit_books(library, &[BOOK], &BooksEdit::default());
    }),
    ("apply_found_covers", |b, _| {
        let _ = b.apply_found_covers(JobId(1), &[BOOK]);
    }),
    ("apply_found_details", |b, _| {
        let pick = FieldPick {
            book: BOOK,
            field: DetailField::Genre,
        };
        let _ = b.apply_found_details(JobId(1), &[pick]);
    }),
    ("apply_fix", |b, library| {
        let change = FixChange {
            book: BOOK,
            title: String::new(),
            field: FixField::Title,
            before: String::new(),
            after: String::new(),
            authors: Vec::new(),
            series: None,
        };
        let _ = b.apply_fix(library, &[change]);
    }),
    ("merge_duplicates", |b, library| {
        let merge = BookMerge {
            keep: BOOK,
            others: vec![OTHER],
            files: Vec::new(),
            progress: None,
        };
        let _ = b.merge_duplicates(library, &merge);
    }),
];

const OF_ANY_BOOK: [(&str, Call); 8] = [
    ("add_books", |b, library| {
        let _ = b.add_books(library, &[]);
    }),
    ("add_reviewed", |b, library| {
        let _ = b.add_reviewed(library, &[]);
    }),
    ("apply_device_sync", |b, library| {
        let _ = b.apply_device_sync(library, 1, &SyncChoices::default());
    }),
    ("import_calibre", |b, _| {
        let _ = b.import_calibre(None);
    }),
    ("import_device_books", |b, library| {
        let _ = b.import_device_books(library, Path::new("/kobo"), &[]);
    }),
    ("import_goodreads", |b, library| {
        let _ = b.import_goodreads(library, "", &[]);
    }),
    ("sync_service", |b, library| {
        let _ = b.sync_service(library, "goodreads", &[]);
    }),
    ("start_import", |b, library| {
        let _ = b.start_import(None, &ImportInto::Library(library.clone()), &[]);
    }),
];

#[test]
fn each_call_that_can_write_is_a_write_of_the_details_or_is_known_to_be_none() {
    let calls = CALLS.iter().filter(|(level, _)| *level == "Admin");
    let calls: Vec<&str> = calls.map(|(_, call)| *call).collect();
    let writes = OF_ONE_BOOK.iter().chain(&OF_ANY_BOOK);
    let writes: Vec<&str> = writes.map(|(call, _)| *call).collect();
    let known: Vec<&str> = NO_DETAILS.split_whitespace().chain(writes).collect();
    for call in &calls {
        let count = known.iter().filter(|known| *known == call).count();
        assert_eq!(count, 1, "{call}: a write of the details, or not?");
    }
    let gone: Vec<_> = known
        .iter()
        .filter(|known| !calls.contains(*known))
        .collect();
    assert!(gone.is_empty(), "no such calls: {gone:?}");
}

#[test]
fn each_write_of_the_details_makes_the_details_of_its_books_old() {
    let library = LibraryId("home".into());
    let cases = OF_ONE_BOOK.iter().map(|case| (case, false));
    for ((name, call), any_book) in cases.chain(OF_ANY_BOOK.iter().map(|case| (case, true))) {
        let (backend, writes) = watched(Quiet);
        call(&backend, &library);
        if *name == "start_import" {
            assert!(!writes.is_old(BOOK, 0, 0), "no import began");
            continue;
        }
        assert!(writes.is_old(BOOK, 0, 0), "{name}");
        assert_eq!(writes.is_old(OTHER, 0, 0), any_book, "{name}");
        let now = writes.now();
        assert!(!writes.is_old(BOOK, now, now), "{name}: the write ended");
    }
}

struct SeesItsWrite(DetailWrites);

impl PartialBackend for SeesItsWrite {
    fn edit_details(&self, _: &LibraryId, book: BookId, _: &BookEdit) -> ApiResult<EditReport> {
        assert!(self.0.runs(book));
        assert!(!self.0.runs(OTHER));
        Ok(EditReport {
            changed_fields: Vec::new(),
        })
    }
}

#[test]
fn a_write_runs_until_its_call_ends() {
    let writes = DetailWrites::default();
    let backend = WatchedBackend::new(Arc::new(SeesItsWrite(writes.clone())), writes.clone());
    let library = LibraryId("home".into());
    let backend: &dyn Backend = &backend;
    let saved = backend.edit_details(&library, BOOK, &BookEdit::default());
    assert!(saved.is_ok(), "the call goes to the library");
    assert!(!writes.runs(BOOK));
}

#[derive(Default)]
struct Imports(parking_lot::Mutex<Vec<Job>>);

impl PartialBackend for Imports {
    fn start_import(
        &self,
        _: Option<std::path::PathBuf>,
        _: &ImportInto,
        _: &[BookId],
    ) -> ApiResult<Job> {
        let job = Job::running(JobId(1), JobKind::Import, &LibraryId("home".into()), 1);
        self.0.lock().push(job.clone());
        Ok(job)
    }
    fn jobs(&self) -> ApiResult<Vec<Job>> {
        Ok(std::mem::take(&mut *self.0.lock()))
    }
}

#[test]
fn an_import_is_a_write_from_its_start_until_the_list_of_the_jobs_shows_its_end() {
    let (backend, writes) = watched(Imports::default());
    let backend: &dyn Backend = &backend;
    let into = ImportInto::Library(LibraryId("home".into()));
    assert!(backend.start_import(None, &into, &[]).is_ok());
    let loaded = writes.now();
    let load_is_old = |loaded| writes.is_old(BOOK, loaded, writes.ask());
    assert!(load_is_old(loaded));
    for (list, asked_once_is_enough) in [("runs", true), ("ended", false)] {
        let asked = writes.ask();
        let loaded = writes.now();
        assert!(backend.jobs().is_ok());
        let is_new = !writes.is_old(BOOK, loaded, asked);
        assert_eq!(is_new, asked_once_is_enough, "{list}");
    }
    assert!(!load_is_old(writes.now()), "no import runs");
}
