use ryn_api::{
    AddReport, ApiError, BookId, DeviceInfo, Job, JobDevice, JobId, JobKind, JobState, Level,
    LibraryInfo,
};

use super::*;
use crate::import::JobsFound;

fn book(title: &str, read: Option<f32>, cannot: Option<CannotImport>) -> DeviceImportBook {
    DeviceImportBook {
        key: format!("Books/{title}.epub"),
        title: title.into(),
        author: Some("Jane Austen".into()),
        size: Some(1_100_000),
        percent_read: read,
        cannot,
    }
}

fn source() -> ImportSource {
    ImportSource {
        mount: "/x/reader".into(),
        name: "Kobo Clara 2E".into(),
    }
}

fn empty_form() -> DeviceImportForm {
    DeviceImportForm::new(source(), LibraryId("home".into()), "Home".into())
}

fn form() -> DeviceImportForm {
    let mut form = empty_form();
    form.apply_list(Ok(DeviceImportBooks {
        books: vec![
            book("Emma", Some(62.), None),
            book("Persuasion", Some(100.), None),
            book("Sanditon", None, None),
            book("Notes", None, Some(CannotImport::Format("TXT".into()))),
            book("Rented", None, Some(CannotImport::Protected)),
        ],
        in_library: 30,
    }));
    form
}

fn rows(form: &DeviceImportForm) -> Vec<(String, String, Option<bool>)> {
    form.items(0..99)
        .into_iter()
        .map(|item| match item {
            DeviceImportItem::Book(row) => (row.title, row.facts, row.ticked),
            DeviceImportItem::Cannot(count) => (format!("cannot {count}"), String::new(), None),
        })
        .collect()
}

fn look(cannot: Option<CannotImport>) -> DeviceImportLook {
    DeviceImportLook {
        cannot,
        cover: None,
    }
}

#[test]
fn the_list_offers_each_book_with_a_tick_and_says_why_a_book_cannot_come_in() {
    let form = form();
    assert_eq!(form.title(), "Import from Kobo Clara 2E");
    assert_eq!(
        form.count_line(),
        "5 books on the e-reader are not in Home. 30 more are in it already."
    );
    let row = |title: &str, facts: &str, ticked| (title.to_owned(), facts.to_owned(), ticked);
    assert_eq!(
        rows(&form),
        [
            row("Emma", "1.1 MB · 62% read", Some(true)),
            row("Persuasion", "1.1 MB · finished", Some(true)),
            row("Sanditon", "1.1 MB · not opened", Some(true)),
            row("cannot 2", "", None),
            row("Notes", "Readwyn does not read TXT files", None),
            row("Rented", "Has copy protection", None),
        ]
    );
    assert_eq!(form.start_label(), "Import 3 books");

    let mut form = empty_form();
    form.apply_list(Ok(DeviceImportBooks {
        books: vec![book("Lady Susan", Some(0.), None)],
        in_library: 0,
    }));
    assert_eq!(rows(&form)[0].1, "1.1 MB · not opened", "opened at 0%");
}

#[test]
fn a_tick_leaves_a_book_out_and_all_books_ticks_all_or_none() {
    let mut form = form();
    form.press(1);
    assert_eq!(form.all_ticked(), AllTicked::Some);
    assert_eq!(form.chosen_line(), "2 of 3 chosen");
    let keys = form.start_request().unwrap().keys;
    assert_eq!(keys, ["Books/Emma.epub", "Books/Sanditon.epub"]);

    form.toggle_all();
    assert_eq!(form.all_ticked(), AllTicked::All);
    form.toggle_all();
    assert_eq!(form.all_ticked(), AllTicked::None);
    assert_eq!(form.start_request(), None);
    assert_eq!(form.start_label(), "Import");

    form.press(3);
    form.press(5);
    assert_eq!(form.start_request(), None);
}

#[test]
fn a_look_turns_a_row_off_in_its_place() {
    let mut form = form();
    let keys = form.looks_request(0..6);
    let names: Vec<&str> = keys.iter().map(|k| &k[6..k.len() - 5]).collect();
    assert_eq!(names, ["Emma", "Persuasion", "Sanditon", "Rented"]);
    assert!(form.looks_request(0..6).is_empty());
    let looks = vec![
        look(Some(CannotImport::Protected)),
        look(None),
        look(None),
        look(None),
    ];
    form.apply_looks(&keys, Ok(looks));
    let rows = rows(&form);
    assert_eq!(rows[0].0, "Emma");
    assert_eq!(rows[0].1, "Has copy protection");
    assert_eq!(rows[0].2, None);
    assert_eq!(form.chosen(), (2, 2));
    assert_eq!(form.start_request().unwrap().keys.len(), 2);
    assert!(form.looks_request(0..6).is_empty());
}

