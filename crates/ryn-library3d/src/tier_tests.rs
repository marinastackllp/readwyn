use super::*;

#[test]
fn a_visit_keeps_the_tier_and_a_chosen_tier_shows_if_it_is_larger() {
    let first = visit(150, &Library3dState::default());
    assert_eq!(first.tier, Tier::Nook);
    assert_eq!(first.change, None);
    let grown = visit(260, &first.stored);
    assert_eq!(grown.tier, Tier::Home);
    assert!(grown.change.is_some());
    assert_eq!(visit(262, &grown.stored).change, None);
    let kids = Library3dState {
        chosen: Some("home".into()),
        ..Library3dState::default()
    };
    assert_eq!(visit(58, &kids).tier, Tier::Home);
    assert_eq!(automatic_of(58, &kids), Tier::Nook);
    assert_eq!(chosen_larger(&kids, Tier::Nook), Some(Tier::Home));
    assert_eq!(chosen_larger(&kids, Tier::Gallery), None);
}

#[test]
fn the_number_of_books_chooses_the_tier() {
    for (count, tier) in [
        (0, Tier::Nook),
        (1, Tier::Nook),
        (22, Tier::Nook),
        (200, Tier::Nook),
        (201, Tier::Home),
        (600, Tier::Home),
        (1_200, Tier::Home),
        (1_201, Tier::Gallery),
        (3_000, Tier::Gallery),
        (5_000, Tier::Gallery),
        (5_001, Tier::Hall),
        (10_000, Tier::Hall),
        (60_000, Tier::Hall),
    ] {
        assert_eq!(Tier::for_count(count), tier, "{count}");
        assert_eq!(automatic_tier(count, None), tier, "{count}");
    }
}

#[test]
fn a_library_moves_up_as_soon_as_it_outgrows_its_tier() {
    assert_eq!(automatic_tier(200, Some(Tier::Nook)), Tier::Nook);
    assert_eq!(automatic_tier(201, Some(Tier::Nook)), Tier::Home);
    assert_eq!(automatic_tier(1_201, Some(Tier::Home)), Tier::Gallery);
    assert_eq!(automatic_tier(6_000, Some(Tier::Nook)), Tier::Hall);
}

#[test]
fn a_library_moves_down_only_with_ten_percent_fewer_books_than_the_lower_limit() {
    assert_eq!(automatic_tier(1_150, Some(Tier::Gallery)), Tier::Gallery);
    assert_eq!(automatic_tier(1_081, Some(Tier::Gallery)), Tier::Gallery);
    assert_eq!(automatic_tier(1_080, Some(Tier::Gallery)), Tier::Home);
    assert_eq!(automatic_tier(181, Some(Tier::Home)), Tier::Home);
    assert_eq!(automatic_tier(180, Some(Tier::Home)), Tier::Nook);
    assert_eq!(automatic_tier(4_501, Some(Tier::Hall)), Tier::Hall);
    assert_eq!(automatic_tier(4_500, Some(Tier::Hall)), Tier::Gallery);
    assert_eq!(automatic_tier(1_150, Some(Tier::Hall)), Tier::Gallery);
    assert_eq!(automatic_tier(100, Some(Tier::Hall)), Tier::Nook);
    let mut tier = Tier::for_count(1_201);
    for count in [1_200, 1_201, 1_199, 1_202, 1_150, 1_210] {
        tier = automatic_tier(count, Some(tier));
        assert_eq!(tier, Tier::Gallery, "{count}");
    }
}

#[test]
fn a_choice_can_only_be_larger_than_automatic() {
    let d = decide_tier(600, None, TierChoice::Chosen(Tier::Hall));
    assert_eq!(
        d.state,
        TierState {
            automatic: Tier::Home,
            shown: Tier::Hall
        }
    );
    let d = decide_tier(3_000, None, TierChoice::Chosen(Tier::Nook));
    assert_eq!(d.state.shown, Tier::Gallery);
    assert_eq!(
        tier_choices(Tier::Gallery).collect::<Vec<_>>(),
        [Tier::Gallery, Tier::Hall]
    );
}

