//! The story plays by itself (`docs/reading/stats.md`, "The story plays"): each card shows
//! for its time ([`card_time`]), a pause or a hold stops the clock, and the last card stays. The clock
//! of these tests is the time that the front end gives to [`StoryState::advance`].

use std::time::Duration;

use super::*;

fn summary() -> ReviewCard {
    ReviewCard::Summary {
        seconds: 3600,
        finished: 3,
        pages: 900,
        longest_streak: None,
        top_author: None,
        top_genre: None,
        covers: Vec::new(),
    }
}

/// A story of `cards` summary cards, with its cards. Its framing cards come first: Opening,
/// Rain on the window, Moments, and Closing ([`story_cards`]).
fn story(cards: usize) -> StoryState {
    let mut state = StatsState::default();
    let home = ryn_api::LibraryId("home".into());
    let request = state.begin_story(2026, Some(&home)).expect("a library");
    state.apply_story(
        YearReview {
            year: 2026,
            shelf: Vec::new(),
            authors: None,
            cards: vec![summary(); cards],
        },
        &request,
    );
    state.story.expect("the story opened")
}

const SECOND: Duration = Duration::from_secs(1);

/// The index of the first summary card of `story`.
fn first_summary(story: &StoryState) -> usize {
    story
        .cards()
        .iter()
        .position(|c| matches!(c, StoryCard::Review(ReviewCard::Summary { .. })))
        .expect("a summary card")
}

#[test]
fn a_framing_card_turns_after_six_seconds_and_a_card_of_figures_after_ten() {
    let mut story = story(3);
    assert!(story.play.playing, "a story plays when it opens");
    assert_eq!(story.card(), Some(StoryCard::Framing(Framing::Opening)));

    assert!(!story.advance(5 * SECOND));
    assert_eq!(story.index, 0, "the framing card shows for 6 seconds");
    assert!(story.advance(SECOND));
    assert_eq!(story.index, 1, "after 6 seconds, the next card shows");

    story.index = first_summary(&story);
    story.play.shown = Duration::ZERO;
    assert!(!story.advance(9 * SECOND));
    assert!(
        story.advance(SECOND),
        "a card of figures shows for 10 seconds"
    );
    assert_eq!(
        story.play.shown,
        Duration::ZERO,
        "the new card starts its time"
    );
}

#[test]
fn the_card_of_the_shelf_turns_after_the_time_of_its_shelf() {
    let mut state = StatsState::default();
    let home = ryn_api::LibraryId("home".into());
    let request = state.begin_story(2026, Some(&home)).expect("a library");
    let book = ryn_api::ReviewBook {
        library: home.clone(),
        book: ryn_api::BookId(1),
        title: "Piranesi".into(),
        authors: Vec::new(),
        cover: None,
        finished: None,
    };
    state.apply_story(
        YearReview {
            year: 2026,
            shelf: vec![ryn_api::ShelfMonth {
                month: 4,
                books: vec![book.clone(), book],
                more: 0,
            }],
            authors: None,
            cards: vec![summary()],
        },
        &request,
    );
    let mut story = state.story.expect("the story opened");
    story.index = story
        .cards()
        .iter()
        .position(|c| matches!(c, StoryCard::Shelf(_)))
        .expect("the shelf");
    // 2 covers: 4 s of breath, 3.2 s of glide, 0.8 s of fade, and 6 s of last words.
    assert_eq!(story.card_time(), Duration::from_millis(14_000));
    let shelf = story.index;
    assert!(!story.advance(Duration::from_millis(13_999)));
    assert_eq!(story.index, shelf);
    assert!(story.advance(Duration::from_millis(1)));
}

#[test]
fn a_paused_story_does_not_move() {
    let mut story = story(3);
    story.advance(4 * SECOND);
    story.toggle_play();
    assert!(!story.play.playing);

    assert!(!story.advance(30 * SECOND));
    assert_eq!(story.index, 0, "a paused story stays on its card");
    assert_eq!(
        story.play.shown,
        4 * SECOND,
        "the bar stays where the pause stopped it"
    );

    story.toggle_play();
    story.advance(6 * SECOND);
    assert_eq!(story.index, 1, "play goes on from the place of the pause");
}

#[test]
fn a_held_story_does_not_move_and_a_short_press_turns_the_card() {
    let mut story = story(3);
    story.hold();
    assert!(!story.advance(30 * SECOND));
    assert_eq!(
        story.index, 0,
        "the story does not move while the user holds the card"
    );

    assert!(
        !story.release(Duration::from_millis(800)),
        "a long press only holds: the card stays"
    );
    assert_eq!(story.index, 0);
    assert!(!story.play.held);

    story.hold();
    assert!(
        story.release(Duration::from_millis(120)),
        "a short press is a click"
    );
}

#[test]
fn on_the_last_card_the_story_does_not_move_by_itself() {
    let mut story = story(2);
    let last = story.count() - 1;
    story.index = last - 1;
    story.advance(10 * SECOND);
    assert!(story.is_last());
    assert!(!story.runs(), "the clock stops on the last card");
    assert!(!story.advance(60 * SECOND));
    assert_eq!(story.index, last);
    assert_eq!(
        story.fill(last),
        1.0,
        "the segment of the last card is full"
    );
}

#[test]
fn a_key_or_a_click_starts_the_ten_seconds_of_the_new_card() {
    let mut story = story(3);
    story.advance(7 * SECOND);
    story.forward();
    assert_eq!(story.play.shown, Duration::ZERO);
    story.advance(7 * SECOND);
    story.back();
    assert_eq!(story.play.shown, Duration::ZERO);
}

#[test]
fn the_bar_fills_the_segment_of_the_card() {
    let mut story = story(3);
    story.forward();
    story.advance(3 * SECOND);
    assert_eq!(story.fill(0), 1.0, "the segments before the card are full");
    assert_eq!(
        story.fill(1),
        0.5,
        "the segment of the framing card fills in 6 s"
    );
    assert_eq!(story.fill(2), 0.0, "the segments after the card are empty");
}

#[test]
fn the_story_waits_for_its_cards() {
    let mut state = StatsState::default();
    let _ = state.begin_story(2026, Some(&ryn_api::LibraryId("home".into())));
    let story = state.story.as_mut().expect("the story opened");
    assert!(!story.runs());
    assert!(!story.advance(30 * SECOND));
    assert_eq!(story.music(false), Music::Paused);
}

#[test]
fn the_music_plays_with_the_story_and_goes_on_on_the_last_card() {
    let mut story = story(2);
    assert_eq!(story.music(false), Music::Plays);
    assert_eq!(story.music(true), Music::Paused, "muted");
    story.hold();
    assert_eq!(story.music(false), Music::Paused, "held");
    story.release(SECOND);
    story.toggle_play();
    assert_eq!(story.music(false), Music::Paused, "paused");
    story.toggle_play();
    story.index = story.count() - 1;
    assert!(story.is_last() && !story.runs(), "the story stops");
    // The owner, 2026-12-06: the music keeps playing on the last card.
    assert_eq!(story.music(false), Music::Plays, "the last card");
    assert_eq!(story.music(true), Music::Paused, "muted on the last card");
    story.hold();
    assert_eq!(story.music(false), Music::Paused, "held on the last card");
}
