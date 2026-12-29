use std::path::{Path, PathBuf};

use ryn_api::{
    ApiError, BookRow, Format, JobId, JobKind, JobState, LinkState, PairRequest, PendingChanges,
    Timestamp,
};

use super::*;

fn scan(source: &str, books: u32) -> CalibreScan {
    CalibreScan {
        source: PathBuf::from(source),
        books,
        bytes: 0,
        seconds: 0,
        list: Vec::new(),
    }
}

fn home(state: &mut ViewState) -> LibraryId {
    let home = LibraryId("home".into());
    state.library.libraries = vec![LibraryInfo {
        id: home.clone(),
        name: "Home".into(),
        data_folder: PathBuf::from("/x/home"),
    }];
    state.library.current = Some(home.clone());
    home
}

pub(super) fn job(id: u64, kind: JobKind, state: JobState, done: u32) -> Job {
    Job {
        id: JobId(id),
        kind,
        library: LibraryId("calibre".into()),
        state,
        done,
        total: 10,
        percent: 0,
        current: None,
        step: None,
        seconds_left: None,
        message: None,
        warnings: vec![],
        problem_books: 0,
        device: None,
    }
}

pub(super) fn info(id: &str, name: &str) -> LibraryInfo {
    LibraryInfo {
        id: LibraryId(id.into()),
        name: name.into(),
        data_folder: PathBuf::from("/data"),
    }
}

