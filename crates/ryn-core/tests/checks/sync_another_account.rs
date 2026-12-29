use crate::support::Env;
use crate::support::goodreads::USER;
use ryn_api::calls::*;
use ryn_api::{
    BookId, ErrorKind, LibraryId, ReadingStatus, ServiceChange, ServiceDirection, ServiceField,
    ServiceProgress,
};

const DUNE: BookId = BookId(1);

const FIRST: u64 = USER;
const OTHER: u64 = 4343;

fn account_has_dune(env: &Env, user: u64, shelf: &str, rating: u8, review: &str) {
    let updated = "Mon Jan 01 10:00:00 +0000 2024";
    let dune = format!(
        "<review><id>9</id><book>\
         <id type=\"integer\">234225</id><title>Dune</title><authors><author><id>1</id>\
         <name>A</name></author></authors></book><rating>{rating}</rating><shelves>\
         <shelf name=\"{shelf}\" id=\"1\" review_shelf_id=\"\" sortable=\"false\"></shelf>\
         </shelves><started_at></started_at><read_at></read_at>\
         <date_added>{updated}</date_added><date_updated>{updated}</date_updated>\
         <body>{review}</body></review>"
    );
    env.goodreads_user_has(user, &[dune]);
}

fn connect(env: &Env, user: u64, token: &str) {
    env.core.disconnect_service("goodreads").unwrap();
    env.goodreads_user(user, token);
    env.connect_goodreads();
}

fn connected() -> (Env, LibraryId) {
    let env = Env::new();
    let library = env.imported_books(&[DUNE]);
    env.on_goodreads();
    connect(&env, FIRST, "first-token");
    (env, library)
}

fn change_of_dune(env: &Env, library: &LibraryId) -> ServiceChange {
    env.core
        .preview_service_sync(library, "goodreads")
        .unwrap()
        .changes
        .into_iter()
        .find(|c| c.book == DUNE)
        .expect("the review shows Dune")
}

fn assert_the_library_wins(change: &ServiceChange) {
    let picked = change.picked().expect("changes that start with a tick");
    let to_goodreads = picked.fields(ServiceDirection::ToService);
    for field in [
        ServiceField::Status,
        ServiceField::Rating,
        ServiceField::Review,
    ] {
        assert!(to_goodreads.contains(&field), "{field:?}: {change:#?}");
    }
    assert_eq!(picked.fields(ServiceDirection::FromService), []);
}

fn assert_a_new_rating_comes_in(change: &ServiceChange) {
    let picked = change.picked().expect("changes that start with a tick");
    assert!(
        picked
            .fields(ServiceDirection::FromService)
            .contains(&ServiceField::Rating),
        "{change:#?}"
    );
}

fn assert_dune_keeps_its_reading_data(env: &Env, library: &LibraryId) {
    let dune = env.core.book(library, DUNE).unwrap();
    assert_eq!(
        (dune.row.status, dune.row.rating, dune.review.as_deref()),
        (Some(ReadingStatus::Read), Some(20), Some("A classic."))
    );
}

#[test]
fn the_library_keeps_its_values_at_the_first_sync_with_another_account() {
    let (env, library) = connected();
    account_has_dune(&env, FIRST, "read", 5, "A classic.");
    env.sync_goodreads(&library);
    assert_dune_keeps_its_reading_data(&env, &library);

    connect(&env, OTHER, "other-token");
    account_has_dune(&env, OTHER, "to-read", 0, "");
    let change = change_of_dune(&env, &library);
    env.sync_goodreads(&library);
    assert_dune_keeps_its_reading_data(&env, &library);
    assert_the_library_wins(&change);

    account_has_dune(&env, OTHER, "read", 3, "A classic.");
    assert_a_new_rating_comes_in(&change_of_dune(&env, &library));
}

#[test]
fn a_book_that_the_other_account_never_had_is_not_removed_from_it() {
    let (env, library) = connected();
    account_has_dune(&env, FIRST, "read", 5, "A classic.");
    env.sync_goodreads(&library);

    connect(&env, OTHER, "other-token");
    env.goodreads_user_has(OTHER, &[]);
    let change = change_of_dune(&env, &library);
    assert!(!change.removed, "{change:#?}");
    assert_the_library_wins(&change);
}

#[test]
fn a_change_of_the_other_account_comes_in_after_a_sync_with_the_same_values() {
    let (env, library) = connected();
    account_has_dune(&env, FIRST, "read", 5, "A classic.");
    env.sync_goodreads(&library);

    connect(&env, OTHER, "other-token");
    account_has_dune(&env, OTHER, "read", 5, "A classic.");
    env.sync_goodreads(&library);
    account_has_dune(&env, OTHER, "read", 3, "A classic.");
    assert_a_new_rating_comes_in(&change_of_dune(&env, &library));
}

#[test]
fn the_same_account_again_goes_on_from_its_last_sync() {
    let (env, library) = connected();
    account_has_dune(&env, FIRST, "read", 5, "A classic.");
    env.sync_goodreads(&library);

    connect(&env, FIRST, "new-token");
    account_has_dune(&env, FIRST, "read", 3, "A classic.");
    assert_a_new_rating_comes_in(&change_of_dune(&env, &library));
    env.goodreads_user_has(FIRST, &[]);
    assert!(change_of_dune(&env, &library).removed);
}

#[test]
fn the_progress_of_the_first_account_is_not_the_progress_of_the_other_one() {
    let (env, library) = connected();
    let progress = || -> ServiceProgress {
        let detail = env.core.book(&library, DUNE).unwrap();
        detail.service_progress.into_iter().next().unwrap()
    };
    env.core
        .set_status(&library, DUNE, Some(ReadingStatus::CurrentlyReading))
        .unwrap();
    env.core.record_progress(&library, DUNE, 43.0).unwrap();
    account_has_dune(&env, FIRST, "currently-reading", 5, "A classic.");
    env.sync_goodreads(&library);
    let sent = env
        .core
        .send_service_progress(&library, "goodreads", DUNE)
        .unwrap();
    assert_eq!(progress().last_sent, Some(sent));

    connect(&env, OTHER, "other-token");
    account_has_dune(&env, OTHER, "currently-reading", 5, "A classic.");
    let error = env
        .core
        .send_service_progress(&library, "goodreads", DUNE)
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
    let note = || {
        let preview = env
            .core
            .preview_service_sync(&library, "goodreads")
            .unwrap();
        let note = preview.progress.into_iter().find(|p| p.book == DUNE);
        note.map(|n| (n.percent, n.last_sent))
    };
    assert_eq!(note(), Some((43, None)));

    env.sync_goodreads(&library);
    assert!(progress().currently_reading);
    assert_eq!(progress().last_sent, None);
    assert_eq!(note(), Some((43, None)));
    env.core
        .send_service_progress(&library, "goodreads", DUNE)
        .unwrap();
}
