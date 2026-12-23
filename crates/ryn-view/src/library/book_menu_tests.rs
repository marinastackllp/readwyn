use std::collections::BTreeMap;

use ryn_api::{
    BookDetail, BookRow, Connection, Format, Level, LibraryId, LinkState, Target, Timestamp,
};

use super::*;
use crate::library::actions::RefreshReply;
use crate::state::Screen;

fn detail(id: u64, readable: bool, percent: Option<f32>) -> BookDetail {
    BookDetail {
        row: BookRow {
            id: BookId(id),
            title: "Middlemarch".into(),
            authors: vec!["George Eliot".into()],
            series: None,
            status: None,
            shelves: vec![],
            rating: None,
            percent_read: percent,
            last_read: None,
            date_added: Timestamp(0),
            languages: vec![],
            formats: vec![if readable { Format::Epub } else { Format::Pdf }],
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
    }
}

fn another_mac(state: &mut ViewState, level: Level, link: LinkState) {
    state.server.connection = Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        state: link,
        level: Some(level),
        ..Connection::this_mac("Sid's iMac")
    };
}

/// The library "a" with seven books on the library screen.
fn library() -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("a".into()));
    state.library.rows = (1..=7).map(|id| detail(id, true, None).row).collect();
    state.screen = Screen::Library;
    state
}

fn more(actions: Vec<MoreAction>) -> Vec<BookMenuItem> {
    actions.into_iter().map(BookMenuItem::More).collect()
}

#[test]
fn a_right_click_selects_only_that_book_and_opens_its_menu_on_the_library() {
    let mut state = library();
    state.selection.toggle(BookId(2));
    assert_eq!(state.book_menu_of(BookId(5)), BookMenuOf::Book(BookId(5)));
    assert_eq!(state.selection.len(), 1);
    assert!(state.selection.contains(BookId(5)));
    assert_eq!(state.selection_bar_count(), None);
    // The library stays: the menu opens over it.
    assert_eq!(state.screen, Screen::Library);
    assert_eq!(state.book.selected, Some(BookId(5)));
    assert_eq!(state.book_target().map(|t| t.book), Some(BookId(5)));
}

#[test]
fn a_right_click_on_a_book_of_a_selection_opens_the_menu_of_the_selection_bar() {
    let mut state = library();
    for book in [2, 3, 4] {
        state.selection.toggle(BookId(book));
    }
    assert_eq!(state.book_menu_of(BookId(3)), BookMenuOf::Selection);
    // The selection stays as it is, and no book is picked.
    assert_eq!(state.selection.len(), 3);
    assert_eq!(state.book.picked, None);
    // A book outside the selection: only that book.
    assert_eq!(state.book_menu_of(BookId(7)), BookMenuOf::Book(BookId(7)));
    assert_eq!(state.selection.len(), 1);
    assert!(state.selection.contains(BookId(7)));
}

/// "Available offline" hides one of two selected books: the list and the selection bar count
/// one selected book.
#[test]
fn a_right_click_opens_the_menu_of_the_one_selected_book_that_shows() {
    let mut state = library();
    state.selection.toggle(BookId(2));
    state.selection.toggle(BookId(3));
    state.library.extras.only_offline = true;
    state.library.offline.insert(BookId(2));
    assert_eq!(state.selection_bar_count(), None);
    assert_eq!(state.book_menu_of(BookId(2)), BookMenuOf::Book(BookId(2)));
    assert!(state.acts_on_book());
}

/// The same with the picked book: ⌘E edits the one selected book that shows.
#[test]
fn cmd_e_edits_the_picked_book_while_the_other_selected_books_are_hidden() {
    let mut state = library();
    state.book_menu_of(BookId(2));
    state.book.detail = Some(detail(2, true, None));
    state.selection.toggle(BookId(3));
    assert_eq!(state.edit_target(), Some(crate::edit::EditTarget::Many));
    state.library.extras.only_offline = true;
    state.library.offline.insert(BookId(2));
    assert!(matches!(
        state.edit_target(),
        Some(crate::edit::EditTarget::One(_))
    ));
}

#[test]
fn a_book_of_a_series_page_opens_its_menu_without_a_selection() {
    let mut state = library();
    state.screen = Screen::Series;
    assert_eq!(state.book_menu_of(BookId(4)), BookMenuOf::Book(BookId(4)));
    assert!(state.selection.is_empty());
    assert_eq!(state.screen, Screen::Series);
    assert!(state.acts_on_book());
}

#[test]
fn a_book_that_is_away_opens_no_menu() {
    let mut state = library();
    another_mac(&mut state, Level::Admin, LinkState::Unreachable);
    assert_eq!(state.book_menu_of(BookId(4)), BookMenuOf::Away);
    assert_eq!(state.book.selected, None);
    assert!(state.selection.is_empty());
    state.library.offline.insert(BookId(4));
    assert_eq!(state.book_menu_of(BookId(4)), BookMenuOf::Book(BookId(4)));
}