fn row(id: u64) -> BookRow {
    BookRow {
        id: BookId(id),
        title: format!("Book {id}"),
        authors: vec![],
        series: None,
        status: None,
        shelves: vec![],
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: Timestamp(0),
        languages: vec![],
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

fn pair_request() -> PairRequest {
    PairRequest {
        id: "7".into(),
        name: "MacBook Air".into(),
        address: "192.168.1.30".into(),
        number: "123456".into(),
        at: Timestamp(0),
    }
}

pub(super) fn found_jobs(jobs: Vec<Job>) -> JobsFound {
    JobsFound {
        jobs: Some(jobs),
        ..JobsFound::default()
    }
}

#[test]
fn the_sheet_scans_at_open_except_in_the_sandbox_without_a_source() {
    assert!(ImportForm::new(false).scans_at_open(None));
    assert!(ImportForm::new(true).scans_at_open(Some(Path::new("/calibre"))));
    assert!(!ImportForm::new(true).scans_at_open(None));
}

#[test]
fn a_scan_of_a_later_folder_drops_the_answer_for_the_earlier_folder() {
    let mut form = ImportForm::new(false);
    form.begin_scan(Some(PathBuf::from("/later")));

    let applied = form.apply_scan(Ok(scan("/earlier", 3)), Some(Path::new("/earlier")));

    assert_eq!(applied, ScanApplied::Stale);
    assert_eq!(form.scan, None);
    assert_eq!(form.scanning, Some(Some(PathBuf::from("/later"))));
}

#[test]
fn a_scan_names_the_library_after_its_folder() {
    let mut form = ImportForm::new(false);
    form.begin_scan(None);

    let applied = form.apply_scan(Ok(scan("/Volumes/Shelf/Old Books", 3)), None);

    assert_eq!(
        applied,
        ScanApplied::Found {
            library_name: "Old Books".into()
        }
    );
    assert_eq!(form.scanning, None);
    assert!(form.ready());
}

#[test]
fn a_scan_keeps_the_name_that_the_user_typed() {
    let libraries = [info("old", "Old Books")];
    let mut form = ImportForm::new(false);
    let first = form.propose_name(ImportForm::default_library_name(), &libraries);
    assert_eq!(first, "Calibre Library");

    assert_eq!(
        form.name_after_scan("Novels", "Old Books", &libraries),
        None
    );
    assert_eq!(form.name_after_scan("", "Old Books", &libraries), None);

    let named = form.name_after_scan(&first, "Old Books", &libraries);
    assert_eq!(named.as_deref(), Some("Old Books 2"));
    let named = form.name_after_scan("Old Books 2", "Comics", &libraries);
    assert_eq!(named.as_deref(), Some("Comics"));
    assert_eq!(form.name_after_scan("Comics", "Comics", &libraries), None);
}

#[test]
fn a_failed_scan_shows_its_error_until_the_next_scan() {
    let mut form = ImportForm::new(false);
    form.scan = Some(scan("/old", 3));
    form.begin_scan(None);

    let applied = form.apply_scan(Err(ApiError::invalid("Not a calibre library")), None);

    assert_eq!(applied, ScanApplied::Failed);
    assert_eq!(form.scan, None);
    assert!(!form.ready());
    form.apply_libraries(vec![(info("home", "Home"), Some(412))]);
    assert_eq!(form.compare_request(), None);
    assert_eq!(form.error.as_deref(), Some("Not a calibre library"));

    form.begin_scan(None);
    assert_eq!(form.error, None);
}

#[test]
fn no_import_starts_while_another_folder_is_scanned() {
    let mut form = ImportForm::new(false);
    form.begin_scan(None);
    form.apply_scan(Ok(scan("/old", 3)), None);
    assert!(form.can_start("Name", &[]));

    form.begin_scan(Some(PathBuf::from("/new")));
    assert_eq!(form.start_request("Name"), None);
    assert!(!form.can_start("Name", &[]));

    form.apply_scan(Ok(scan("/new", 5)), Some(Path::new("/new")));
    assert_eq!(
        form.start_request("Name").map(|r| r.source),
        Some(PathBuf::from("/new"))
    );
}

#[test]
fn the_sheet_shows_the_default_folder_then_the_folder_of_the_scan() {
    let default = PathBuf::from("/Users/sid/Calibre Library");
    for sandboxed in [false, true] {
        let mut form = ImportForm {
            default_source: default.clone(),
            ..ImportForm::new(sandboxed)
        };
        assert_eq!(form.folder(), None);
        assert_eq!(form.source_path(), default);
        assert_eq!(form.waits_for_folder(), sandboxed);

        form.begin_scan(None);
        assert_eq!(form.source_path(), default, "a scan of the default folder");

        form.begin_scan(Some(PathBuf::from("/running")));
        assert_eq!(form.folder(), Some(PathBuf::from("/running")));
        assert_eq!(form.source_path(), PathBuf::from("/running"));
        assert!(!form.waits_for_folder());

        form.scan = Some(scan("/found", 1));
        assert_eq!(form.folder(), Some(PathBuf::from("/found")));
        assert_eq!(form.source_path(), PathBuf::from("/found"));
    }
}

#[test]
fn the_new_library_row_is_chosen_at_first_and_while_the_chosen_library_is_gone() {
    let mut form = ImportForm::new(false);
    assert!(form.into_new_library());

    form.apply_libraries(vec![(info("empty", "My library"), Some(0))]);
    form.choose_library(Some(LibraryId("empty".into())));
    assert!(!form.into_new_library());

    form.apply_libraries(vec![(info("other", "Other"), Some(3))]);
    assert!(form.into_new_library());
}

#[test]
fn an_import_starts_only_if_the_scan_found_books() {
    let mut form = ImportForm::new(false);
    assert_eq!(form.start_request("Name"), None);

    form.scan = Some(scan("/calibre", 0));
    assert!(!form.ready());
    assert_eq!(form.start_request("Name"), None);
}

#[test]
fn an_import_into_a_new_library_takes_the_typed_name_or_the_name_of_the_folder() {
    let mut form = ImportForm::new(false);
    form.scan = Some(scan("/Volumes/Old Books", 2));

    assert_eq!(
        form.start_request("  Fiction  "),
        Some(ImportRequest {
            source: PathBuf::from("/Volumes/Old Books"),
            into: ImportInto::NewLibrary("Fiction".into()),
            skip: Vec::new(),
        })
    );
    assert_eq!(
        form.start_request("   ").map(|r| r.into),
        Some(ImportInto::NewLibrary("Old Books".into()))
    );
}

#[test]
fn an_import_goes_into_the_empty_library_if_the_user_chose_it() {
    let mut form = ImportForm::new(false);
    form.scan = Some(scan("/calibre", 2));
    form.apply_libraries(vec![(info("empty", "My library"), Some(0))]);
    assert_eq!(form.choose_library(Some(LibraryId("empty".into()))), None);

    assert_eq!(
        form.start_request("ignored").map(|r| r.into),
        Some(ImportInto::Library(LibraryId("empty".into())))
    );
}

#[test]
fn the_libraries_of_import_into_start_at_the_current_library() {
    let mut state = ViewState::default();
    state.library.libraries = vec![info("a", "A"), info("b", "B"), info("c", "C")];
    state.library.current = Some(LibraryId("c".into()));

    let ids: Vec<String> = state
        .import_libraries_request()
        .into_iter()
        .map(|l| l.id.0)
        .collect();

    assert_eq!(ids, ["c", "a", "b"]);
}

#[test]
fn a_started_import_shows_the_library_of_its_job() {
    let mut state = ViewState::default();
    state.go(Screen::Notebook);
    state.library.current = Some(LibraryId("home".into()));
    state.library.rows = vec![row(1)];
    state.library.extras.jobs = vec![job(1, JobKind::Import, JobState::Running, 0)];

    state.apply_import_started(job(1, JobKind::Import, JobState::Running, 7));

    assert_eq!(state.screen, Screen::Library);
    assert_eq!(state.library.current, Some(LibraryId("calibre".into())));
    assert!(state.library.rows.is_empty());
    assert_eq!(state.library.extras.jobs.len(), 1);
    assert_eq!(state.library.extras.jobs[0].done, 7);
}

#[test]
fn a_started_import_says_that_the_window_shows_another_library() {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("home".into()));
    let said = state.apply_import_started(job(1, JobKind::Import, JobState::Running, 0));
    assert!(
        said.is_some_and(|s| s.contains("now shows the library")),
        "{said:?}"
    );
    let said = state.apply_import_started(job(2, JobKind::Import, JobState::Running, 0));
    assert_eq!(said, None);
}

#[test]
fn the_first_focus_of_the_import_waits_for_the_scan() {
    let mut form = ImportForm::new(false);
    form.begin_scan(None);
    form.apply_libraries(Vec::new());
    assert!(!form.takes_first_focus(), "the scan runs");
    form.apply_scan(Ok(scan("/calibre", 8)), None);
    assert!(form.takes_first_focus());
    let mut failed = ImportForm::new(false);
    failed.begin_scan(None);
    failed.apply_scan(Err(ApiError::other("no library")), None);
    assert!(
        !failed.takes_first_focus(),
        "the search for the libraries runs"
    );
    failed.apply_libraries(Vec::new());
    assert!(failed.takes_first_focus());
    let sandboxed = ImportForm::new(true);
    assert!(sandboxed.takes_first_focus());
}

#[test]
fn the_watch_asks_for_macs_only_while_a_request_waits_on_this_mac() {
    let mut state = ViewState::default();
    assert_eq!(
        state.jobs_request(),
        JobsRequest {
            remote: false,
            away: false,
            requests: false,
            unseen_imports: true,
        }
    );

    state.server.macs.requests = vec![pair_request()];
    assert!(state.jobs_request().requests);

    state.server.connection.state = LinkState::Unreachable;
    assert!(state.jobs_request().away);
}

#[test]
fn a_finished_import_sets_the_notice_of_its_library_and_loads_the_libraries_again() {
    let mut state = ViewState::default();
    state.library.libraries = vec![info("calibre", "Old Books")];
    state.library.extras.jobs = vec![job(1, JobKind::Import, JobState::Running, 4)];

    let applied = state.apply_jobs_found(
        found_jobs(vec![job(1, JobKind::Import, JobState::Done, 10)]),
        false,
    );

    assert!(!applied.toast);
    assert!(applied.reload_libraries);
    assert!(!applied.refresh);
    assert!(applied.changed);
    assert!(!applied.running);
    assert_eq!(state.notices.message, None);
    let calibre = LibraryId("calibre".into());
    let done = &state.library.extras.imports_done[&calibre];
    assert_eq!(done.headline, "Imported 10 books into Old Books.");
    assert_eq!(done.problems, None);
}

#[test]
fn a_finished_import_of_an_unknown_library_names_the_library_in_general_words() {
    let mut state = ViewState::default();
    state.library.extras.jobs = vec![job(1, JobKind::Import, JobState::Running, 1)];

    state.apply_jobs_found(
        found_jobs(vec![job(1, JobKind::Import, JobState::Done, 2)]),
        false,
    );

    assert_eq!(
        state.library.extras.imports_done[&LibraryId("calibre".into())].headline,
        "Imported 2 books into the library."
    );
}

#[test]
fn a_failed_import_sets_an_error_toast() {
    let mut state = ViewState::default();
    state.library.extras.jobs = vec![job(1, JobKind::Import, JobState::Running, 1)];

    let applied = state.apply_jobs_found(
        found_jobs(vec![job(1, JobKind::Import, JobState::Failed, 1)]),
        false,
    );

    assert!(applied.toast);
    assert!(state.notices.is_error);
}

#[test]
fn books_that_arrive_load_the_library_only_at_a_refresh_check() {
    let running = |done| job(1, JobKind::Import, JobState::Running, done);
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("calibre".into()));
    state.library.extras.jobs = vec![running(1)];

    let applied = state.apply_jobs_found(found_jobs(vec![running(2)]), false);
    assert!(!applied.refresh);
    assert!(applied.running);

    let applied = state.apply_jobs_found(found_jobs(vec![running(3)]), true);
    assert!(applied.refresh);
    assert!(!applied.toast);
}

