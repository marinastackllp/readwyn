use ryn_api::test_book_rows::book_row;
use std::collections::BTreeMap;

use ryn_api::{BookDetail, BookRow, Connection, LinkState, Target};

use super::*;
use crate::sync::service_review::ServiceReview;

fn library(id: &str) -> LibraryId {
    LibraryId(id.into())
}

fn another_mac(level: Level) -> Connection {
    Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        state: LinkState::Connected,
        level: Some(level),
        ..Connection::this_mac("Sid's iMac")
    }
}

fn detail(readable: bool) -> BookDetail {
    BookDetail {
        row: BookRow {
            readable,
            ..book_row(1, "Book")
        },
        description: None,
        publisher: None,
        pubdate: None,
        identifiers: BTreeMap::new(),
        genres: vec![],
        tags: vec![],
        page_count: None,
        page_count_estimated: false,
        word_count: None,
        time_spent_seconds: None,
        rest_of_book_estimate_seconds: None,
        review: None,
        reads: vec![],
        annotations: vec![],
        bookmarks: vec![],
        files: vec![],
        extra: BTreeMap::new(),
        voice: Default::default(),
        review_spoilers: false,
        service_reviews: vec![],
        service_progress: Vec::new(),
        word_count_at: None,
        metadata_fetched: None,
        origin: Default::default(),
        time_left_seconds: None,
        section: Default::default(),
        comic: None,
        spine: None,
        file_spine: false,
        narrated: false,
        guest_sees: None,
    }
}

#[test]
fn an_error_toast_says_the_message_as_an_error() {
    let mut notices = Notices::default();
    notices.error("Give the book a title.");
    assert_eq!(notices.message.as_deref(), Some("Give the book a title."));
    assert!(notices.is_error);
    notices.info("Saved.");
    assert!(!notices.is_error);
}

#[test]
fn the_error_of_a_load_that_no_person_asked_for_keeps_the_error_that_shows() {
    let mut notices = Notices::default();
    notices.info("Saved.");
    notices.error("Your place was not saved.");
    assert_eq!(
        notices.message.as_deref(),
        Some("Your place was not saved.")
    );
    let both = "Your place was not saved. The list failed.";
    for time in ["first", "again"] {
        notices.error("The list failed.");
        assert_eq!(notices.message.as_deref(), Some(both), "{time}");
        assert!(notices.is_error, "{time}");
    }
}

fn shown(notices: &Notices) -> (Option<&str>, bool) {
    (notices.message.as_deref(), notices.is_error)
}

const RATING: &str = "The rating was not saved.";
const SHELF: &str = "The shelf was not saved.";

#[test]
fn an_information_covers_a_failure_only_for_its_time() {
    let mut notices = Notices::default();
    notices.error(RATING);
    notices.info("Copied.");
    assert_eq!(shown(&notices), (Some("Copied."), false));
    notices.message = None;
    assert!(notices.show_covered());
    assert_eq!(shown(&notices), (Some(RATING), true));

    notices.info("Copied.");
    notices.error(SHELF);
    let both = format!("{RATING} {SHELF}");
    assert_eq!(shown(&notices), (Some(both.as_str()), true));
    notices.message = None;
    assert!(!notices.show_covered(), "the user dismissed both");
    notices.error(SHELF);
    assert_eq!(shown(&notices), (Some(SHELF), true));
}

#[test]
fn a_new_try_of_a_step_ends_only_the_failure_of_that_step() {
    for worked in [true, false] {
        let mut notices = Notices::default();
        notices.error(RATING);
        notices.begin_busy("Copying");
        notices.end_busy("Copying");
        notices.error("The book was not copied. The device is full.");
        notices.uncover();
        notices.begin_busy("Copying");
        notices.end_busy("Copying");
        if worked {
            notices.info("Copied.");
            notices.uncover();
            notices.message = None;
            assert!(notices.show_covered());
            assert_eq!(shown(&notices), (Some(RATING), true));
        } else {
            notices.error("The book was not copied. The device is gone.");
            let both = format!("{RATING} The book was not copied. The device is gone.");
            assert_eq!(shown(&notices), (Some(both.as_str()), true));
        }
    }
}

