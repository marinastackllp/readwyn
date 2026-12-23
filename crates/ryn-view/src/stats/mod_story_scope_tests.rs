use super::*;

fn review(finished: u32, seconds: u64) -> YearReview {
    YearReview {
        year: 2025,
        shelf: Vec::new(),
        authors: None,
        cards: vec![ReviewCard::Summary {
            seconds,
            finished,
            pages: u64::from(finished) * 300,
            longest_streak: None,
            top_author: None,
            top_genre: None,
            covers: Vec::new(),
        }],
    }
}

#[test]
fn the_story_of_one_library_does_not_take_the_cards_of_another() {
    let mut state = StatsState::default();
    let home = ryn_api::LibraryId("home".into());
    let kids = ryn_api::LibraryId("kids".into());

    let home_asked = state.begin_story(2025, Some(&home)).expect("a library");

    state.story = None;
    let _ = state.begin_story(2025, Some(&kids));

    let home_cards = review(40, 400 * 3600);
    state.apply_story(home_cards.clone(), &home_asked);

    let shown = state.story.as_ref().and_then(|s| s.review.clone());
    assert_ne!(
        shown,
        Some(home_cards),
        "the story of 2025 of \"kids\" shows the cards of the story of 2025 of \"home\", which \
         the user closed: the reply of the other library is not stale"
    );
}

#[test]
fn all_libraries_open_the_story_of_the_current_library() {
    let mut state = StatsState::default();
    assert!(state.choose_scope(true));
    let home = ryn_api::LibraryId("home".into());
    let asked = state.begin_story(2025, Some(&home)).expect("a library");
    assert_eq!(asked.query.scope, StatsScope::Library(home.clone()));
    let query = state.query(Some(&home)).expect("a scope");
    assert_eq!(query.scope, StatsScope::All);
    assert_eq!(query.years_of, Some(home.clone()));
    assert!(state.choose_scope(false));
    assert_eq!(state.query(Some(&home)).expect("a scope").years_of, None);
}

#[test]
fn no_story_opens_without_a_current_library() {
    let mut state = StatsState::default();
    assert_eq!(state.begin_story(2025, None), None);
    assert_eq!(state.story, None);
}
