use std::path::{Path, PathBuf};

use ryn_api::{AddReport, BookId, LibraryId, LibraryInfo};

use super::*;
use crate::health::AddReview;

fn library(id: &str, name: &str) -> LibraryInfo {
    LibraryInfo {
        id: LibraryId(id.into()),
        name: name.into(),
        data_folder: PathBuf::from(id),
    }
}

fn state_with_two_libraries() -> ViewState {
    let mut state = ViewState::default();
    state.library.libraries = vec![library("a", "Home"), library("b", "Classics")];
    state.library.current = Some(LibraryId("a".into()));
    state
}

#[test]
fn no_file_starts_nothing() {
    assert_eq!(ViewState::default().open_file_start(&[]), None);
}

#[test]
fn a_running_review_refuses_the_file() {
    let mut state = ViewState::default();
    state.health.review = Some(AddReview::new(Vec::new(), 0, LibraryId("a".into()), false));
    assert_eq!(
        state.open_file_start(&[PathBuf::from("/a.epub")]),
        Some(OpenFileStart::Refused(finish_review().to_owned()))
    );
}

#[test]
fn the_first_file_opens_and_the_others_are_counted() {
    let state = state_with_two_libraries();
    let paths = [
        PathBuf::from("/a.epub"),
        PathBuf::from("/b.epub"),
        PathBuf::from("/c.epub"),
    ];
    let Some(OpenFileStart::Open { request, more }) = state.open_file_start(&paths) else {
        panic!("the file opens");
    };
    assert_eq!(request.path, PathBuf::from("/a.epub"));
    assert_eq!(request.current, Some(LibraryId("a".into())));
    assert_eq!(request.can_add, state.is_admin() && !state.unreachable());
    assert!(more.is_some_and(|text| text.contains("other 2 files")));
}

#[test]
fn a_book_of_another_library_says_where_it_came_from() {
    let state = state_with_two_libraries();
    let found = state.found_book(&LibraryId("b".into()));
    assert!(found.other);
    assert_eq!(
        found.notice(None),
        Some("Opened from your Classics library.".to_owned())
    );
}

#[test]
fn the_notice_of_another_library_comes_before_the_other_files() {
    let state = state_with_two_libraries();
    let found = state.found_book(&LibraryId("b".into()));
    assert_eq!(
        found.notice(Some("One more.".to_owned())),
        Some("Opened from your Classics library. One more.".to_owned())
    );
}

#[test]
fn a_book_of_the_current_library_says_only_the_other_files() {
    let state = state_with_two_libraries();
    let found = state.found_book(&LibraryId("a".into()));
    assert!(!found.other);
    assert_eq!(found.clone().notice(None), None);
    assert_eq!(
        found.notice(Some("One more.".to_owned())),
        Some("One more.".to_owned())
    );
}

#[test]
fn the_book_of_an_add_is_the_added_one_first() {
    let report = AddReport {
        added: vec![BookId(1)],
        duplicates: vec![(PathBuf::from("/a"), BookId(2))],
        added_to: vec![(PathBuf::from("/a"), BookId(3))],
        ..AddReport::default()
    };
    assert_eq!(file_added(&report), FileAdded::Attach(BookId(1)));
}

#[test]
fn the_book_of_an_add_is_the_duplicate_then_the_book_that_took_the_format() {
    let duplicate = AddReport {
        duplicates: vec![(PathBuf::from("/a"), BookId(2))],
        added_to: vec![(PathBuf::from("/a"), BookId(3))],
        ..AddReport::default()
    };
    assert_eq!(file_added(&duplicate), FileAdded::Attach(BookId(2)));
    let added_to = AddReport {
        added_to: vec![(PathBuf::from("/a"), BookId(3))],
        ..AddReport::default()
    };
    assert_eq!(file_added(&added_to), FileAdded::Attach(BookId(3)));
}

#[test]
fn a_failed_file_comes_before_the_book() {
    let report = AddReport {
        added: vec![BookId(1)],
        failed: vec![(PathBuf::from("/a"), "broken".to_owned())],
        ..AddReport::default()
    };
    assert_eq!(file_added(&report), FileAdded::Failed("broken".to_owned()));
}

#[test]
fn an_add_without_a_book_has_no_pages() {
    assert_eq!(
        file_added(&AddReport::default()),
        FileAdded::Failed("The file has no pages.".to_owned())
    );
}