#[test]
fn a_book_that_needs_a_password_says_so_in_its_row_and_at_the_end() {
    let mut form = form();
    let keys = form.looks_request(0..6);
    form.apply_looks(&keys, Ok(vec![look(Some(CannotImport::NeedsPassword))]));
    assert_eq!(rows(&form)[0].1, "Needs a password");

    let mut state = state();
    let mut done = report(&[7], 2);
    done.not_imported = vec![("Emma".into(), CannotImport::NeedsPassword)];
    state.apply_device_import(&request(), &done);
    let notice = state.import_done().cloned().unwrap();
    assert_eq!(notice.warnings, ["Emma: needs a password"]);
}

#[test]
fn only_the_shown_books_are_looked_at() {
    let mut form = empty_form();
    let books = (0..4000).map(|n| book(&format!("{n:04}"), None, None));
    form.apply_list(Ok(DeviceImportBooks {
        books: books.collect(),
        in_library: 0,
    }));
    let keys = form.looks_request(1000..1020);
    let first_six = (1000..1006).map(|n| format!("Books/{n}.epub"));
    assert_eq!(keys, first_six.collect::<Vec<_>>());
    form.apply_looks(&keys, Err(ApiError::other("gone")));
    assert_eq!(form.looks_request(1000..1020)[0], "Books/1006.epub");
}

#[test]
fn the_keys_move_the_cursor_over_the_heading() {
    let mut form = form();
    for (key, at) in [
        ("up", 0),
        ("down", 1),
        ("down", 2),
        ("down", 4),
        ("up", 2),
        ("end", 5),
        ("pageup", 2),
        ("home", 0),
        ("pagedown", 4),
    ] {
        assert!(form.cursor_key(key, 3));
        assert_eq!(form.cursor(), at, "after {key}");
    }
    assert!(!form.cursor_key("a", 3));

    form.press(2);
    form.cursor_key("up", 3);
    assert_eq!(form.cursor(), 1, "the keys go on from the pressed book");
}

#[test]
fn a_list_of_books_that_cannot_come_in_has_a_cursor_on_a_book() {
    let mut form = empty_form();
    form.apply_list(Ok(DeviceImportBooks {
        books: vec![book("Rented", None, Some(CannotImport::Protected))],
        in_library: 0,
    }));
    assert_eq!(form.item_count(), 2);
    assert_eq!(form.cursor(), 1);
    form.cursor_key("up", 3);
    assert_eq!(form.cursor(), 1);
}

#[test]
fn a_reader_without_a_new_book_says_so() {
    let mut form = empty_form();
    assert!(form.reading());
    assert_eq!(form.nothing_text(), None);
    form.apply_list(Ok(DeviceImportBooks {
        books: Vec::new(),
        in_library: 30,
    }));
    assert_eq!(
        form.nothing_text().unwrap(),
        "Every book on Kobo Clara 2E is in Home already."
    );
    form.apply_list(Ok(DeviceImportBooks::default()));
    assert_eq!(
        form.nothing_text().unwrap(),
        "There are no books on Kobo Clara 2E."
    );
}

fn state() -> ViewState {
    let mut state = ViewState::default();
    let home = LibraryId("home".into());
    state.library.libraries = vec![LibraryInfo {
        id: home.clone(),
        name: "Home".into(),
        data_folder: "/x/home".into(),
    }];
    state.library.current = Some(home);
    state.sync.devices = vec![DeviceInfo {
        name: "Reader".into(),
        model: Some("Kobo Clara 2E".into()),
        mount_point: source().mount,
        ..DeviceInfo::default()
    }];
    state
}

#[test]
fn only_a_readable_e_reader_and_a_user_who_can_add_books_get_the_import() {
    let mut state = state();
    assert_eq!(state.import_sources(), [source()]);
    assert!(state.device_import_form(None).is_some());
    state.sync.devices[0].needs_access = true;
    assert_eq!(state.import_sources(), []);
    assert!(state.device_import_form(None).is_none());
    state.sync.devices[0].needs_access = false;
    state.server.connection.target = ryn_api::Target::AnotherMac {
        address: "other:1".into(),
    };
    state.server.connection.level = Some(Level::Guest);
    assert_eq!(state.import_sources(), []);
}

fn request() -> DeviceImportRequest {
    form().start_request().unwrap()
}

fn report(added: &[u64], total: u32) -> DeviceImportReport {
    DeviceImportReport {
        report: AddReport {
            added: added.iter().map(|id| BookId(*id)).collect(),
            ..AddReport::default()
        },
        total,
        ..DeviceImportReport::default()
    }
}

