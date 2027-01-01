use ryn_api::health::LibraryHealth;
use ryn_api::{ApiError, LibraryId, LinkState, Target};

use super::*;

const COVER: DetailField = DetailField::Cover;
const PUBLISHER: DetailField = DetailField::Publisher;
const PUBLISHED: DetailField = DetailField::Published;

fn counts(fields: &[DetailField]) -> LibraryHealth {
    LibraryHealth {
        fields: fields.to_vec(),
        ..LibraryHealth::default()
    }
}

fn shows(fields: &[DetailField]) -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("home".into()));
    state.health.health = Some(counts(fields));
    state
}

fn chips(state: &ViewState) -> &[DetailField] {
    state
        .health
        .health
        .as_ref()
        .map_or(&[], |health| &health.fields)
}

#[test]
fn a_click_during_a_save_is_stored_after_the_reply() {
    let mut state = shows(&[COVER]);
    let first = state
        .toggle_health_field(&OpenStores::default(), PUBLISHER)
        .expect("a save starts");
    assert_eq!(first.fields, [COVER, PUBLISHER]);
    assert_eq!(
        state.toggle_health_field(&OpenStores::default(), PUBLISHED),
        None
    );
    assert_eq!(chips(&state), [COVER, PUBLISHER, PUBLISHED]);

    let FieldsSaved::Save(second) = state.apply_health_fields_saved(&first, Ok(())) else {
        panic!("the second click is not stored");
    };
    assert_eq!(second.fields, [COVER, PUBLISHER, PUBLISHED]);
    assert_eq!(
        state.apply_health_fields_saved(&second, Ok(())),
        FieldsSaved::LoadHealth
    );
    let third = state
        .toggle_health_field(&OpenStores::default(), COVER)
        .expect("a save starts");
    assert_eq!(third.fields, [PUBLISHER, PUBLISHED]);
}

#[test]
fn a_load_during_a_save_keeps_the_fields_of_the_click() {
    let mut state = shows(&[COVER]);
    let load = state.health_load_request().expect("the panel loads");
    let save = state
        .toggle_health_field(&OpenStores::default(), PUBLISHER)
        .expect("a save starts");
    assert_eq!(state.apply_health(&load, counts(&[COVER])), None);
    assert_eq!(chips(&state), [COVER, PUBLISHER]);

    state.apply_health_fields_saved(&save, Ok(()));
    let load = state.health_load_request().expect("the panel loads");
    assert!(state.apply_health(&load, counts(&[COVER])).is_some());
}

#[test]
fn a_save_that_fails_says_why_and_loads_the_stored_fields() {
    let mut state = shows(&[COVER]);
    let save = state
        .toggle_health_field(&OpenStores::default(), PUBLISHER)
        .expect("a save starts");
    let error = ApiError::other("The disk is full.");
    assert_eq!(
        state.apply_health_fields_saved(&save, Err(error)),
        FieldsSaved::LoadHealth
    );
    let said = "The setting was not saved. The disk is full.";
    assert_eq!(state.notices.message.as_deref(), Some(said));
}

#[test]
fn a_click_survives_a_switch_of_the_library_but_goes_to_no_other_server() {
    let clicked = || {
        let stores = OpenStores::default();
        let mut state = shows(&[COVER]);
        let save = state
            .toggle_health_field(&stores, PUBLISHER)
            .expect("a save starts");
        state.toggle_health_field(&stores, PUBLISHED);
        state.select_library(LibraryId("work".into()));
        (state, save, stores)
    };
    let (mut state, save, _stores) = clicked();
    let FieldsSaved::Save(next) = state.apply_health_fields_saved(&save, Ok(())) else {
        panic!("the second click is not stored");
    };
    assert_eq!(next.fields, [COVER, PUBLISHER, PUBLISHED]);

    let (mut state, save, stores) = clicked();
    state.server.connection = Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        state: LinkState::Connected,
        ..Connection::this_mac("Sid’s iMac")
    };
    assert_eq!(
        state.apply_health_fields_saved(&save, Ok(())),
        FieldsSaved::Stale
    );
    assert_eq!(
        stores.begin_end().len(),
        1,
        "only the first store is open: the second click writes nothing on the other server"
    );
}

/// The library refuses the second click, and in the first run also the first one. Then the load
/// shows the stored fields.
#[test]
fn a_click_during_a_refused_save_keeps_the_failure_of_the_earlier_click() {
    let refused = || Err(ApiError::other("The disk is full."));
    let message = "The setting was not saved. The disk is full.";
    for first_reply in [refused(), Ok(())] {
        let is_lost = first_reply.is_err();
        let mut state = shows(&[COVER]);
        let stores = OpenStores::default();
        let first = state.toggle_health_field(&stores, PUBLISHER).unwrap();
        state.toggle_health_field(&stores, PUBLISHED);
        let FieldsSaved::Save(second) = state.apply_health_fields_saved(&first, first_reply) else {
            panic!("the second click is stored");
        };
        state.apply_health_fields_saved(&second, refused());
        assert_eq!(state.notices.message.as_deref(), Some(message));
        let stored: &[DetailField] = if is_lost {
            &[COVER]
        } else {
            &[COVER, PUBLISHER]
        };
        state.health.health = Some(counts(stored));
        let again = state.toggle_health_field(&stores, PUBLISHED).unwrap();
        state.apply_health_fields_saved(&again, Ok(()));
        assert_eq!(state.notices.message.is_some(), is_lost);
    }
}
