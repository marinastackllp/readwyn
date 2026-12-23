//! A book whose `goodreads` identifier the user corrects after a sync: the values that the
//! last sync kept are of another Goodreads book, so the next review merges the book as at a
//! first sync, and the values of the library win.

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{
    BookEdit, BookId, ErrorKind, LibraryId, ReadingStatus, ServiceChange, ServiceDirection,
    ServiceField, ServiceProgress, ServiceSyncReport,
};
use ryn_http::{Method, Response};
use support::Env;

const GR: &str = "https://www.goodreads.com";

/// Dune of the imported library: read, 5 stars, and the review "A classic.".
const DUNE: BookId = BookId(1);
const DUNE_ID: u64 = 234225;

/// The Goodreads book of the corrected identifier.
const RIGHT_ID: u64 = 777001;

/// A book of the account on `shelf`, without a date read.
fn on_goodreads(book: u64, shelf: &str, rating: u8, review: &str) -> String {
    let updated = "Mon Jan 01 10:00:00 +0000 2024";
    format!(
        "<review><id>{book}9</id><book><id type=\"integer\">{book}</id><title>T</title>\
         <authors><author><id>1</id><name>A</name></author></authors></book><rating>{rating}</rating>\
         <shelves><shelf name=\"{shelf}\" id=\"1\" review_shelf_id=\"\" sortable=\"false\"></shelf></shelves>\
         <started_at></started_at><read_at></read_at><date_added>{updated}</date_added>\
         <date_updated>{updated}</date_updated><body>{review}</body></review>"
    )
}

/// The account has exactly `books`.
fn account_has(env: &Env, books: &[String]) {
    let n = books.len();
    env.http.on(
        Method::Get,
        &format!("{GR}/review/list/4242.xml"),
        Response::ok(format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><GoodreadsResponse><reviews start=\"1\" end=\"{n}\" total=\"{n}\">{}</reviews></GoodreadsResponse>",
            books.concat()
        )),
    );
}

/// An imported library with a connected account.
fn connected() -> (Env, LibraryId) {
    let env = Env::new();
    let library = env.imported();
    let ok = "<?xml version=\"1.0\"?><GoodreadsResponse><user id=\"4242\"><name>R</name></user></GoodreadsResponse>";
    for (method, path, response) in [
        (
            Method::Get,
            "/oauth/request_token",
            Response::ok("oauth_token=req-token&oauth_token_secret=req-secret"),
        ),
        (
            Method::Post,
            "/oauth/access_token",
            Response::ok("oauth_token=user-token&oauth_token_secret=user-secret"),
        ),
        (Method::Get, "/api/auth_user", Response::ok(ok)),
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
    env.core.begin_connect("goodreads").unwrap();
    env.core.finish_connect("goodreads").unwrap();
    (env, library)
}

/// A review of the sync, then the sync with each change that the review ticks at the start.
fn sync_all(env: &Env, library: &LibraryId) -> ServiceSyncReport {
    let preview = env.core.preview_service_sync(library, "goodreads").unwrap();
    let report = env
        .core
        .sync_service(library, "goodreads", &preview.picked())
        .unwrap();
    assert!(report.errors.is_empty(), "{:?}", report.errors);
    report
}

/// The user gives Dune the identifier [`RIGHT_ID`] in the details of the book.
fn correct_the_identifier(env: &Env, library: &LibraryId) {
    let edit = BookEdit {
        identifiers: [("goodreads".to_owned(), Some(RIGHT_ID.to_string()))].into(),
        ..BookEdit::default()
    };
    env.core.edit_details(library, DUNE, &edit).unwrap();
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
    assert_eq!(change.remote_id, RIGHT_ID.to_string());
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

fn assert_dune_keeps_its_reading_data(env: &Env, library: &LibraryId) {
    let dune = env.core.book(library, DUNE).unwrap();
    assert_eq!(
        (dune.row.status, dune.row.rating, dune.review.as_deref()),
        (Some(ReadingStatus::Read), Some(20), Some("A classic."))
    );
}

#[test]
fn the_library_keeps_its_values_after_the_identifier_changes() {
    let (env, library) = connected();
    account_has(&env, &[on_goodreads(DUNE_ID, "read", 5, "A classic.")]);
    sync_all(&env, &library);
    assert_dune_keeps_its_reading_data(&env, &library);

    correct_the_identifier(&env, &library);
    account_has(&env, &[on_goodreads(RIGHT_ID, "to-read", 0, "")]);
    let change = change_of_dune(&env, &library);
    sync_all(&env, &library);
    assert_dune_keeps_its_reading_data(&env, &library);
    assert_the_library_wins(&change);

    // The sync kept the values of the right book: a later change there comes in.
    account_has(&env, &[on_goodreads(RIGHT_ID, "read", 3, "A classic.")]);
    let change = change_of_dune(&env, &library);
    let picked = change.picked().unwrap();
    assert!(
        picked
            .fields(ServiceDirection::FromService)
            .contains(&ServiceField::Rating),
        "{change:#?}"
    );
}

#[test]
fn a_book_that_was_never_on_goodreads_is_not_removed_from_it() {
    let (env, library) = connected();
    account_has(&env, &[on_goodreads(DUNE_ID, "read", 5, "A classic.")]);
    sync_all(&env, &library);

    correct_the_identifier(&env, &library);
    let change = change_of_dune(&env, &library);
    assert!(!change.removed, "{change:#?}");
    assert_the_library_wins(&change);
}

/// "Send progress to Goodreads" and the progress of the review are of the Goodreads book of
/// the identifier too.
#[test]
fn the_progress_of_the_old_goodreads_book_is_not_the_progress_of_the_new_one() {
    let (env, library) = connected();
    let progress = || -> ServiceProgress {
        let detail = env.core.book(&library, DUNE).unwrap();
        detail.service_progress.into_iter().next().unwrap()
    };
    let reading = |id| {
        account_has(
            &env,
            &[on_goodreads(id, "currently-reading", 5, "A classic.")],
        )
    };
    env.core
        .set_status(&library, DUNE, Some(ReadingStatus::CurrentlyReading))
        .unwrap();
    env.core.record_progress(&library, DUNE, 43.0).unwrap();
    reading(DUNE_ID);
    sync_all(&env, &library);
    let sent = env
        .core
        .send_service_progress(&library, "goodreads", DUNE)
        .unwrap();
    assert!(progress().currently_reading);
    assert_eq!(progress().last_sent, Some(sent));

    // The app does not know yet if the right book is on currently-reading.
    correct_the_identifier(&env, &library);
    assert!(!progress().currently_reading);
    assert_eq!(progress().last_sent, None);
    let error = env
        .core
        .send_service_progress(&library, "goodreads", DUNE)
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);

    // After a sync the right book can get the progress. It never got one.
    reading(RIGHT_ID);
    sync_all(&env, &library);
    assert!(progress().currently_reading);
    assert_eq!(progress().last_sent, None);
    let preview = env
        .core
        .preview_service_sync(&library, "goodreads")
        .unwrap();
    let note = preview.progress.iter().find(|p| p.book == DUNE).unwrap();
    assert_eq!((note.percent, note.last_sent), (43, None));
}