#[test]
fn the_end_says_what_came_in_what_did_not_and_leads_to_the_books_and_the_sync() {
    let mut state = state();
    let mut done = report(&[7, 8], 4);
    done.report.duplicates = vec![("Sanditon.epub".into(), BookId(3))];
    done.not_imported = vec![("Rented".into(), CannotImport::Protected)];
    state.apply_device_import(&request(), &done);
    let notice = state.import_done().cloned().unwrap();
    assert_eq!(
        notice.headline,
        "Imported 2 books from Kobo Clara 2E into Home."
    );
    assert_eq!(
        notice.problems.as_deref(),
        Some("1 already in the library. 1 book did not come in.")
    );
    assert_eq!(notice.warnings, ["Rented: has copy protection"]);
    assert!(!notice.follow_up.as_ref().unwrap().warn);

    assert_eq!(state.import_sync_offer(), Some(source().mount));
    let devices = std::mem::take(&mut state.sync.devices);
    assert_eq!(state.import_sync_offer(), None);
    state.sync.devices = devices;

    state.library.extras.search_open = true;
    state.show_imported();
    assert!(!state.library.extras.search_open);
    assert_eq!(state.just_added(), Some(&[BookId(7), BookId(8)][..]));
    assert_eq!(state.import_done(), None);
}

#[test]
fn a_pulled_cable_and_a_full_disk_say_what_is_in_and_what_to_do() {
    let mut state = state();
    let mut done = report(&[7, 8], 12);
    done.fault = Some(Fault::DeviceGone.message());
    state.apply_device_import(&request(), &done);
    let notice = state.import_done().cloned().unwrap();
    assert_eq!(
        notice.headline,
        "The import stopped: the e-reader was disconnected."
    );
    assert_eq!(
        notice.problems.as_deref(),
        Some("2 of 12 books are in Home. Connect the e-reader and import again to bring the rest.")
    );
    assert!(notice.follow_up.unwrap().warn);

    done.fault = Some(Fault::DiskFull.message());
    state.apply_device_import(&request(), &done);
    let notice = state.import_done().cloned().unwrap();
    assert_eq!(
        notice.headline,
        "The import stopped. The disk is full. Make space on the disk, then try again."
    );
    assert_eq!(
        notice.problems.as_deref(),
        Some("2 of 12 books are in Home. Import again to bring the rest.")
    );
}

#[test]
fn a_new_import_shows_the_library_without_the_notice_of_the_last_import() {
    let mut state = state();
    state.apply_device_import(&request(), &report(&[7], 3));
    assert!(state.import_done().is_some());
    state.go(Screen::Stats);

    state.begin_device_import(&request().library);

    assert_eq!(state.screen, Screen::Library);
    assert_eq!(state.import_done(), None);
}

fn job(state: JobState, here: bool) -> Job {
    Job {
        id: JobId(4),
        kind: JobKind::Import,
        library: LibraryId("home".into()),
        state,
        done: 2,
        total: 12,
        percent: 16,
        current: None,
        step: None,
        seconds_left: None,
        message: None,
        warnings: Vec::new(),
        problem_books: 0,
        device: Some(JobDevice {
            name: "Kobo Clara 2E".into(),
            here,
        }),
    }
}

#[test]
fn the_job_of_the_import_sets_no_notice_of_its_own() {
    for (here, notice) in [(true, false), (false, true)] {
        let mut state = state();
        state.library.extras.jobs = vec![job(JobState::Running, here)];
        let found = JobsFound {
            jobs: Some(vec![job(JobState::Done, here)]),
            ..JobsFound::default()
        };
        let applied = state.apply_jobs_found(found, true);
        assert!(applied.reload_libraries);
        assert_eq!(state.import_done().is_some(), notice);
    }
}

#[test]
fn a_quit_asks_while_the_books_of_an_e_reader_come_in() {
    let mut state = state();
    state.server.connection.target = ryn_api::Target::AnotherMac {
        address: "other:1".into(),
    };
    state.quit.jobs = vec![job(JobState::Running, true)];
    assert_eq!(state.ask_quit(Vec::new()), crate::import::QuitStep::Ask);
    assert_eq!(
        state.quit_alert().unwrap().0,
        "Stop the import from Kobo Clara 2E and quit?"
    );
    state.cancel_quit();
    state.quit.jobs = Vec::new();
    state.library.extras.jobs = vec![job(JobState::Running, false)];
    assert_eq!(state.ask_quit(Vec::new()), crate::import::QuitStep::Now);
}

#[test]
fn the_running_import_says_to_keep_the_e_reader_connected() {
    let running = job(JobState::Running, true);
    assert_eq!(
        crate::library::import_note(&running),
        "Keep Kobo Clara 2E connected. You can read while the import runs."
    );
    assert_eq!(
        crate::library::import_title(&running),
        "Importing from Kobo Clara 2E"
    );
}