#[test]
fn the_first_check_of_a_running_import_loads_the_library() {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("calibre".into()));

    let applied = state.apply_jobs_found(
        found_jobs(vec![job(1, JobKind::Import, JobState::Running, 0)]),
        false,
    );

    assert!(applied.refresh);
    assert!(applied.changed);
}

#[test]
fn the_jobs_of_the_two_searches_go_to_their_own_follow_ups() {
    let mut state = ViewState::default();
    state.library.extras.jobs = vec![
        job(1, JobKind::FindCovers, JobState::Running, 0),
        job(2, JobKind::FetchDetails, JobState::Running, 0),
    ];

    let applied = state.apply_jobs_found(
        found_jobs(vec![
            job(1, JobKind::FindCovers, JobState::Done, 0),
            job(2, JobKind::FetchDetails, JobState::Done, 0),
        ]),
        false,
    );

    assert_eq!(applied.covers_finished.len(), 1);
    assert_eq!(applied.covers_finished[0].id, JobId(1));
    assert_eq!(applied.details_finished.len(), 1);
    assert_eq!(applied.details_finished[0].id, JobId(2));
    assert!(!applied.toast);
    assert!(!applied.reload_libraries);
}

#[test]
fn the_watch_runs_often_while_a_search_for_covers_runs() {
    let mut state = ViewState::default();

    let applied = state.apply_jobs_found(
        found_jobs(vec![job(1, JobKind::FindCovers, JobState::Running, 0)]),
        false,
    );

    assert!(applied.running);
}