#[test]
fn a_cancelled_review_stops_the_add() {
    assert_eq!(review_done(None), ReviewDone::Stop);
}

#[test]
fn a_review_without_a_book_stops_the_add() {
    assert_eq!(review_done(Some(&AddReport::default())), ReviewDone::Stop);
}

#[test]
fn a_review_that_failed_says_the_first_reason() {
    let report = AddReport {
        failed: vec![
            (PathBuf::from("/a"), "first".to_owned()),
            (PathBuf::from("/b"), "second".to_owned()),
        ],
        ..AddReport::default()
    };
    assert_eq!(
        review_done(Some(&report)),
        ReviewDone::Failed("first".to_owned())
    );
}

#[test]
fn a_review_with_a_book_attaches_the_reader() {
    let report = AddReport {
        added_to: vec![(PathBuf::from("/a"), BookId(3))],
        ..AddReport::default()
    };
    assert_eq!(review_done(Some(&report)), ReviewDone::Attach(BookId(3)));
}

#[test]
fn the_text_of_a_failed_add_gives_the_reason() {
    assert_eq!(add_failed_text("broken"), "Could not add the book. broken");
}

#[test]
fn the_attached_notice_names_the_library() {
    let state = state_with_two_libraries();
    assert_eq!(
        state.attached_notice(&LibraryId("b".into())),
        "Added to Classics."
    );
    assert_eq!(state.attached_notice(&LibraryId("z".into())), "Added to .");
}

#[test]
fn file_urls_leave_the_list_and_other_urls_stay() {
    // A `file:` URL of Windows has a drive, so these are paths of this system.
    let a = std::env::temp_dir().join("a.epub");
    let b = std::env::temp_dir().join("b.epub");
    let mut urls = vec![
        ryn_api::file_url(&a),
        "readwyn://share".to_owned(),
        ryn_api::file_url(&b),
    ];
    assert_eq!(take_file_urls(&mut urls), vec![a, b]);
    assert_eq!(urls, vec!["readwyn://share".to_owned()]);
}

#[test]
fn the_reader_of_a_file_leaves_only_the_3d_library() {
    let mut state = state_with_two_libraries();
    state.screen = Screen::Notebook;
    assert!(!state.leave_3d_for_file());
    assert_eq!(state.screen, Screen::Notebook);
    state.screen = Screen::Library3d;
    assert!(state.leave_3d_for_file());
    assert_eq!(state.screen, Screen::Library);
}

#[test]
fn a_found_book_shows_its_book_screen_also_from_the_3d_library() {
    let mut state = state_with_two_libraries();
    state.screen = Screen::Library3d;
    state.apply_found_book(BookId(5));
    assert_eq!(state.screen, Screen::Book);
    assert_eq!(state.book.selected, Some(BookId(5)));
    assert!(!state.from_3d);
}

#[test]
fn a_book_of_another_library_is_in_another_library() {
    let state = state_with_two_libraries();
    assert!(!state.is_other_library(&LibraryId("a".into())));
    assert!(state.is_other_library(&LibraryId("b".into())));
}

#[test]
fn an_attached_reader_is_private_only_on_a_device_that_cannot_save() {
    let mut state = state_with_two_libraries();
    assert!(!state.attached_private());
    state.server.connection = ryn_api::Connection {
        target: ryn_api::Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        level: Some(ryn_api::Level::Guest),
        ..ryn_api::Connection::this_mac("Sid's iMac")
    };
    assert!(state.attached_private());
}

fn answer(opening: Result<FileOpening, String>) -> OpenFileAnswer {
    OpenFileAnswer {
        opening,
        targets: Vec::new(),
        settings: ReaderSettings::default(),
    }
}

#[test]
fn a_file_that_does_not_open_is_said_as_an_error() {
    let opened = answer(Err("Broken.".to_owned())).step(1, &mut ReaderOpens::default(), true);
    assert_eq!(opened, FileOpened::Failed("Broken.".to_owned()));
}

#[test]
fn a_file_of_a_library_opens_its_book() {
    let library = LibraryId("b".into());
    let mut opens = ReaderOpens::default();
    let seq = opens.ask_file(Path::new("/a.epub"));
    let opened = answer(Ok(FileOpening::InLibrary {
        library: library.clone(),
        book: BookId(4),
    }))
    .step(seq, &mut opens, true);
    assert_eq!(
        opened,
        FileOpened::InLibrary {
            library,
            book: BookId(4)
        }
    );
}

