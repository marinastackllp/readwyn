#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{BookEdit, BookId};
use ryn_http::{Method, Response};
use support::{DUNE_ISBN, Env, OpenLibraryBook};

#[test]
fn fetch_sets_genres_description_and_cover_and_never_tags() {
    let env = Env::new();
    let lib = env.imported();
    // A fetch writes a description and genres only if the book has none.
    let none = BookEdit {
        description: Some(None),
        genres: Some(Vec::new()),
        ..BookEdit::default()
    };
    env.core.edit_details(&lib, BookId(1), &none).unwrap();
    let before = env.core.book(&lib, BookId(1)).unwrap();
    env.on_open_library(&OpenLibraryBook {
        isbn: DUNE_ISBN,
        pages: Some(896),
        cover: Some(42),
        description: "Fetched description.",
        subjects: &["Science Fiction", "Classics"],
    });
    // Taller than the 180 x 180 cover of the calibre import, which the user did not
    // choose. The original upload does not download; the large size is the fallback.
    let cover = ryn_fixtures::books::cover_jpeg_sized([1, 2, 3], [4, 5, 6], 200, 300);
    env.http.on(
        Method::Get,
        "https://covers.openlibrary.org/b/id/42-L.jpg",
        Response::ok(cover.clone()),
    );
    let report = env.core.fetch_metadata(&lib, BookId(1)).unwrap();
    assert_eq!(report.sources_used, ["openlibrary"]);
    let after = env.core.book(&lib, BookId(1)).unwrap();
    assert_eq!(after.genres, ["Science Fiction", "Classics"]);
    assert_eq!(
        after.description.as_deref(),
        Some("<p>Fetched description.</p>")
    );
    assert_eq!(after.tags, before.tags, "fetch must not add tags");
    assert_eq!(after.page_count, Some(412));
    assert_eq!(std::fs::read(after.row.cover_path.unwrap()).unwrap(), cover);
    assert!(
        env.http
            .requests()
            .iter()
            .all(|r| r.url.starts_with("https://"))
    );
}

#[test]
fn google_books_fills_a_missing_page_count() {
    let env = Env::new();
    let lib = env.imported();
    env.http.on(
        Method::Get,
        "https://www.googleapis.com/books/v1/volumes",
        Response::ok(r#"{"totalItems":1,"items":[{"id":"g1","volumeInfo":{"title":"Emma","pageCount":474,"categories":["Fiction / Classics"]}}]}"#),
    );
    let report = env.core.fetch_metadata(&lib, BookId(3)).unwrap();
    assert!(report.sources_used.contains(&"google".to_owned()));
    let emma = env.core.book(&lib, BookId(3)).unwrap();
    assert_eq!(emma.page_count, Some(474));
    assert_eq!(emma.genres, ["Fiction", "Classics"]);
    assert_eq!(emma.tags, ["Ciencia ficción"]);
    assert_eq!(
        emma.identifiers.get("google").map(String::as_str),
        Some("g1")
    );
}

#[test]
fn network_failure_of_every_source_is_an_error() {
    let env = Env::new();
    let lib = env.imported();
    env.http
        .on(Method::Get, "https://", Response::new(500, "down"));
    assert!(env.core.fetch_metadata(&lib, BookId(1)).is_err());
}

#[test]
fn a_failed_fetch_names_each_source_and_what_to_do() {
    let env = Env::new();
    let lib = env.imported();
    // Open Library does not know the book (every request gets 404), and Google Books
    // answers 429, as it does without a key when the shared quota is used up.
    env.http.on(
        Method::Get,
        "https://www.googleapis.com/books/v1/volumes",
        Response::new(429, "rate limit"),
    );
    let error = env.core.fetch_metadata(&lib, BookId(1)).unwrap_err();
    assert_eq!(
        error.message,
        "Open Library does not know this book. Check the title and the author, or try \
         another source. Google Books is busy. Try again in a few minutes."
    );
}