#[test]
fn the_same_jobs_change_nothing() {
    let mut state = ViewState::default();
    let jobs = vec![job(1, JobKind::Compact, JobState::Running, 0)];
    state.library.extras.jobs = jobs.clone();

    let applied = state.apply_jobs_found(found_jobs(jobs), true);

    assert_eq!(applied, JobsApplied::default());
}

#[test]
fn a_check_without_jobs_keeps_the_jobs() {
    let mut state = ViewState::default();
    state.library.extras.jobs = vec![job(1, JobKind::Import, JobState::Running, 3)];

    let applied = state.apply_jobs_found(JobsFound::default(), true);

    assert_eq!(state.library.extras.jobs[0].done, 3);
    assert!(applied.running);
    assert!(!applied.changed);
}

#[test]
fn the_pending_changes_keep_their_peak_until_the_queue_is_empty() {
    let mut state = ViewState::default();
    let waiting = |books| PendingChanges {
        books,
        ..PendingChanges::default()
    };
    let pending = |books| JobsFound {
        pending: Some(library::QueueFound {
            changes: waiting(books),
            away: false,
        }),
        ..JobsFound::default()
    };

    assert!(state.apply_jobs_found(pending(5), false).changed);
    assert_eq!(state.library.extras.pending_peak, 5);

    assert!(state.apply_jobs_found(pending(2), false).changed);
    assert_eq!(state.library.extras.pending_peak, 5);
    assert_eq!(state.library.extras.pending, waiting(2));

    assert!(!state.apply_jobs_found(pending(2), false).changed);

    assert!(state.apply_jobs_found(pending(0), false).changed);
    assert_eq!(state.library.extras.pending_peak, 0);
}