#[test]
fn an_open_file_releases_its_copy_only_if_no_reader_shows_it() {
    let file = ryn_api::FileId(9);
    let mut opens = ReaderOpens::default();
    let seq = opens.ask_file(Path::new("/a.epub"));
    let shown = answer(Ok(FileOpening::AlreadyOpen(file))).step(seq, &mut opens, true);
    assert_eq!(shown, FileOpened::AlreadyOpen { close_copy: None });
    let seq = opens.ask_file(Path::new("/a.epub"));
    let gone = answer(Ok(FileOpening::AlreadyOpen(file))).step(seq, &mut opens, false);
    assert_eq!(
        gone,
        FileOpened::AlreadyOpen {
            close_copy: Some(file)
        }
    );
}

#[test]
fn a_found_book_that_shows_says_only_the_other_files() {
    let state = state_with_two_libraries();
    assert_eq!(
        state.found_book_step(LibraryId("b".into()), Some("One more.".to_owned()), true),
        FoundBookStep::Shown(Some("One more.".to_owned()))
    );
}

#[test]
fn a_found_book_of_another_library_selects_it_and_says_where_it_came_from() {
    let state = state_with_two_libraries();
    let other = LibraryId("b".into());
    let step = state.found_book_step(other.clone(), None, false);
    assert_eq!(
        step,
        FoundBookStep::Open {
            select: Some(other),
            notice: Some("Opened from your Classics library.".to_owned()),
        }
    );
    assert_eq!(
        state.found_book_step(LibraryId("a".into()), None, false),
        FoundBookStep::Open {
            select: None,
            notice: None,
        }
    );
}

#[test]
fn an_attached_reader_releases_the_copy_unless_in_place_and_selects_another_library() {
    let state = state_with_two_libraries();
    assert_eq!(
        state.attached_follow_up(&LibraryId("a".into()), true),
        AttachedFollowUp {
            close_copy: false,
            select_library: false,
        }
    );
    assert_eq!(
        state.attached_follow_up(&LibraryId("b".into()), false),
        AttachedFollowUp {
            close_copy: true,
            select_library: true,
        }
    );
}

#[test]
fn an_attached_book_shows_under_the_reader_and_loads_its_detail() {
    let mut state = state_with_two_libraries();
    assert_eq!(
        state.apply_attached(BookId(7)),
        AttachedBook {
            load_detail: BookId(7),
        }
    );
    assert_eq!(state.screen, Screen::Book);
    assert_eq!(state.book.selected, Some(BookId(7)));
}

fn a_match() -> ryn_api::health::AddMatch {
    ryn_api::health::AddMatch {
        path: PathBuf::from("/in/Persuasion.epub"),
        title: "Persuasion".into(),
        authors: vec!["Jane Austen".into()],
        format: ryn_api::Format::Epub,
        book: ryn_api::BookRow {
            id: BookId(4),
            title: "Persuasion".into(),
            authors: vec!["Jane Austen".into()],
            series: None,
            status: None,
            shelves: Vec::new(),
            rating: None,
            percent_read: None,
            last_read: None,
            date_added: ryn_api::Timestamp(0),
            languages: Vec::new(),
            formats: vec![ryn_api::Format::Epub],
            readable: true,
            cover_path: None,
            thumb_path: None,
            highlights: 0,
            notes: 0,
            reviewed: false,
            series_group: None,
        },
        strength: ryn_api::health::MatchStrength::SameEdition,
        can_add_to: false,
    }
}

#[test]
fn only_the_review_of_an_added_file_opens_with_its_library() {
    let mut state = state_with_two_libraries();
    let attach = AddReport {
        added: vec![BookId(1)],
        ..AddReport::default()
    };
    assert_eq!(
        state.apply_file_added(LibraryId("b".into()), &attach, true),
        FileAdded::Attach(BookId(1))
    );
    assert_eq!(state.health.review, None);
    let review = AddReport {
        review: vec![a_match()],
        ..AddReport::default()
    };
    assert_eq!(
        state.apply_file_added(LibraryId("b".into()), &review, true),
        FileAdded::Review
    );
    let review = state
        .health
        .review
        .as_ref()
        .map(|r| (r.library.clone(), r.file));
    assert_eq!(review, Some((LibraryId("b".into()), true)));
}
