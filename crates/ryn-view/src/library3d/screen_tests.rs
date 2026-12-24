use super::*;
use ryn_api::Genre;
use ryn_library3d::search::{Field, Match, Rank};

fn screen() -> Library3dScreen {
    Library3dScreen::new(LibraryId("a".into()), Level::Admin, 3)
}

fn results(count: usize) -> Results {
    Results {
        matches: (0..count).map(a_match).collect(),
        total: count,
    }
}

fn a_match(i: usize) -> Match {
    Match {
        position: 10 + i,
        book: i,
        genre: Genre::LiteraryFiction,
        field: Field::Title,
        rank: Rank::Start,
        range: 0..1,
    }
}

#[test]
fn a_new_screen_has_no_cards_and_no_search() {
    let s = screen();
    assert_eq!(s.count, 3);
    assert_eq!(s.tier, None);
    assert_eq!(s.card(), None);
    assert!(!s.search_open);
    assert_eq!(s.panel_slot, None);
}

#[test]
fn the_books_of_a_visit_give_the_tier_the_count_and_the_controls_card() {
    let mut s = screen();
    let settings = Library3dSettings::default();
    s.apply_loaded(22, Tier::Nook, None, settings.clone(), false);
    assert_eq!(s.tier, Some(Tier::Nook));
    assert_eq!(s.count, 22);
    assert_eq!(s.card(), Some(&Card::Controls));
    assert_eq!(s.settings, settings);
}

#[test]
fn a_visit_that_fails_names_the_smallest_tier() {
    let mut s = screen();
    s.apply_load_failed();
    assert_eq!(s.tier, Some(Tier::Nook));
}

#[test]
fn a_new_screen_shows_the_opening_and_has_not_failed() {
    let s = screen();
    assert_eq!(s.failed, None);
    assert!(s.shows_opening(false));
    assert!(!s.shows_opening(true));
}

#[test]
fn an_error_of_the_renderer_gives_the_state_failed_without_the_opening() {
    let mut s = screen();
    s.apply_loaded(22, Tier::Nook, None, Library3dSettings::default(), false);
    s.open_search();
    s.panel_slot = Some(2);
    s.walk_to(2);
    assert!(s.apply_renderer_error());
    assert_eq!(s.failed, Some(Failure::Renderer));
    assert!(!s.shows_opening(false));
    assert_eq!(s.card(), None);
    assert!(!s.search_open);
    assert_eq!(s.panel_slot, None);
    assert_eq!(s.cursor, None);
    assert!(!s.keyboard);
    assert!(!s.apply_renderer_error());
    assert_eq!(s.failed, Some(Failure::Renderer));
}

#[test]
fn a_visit_whose_books_do_not_load_gives_the_state_failed() {
    let mut s = screen();
    s.apply_load_failed();
    assert_eq!(s.failed, Some(Failure::Load));
    assert!(!s.shows_opening(false));
    assert!(!s.apply_renderer_error());
    assert_eq!(s.failed, Some(Failure::Load));
}

#[test]
fn the_button_of_the_state_failed_opens_the_grid_of_the_library() {
    let mut state = ViewState::default();
    state.go(crate::state::Screen::Library3d);
    let mut s = screen();
    s.apply_renderer_error();
    assert!(state.leave_library_3d());
    assert_eq!(state.screen, crate::state::Screen::Library);
    assert_eq!(state.library.layout, crate::state::Layout::Grid);
}

#[test]
fn the_state_failed_words_its_reason_and_its_button() {
    assert_eq!(state::failed_title(), "The 3D library could not open");
    assert_eq!(
        state::failed_text(Failure::Renderer),
        "The graphics of this computer could not draw it. Your books are all in the library."
    );
    assert_eq!(
        state::failed_text(Failure::Load),
        "The books of this library could not be loaded. Your books are all in the library."
    );
    assert_eq!(state::failed_back(), "Back to the library");
}

#[test]
fn closing_the_controls_for_the_first_time_saves_the_settings() {
    let mut s = screen();
    s.apply_loaded(3, Tier::Nook, None, Library3dSettings::default(), false);
    assert_eq!(s.cards, vec![Card::Controls]);
    assert_eq!(
        s.close_card(),
        Some(CardClosed {
            save_settings: true
        })
    );
    assert!(s.settings.controls_shown);
    assert!(s.cards.is_empty());
}

