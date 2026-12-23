//! A library that synced with one Goodreads account and then with another one: the values that
//! the last sync kept are of the first account, so the first review with the other account
//! merges each book as at a first sync, and the values of the library win.

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{
    BookId, ErrorKind, LibraryId, ReadingStatus, ServiceChange, ServiceDirection, ServiceField,
    ServiceProgress,
};
use ryn_http::{Method, Response};
use support::Env;

const GR: &str = "https://www.goodreads.com";

/// Dune of the imported library: read, 5 stars, and the review "A classic.".
const DUNE: BookId = BookId(1);

/// The user IDs of the two accounts.
const FIRST: u64 = 4242;
const OTHER: u64 = 4343;

/// The account `user` has only Dune, on `shelf` and without a date read.
fn account_has_dune(env: &Env, user: u64, shelf: &str, rating: u8, review: &str) {
    let updated = "Mon Jan 01 10:00:00 +0000 2024";
    account_has(
        env,
        user,
        &format!(
            "<reviews start=\"1\" end=\"1\" total=\"1\"><review><id>9</id><book>\
             <id type=\"integer\">234225</id><title>Dune</title><authors><author><id>1</id>\
             <name>A</name></author></authors></book><rating>{rating}</rating><shelves>\
             <shelf name=\"{shelf}\" id=\"1\" review_shelf_id=\"\" sortable=\"false\"></shelf>\
             </shelves><started_at></started_at><read_at></read_at>\
             <date_added>{updated}</date_added><date_updated>{updated}</date_updated>\
             <body>{review}</body></review></reviews>"
        ),
    );
}

fn account_has_no_book(env: &Env, user: u64) {
    account_has(
        env,
        user,
        "<reviews start=\"0\" end=\"0\" total=\"0\"></reviews>",
    );
}

fn account_has(env: &Env, user: u64, reviews: &str) {
    env.http.on(
        Method::Get,
        &format!("{GR}/review/list/{user}.xml"),
        Response::ok(format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><GoodreadsResponse>{reviews}</GoodreadsResponse>"
        )),
    );
}

/// The user disconnects the account, if one is connected, and allows Readwyn in the browser as
/// `user`. Each connection gives new tokens: `token` names them.
fn connect(env: &Env, user: u64, token: &str) {
    env.core.disconnect_service("goodreads").unwrap();
    env.http.on(
        Method::Post,
        &format!("{GR}/oauth/access_token"),
        Response::ok(format!("oauth_token={token}&oauth_token_secret=secret")),
    );
    env.http.on(
        Method::Get,
        &format!("{GR}/api/auth_user"),
        Response::ok(format!(
            "<?xml version=\"1.0\"?><GoodreadsResponse><user id=\"{user}\"><name>R</name></user></GoodreadsResponse>"
        )),
    );
    env.core.begin_connect("goodreads").unwrap();
    env.core.finish_connect("goodreads").unwrap();
}

/// An imported library, with the first account connected.
fn connected() -> (Env, LibraryId) {
    let env = Env::new();
    let library = env.imported();
    for (method, path, response) in [
        (
            Method::Get,
            "/oauth/request_token",
            Response::ok("oauth_token=req-token&oauth_token_secret=req-secret"),
        ),
        (
            Method::Post,
            "/shelf/add_to_shelf.xml",
            Response::new(201, "<shelf/>"),
        ),
        (Method::Put, "/review/", Response::ok("<review/>")),
        (
            Method::Post,
            "/review.xml",
            Response::new(201, "<review><id>901</id></review>"),
        ),
        (
            Method::Post,
            "/user_status.xml",
            Response::new(201, "<user_status/>"),
        ),
    ] {
        env.http.on(method, &format!("{GR}{path}"), response);
    }
    connect(&env, FIRST, "first-token");
    (env, library)
}

/// A review of the sync, then the sync with each change that the review ticks at the start.
fn sync_all(env: &Env, library: &LibraryId) {
    let preview = env.core.preview_service_sync(library, "goodreads").unwrap();
    let report = env
        .core
        .sync_service(library, "goodreads", &preview.picked())
        .unwrap();
    assert!(report.errors.is_empty(), "{:?}", report.errors);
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

/// The status, the rating, and the review of the library start with a tick on their way to
/// Goodreads, and nothing starts with a tick on its way into the library.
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
    sync_all(&env, &library);
    assert_dune_keeps_its_reading_data(&env, &library);

    connect(&env, OTHER, "other-token");
    account_has_dune(&env, OTHER, "to-read", 0, "");
    let change = change_of_dune(&env, &library);
    sync_all(&env, &library);
    assert_dune_keeps_its_reading_data(&env, &library);
    assert_the_library_wins(&change);

    // The sync kept the values of the other account: a later change there comes in.
    account_has_dune(&env, OTHER, "read", 3, "A classic.");
    assert_a_new_rating_comes_in(&change_of_dune(&env, &library));
}

#[test]
fn a_book_that_the_other_account_never_had_is_not_removed_from_it() {
    let (env, library) = connected();
    account_has_dune(&env, FIRST, "read", 5, "A classic.");
    sync_all(&env, &library);

    connect(&env, OTHER, "other-token");
    account_has_no_book(&env, OTHER);
    let change = change_of_dune(&env, &library);
    assert!(!change.removed, "{change:#?}");
    assert_the_library_wins(&change);
}

/// The other account has the values of the first one. The sync keeps them as the values of
/// that account all the same.
#[test]
fn a_change_of_the_other_account_comes_in_after_a_sync_with_the_same_values() {
    let (env, library) = connected();
    account_has_dune(&env, FIRST, "read", 5, "A classic.");
    sync_all(&env, &library);

    connect(&env, OTHER, "other-token");
    account_has_dune(&env, OTHER, "read", 5, "A classic.");
    sync_all(&env, &library);
    account_has_dune(&env, OTHER, "read", 3, "A classic.");
    assert_a_new_rating_comes_in(&change_of_dune(&env, &library));
}

#[test]
fn the_same_account_again_goes_on_from_its_last_sync() {
    let (env, library) = connected();
    account_has_dune(&env, FIRST, "read", 5, "A classic.");
    sync_all(&env, &library);

    connect(&env, FIRST, "new-token");
    account_has_dune(&env, FIRST, "read", 3, "A classic.");
    assert_a_new_rating_comes_in(&change_of_dune(&env, &library));
    account_has_no_book(&env, FIRST);
    assert!(change_of_dune(&env, &library).removed);
}

/// "Send progress to Goodreads" and the progress of the review are of the connected account
/// too.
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
    sync_all(&env, &library);
    let sent = env
        .core
        .send_service_progress(&library, "goodreads", DUNE)
        .unwrap();
    assert_eq!(progress().last_sent, Some(sent));

    // The app does not know yet if the other account has the book on currently-reading.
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

    // After a sync the other account can get the progress. It never got one.
    sync_all(&env, &library);
    assert!(progress().currently_reading);
    assert_eq!(progress().last_sent, None);
    assert_eq!(note(), Some((43, None)));
    env.core
        .send_service_progress(&library, "goodreads", DUNE)
        .unwrap();
}
