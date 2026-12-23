//! A book that the reader changes while a reading-service sync sends its older value: the
//! next sync sends the change. It never takes the value back that the app itself sent.

use ryn_api::calls::*;
use ryn_api::{ServiceDirection, ServiceField, Timestamp};
use ryn_core::Core;

use super::service_sync_race::{Connected, PIRANESI, START, connected, remote_piranesi, sync_all};

/// A library whose Piranesi has 3 stars here, on the service, and in the base.
fn synced_with_3_stars() -> Connected {
    let env = connected();
    env.core.set_rating(&env.lib, PIRANESI, Some(12)).unwrap();
    sync_all(&env.core, &env.lib, "goodreads").unwrap();
    assert_eq!(rating_on_service(&env), Some(12));
    env.clock.advance(3600);
    env
}

fn rating_on_service(env: &Connected) -> Option<u8> {
    env.service.remote.lock().unwrap()[0].state.rating
}

fn rating(env: &Connected) -> Option<u8> {
    env.core.book(&env.lib, PIRANESI).unwrap().row.rating
}

fn review(env: &Connected) -> Option<String> {
    env.core.book(&env.lib, PIRANESI).unwrap().review
}

/// Sets 4 stars and syncs. Before the service takes the push, `change` runs, and a minute
/// goes by: the push is the newer change of the book.
fn sync_4_stars_and_during_the_push(
    env: &Connected,
    change: impl FnOnce(&Core, &ryn_api::LibraryId) + Send + 'static,
) {
    env.core.set_rating(&env.lib, PIRANESI, Some(16)).unwrap();
    let (library, clock) = (env.lib.clone(), env.clock.clone());
    *env.service.during_push.lock().unwrap() = Some(Box::new(move |core: &Core| {
        change(core, &library);
        clock.advance(60);
    }));
    sync_all(&env.core, &env.lib, "goodreads").unwrap();
    assert_eq!(rating_on_service(env), Some(16), "the sync sent 4 stars");
    env.clock.advance(3600);
}

/// Syncs again, with the changes that start with a tick.
fn the_next_sync_sends_the_rating(env: &Connected, stars: u8) {
    assert_eq!(rating(env), Some(stars), "the change stays in the library");
    let preview = env
        .core
        .preview_service_sync(&env.lib, "goodreads")
        .unwrap();
    let picked = preview.picked();
    let change = picked
        .iter()
        .find(|c| c.book == PIRANESI)
        .expect("a change of Piranesi");
    assert_eq!(
        (
            change
                .fields(ServiceDirection::ToService)
                .contains(&ServiceField::Rating),
            change
                .fields(ServiceDirection::FromService)
                .contains(&ServiceField::Rating),
        ),
        (true, false),
        "(to the service, from the service): the newer rating of the reader goes to the service"
    );
    env.core
        .sync_service(&env.lib, "goodreads", &picked)
        .unwrap();
    assert_eq!(
        (rating(env), rating_on_service(env)),
        (Some(stars), Some(stars)),
        "(here, on the service): both have the newer rating of the reader"
    );
}

#[test]
fn a_rating_changed_while_a_sync_sends_the_older_one_goes_with_the_next_sync() {
    let env = synced_with_3_stars();
    sync_4_stars_and_during_the_push(&env, |core, library| {
        core.set_rating(library, PIRANESI, Some(20)).unwrap();
    });
    the_next_sync_sends_the_rating(&env, 20);
}

#[test]
fn a_rating_set_back_while_a_sync_sends_the_new_one_goes_with_the_next_sync() {
    let env = synced_with_3_stars();
    sync_4_stars_and_during_the_push(&env, |core, library| {
        core.set_rating(library, PIRANESI, Some(12)).unwrap();
    });
    the_next_sync_sends_the_rating(&env, 12);
}

/// The service has a review that is new since the last sync: the sync takes it, and sends
/// the rating.
fn write_a_review_on_the_service(env: &Connected) {
    let mut book = remote_piranesi(Some("Written on the service"), START + 1_800_000);
    book.state.rating = Some(12);
    let mut remote = env.service.remote.lock().unwrap();
    book.state.status = remote[0].state.status;
    book.state.shelves = remote[0].state.shelves.clone();
    book.state.read_at = remote[0].state.read_at;
    assert!(remote[0].updated_at < Some(Timestamp(START + 1_800_000)));
    *remote = vec![book];
}

#[test]
fn a_review_that_the_changed_book_did_not_take_comes_with_the_next_sync() {
    let env = synced_with_3_stars();
    write_a_review_on_the_service(&env);
    sync_4_stars_and_during_the_push(&env, |core, library| {
        core.set_rating(library, PIRANESI, Some(20)).unwrap();
    });
    assert_eq!(review(&env), None, "the changed book takes nothing");
    the_next_sync_sends_the_rating(&env, 20);
    assert_eq!(review(&env).as_deref(), Some("Written on the service"));
}

#[test]
fn a_review_written_during_the_push_stays_over_the_older_review_of_the_service() {
    let env = synced_with_3_stars();
    write_a_review_on_the_service(&env);
    sync_4_stars_and_during_the_push(&env, |core, library| {
        core.set_review(library, PIRANESI, Some("My own review, written now".into()))
            .unwrap();
    });
    sync_all(&env.core, &env.lib, "goodreads").unwrap();
    assert_eq!(
        review(&env).as_deref(),
        Some("My own review, written now"),
        "the push of the rating is no newer change of the review"
    );
}