#[test]
fn closing_the_controls_before_the_load_ends_saves_and_shares_nothing() {
    let mut s = screen();
    s.show_controls();
    assert_eq!(
        s.close_card(),
        Some(CardClosed {
            save_settings: false
        })
    );
    assert_eq!(s.settings_to_share(), None);
}

#[test]
fn closing_a_card_that_is_not_new_saves_nothing() {
    let mut s = screen();
    let settings = Library3dSettings {
        controls_shown: true,
        ..Library3dSettings::default()
    };
    s.apply_loaded(3, Tier::Nook, None, settings, false);
    s.cards = vec![Card::Controls, Card::Controls];
    assert_eq!(
        s.close_card(),
        Some(CardClosed {
            save_settings: false
        })
    );
    assert_eq!(s.cards.len(), 1);
}

#[test]
fn closing_with_no_card_does_nothing() {
    let mut s = screen();
    assert_eq!(s.close_card(), None);
}

#[test]
fn the_controls_come_first_and_only_once() {
    let mut s = screen();
    let tier = Card::Tier {
        count: "3 books".into(),
        message: "Bigger".into(),
    };
    s.cards = vec![tier.clone(), Card::Controls];
    s.show_controls();
    assert_eq!(s.cards, vec![Card::Controls, tier.clone()]);
    s.show_controls();
    assert_eq!(s.cards, vec![Card::Controls, tier]);
}

#[test]
fn open_search_has_no_matches() {
    let mut s = screen();
    s.search_results = results(2);
    s.search_index = 1;
    s.open_search();
    assert!(s.search_open);
    assert_eq!(s.search_results, Results::default());
    assert_eq!(s.search_index, 0);
}

#[test]
fn a_new_search_starts_at_the_first_match() {
    let mut s = screen();
    s.search_index = 1;
    s.apply_search(results(3));
    assert_eq!(s.search_index, 0);
    assert_eq!(s.search_results.total, 3);
}

#[test]
fn the_current_match_stays_inside_the_matches() {
    let mut s = screen();
    assert!(!s.move_search(1));
    s.search_results = results(2);
    assert!(s.move_search(5));
    assert_eq!(s.search_index, 1);
    assert!(s.move_search(-5));
    assert_eq!(s.search_index, 0);
}

#[test]
fn going_to_a_match_closes_the_search_and_gives_its_slot() {
    let mut s = screen();
    s.search_open = true;
    s.search_results = results(3);
    s.search_index = 1;
    assert_eq!(s.go_to_match(None), Some(11));
    assert!(!s.search_open);
    s.search_open = true;
    assert_eq!(s.go_to_match(Some(2)), Some(12));
    assert!(!s.search_open);
}

#[test]
fn going_to_a_match_that_is_not_there_keeps_the_search_open() {
    let mut s = screen();
    s.search_open = true;
    assert_eq!(s.go_to_match(Some(4)), None);
    assert!(s.search_open);
}

#[test]
fn a_cover_is_asked_once_in_a_visit() {
    let mut s = screen();
    assert!(s.wants_cover(0, true));
    assert!(!s.wants_cover(0, false));
    s.begin_cover(0);
    assert!(!s.wants_cover(0, true));
    s.apply_cover(0, true);
    assert!(s.wants_cover(0, true));
    s.begin_cover(0);
    s.apply_cover(0, false);
    assert!(!s.wants_cover(0, true));
}

#[test]
fn a_reader_is_not_prepared_without_a_library() {
    let state = ViewState::default();
    assert_eq!(
        state.prepare_reader_request(BookId(1), false),
        PrepareStart::NoLibrary
    );
}

#[test]
fn a_prepared_reader_opens_privately_when_it_was_asked_to() {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("a".into()));
    assert_eq!(
        state.prepare_reader_request(BookId(7), true),
        PrepareStart::Open(PrepareRequest {
            library: LibraryId("a".into()),
            book: BookId(7),
            private: true,
        })
    );
}

fn request(book: u64) -> PrepareRequest {
    PrepareRequest {
        library: LibraryId("a".into()),
        book: BookId(book),
        private: false,
    }
}

#[test]
fn the_reply_of_a_prepared_reader_counts_only_for_the_book_that_waits() {
    let r = request(7);
    assert_eq!(
        r.reply_step(Some((BookId(7), false)), true),
        PrepareReply::Make { show: false }
    );
    assert_eq!(
        r.reply_step(Some((BookId(7), true)), true),
        PrepareReply::Make { show: true }
    );
    assert_eq!(r.reply_step(None, true), PrepareReply::Release);
    assert_eq!(
        r.reply_step(Some((BookId(8), true)), true),
        PrepareReply::Release
    );
    assert_eq!(
        r.reply_step(Some((BookId(7), true)), false),
        PrepareReply::Failed { open: true }
    );
    assert_eq!(
        r.reply_step(Some((BookId(7), false)), false),
        PrepareReply::Failed { open: false }
    );
    assert_eq!(
        r.reply_step(Some((BookId(8), true)), false),
        PrepareReply::Ignore
    );
}