#[test]
fn only_other_macs_or_requests_change_the_window() {
    let mut state = ViewState::default();
    let found = |requests: Vec<PairRequest>| JobsFound {
        macs: Some(ConnectedMacs {
            requests,
            ..ConnectedMacs::default()
        }),
        ..JobsFound::default()
    };
    assert!(!state.apply_jobs_found(found(vec![]), false).changed);

    let asks = || found(vec![pair_request()]);
    assert!(state.apply_jobs_found(asks(), false).changed);
    assert_eq!(state.server.macs.requests, [pair_request()]);
    assert!(!state.apply_jobs_found(asks(), false).changed);
}

#[test]
fn added_books_show_with_their_toast_and_the_first_is_selected() {
    let mut state = ViewState::default();
    state.library.extras.search_open = true;
    let report = AddReport {
        added: vec![BookId(4), BookId(5)],
        ..AddReport::default()
    };

    let library = home(&mut state);
    let applied = state.apply_add_report(&report, &library, 0, false);

    assert!(applied.clear_search);
    assert_eq!(applied.then, AddThen::Refresh);
    assert!(!state.library.extras.search_open);
    assert_eq!(state.book.selected, Some(BookId(4)));
    assert_eq!(
        state.notices.message.as_deref(),
        Some("Added 2 books to Home.")
    );
    assert_eq!(state.just_added(), Some(&[BookId(4), BookId(5)][..]));
}

#[test]
fn an_add_that_ends_over_the_page_of_a_book_keeps_its_book_and_its_alert() {
    let mut state = ViewState::default();
    let library = home(&mut state);
    state.open_book(BookId(1));
    state.book.ask_removal();
    let report = AddReport {
        added: vec![BookId(4)],
        ..AddReport::default()
    };

    state.apply_add_report(&report, &library, 0, false);

    assert!(state.book.confirm_remove);
    assert_eq!(state.book.selected, Some(BookId(1)));
}

#[test]
fn an_add_that_ends_over_the_menu_of_a_book_keeps_its_book() {
    let mut state = ViewState::default();
    let library = home(&mut state);
    state.hold_book_menu(BookId(1));
    let report = AddReport {
        added: vec![BookId(4)],
        ..AddReport::default()
    };

    state.apply_add_report(&report, &library, 0, false);

    assert_eq!(state.book.selected, Some(BookId(1)));
}

#[test]
fn a_drop_selects_no_book() {
    let mut state = ViewState::default();
    let report = AddReport {
        added: vec![BookId(4)],
        ..AddReport::default()
    };

    let library = home(&mut state);
    let applied = state.apply_add_report(&report, &library, 1, true);

    assert!(applied.clear_search);
    assert_eq!(applied.then, AddThen::RevealDropped);
    assert_eq!(state.book.selected, None);
    assert_eq!(
        state.notices.message.as_deref(),
        Some("Added 1 book to Home. 1 file skipped.")
    );
}

#[test]
fn a_drop_that_brought_no_book_only_loads_the_books_again() {
    let mut state = ViewState::default();

    let library = home(&mut state);
    let applied = state.apply_add_report(&AddReport::default(), &library, 2, true);

    assert_eq!(applied.then, AddThen::Refresh);

    let report = AddReport {
        duplicates: vec![(PathBuf::from("/x/a.epub"), BookId(4))],
        ..AddReport::default()
    };
    let library = home(&mut state);
    let applied = state.apply_add_report(&report, &library, 0, true);

    assert_eq!(applied.then, AddThen::RevealDropped);
}