/// `mark` is "not duplicates" that fails. The fix of the names after it has the same busy line.
fn after_a_mark(fix_works: bool) -> (ViewState, String) {
    let mut state = ViewState::default();
    let saving = ryn_text::text!("health-screen-saving");
    let (mark, fix) = (
        Step::of(saving, Place::App, "mark"),
        Step::of(saving, Place::App, "fix"),
    );
    let not_marked = |reason: &str| ryn_text::text!("health-mark-not-changed", reason = reason);
    state.begin_call(Some(mark.clone()));
    let full = Err(ApiError::other("The disk is full."));
    state.finish_call::<()>(Some(mark), not_marked, full);
    state.notices.uncover();
    let of_mark = not_marked("The disk is full.");
    assert_eq!(state.notices.message.as_ref(), Some(&of_mark));
    state.begin_call(Some(fix.clone()));
    state.end_call(Some(fix));
    if fix_works {
        state.notices.info("Fixed 2 books.");
    } else {
        state.notices.error("The names were not fixed.");
    }
    state.notices.uncover();
    (state, of_mark)
}

/// The information of the reply waits behind the error, so it does not end the failure.
#[test]
fn a_new_try_that_works_ends_its_failure_without_a_message_or_with_one_that_waits() {
    for waits in [false, true] {
        for step in [
            Step::of("Copying", Place::App, 1),
            Step::quiet("rating", Place::App, 1),
        ] {
            let mut state = ViewState::default();
            for works in [false, true] {
                state.notices.begin_busy("Syncing");
                state.begin_call(Some(step.clone()));
                state.end_call(Some(step.clone()));
                if !works {
                    state.notices.error(RATING);
                } else if waits {
                    state.notices.hold(Wait::Kept);
                    state.notices.info("Copied.");
                }
                state.notices.uncover();
                let shown = state.notices.message.as_deref();
                assert_eq!(shown == Some(RATING), !works, "{step:?} {waits}");
                state.notices.end_busy("Syncing");
                state.notices.uncover();
            }
        }
    }
}

#[test]
fn a_step_with_the_same_busy_line_and_another_target_ends_no_failure() {
    let (state, of_mark) = after_a_mark(false);
    let both = format!("{of_mark} The names were not fixed.");
    assert_eq!(state.notices.message, Some(both));

    let (mut state, of_mark) = after_a_mark(true);
    state.notices.message = None;
    assert!(state.notices.show_covered());
    assert_eq!(state.notices.message, Some(of_mark));
}

#[test]
fn a_dismiss_ends_the_failures_that_show_and_then_the_others_show() {
    let mut notices = Notices::default();
    for failure in ["A.", "B.", "C.", "D.", "E."] {
        notices.error(failure);
    }
    let since = notices.failures_shown_since();
    assert!(since.is_some());
    assert_eq!(
        shown(&notices),
        (Some("A. B. C. And 2 more problems."), true)
    );
    notices.message = None;
    assert!(notices.show_covered());
    assert_eq!(shown(&notices), (Some("D. E."), true));
    assert_eq!(notices.failures_shown_since(), since);
    notices.message = None;
    assert!(!notices.show_covered());
    notices.error("F.");
    assert_eq!(shown(&notices), (Some("F."), true));
    assert_ne!(notices.failures_shown_since(), since);
}

#[test]
fn a_failure_that_ends_by_itself_leaves_the_others() {
    let mut notices = Notices::default();
    notices.error(RATING);
    notices.error("The list failed.");
    notices.end_error("The list failed.");
    assert_eq!(shown(&notices), (Some(RATING), true));
    notices.end_error(RATING);
    assert_eq!(notices.message, None);
}

