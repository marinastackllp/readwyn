use std::path::PathBuf;

use ryn_api::{ChangeCount, DeviceKind};

use super::*;
use crate::sync::{CardFacts, DirectionCard, direction_cards, direction_to_review};

fn counts(to_device: u32) -> SyncCounts {
    SyncCounts {
        from_device: ChangeCount::default(),
        to_device: ChangeCount {
            changes: to_device,
            books: to_device.min(1),
        },
    }
}

fn mount() -> PathBuf {
    PathBuf::from("/reader")
}

fn applied_to_device(unticked: usize) -> ViewState {
    let library = LibraryId("main".to_owned());
    let mut state = ViewState::default();
    state.library.current = Some(library.clone());
    state.sync.set_devices(vec![DeviceInfo {
        mount_point: mount(),
        ..Default::default()
    }]);
    state.sync.counts = Some((mount(), counts(5)));
    let summary = AppliedSummary {
        direction: SyncDirection::ToDevice,
        changes: 5 - unticked,
        unticked,
        placed_highlights: 0,
        name: "Kobo Clara 2E".into(),
        device: Some(mount()),
        forward: Vec::new(),
        device_seq: state.sync.device_seq(),
    };
    state.apply_sync(&library, SyncReport::default(), summary);
    state
}

fn cards(state: &ViewState) -> [DirectionCard; 2] {
    let facts = CardFacts {
        maker: "Kobo",
        known_maker: true,
        kind: DeviceKind::Kobo,
        lacks: &[],
        library: "the library",
        adding: false,
        shares_no_book: false,
        placed_highlights: 0,
        count_failed: None,
    };
    direction_cards(
        state.sync.counts_of(&mount()),
        state.applied_sync(&mount()),
        &facts,
        Timestamp::now(),
    )
}

#[test]
fn new_changes_after_an_apply_show_on_its_card_and_open_its_review() {
    let mut state = applied_to_device(1);
    state.sync.counts = Some((mount(), counts(3)));
    let cards = cards(&state);
    let [_, to] = &cards;
    assert!(!to.done, "{to:?}");
    assert_eq!(to.button, "Review 3 changes");
    assert_eq!(direction_to_review(&cards), Some(SyncDirection::ToDevice));
}

#[test]
fn the_card_of_an_apply_is_up_to_date_before_and_after_the_new_count() {
    for unticked in [0, 1] {
        let mut state = applied_to_device(unticked);
        let [_, to] = cards(&state);
        assert!(to.done, "the count of before the apply: {to:?}");
        assert_eq!(to.button, "Review again");
        state.sync.counts = Some((mount(), counts(unticked as u32)));
        let [_, to] = cards(&state);
        assert!(to.done, "{to:?}");
        assert_eq!(to.button, "Review again");
    }
}