#[test]
fn an_add_without_new_books_keeps_the_search_and_sets_the_toast() {
    let mut state = ViewState::default();
    state.library.extras.search_open = true;

    let library = home(&mut state);
    let applied = state.apply_add_report(&AddReport::default(), &library, 0, false);

    assert!(!applied.clear_search);
    assert!(state.library.extras.search_open);
    assert_eq!(state.notices.message.as_deref(), Some("No books added."));
    assert!(!state.notices.is_error);
}

#[test]
fn an_add_with_a_failed_file_shows_the_new_books_and_names_the_file() {
    let mut state = ViewState::default();
    let library = home(&mut state);
    state.library.query.filter.text = Some("hidden".into());
    state.library.extras.search_open = true;
    let report = AddReport {
        added: vec![BookId(4)],
        failed: vec![(PathBuf::from("/x/bad.epub"), "broken".into())],
        ..AddReport::default()
    };

    let applied = state.apply_add_report(&report, &library, 0, false);

    assert!(applied.clear_search);
    assert!(!state.library.extras.search_open);
    assert_eq!(state.library.query.filter, ryn_api::Filter::default());
    assert_eq!(state.library.query.sort, ryn_api::SortKey::DateAdded);
    assert_eq!(state.just_added(), Some(&[BookId(4)][..]));
    assert_eq!(state.book.selected, Some(BookId(4)));
    assert_eq!(
        state.notices.message.as_deref(),
        Some("Added 1 book to Home. bad.epub failed: broken")
    );
    assert!(!state.notices.is_error);
}

#[test]
fn an_add_of_which_every_file_failed_sets_an_error_toast_and_keeps_the_search() {
    let mut state = ViewState::default();
    let library = home(&mut state);
    let report = AddReport {
        failed: vec![(PathBuf::from("/x/bad.epub"), "broken".into())],
        ..AddReport::default()
    };

    let applied = state.apply_add_report(&report, &library, 0, false);

    assert!(!applied.clear_search);
    assert!(state.notices.is_error);
}

#[test]
fn an_add_that_opens_only_the_review_counts_the_skipped_files() {
    let mut state = ViewState::default();
    let library = home(&mut state);
    let report = AddReport {
        review: vec![ryn_api::health::AddMatch {
            path: PathBuf::from("/x/emma.epub"),
            title: "Emma".into(),
            authors: vec!["Jane Austen".into()],
            format: Format::Epub,
            book: row(4),
            strength: ryn_api::health::MatchStrength::SameText,
            can_add_to: true,
        }],
        ..AddReport::default()
    };

    state.apply_add_report(&report, &library, 0, false);
    assert_eq!(state.notices.message, None);

    state.apply_add_report(&report, &library, 1, false);
    assert_eq!(
        state.notices.message.as_deref(),
        Some("No books added. 1 file skipped.")
    );
    assert!(!state.notices.is_error);
}

#[test]
fn a_filter_that_hides_a_dropped_book_goes_and_the_sort_stays() {
    type Narrow = fn(&mut ViewState);
    let filters: [(&str, Narrow); 3] = [
        ("a search text", |state| {
            state.library.query.filter.text = Some("hidden".into());
        }),
        ("a filter of the panel", |state| {
            state.library.query.filter.language = Some("fr".into());
        }),
        ("only the books on the e-reader", |state| {
            state.sync.only_on_device = true;
        }),
    ];
    let report = AddReport {
        added: vec![BookId(9)],
        ..AddReport::default()
    };
    for (filter, narrow) in filters {
        let mut state = ViewState::default();
        state.library.query.descending = true;
        narrow(&mut state);

        let applied = state.apply_reveal_dropped(&report, true);

        assert_eq!(applied, RevealDropped::FilterCleared, "{filter}");
        assert_eq!(state.library.query.filter, ryn_api::Filter::default());
        assert!(!state.sync.only_on_device, "{filter}");
        assert!(state.library.query.descending, "{filter}");
    }
}

#[test]
fn the_second_pass_keeps_the_filter_and_reveals_what_shows() {
    let mut state = ViewState::default();
    state.library.query.filter.text = Some("hidden".into());
    state.library.rows = vec![row(2)];
    let report = AddReport {
        added: vec![BookId(9), BookId(2)],
        ..AddReport::default()
    };

    let applied = state.apply_reveal_dropped(&report, false);

    assert_eq!(
        applied,
        RevealDropped::Reveal {
            books: vec![BookId(9), BookId(2)],
            first: Some(BookId(2)),
        }
    );
    assert_eq!(state.library.query.filter.text.as_deref(), Some("hidden"));
}

