use ryn_api::{
    Connection, DeviceBlockReason, DeviceBlocked, DeviceContents, DeviceInfo, Format, LinkState,
    SeriesGroup, Target, Timestamp,
};

use super::*;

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

fn series_row(id: u64, books: &[u64]) -> BookRow {
    let mut head = row(id);
    head.series_group = Some(Box::new(SeriesGroup {
        name: "Barsetshire".into(),
        rows: books.iter().map(|b| row(*b)).collect(),
        size: None,
        read: None,
    }));
    head
}

#[test]
fn a_row_filter_is_on_while_only_books_on_the_device_or_offline_show() {
    let mut state = ViewState::default();
    assert!(!state.row_filter_on());
    state.sync.only_on_device = true;
    assert!(state.row_filter_on());
    state.sync.only_on_device = false;
    state.library.extras.only_offline = true;
    assert!(state.row_filter_on());
    state.sync.only_on_device = true;
    assert!(state.row_filter_on());
}

#[test]
fn without_a_row_filter_every_row_shows_and_no_index_is_listed() {
    let mut state = ViewState::default();
    state.library.rows = vec![row(1), row(2), row(3)];
    assert_eq!(state.visible_row_indices(), None);
}

#[test]
fn a_row_filter_lists_the_indices_of_the_rows_that_show() {
    let mut state = ViewState::default();
    state.library.rows = vec![row(1), row(2), row(3), row(4)];
    state.sync.device_contents = Some(DeviceContents {
        in_library: vec![BookId(1), BookId(3), BookId(4)],
        not_in_library: vec![],
        registered: None,
        not_yet_added: 0,
    });
    state.sync.only_on_device = true;
    assert_eq!(state.visible_row_indices(), Some(vec![0, 2, 3]));
    state.library.offline = [BookId(3), BookId(2)].into_iter().collect();
    state.library.extras.only_offline = true;
    assert_eq!(state.visible_row_indices(), Some(vec![2]));
    state.sync.only_on_device = false;
    assert_eq!(state.visible_row_indices(), Some(vec![1, 2]));
    state.library.offline.clear();
    assert_eq!(state.visible_row_indices(), Some(vec![]));
}

fn another_mac(state: LinkState) -> Connection {
    Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        state,
        level: Some(Level::Reading),
        ..Connection::this_mac("Sid's iMac")
    }
}

#[test]
fn every_book_shows_again_after_the_other_mac_is_back_or_this_mac_takes_over() {
    let this_mac = Connection::this_mac("This Mac");
    for next in [another_mac(LinkState::Connected), this_mac] {
        let mut away = ViewState::default();
        away.server.connection = another_mac(LinkState::Unreachable);
        away.library.rows = vec![row(1), row(2), row(3)];
        away.library.offline = [BookId(2)].into_iter().collect();
        away.set_only_offline(true);
        assert_eq!(away.visible_rows().len(), 1);

        let mut checked = away.clone();
        assert!(checked.apply_new_connection(next.clone()).is_some());
        assert_eq!(checked.visible_rows().len(), 3, "{next:?}");

        let mut reloaded = away;
        assert!(reloaded.apply_connection(next.clone()).changed);
        assert_eq!(reloaded.visible_rows().len(), 3, "{next:?}");
    }
}

#[test]
fn the_books_offline_stay_chosen_while_the_other_mac_is_away() {
    let mut state = ViewState::default();
    state.server.connection = another_mac(LinkState::Unreachable);
    state.library.rows = vec![row(1), row(2)];
    state.library.offline = [BookId(2)].into_iter().collect();
    state.set_only_offline(true);
    let still_away = Connection {
        message: Some("No answer.".into()),
        ..another_mac(LinkState::Unreachable)
    };
    assert!(state.apply_new_connection(still_away).is_some());
    assert_eq!(state.visible_rows().len(), 1);
    state.apply_connection(another_mac(LinkState::Unreachable));
    assert_eq!(state.visible_rows().len(), 1);
}

fn reader(blocked: Option<DeviceBlocked>) -> DeviceInfo {
    DeviceInfo {
        name: "Reader".into(),
        mount_point: "/reader".into(),
        blocked,
        ..Default::default()
    }
}

