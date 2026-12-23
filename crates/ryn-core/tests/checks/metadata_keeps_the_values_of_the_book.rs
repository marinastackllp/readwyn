//! `Backend::fetch_metadata` (`readwyn-cli book fetch-details`) writes at once, without a
//! review: it fills the fields that have no value, and it never replaces a description or
//! genres that the book has.

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{BookEdit, BookId};
use ryn_http::{Method, Response};
use support::Env;

/// A book of the import without a page count.
const EMMA: BookId = BookId(3);

/// Google Books knows Emma, with a description, genres, and a page count.
fn emma_on_google_books(env: &Env) {
    env.http.on(
        Method::Get,
        "https://www.googleapis.com/books/v1/volumes",
        Response::ok(r#"{"totalItems":1,"items":[{"id":"g1","volumeInfo":{"title":"Emma","pageCount":474,"description":"The words of the source.","categories":["Fiction / Classics"]}}]}"#),
    );
}

#[test]
fn a_fetch_keeps_the_description_and_the_genres_of_the_user() {
    let env = Env::new();
    let lib = env.imported();
    emma_on_google_books(&env);
    let edit = BookEdit {
        description: Some(Some("My own words.".into())),
        genres: Some(vec!["Mine".into()]),
        ..BookEdit::default()
    };
    env.core.edit_details(&lib, EMMA, &edit).unwrap();
    let before = env.core.book(&lib, EMMA).unwrap();
    assert_eq!(before.page_count, None);

    let report = env.core.fetch_metadata(&lib, EMMA).unwrap();

    let after = env.core.book(&lib, EMMA).unwrap();
    assert_eq!(after.page_count, Some(474), "a missing field is filled");
    assert_eq!(
        (&after.description, &after.genres),
        (&before.description, &before.genres),
        "the values of the user stay"
    );
    assert_eq!(report.changed_fields, ["page count", "google identifier"]);
}

#[test]
fn a_fetch_fills_each_field_without_a_value_beside_a_field_that_stays() {
    let env = Env::new();
    let lib = env.imported();
    emma_on_google_books(&env);
    let set = |description: Option<&str>, genres: &[&str]| {
        let edit = BookEdit {
            description: Some(description.map(str::to_owned)),
            genres: Some(genres.iter().map(|g| (*g).to_owned()).collect()),
            ..BookEdit::default()
        };
        env.core.edit_details(&lib, EMMA, &edit).unwrap();
        env.core.book(&lib, EMMA).unwrap()
    };

    let before = set(Some("My own words."), &[]);
    env.core.fetch_metadata(&lib, EMMA).unwrap();
    let after = env.core.book(&lib, EMMA).unwrap();
    assert_eq!(after.genres, ["Fiction", "Classics"]);
    assert_eq!(after.description, before.description);

    set(None, &["Mine"]);
    env.core.fetch_metadata(&lib, EMMA).unwrap();
    let after = env.core.book(&lib, EMMA).unwrap();
    assert_eq!(after.genres, ["Mine"]);
    let description = after.description.expect("the fetch fills the description");
    assert!(
        description.contains("The words of the source."),
        "{description}"
    );
}