#[test]
fn a_dropped_book_inside_a_series_tile_reveals_the_tile() {
    let mut tile = row(1);
    tile.series_group = Some(Box::new(ryn_api::SeriesGroup {
        name: "Barsetshire".into(),
        rows: vec![row(1), row(2)],
        size: None,
        read: None,
    }));
    let mut state = ViewState::default();
    state.library.query.filter.text = Some("book".into());
    state.library.rows = vec![row(7), tile];
    let report = AddReport {
        duplicates: vec![(PathBuf::from("/x/2.epub"), BookId(2))],
        ..AddReport::default()
    };

    assert_eq!(
        state.apply_reveal_dropped(&report, true),
        RevealDropped::Reveal {
            books: vec![BookId(2)],
            first: Some(BookId(1)),
        }
    );
}

#[test]
fn a_list_without_a_filter_reveals_the_books_at_once() {
    let mut state = ViewState::default();
    let report = AddReport {
        added: vec![BookId(9)],
        ..AddReport::default()
    };

    assert_eq!(
        state.apply_reveal_dropped(&report, true),
        RevealDropped::Reveal {
            books: vec![BookId(9)],
            first: None,
        }
    );
}

#[test]
fn a_mac_that_cannot_add_books_refuses_a_drop() {
    let mut state = ViewState::default();
    state.server.connection.state = LinkState::Unreachable;
    state.server.connection.name = "Sid’s iMac".into();

    let view = state.drop_view(&[], false);

    assert!(view.refused);
    assert_eq!(
        view.title,
        ryn_api::system::text("This Mac can’t add books")
    );
    assert_eq!(
        view.note.as_deref(),
        Some("Adding books needs the Admin level on Sid’s iMac.")
    );
}

#[test]
fn a_mac_that_can_add_books_gets_the_rules_of_the_drop() {
    let mut state = ViewState::default();
    state.library.libraries = vec![info("home", "Home")];
    state.library.current = Some(LibraryId("home".into()));
    let check = FileCheck {
        path: PathBuf::from("/x/a.epub"),
        format: Some(Format::Epub),
        folder: false,
    };

    let view = state.drop_view(std::slice::from_ref(&check), false);
    assert!(!view.refused);
    assert_eq!(view.title, "Drop to add 1 book to Home");

    let view = state.drop_view(&[check], true);
    assert!(view.refused);
    assert_eq!(view.title, "Save or cancel your changes first");
    assert!(view.rows.is_empty());
}

#[test]
fn a_drop_that_adds_closes_the_open_views_and_goes_to_the_library() {
    let mut state = ViewState {
        screen: Screen::Stats,
        ..Default::default()
    };
    state.library.libraries = vec![info("home", "Home")];
    state.library.current = Some(LibraryId("home".into()));
    let book = FileCheck {
        path: PathBuf::from("/x/a.epub"),
        format: Some(Format::Epub),
        folder: false,
    };
    let other = FileCheck {
        path: PathBuf::from("/x/notes.txt"),
        format: None,
        folder: false,
    };

    assert_eq!(
        state.drop_add(&[book, other], false),
        Some(DropAdd {
            close_reader: true,
            close_comic: true,
            close_edit: true,
            close_sync: true,
            go: Screen::Library,
            library: LibraryId("home".into()),
            files: vec![PathBuf::from("/x/a.epub")],
            skipped: 1,
        })
    );
    assert_eq!(state.screen, Screen::Stats);
}

#[test]
fn a_refused_drop_or_a_drop_without_a_library_does_nothing() {
    let mut state = ViewState::default();
    state.library.libraries = vec![info("home", "Home")];
    state.library.current = Some(LibraryId("home".into()));
    let book = FileCheck {
        path: PathBuf::from("/x/a.epub"),
        format: Some(Format::Epub),
        folder: false,
    };

    assert_eq!(state.drop_add(std::slice::from_ref(&book), true), None);

    state.library.current = None;
    assert_eq!(state.drop_add(&[book], false), None);
}