fn only_books_on_the_reader() -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("home".into()));
    state.library.loaded = true;
    state.library.rows = vec![row(1), row(2)];
    state.appearance.group_series = true;
    state.sync.set_devices(vec![reader(None)]);
    state.sync.device_contents = Some(DeviceContents {
        in_library: vec![BookId(1)],
        ..Default::default()
    });
    state.sync.only_on_device = true;
    assert_eq!(state.visible_rows().len(), 1);
    state
}

#[test]
fn a_switch_of_the_library_ends_the_filter_of_the_books_on_the_device() {
    let mut state = only_books_on_the_reader();
    let _ = state.choose_library(LibraryId("work".into()));
    state.library.rows = vec![row(7), row(8)];
    assert_eq!(
        state.visible_rows().len(),
        2,
        "the device is not read yet for this library"
    );
    assert!(state.shown_filters().is_empty());
    assert_ne!(
        state.empty_books_message(),
        Some(ryn_text::text!("library-empty-on-device"))
    );
}

#[test]
fn a_device_that_becomes_unreadable_ends_the_filter_of_its_books() {
    let mut state = only_books_on_the_reader();
    let busy = DeviceBlocked {
        reason: DeviceBlockReason::Busy,
        message: "The device is busy.".into(),
    };
    assert!(state.sync.set_devices(vec![reader(Some(busy))]));
    let library = state.library.current.clone();
    assert_eq!(state.sync.device_contents_request(library), None);
    assert_eq!(state.visible_rows().len(), 2);
    assert!(state.shown_filters().is_empty());
    assert!(
        state.device_filter_ended(),
        "the list loads again with its series grouped"
    );
    assert!(!state.device_filter_ended());
}

#[test]
fn a_device_that_goes_ends_the_filter_of_its_books_and_groups_the_series_again() {
    let mut state = only_books_on_the_reader();
    assert!(state.sync.set_devices(Vec::new()));
    assert!(!state.sync.only_on_device);
    assert!(state.device_filter_ended());

    let mut state = only_books_on_the_reader();
    state.appearance.group_series = false;
    assert!(state.sync.set_devices(Vec::new()));
    assert!(!state.device_filter_ended(), "the rows stay the same");
}

#[test]
fn a_book_tile_of_the_last_add_is_new() {
    let mut state = ViewState::default();
    assert!(!state.row_is_new(&row(7)));
    state.show_added(
        vec![BookId(7), BookId(8)],
        "Added 2 books to Home library.".into(),
    );
    assert!(state.row_is_new(&row(7)));
    assert!(state.row_is_new(&row(8)));
    assert!(!state.row_is_new(&row(9)));
    state.notices.info("Copied.");
    assert!(!state.row_is_new(&row(7)));
}

#[test]
fn a_switch_of_the_library_ends_the_added_view() {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("home".into()));
    state.library.query.sort = SortKey::Title;
    state.library.query.descending = false;
    state.show_added(vec![BookId(7)], "Added 1 book to Home library.".into());
    state.select_library(LibraryId("home".into()));
    assert!(state.row_is_new(&row(7)));
    let _ = state.choose_library(LibraryId("work".into()));
    assert_eq!(state.just_added(), None);
    assert!(!state.row_is_new(&row(7)), "another book with the same ID");
    assert_eq!(state.library.query.sort, SortKey::Title);
    assert!(!state.library.query.descending);
}

#[test]
fn a_series_tile_is_new_if_one_of_its_books_came_with_the_last_add() {
    let mut state = ViewState::default();
    state.show_added(vec![BookId(8)], "Added 1 book to Home library.".into());
    assert!(state.row_is_new(&series_row(2, &[2, 8, 9])));
    assert!(!state.row_is_new(&series_row(8, &[2, 3])));
    assert!(!state.row_is_new(&series_row(4, &[])));
}

#[test]
fn the_sidebar_highlights_library_for_a_book_the_3d_library_and_a_series() {
    assert_eq!(Screen::Book.sidebar_place(), Screen::Library);
    assert_eq!(Screen::Library3d.sidebar_place(), Screen::Library);
    assert_eq!(Screen::Series.sidebar_place(), Screen::Library);
    for place in [
        Screen::Library,
        Screen::Notebook,
        Screen::Sync,
        Screen::Stats,
        Screen::Health,
        Screen::BookSources,
    ] {
        assert_eq!(place.sidebar_place(), place);
    }
}
