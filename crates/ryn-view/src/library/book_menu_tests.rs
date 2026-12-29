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
        guest_sees: None,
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
    assert_eq!(state.selection.len(), 3);
    assert_eq!(state.book.picked, None);
    assert_eq!(state.book_menu_of(BookId(7)), BookMenuOf::Book(BookId(7)));
    assert_eq!(state.selection.len(), 1);
    assert!(state.selection.contains(BookId(7)));
}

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
                tab_books: None,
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
fn the_menu_has_the_items_and_the_rules_of_the_board() {
    let state = library();
    let reading = detail(1, true, Some(22.0));
    assert_eq!(
        state.book_menu_items(&reading),
        [
            vec![
                BookMenuItem::Open,
                BookMenuItem::Primary(PrimaryAction::ContinueReading),
            ],
            more(vec![
                MoreAction::ReadPrivately,
                MoreAction::Listen,
                MoreAction::Rule,
                MoreAction::Status,
                MoreAction::Shelves,
                MoreAction::Rating,
                MoreAction::SetProgress,
                MoreAction::Highlights,
                MoreAction::Rule,
                MoreAction::EditDetails,
                MoreAction::FetchMetadata,
                MoreAction::CountWords,
                MoreAction::Split,
                MoreAction::MergeWithOthers,
                MoreAction::CreateAudiobook,
                MoreAction::Rule,
                MoreAction::ShowInFinder,
                MoreAction::OpenFile,
                MoreAction::Rule,
                MoreAction::Remove,
            ]),
        ]
        .concat()
    );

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
fn a_book_without_an_epub_has_no_second_open_and_no_item_that_needs_the_text() {
    let items = library().book_menu_items(&detail(1, false, None));
    assert_eq!(
        items,
        [
            vec![BookMenuItem::Open],
            more(vec![
                MoreAction::Rule,
                MoreAction::Status,
                MoreAction::Shelves,
                MoreAction::Rating,
                MoreAction::SetProgress,
                MoreAction::Highlights,
                MoreAction::Rule,
                MoreAction::EditDetails,
                MoreAction::FetchMetadata,
                MoreAction::CountWords,
                MoreAction::Rule,
                MoreAction::ShowInFinder,
                MoreAction::OpenFile,
                MoreAction::Rule,
                MoreAction::Remove,
            ]),
        ]
        .concat()
    );
}

#[test]
fn read_privately_takes_only_a_book_that_the_reader_opens() {
    let mut state = library();
    state.library.rows[1] = detail(2, false, None).row;
    for (book, taken) in [(1, Some(BookId(1))), (2, None)] {
        state.selection.clear();
        state.selection.toggle(BookId(book));
        assert_eq!(state.read_privately_book(None), taken, "book {book}");
    }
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
    state.book.selected = Some(BookId(1));
    state.book.detail = Some(detail(1, true, None));
    assert!(!state.acts_on_book());
    assert!(state.edit_target().is_none());
    assert!(!state.can_read_privately());

    state.book_menu_of(BookId(1));
    assert!(state.acts_on_book());
    assert!(state.can_read_privately());
    assert!(matches!(
        state.edit_target(),
        Some(crate::edit::EditTarget::One(_))
    ));
    state.selection.toggle(BookId(2));
    assert!(!state.acts_on_book());
    assert!(matches!(
        state.edit_target(),
        Some(crate::edit::EditTarget::Many)
    ));
    state.selection.clear();
    assert!(!state.acts_on_book());
    state.book_menu_of(BookId(1));
    state.go(Screen::Stats);
    state.go(Screen::Library);
    assert!(!state.acts_on_book());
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