#[test]
fn the_busy_line_wins_over_the_message_in_the_toast() {
    let mut state = ViewState::default();
    assert_eq!(state.toast(), None);
    state.notices.error("Can’t reach Sid's iMac.");
    assert_eq!(
        state.toast(),
        Some(Toast {
            text: "Can’t reach Sid's iMac.".into(),
            error: true,
            busy: false,
            checked: false,
        })
    );
    state.notices.busy = Some("Connecting".into());
    assert_eq!(
        state.toast(),
        Some(Toast {
            text: "Connecting…".into(),
            error: false,
            busy: true,
            checked: false,
        })
    );
}

#[test]
fn a_toast_of_something_done_has_a_check() {
    let mut state = ViewState::default();
    state.checked("3 books came in.".into());
    assert!(state.toast().is_some_and(|t| t.checked && !t.error));
    state.notices.error("3 books came in.");
    assert!(state.toast().is_some_and(|t| !t.checked));
}

#[test]
fn the_review_tab_opens_in_edit() {
    let mut state = ViewState::default();
    state.book.edit_review();
    assert_eq!(state.book.book_tab, BookTab::Review);
    assert!(state.book.editing_review);
}

#[test]
fn each_place_loads_its_own_data_and_a_guest_does_not_go_to_stats() {
    let mut state = ViewState::default();
    assert_eq!(
        state.screen_loads(Screen::Notebook),
        Some(ScreenLoads {
            highlights: true,
            notebook_books: true,
            words: true,
            ..ScreenLoads::default()
        })
    );
    let only = |screen| state.screen_loads(screen);
    assert!(only(Screen::Sync).is_some_and(|l| l.device_contents && !l.stats));
    assert!(only(Screen::Stats).is_some_and(|l| l.stats && !l.health));
    assert!(only(Screen::Health).is_some_and(|l| l.health && !l.series));
    assert!(only(Screen::Library3d).is_some_and(|l| l.library_3d && !l.words));
    assert!(only(Screen::Series).is_some_and(|l| l.series && !l.library_3d));
    assert_eq!(only(Screen::Library), Some(ScreenLoads::default()));
    assert_eq!(only(Screen::Book), Some(ScreenLoads::default()));
    state.server.connection = another_mac(Level::Guest);
    assert_eq!(state.screen_loads(Screen::Stats), None);
    assert!(state.screen_loads(Screen::Library).is_some());
}

#[test]
fn only_a_device_that_can_save_goes_to_library_health_and_sync() {
    let mut state = ViewState::default();
    for screen in [Screen::Health, Screen::Sync] {
        state.server.connection = another_mac(Level::Guest);
        assert_eq!(state.screen_loads(screen), None, "{screen:?}");
        state.server.connection = another_mac(Level::Reading);
        assert!(state.screen_loads(screen).is_some(), "{screen:?}");
    }
}

#[test]
fn leaving_the_3d_library_shows_the_library_only_from_the_3d_library_or_its_book() {
    let mut state = ViewState {
        screen: Screen::Notebook,
        ..Default::default()
    };
    assert!(!state.leave_library_3d());
    assert_eq!(state.screen, Screen::Notebook);

    state.screen = Screen::Library3d;
    assert!(state.leave_library_3d());
    assert_eq!(state.screen, Screen::Library);

    state.open_book_from_3d(BookId(4));
    assert!(state.leave_library_3d());
    assert_eq!(state.screen, Screen::Library);
    assert!(!state.from_3d);
}

#[test]
fn the_3d_library_selects_the_book_that_it_opens() {
    let mut state = ViewState::default();
    state.select_book_from_3d(BookId(7));
    assert_eq!(state.book.selected, Some(BookId(7)));
}

#[test]
fn a_prepared_reader_is_private_if_asked_or_on_a_guest_mac() {
    let mut state = ViewState::default();
    assert!(!state.apply_prepared_reader(false));
    assert!(!state.book.private_reading);
    assert!(state.apply_prepared_reader(true));
    assert!(state.book.private_reading);
    assert!(!state.apply_prepared_reader(false));
    assert!(!state.book.private_reading);
    state.server.connection = another_mac(Level::Guest);
    assert!(state.apply_prepared_reader(false));
    assert!(state.book.private_reading);
}

