use std::collections::BTreeMap;

use ryn_api::{BookDetail, BookRow, Connection, Format, LinkState, Target, Timestamp};

use super::*;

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
            id: BookId(1),
            title: "Book".into(),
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
            readable,
            cover_path: None,
            thumb_path: None,
            highlights: 0,
            notes: 0,
            reviewed: false,
            series_group: None,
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
    state.library.facets.total = 412;
    assert_eq!(state.switcher_line(), "412 books");
    state.library.facets.total = 0;
    assert_eq!(state.switcher_line(), "No books yet");
    state.library.library_had_books.insert(library("a"));
    assert_eq!(state.switcher_line(), "No books");
    state.server.connection = another_mac(Level::Reading);
    assert_eq!(state.switcher_line(), "Sid's iMac · Read");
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