#[test]
fn the_end_of_a_read_shows_the_prepared_reader_or_opens_the_book() {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("a".into()));
    assert_eq!(
        state.read_ends_3d(BookId(7), Some(BookId(7))),
        ReadEnd::ShowPrepared
    );
    assert_eq!(state.book.selected, Some(BookId(7)));
    assert_eq!(
        state.read_ends_3d(BookId(8), Some(BookId(7))),
        ReadEnd::OpenReader { back: false }
    );
    assert_eq!(state.book.selected, Some(BookId(8)));
    state.server.connection = ryn_api::Connection {
        target: ryn_api::Target::AnotherMac {
            address: "host:1".into(),
        },
        state: ryn_api::LinkState::Unreachable,
        ..ryn_api::Connection::this_mac("Other")
    };
    assert_eq!(
        state.read_ends_3d(BookId(8), None),
        ReadEnd::OpenReader { back: true }
    );
    state.library.offline.insert(BookId(8));
    assert_eq!(
        state.read_ends_3d(BookId(8), None),
        ReadEnd::OpenReader { back: false }
    );
}

#[test]
fn the_saved_position_comes_back_only_in_the_same_tier() {
    let pose = Pose {
        yaw: 1.5,
        ..Pose::default()
    };
    assert_eq!(
        restored_pose(Some((Tier::Home, pose)), Tier::Home),
        Some(pose)
    );
    assert_eq!(restored_pose(Some((Tier::Home, pose)), Tier::Gallery), None);
    assert_eq!(restored_pose(None, Tier::Home), None);
}

#[test]
fn the_same_words_twice_are_said_again() {
    let mut s = screen();
    assert_eq!(s.spoken_label(), "");
    s.say("Room 3".into());
    assert_eq!(s.spoken_label(), "Room 3");
    s.say("Room 3".into());
    assert_ne!(s.spoken_label(), "Room 3");
    assert_eq!(s.spoken_label().trim(), "Room 3");
    s.say("Room 3".into());
    assert_eq!(s.spoken_label(), "Room 3");
}

#[test]
fn the_keys_hold_a_book_until_the_user_walks_or_looks() {
    let mut s = screen();
    assert!(!s.keyboard);
    s.walk_to(7);
    assert_eq!((s.cursor, s.keyboard), (Some(7), true));
    s.free_walk();
    assert_eq!((s.cursor, s.keyboard), (None, false));
}

#[test]
fn a_space_chosen_during_the_load_stays_with_the_spaces_of_the_visit() {
    let mut s = screen();
    let library = s.library_id.clone();
    let state = |chosen: Option<Tier>, shown: Option<Tier>| ryn_api::Library3dState {
        chosen: chosen.map(|t| t.id().to_owned()),
        automatic: shown.map(|t| t.id().to_owned()),
        shown: shown.map(|t| t.id().to_owned()),
    };
    let with = |state| {
        let mut settings = Library3dSettings::default();
        settings.set_library(&library, state);
        settings
    };
    s.take_settings(with(state(Some(Tier::Hall), None)));
    let read = with(state(None, Some(Tier::Nook)));
    s.apply_loaded(3, Tier::Nook, None, read, false);
    assert_eq!(s.settings, with(state(Some(Tier::Hall), Some(Tier::Nook))));
}

#[test]
fn the_greeting_describes_the_question_of_the_materials_and_not_the_card_under_it() {
    let mut s = screen();
    s.apply_loaded(3, Tier::Nook, None, Library3dSettings::default(), false);
    s.apply_materials(&ryn_api::Library3dMaterials {
        missing: 40_000_000,
        ..Default::default()
    });
    let greeting = s.greeting().expect("the tier is known");
    assert!(
        greeting.contains("Download the wood, the plaster, and the furniture of your library?"),
        "{greeting}"
    );
    assert!(!greeting.contains("card"), "{greeting}");
    s.decline_materials();
    assert_eq!(
        s.greeting(),
        Some(state::entered_with_card(Tier::Nook, 3)),
        "the card shows after the answer"
    );
}
