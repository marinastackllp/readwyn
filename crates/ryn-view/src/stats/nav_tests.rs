use super::*;
use crate::stats::StoryState;
use ryn_api::{FacetKind, ReadingStatus};

fn guest(state: &mut ViewState) {
    state.server.connection.target = ryn_api::Target::AnotherMac {
        address: "192.168.1.20:7313".into(),
    };
    state.server.connection.state = ryn_api::LinkState::Connected;
    state.server.connection.level = Some(ryn_api::Level::Guest);
}

fn story() -> StoryState {
    StoryState {
        year: 2026,
        review: None,
        index: 0,
        seq: 0,
        play: crate::stats::StoryPlay::default(),
    }
}

#[test]
fn stats_count_again_only_on_their_screen() {
    let mut state = ViewState::default();
    assert_eq!(state.stats_reload(), StatsReload::default());
    state.screen = Screen::Stats;
    state.stats.story = Some(story());
    assert_eq!(
        state.stats_reload(),
        StatsReload {
            close_story: false,
            leave: false,
            load: true,
        }
    );
}

#[test]
fn a_guest_mac_closes_the_story_and_leaves_stats() {
    let mut state = ViewState::default();
    guest(&mut state);
    assert_eq!(state.stats_reload(), StatsReload::default());
    state.stats.story = Some(story());
    assert_eq!(
        state.stats_reload(),
        StatsReload {
            close_story: true,
            leave: false,
            load: false,
        }
    );
    state.screen = Screen::Stats;
    assert_eq!(
        state.stats_reload(),
        StatsReload {
            close_story: true,
            leave: true,
            load: false,
        }
    );
}

#[test]
fn a_finished_book_of_another_library_selects_that_library_first() {
    let mut state = ViewState::default();
    let main = LibraryId("main".into());
    let other = LibraryId("other".into());
    assert_eq!(state.stats_book_library(main.clone()), Some(main.clone()));
    state.library.current = Some(main.clone());
    assert_eq!(state.stats_book_library(main), None);
    assert_eq!(state.stats_book_library(other.clone()), Some(other));
}

#[test]
fn all_finished_shows_the_library_with_only_the_books_read() {
    let mut state = ViewState::default();
    state.library.toggle_facet(FacetKind::Author, "Ann Leckie");
    state.screen = Screen::Stats;
    state.library_with_status(StatusFilter::Is(ReadingStatus::Read));
    assert_eq!(
        state.library.query.filter,
        Filter {
            status: Some(StatusFilter::Is(ReadingStatus::Read)),
            ..Filter::default()
        }
    );
    assert_eq!(state.screen, Screen::Library);
}

#[test]
fn all_finished_shows_also_the_books_that_are_not_on_the_device() {
    let mut state = ViewState::default();
    state.sync.only_on_device = true;
    state.screen = Screen::Stats;
    assert!(!state.row_visible(BookId(1)), "precondition");
    state.library_with_status(StatusFilter::Is(ReadingStatus::Read));
    assert!(state.row_visible(BookId(1)));
    assert!(!state.sync.only_on_device);
}

#[test]
fn the_scope_of_stats_shows_only_with_two_libraries() {
    let mut state = ViewState::default();
    let library = |id: &str| ryn_api::LibraryInfo {
        id: LibraryId(id.into()),
        name: id.into(),
        data_folder: std::path::PathBuf::from(id),
    };
    assert!(!state.stats_scope_shows());
    state.library.libraries.push(library("home"));
    assert!(!state.stats_scope_shows());
    state.library.libraries.push(library("work"));
    assert!(state.stats_scope_shows());
}

#[test]
fn a_book_of_books_finished_goes_back_to_stats_and_its_tile() {
    let mut state = ViewState::default();
    state.go(Screen::Stats);
    state.open_book_from_stats(BookId(11), 2);
    assert_eq!(state.screen, Screen::Book);
    assert_eq!(state.back_target(), Screen::Stats);
    state.go(state.back_target());
    assert_eq!(state.screen, Screen::Stats);
    assert_eq!(state.stats.back_tile, Some(2));
    assert_eq!(state.back_target(), Screen::Library);
    state.stats.back_tile = None;
    state.open_book(BookId(12));
    assert_eq!(state.back_target(), Screen::Library);
}

#[test]
fn the_way_back_to_stats_ends_when_the_book_screen_goes_elsewhere() {
    let mut state = ViewState::default();
    state.open_book_from_stats(BookId(11), 1);
    state.go(Screen::Library);
    assert_eq!(state.stats.back_tile, None);
    state.open_book(BookId(11));
    assert_eq!(state.back_target(), Screen::Library);
    state.open_book_from_stats(BookId(11), 1);
    state.open_book(BookId(12));
    assert_eq!(state.back_target(), Screen::Library);
    state.open_book_from_stats(BookId(11), 1);
    guest(&mut state);
    assert_eq!(state.back_target(), Screen::Library);
}