/// A new shelf can take the book out of the list, and the page of a series shows books that
/// the filters of the list leave out: the menu of a right click keeps its book.
#[test]
fn a_list_without_the_book_of_the_menu_keeps_the_book_and_its_details() {
    for screen in [Screen::Library, Screen::Series] {
        let mut state = library();
        state.screen = screen;
        state.book_menu_of(BookId(4));
        state.book.detail = Some(detail(4, true, None));
        let request = state.refresh_request().expect("a library shows");
        let next = state.apply_refresh(
            RefreshReply {
                rows: vec![detail(1, true, None).row],
                facets: Default::default(),
                query_facets: Default::default(),
                notebook_counts: None,
                offline: Vec::new(),
            },
            request.generation,
        );
        assert_eq!(state.book.selected, Some(BookId(4)), "{screen:?}");
        assert_eq!(state.book.picked, Some(BookId(4)), "{screen:?}");
        let kept = state.book.detail.as_ref().map(|d| d.row.id);
        assert_eq!(kept, Some(BookId(4)), "{screen:?}");
        // The check boxes of its shelves show the new shelves.
        assert_eq!(next.load_detail, Some(BookId(4)), "{screen:?}");
    }
}

#[test]
fn the_details_of_another_book_go_when_a_book_is_picked() {
    let mut state = library();
    state.book.selected = Some(BookId(1));
    state.book.detail = Some(detail(1, true, None));
    state.book_menu_of(BookId(1));
    assert!(
        state.book.detail.is_some(),
        "the same book keeps its details"
    );
    state.book_menu_of(BookId(2));
    assert!(state.book.detail.is_none());
}

#[test]
fn the_menu_starts_with_open_and_the_main_action_then_the_items_of_the_more_menu() {
    let state = library();
    let reading = detail(1, true, Some(22.0));
    let mut expected = vec![
        BookMenuItem::Open,
        BookMenuItem::Primary(PrimaryAction::ContinueReading),
    ];
    // "Read privately" comes first in the "…" menu: it joins the group of the reads.
    expected.extend(more(state.book_more_actions(&reading)));
    assert_eq!(state.book_menu_items(&reading), expected);
    assert_eq!(expected[2], BookMenuItem::More(MoreAction::ReadPrivately));

    let new = detail(1, true, None);
    assert_eq!(
        state.book_menu_items(&new)[1],
        BookMenuItem::Primary(PrimaryAction::Read)
    );
    let finished = detail(1, true, Some(100.0));
    assert_eq!(
        state.book_menu_items(&finished)[1],
        BookMenuItem::Primary(PrimaryAction::ReadAgain)
    );
}

#[test]
fn a_book_without_an_epub_has_no_second_open_and_a_rule_before_the_more_items() {
    let state = library();
    let pdf = detail(1, false, None);
    let items = state.book_menu_items(&pdf);
    let mut expected = vec![BookMenuItem::Open, BookMenuItem::More(MoreAction::Rule)];
    expected.extend(more(state.book_more_actions(&pdf)));
    assert_eq!(items, expected);
    // "Open in …" of the "…" items opens the file in another app, as the main button.
    assert!(items.contains(&BookMenuItem::More(MoreAction::OpenFile)));
}

#[test]
fn the_levels_hide_what_they_hide_in_the_more_menu() {
    let book = detail(1, true, Some(22.0));
    let mut read = library();
    another_mac(&mut read, Level::Reading, LinkState::Connected);
    let items = read.book_menu_items(&book);
    assert!(items.contains(&BookMenuItem::More(MoreAction::Shelves)));
    for admin in [
        MoreAction::EditDetails,
        MoreAction::FetchMetadata,
        MoreAction::Split,
        MoreAction::Remove,
    ] {
        assert!(!items.contains(&BookMenuItem::More(admin)), "{admin:?}");
    }
    // A Guest device has no "…" menu: "Open" and "Read privately" only.
    let mut guest = library();
    another_mac(&mut guest, Level::Guest, LinkState::Connected);
    assert_eq!(
        guest.book_menu_items(&book),
        [
            BookMenuItem::Open,
            BookMenuItem::Primary(PrimaryAction::ReadPrivately)
        ]
    );
}

#[test]
fn the_actions_act_on_the_picked_book_while_it_is_the_one_selected_book() {
    let mut state = library();
    // The book of the last page stays selected on the library: Cmd+E does not edit it.
    state.book.selected = Some(BookId(1));
    state.book.detail = Some(detail(1, true, None));
    assert!(!state.acts_on_book());
    assert!(state.edit_target().is_none());
    assert!(!state.can_read_privately());

    state.book_menu_of(BookId(1));
    assert!(state.acts_on_book());
    // ⌥⌘R and ⌘E act on the book of the menu, as its items do.
    assert!(state.can_read_privately());
    assert!(matches!(
        state.edit_target(),
        Some(crate::edit::EditTarget::One(_))
    ));
    // A Cmd+click of a second book: the selection bar edits both.
    state.selection.toggle(BookId(2));
    assert!(!state.acts_on_book());
    assert!(matches!(
        state.edit_target(),
        Some(crate::edit::EditTarget::Many)
    ));
    // Escape clears the selection: the picked book is no longer the target.
    state.selection.clear();
    assert!(!state.acts_on_book());
    // A move to another place ends the pick.
    state.book_menu_of(BookId(1));
    state.go(Screen::Stats);
    state.go(Screen::Library);
    assert!(!state.acts_on_book());
    // The book page acts on its book.
    state.open_book(BookId(1));
    assert!(state.acts_on_book());
}

#[test]
fn a_removal_from_the_page_of_a_series_stays_on_the_series() {
    let mut state = library();
    assert_eq!(state.screen_after_removal(), Screen::Library);
    state.screen = Screen::Series;
    assert_eq!(state.screen_after_removal(), Screen::Series);
    state.screen = Screen::Book;
    assert_eq!(state.screen_after_removal(), Screen::Library);
}