#[test]
fn the_first_visit_after_a_change_tells_what_changed() {
    let first = decide_tier(150, None, TierChoice::Automatic);
    assert_eq!(first.change, None);
    let same = decide_tier(190, Some(first.state), TierChoice::Automatic);
    assert_eq!(same.change, None);
    let grown = decide_tier(260, Some(same.state), TierChoice::Automatic);
    let change = grown.change.unwrap();
    assert_eq!(
        change,
        TierChange {
            from: Tier::Nook,
            to: Tier::Home
        }
    );
    assert_eq!(
        change.message(),
        "Your library has outgrown the reading nook. Welcome to your home library."
    );
    assert_eq!(
        decide_tier(262, Some(grown.state), TierChoice::Automatic).change,
        None
    );
    let hall = TierChange {
        from: Tier::Gallery,
        to: Tier::Hall,
    };
    assert_eq!(
        hall.message(),
        "Your library has outgrown the gallery library. Welcome to the grand hall."
    );
    let shrunk = decide_tier(170, Some(grown.state), TierChoice::Automatic)
        .change
        .unwrap();
    assert!(!shrunk.grew());
    assert_eq!(
        shrunk.message(),
        "Your library now fits in a smaller space. Welcome to your reading nook."
    );
}

#[test]
fn a_change_of_the_choice_gives_no_card_and_a_larger_choice_hides_growth() {
    let a = decide_tier(600, None, TierChoice::Automatic);
    let b = decide_tier(600, Some(a.state), TierChoice::Chosen(Tier::Hall));
    assert_eq!(b.state.shown, Tier::Hall);
    assert_eq!(b.change, None);
    let c = decide_tier(2_000, Some(b.state), TierChoice::Chosen(Tier::Hall));
    assert_eq!(
        c.state,
        TierState {
            automatic: Tier::Gallery,
            shown: Tier::Hall
        }
    );
    assert_eq!(c.change, None);
    let d = decide_tier(2_000, Some(c.state), TierChoice::Automatic);
    assert_eq!(d.state.shown, Tier::Gallery);
    assert_eq!(d.change, None);
}

#[test]
fn a_tier_is_stored_by_its_id() {
    let ids = ["nook", "home", "gallery", "hall"];
    assert_eq!(Tier::ALL.map(Tier::id), ids);
    assert_eq!(ids.map(Tier::from_id), Tier::ALL.map(Some));
    assert_eq!(Tier::from_id("castle"), None);
}

#[test]
fn a_change_of_the_choice_with_a_change_of_the_books_never_gives_a_false_card() {
    let hall = TierChoice::Chosen(Tier::Hall);
    let gallery = TierChoice::Chosen(Tier::Gallery);
    for (books, choice, books_after, choice_after) in [
        (150, hall, 250, TierChoice::Automatic),
        (150, hall, 250, gallery),
        (150, gallery, 250, hall),
        (250, TierChoice::Automatic, 150, hall),
        (250, hall, 150, gallery),
    ] {
        let before = decide_tier(books, None, choice);
        let after = decide_tier(books_after, Some(before.state), choice_after);
        assert_ne!(after.state.automatic, before.state.automatic);
        assert_eq!(
            after.change, None,
            "{books} books, {choice:?}, then {books_after} books, {choice_after:?}"
        );
    }
}

#[test]
fn a_library_that_outgrows_the_chosen_tier_gives_a_card() {
    let home = TierChoice::Chosen(Tier::Home);
    let before = decide_tier(150, None, home);
    assert_eq!(
        decide_tier(1_300, Some(before.state), home).change,
        Some(TierChange {
            from: Tier::Home,
            to: Tier::Gallery
        })
    );
}
