use std::path::PathBuf;

use ryn_api::{DeviceKind, SyncPreview};

use super::*;
use crate::sync::{CardFacts, DirectionCard, direction_cards, direction_to_review};

fn mount() -> PathBuf {
    PathBuf::from("/reader")
}

fn library() -> LibraryId {
    LibraryId("main".to_owned())
}

fn review(state: &mut ViewState, placed_highlights: u32) {
    let preview = SyncPreview {
        id: 7,
        direction: SyncDirection::FromDevice,
        device_name: "Kobo Clara 2E".into(),
        rows: Vec::new(),
        notes: Vec::new(),
        left_out: Vec::new(),
        left_out_rows: Vec::new(),
        unread_highlights: Vec::new(),
        placed_highlights,
        notice: None,
    };
    let reply = SyncPreviewReply {
        preview,
        rows: Vec::new(),
        options: DeviceOptions::default(),
    };
    state.sync.apply_preview(reply, mount());
}

fn card(state: &ViewState) -> (DirectionCard, Option<SyncDirection>) {
    let facts = CardFacts {
        maker: "Kobo",
        known_maker: true,
        kind: DeviceKind::Kobo,
        lacks: &[],
        library: "the library",
        adding: false,
        shares_no_book: false,
        placed_highlights: state.sync.placed_highlights_of(&mount()),
        count_failed: None,
    };
    let cards = direction_cards(
        state.sync.counts_of(&mount()),
        state.applied_sync(&mount()),
        &facts,
        Timestamp::now(),
    );
    let next = direction_to_review(&cards);
    let [from, _] = cards;
    (from, next)
}

fn connected() -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(library());
    state.sync.set_devices(vec![DeviceInfo {
        mount_point: mount(),
        ..Default::default()
    }]);
    state.sync.device_contents = Some(DeviceContents {
        in_library: vec![BookId(1)],
        ..Default::default()
    });
    state.sync.counts = Some((mount(), SyncCounts::default()));
    state
}

#[test]
fn a_direction_is_not_up_to_date_until_the_places_of_its_review_are_applied() {
    let mut state = connected();
    let up_to_date = state.sync.card_line(&state.sync.devices[0]);
    review(&mut state, 3);
    let (from, next) = card(&state);
    assert!(!from.done, "{from:?}");
    assert_eq!(next, Some(SyncDirection::FromDevice));
    assert_ne!(state.sync.card_line(&state.sync.devices[0]), up_to_date);

    let (request, summary) = state.sync.apply_sync_request(Some(library())).unwrap();
    assert_eq!(request.preview, 7);
    state.apply_sync(&library(), SyncReport::default(), summary);
    assert_eq!(
        state.notices.message.as_deref(),
        Some("Found the place of 3 highlights.")
    );
    let (from, next) = card(&state);
    assert!(from.done, "{from:?}");
    assert_eq!(from.text, "Found the place of 3 highlights.");
    assert_eq!(next, None);
    assert_eq!(state.sync.card_line(&state.sync.devices[0]), up_to_date);
}

#[test]
fn a_new_review_without_places_makes_the_direction_up_to_date() {
    let mut state = connected();
    review(&mut state, 3);
    assert!(!card(&state).0.done);
    review(&mut state, 0);
    assert!(card(&state).0.done);
}