#[test]
fn new_books_of_a_running_import_show_within_two_seconds() {
    let most = Duration::from_secs(2);
    for arrived in 0..8 {
        let checks = (arrived..).take_while(|&tick| !jobs_refresh_at(tick));
        let waited: Duration = checks.map(|_| jobs_wait(true)).sum();
        assert!(waited <= most, "a book that arrived at check {arrived}");
    }
    assert!(jobs_wait(false) <= most, "an import that starts elsewhere");

    let loads = (0..100).filter(|&tick| jobs_refresh_at(tick)).count() as u32;
    let time = jobs_wait(true) * 100;
    assert!(
        time / loads >= Duration::from_secs(1),
        "{loads} loads in {time:?}"
    );
}

#[test]
fn what_comes_over_is_one_line_with_its_items_apart() {
    assert_eq!(
        crate::import::keeps_spoken(&["Book files and covers", "Ratings and reviews"]),
        "What comes over: Book files and covers, Ratings and reviews"
    );
    assert_eq!(crate::import::keeps_spoken(&[]), "What comes over");
}

#[test]
fn import_into_offers_a_choice_only_with_a_library_to_choose() {
    let mut form = ImportForm::new(false);
    assert!(!form.libraries_known);
    assert!(!form.offers_a_choice());
    form.apply_libraries(Vec::new());
    assert!(form.libraries_known);
    assert!(!form.offers_a_choice());
    assert!(form.into_new_library());
    form.apply_libraries(vec![(info("travel", "Travel"), Some(0))]);
    assert!(form.offers_a_choice());
}

#[test]
fn a_failed_scan_keeps_the_folder_that_the_user_chose() {
    for sandboxed in [true, false] {
        let mut form = ImportForm::new(sandboxed);
        form.default_source = PathBuf::from("/default");
        let chosen = PathBuf::from("/Users/sid/Books");
        form.begin_scan(Some(chosen.clone()));
        let failed = Err(ApiError::invalid("Not a calibre library"));
        assert_eq!(form.apply_scan(failed, Some(&chosen)), ScanApplied::Failed);
        assert_eq!(form.source_path(), chosen);
        assert!(!form.waits_for_folder());

        form.begin_scan(None);
        assert_eq!(form.source_path(), PathBuf::from("/default"));
    }
}

#[test]
fn the_state_says_while_an_add_of_book_files_runs() {
    let mut state = ViewState::default();
    assert!(!state.adding_books());
    state.begin_call(Some(ryn_text::text!("import-adding-books")));
    assert!(state.adding_books());
    let _ = state.finish_call::<()>(
        Some(ryn_text::text!("import-adding-books")),
        Err(ApiError::other("no")),
    );
    assert!(!state.adding_books());
    state.begin_call(Some(ryn_text::text!("import-starting")));
    assert!(!state.adding_books());
}

#[test]
fn the_sheet_proposes_a_free_name_and_import_waits_for_one() {
    let libraries = vec![
        info("main", "My library"),
        info("calibre", "Calibre Library"),
        info("calibre-2", "calibre library 2"),
    ];
    assert_eq!(free_library_name("Old Books", &libraries), "Old Books");
    assert_eq!(
        free_library_name("Calibre Library", &libraries),
        "Calibre Library 3"
    );
    assert_eq!(
        free_library_name("Bu\u{308}cher", &[info("books", "B\u{fc}cher")]),
        "Bu\u{308}cher 2"
    );

    let mut form = ImportForm::new(false);
    assert!(!form.can_start("Poetry", &libraries), "no scan yet");
    form.scan = Some(scan("/Users/sid/Calibre Library", 22));
    assert!(form.can_start("Poetry", &libraries));
    assert!(!form.can_start(" calibre LIBRARY ", &libraries));
    assert!(!form.can_start("", &libraries));
    assert!(form.can_start("Calibre Library 3", &libraries));

    form.apply_libraries(vec![(info("main", "My library"), Some(0))]);
    form.choose_library(Some(LibraryId("main".into())));
    assert!(form.can_start(" calibre LIBRARY ", &libraries));
}