#[test]
fn read_privately_needs_the_book_screen_and_a_readable_book() {
    let mut state = ViewState {
        screen: Screen::Book,
        ..Default::default()
    };
    assert!(!state.can_read_privately());
    state.book.detail = Some(detail(false));
    assert!(!state.can_read_privately());
    state.book.detail = Some(detail(true));
    assert!(state.can_read_privately());
    state.screen = Screen::Library;
    assert!(!state.can_read_privately());
}

#[test]
fn the_switcher_counts_the_books_of_the_current_library_or_names_the_other_device() {
    let mut state = ViewState::default();
    state.library.current = Some(library("a"));
    assert_eq!(state.switcher_line(), "");
    state.library.loaded = true;
    for (total, line) in [
        (412, "412 books"),
        (1, "1 book"),
        (1206, "1,206 books"),
        (0, "No books yet"),
    ] {
        state.library.facets.total = total;
        assert_eq!(state.switcher_line(), line);
    }
    state.library.library_had_books.insert(library("a"));
    assert_eq!(state.switcher_line(), "No books");
    state.server.connection = another_mac(Level::Reading);
    assert_eq!(state.switcher_line(), "Sid's iMac · Read");
}

#[test]
fn a_switch_of_the_library_leaves_nothing_of_the_one_before_on_the_screen() {
    let mut state = ViewState::default();
    state.select_library(library("a"));
    state.set_rows(vec![detail(true).row], Facets::default());
    state.library.facets.total = 1;
    state.open_book(BookId(1));
    state.book.detail = Some(detail(true));
    state.series.name = Some("Barsetshire".into());
    state.book.device_files = (Some(BookId(1)), Vec::new());
    state.book.audiobook = (Some(BookId(1)), None);
    state.series.page = Some(ryn_api::SeriesPage::default());
    state.series.from_series = true;
    state.stats.card = Some(ryn_api::ReviewTeaser {
        year: 2025,
        seconds: 3_600,
        finished: 4,
        top_author: None,
        closed: false,
        covers: Vec::new(),
    });
    state.library.query_facets = Some(Facets::default());
    state.sync.only_on_device = true;
    state.sync.service_review = Some(ServiceReview::new(
        library("a"),
        "goodreads".into(),
        "Goodreads".into(),
        1,
    ));

    state.select_library(library("b"));

    assert!(state.library.rows.is_empty());
    assert_eq!(state.switcher_line(), "", "the count of its books loads");
    assert_eq!(state.library.facets, Facets::default());
    assert_eq!(state.library.query_facets, None);
    assert_eq!(state.screen, Screen::Library);
    assert_eq!(state.book.detail, None);
    let of_book = (state.book.device_files.0, state.book.audiobook.0);
    assert_eq!(of_book, (None, None), "the other library has a book 1 too");
    assert_eq!(state.series.name, None);
    assert_eq!(state.series.page, None);
    assert!(!state.series.from_series);
    assert_eq!(state.stats.card, None);
    assert!(!state.sync.only_on_device);
    assert_eq!(state.sync.service_review, None);
}

#[test]
fn a_row_of_the_library_menu_counts_its_books_and_on_another_device_its_offline_books() {
    let mut state = ViewState::default();
    state.library.current = Some(library("a"));
    state.library.loaded = true;
    state.library.facets.total = 12;
    state.library.library_books.insert(library("b"), 3);
    assert_eq!(
        state.library_menu_row(&library("a")),
        ("12 books".into(), None)
    );
    assert_eq!(
        state.library_menu_row(&library("b")),
        ("3 books".into(), None)
    );

    state.server.connection = another_mac(Level::Reading);
    state.library.offline.insert(BookId(1));
    state.library.offline.insert(BookId(2));
    state.library.extras.library_offline.insert(library("b"), 1);
    assert_eq!(
        state.library_menu_row(&library("a")),
        ("12 books".into(), Some("2 offline".into()))
    );
    assert_eq!(
        state.library_menu_row(&library("b")),
        ("3 books".into(), Some("1 offline".into()))
    );
    assert_eq!(state.library_menu_row(&library("c")), (String::new(), None));
}
