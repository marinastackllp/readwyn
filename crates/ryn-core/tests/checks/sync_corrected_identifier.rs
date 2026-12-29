use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{
    BookEdit, BookId, ErrorKind, LibraryId, ReadingStatus, ServiceChange, ServiceDirection,
    ServiceField, ServiceProgress,
};

const DUNE: BookId = BookId(1);
const DUNE_ID: u64 = 234225;

const RIGHT_ID: u64 = 777001;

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

fn connected() -> (Env, LibraryId) {
    let env = Env::new();
    let library = env.imported_books(&[DUNE]);
    env.on_goodreads();
    env.connect_goodreads();
    (env, library)
}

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
    env.goodreads_has(&[on_goodreads(DUNE_ID, "read", 5, "A classic.")]);
    env.sync_goodreads(&library);
    assert_dune_keeps_its_reading_data(&env, &library);

    correct_the_identifier(&env, &library);
    env.goodreads_has(&[on_goodreads(RIGHT_ID, "to-read", 0, "")]);
    let change = change_of_dune(&env, &library);
    env.sync_goodreads(&library);
    assert_dune_keeps_its_reading_data(&env, &library);
    assert_the_library_wins(&change);

    env.goodreads_has(&[on_goodreads(RIGHT_ID, "read", 3, "A classic.")]);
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
    env.goodreads_has(&[on_goodreads(DUNE_ID, "read", 5, "A classic.")]);
    env.sync_goodreads(&library);

    correct_the_identifier(&env, &library);
    let change = change_of_dune(&env, &library);
    assert!(!change.removed, "{change:#?}");
    assert_the_library_wins(&change);
}

#[test]
fn the_progress_of_the_old_goodreads_book_is_not_the_progress_of_the_new_one() {
    let (env, library) = connected();
    let progress = || -> ServiceProgress {
        let detail = env.core.book(&library, DUNE).unwrap();
        detail.service_progress.into_iter().next().unwrap()
    };
    let reading = |id| env.goodreads_has(&[on_goodreads(id, "currently-reading", 5, "A classic.")]);
    env.core
        .set_status(&library, DUNE, Some(ReadingStatus::CurrentlyReading))
        .unwrap();
    env.core.record_progress(&library, DUNE, 43.0).unwrap();
    reading(DUNE_ID);
    env.sync_goodreads(&library);
    let sent = env
        .core
        .send_service_progress(&library, "goodreads", DUNE)
        .unwrap();
    assert!(progress().currently_reading);
    assert_eq!(progress().last_sent, Some(sent));

    correct_the_identifier(&env, &library);
    assert!(!progress().currently_reading);
    assert_eq!(progress().last_sent, None);
    let error = env
        .core
        .send_service_progress(&library, "goodreads", DUNE)
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);

    reading(RIGHT_ID);
    env.sync_goodreads(&library);
    assert!(progress().currently_reading);
    assert_eq!(progress().last_sent, None);
    let preview = env
        .core
        .preview_service_sync(&library, "goodreads")
        .unwrap();
    let note = preview.progress.iter().find(|p| p.book == DUNE).unwrap();
    assert_eq!((note.percent, note.last_sent), (43, None));
}
