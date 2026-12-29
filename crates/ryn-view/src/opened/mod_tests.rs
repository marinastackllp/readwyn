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
        Some(OpenFileStart::Refused(
            "Finish the review first, then open the file again.".to_owned()
        ))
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
    assert!(more.is_some_and(|text| text.contains("other 2 files")));
}

#[test]
fn a_file_can_be_added_only_on_a_server_that_answers_and_lets_this_device_change_it() {
    use ryn_api::{Connection, Level, LinkState, Target};
    let can_add = |connection: Connection| {
        let mut state = state_with_two_libraries();
        state.server.connection = connection;
        match state.open_file_start(&[PathBuf::from("/a.epub")]) {
            Some(OpenFileStart::Open { request, .. }) => request.can_add,
            other => panic!("the file opens: {other:?}"),
        }
    };
    let there = |level, state| Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        level: Some(level),
        state,
        ..Connection::this_mac("Sid's iMac")
    };
    assert!(can_add(Connection::this_mac("Mac")));
    assert!(can_add(there(Level::Admin, LinkState::Connected)));
    assert!(!can_add(there(Level::Admin, LinkState::Unreachable)));
    assert!(!can_add(there(Level::Reading, LinkState::Connected)));
    assert!(!can_add(there(Level::Guest, LinkState::Connected)));
}

fn failed(reasons: &[&str]) -> Vec<(PathBuf, String)> {
    let of = |reason: &&str| (PathBuf::from("/a"), (*reason).to_owned());
    reasons.iter().map(of).collect()
}

#[test]
fn an_added_file_opens_the_book_that_took_it_if_nothing_failed_and_no_review_waits() {
    let none = AddReport::default();
    let added_to = AddReport {
        added_to: vec![(PathBuf::from("/a"), BookId(3))],
        ..AddReport::default()
    };
    let duplicate = AddReport {
        duplicates: vec![(PathBuf::from("/a"), BookId(2))],
        ..added_to.clone()
    };
    let added = AddReport {
        added: vec![BookId(1)],
        ..duplicate.clone()
    };
    let review = AddReport {
        review: vec![a_match()],
        ..added.clone()
    };
    let broken = AddReport {
        failed: failed(&["broken"]),
        ..review.clone()
    };
    for (what, report, next) in [
        (
            "no book",
            none,
            FileAdded::Failed("The file has no pages.".into()),
        ),
        ("a new format", added_to, FileAdded::Attach(BookId(3))),
        ("a duplicate", duplicate, FileAdded::Attach(BookId(2))),
        ("a new book", added, FileAdded::Attach(BookId(1))),
        ("a review", review, FileAdded::Review),
        ("a failure", broken, FileAdded::Failed("broken".into())),
    ] {
        assert_eq!(file_added(&report), next, "{what}");
    }
}

#[test]
fn the_end_of_a_review_gives_its_book_or_its_first_failure_or_stops_the_add() {
    let book = AddReport {
        added_to: vec![(PathBuf::from("/a"), BookId(3))],
        ..AddReport::default()
    };
    let broken = AddReport {
        failed: failed(&["first", "second"]),
        ..book.clone()
    };
    for (what, report, next) in [
        ("cancelled", None, ReviewDone::Stop),
        ("no book", Some(AddReport::default()), ReviewDone::Stop),
        ("a book", Some(book), ReviewDone::Attach(BookId(3))),
        (
            "a failure",
            Some(broken),
            ReviewDone::Failed("first".into()),
        ),
    ] {
        assert_eq!(review_done(report.as_ref()), next, "{what}");
    }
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
fn links_to_books_leave_the_list_and_other_urls_stay() {
    let mut urls = vec![
        "readwyn://share".to_owned(),
        "readwyn://book/main/12".to_owned(),
        "readwyn://book/main/Emma".to_owned(),
    ];
    let link = ryn_api::BookLink {
        library: LibraryId("main".into()),
        book: BookId(12),
    };
    assert_eq!(take_book_links(&mut urls), vec![link]);
    assert_eq!(urls, vec!["readwyn://share", "readwyn://book/main/Emma"]);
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
fn a_found_book_of_another_library_selects_it_and_says_where_it_came_from() {
    let state = state_with_two_libraries();
    let more = "One more.";
    let from = "Opened from your Classics library.";
    for (library, more, notice) in [
        ("b", None, Some(from.to_owned())),
        ("b", Some(more), Some(format!("{from} {more}"))),
        ("a", None, None),
        ("a", Some(more), Some(more.to_owned())),
    ] {
        let id = LibraryId(library.into());
        let more = more.map(str::to_owned);
        assert_eq!(
            state.found_book_step(id.clone(), more.clone(), true),
            FoundBookStep::Shown(more.clone()),
            "{library}, {more:?}: a book that shows"
        );
        assert_eq!(
            state.found_book_step(id.clone(), more.clone(), false),
            FoundBookStep::Open {
                select: (library == "b").then_some(id),
                notice,
            },
            "{library}, {more:?}"
        );
    }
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
    let review = AddReport {
        review: vec![a_match()],
        ..AddReport::default()
    };
    let gone = "The library already has a similar book. To choose what to do, open the file and \
                add it again.";
    assert_eq!(
        state.apply_file_added(LibraryId("b".into()), &review, false),
        FileAdded::Failed(gone.to_owned()),
        "the reader of the file is closed"
    );
    assert_eq!(state.health.review, None);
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
