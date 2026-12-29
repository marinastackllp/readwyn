use crate::support::{DUNE_ISBN, Env, OpenLibraryBook};
use ryn_api::calls::*;
use ryn_api::{BookEdit, BookId};
use ryn_http::{Method, Response};

#[test]
fn fetch_sets_genres_description_and_cover_and_never_tags() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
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
    let lib = env.imported_books(&[BookId(3)]);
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
fn a_failed_fetch_names_each_source_and_what_to_do() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    let google = "https://www.googleapis.com/books/v1/volumes";
    env.http
        .on(Method::Get, google, Response::new(429, "rate limit"));
    let error = env.core.fetch_metadata(&lib, BookId(1)).unwrap_err();
    assert_eq!(
        error.message,
        "Open Library does not know this book. Check the title and the author, or try \
         another source. Google Books is busy. Try again in a few minutes."
    );

    for source in ["https://openlibrary.org/", google] {
        env.http.on(Method::Get, source, Response::new(500, "down"));
    }
    let error = env.core.fetch_metadata(&lib, BookId(1)).unwrap_err();
    assert_eq!(
        error.message,
        "Open Library could not answer now. Try again later. Google Books could not answer now. \
         Try again later."
    );
}

#[test]
fn a_fetch_of_a_book_that_no_source_knows_says_so() {
    let env = Env::new();
    let lib = env.imported_books(&[BookId(1)]);
    env.http.on(
        Method::Get,
        "https://www.googleapis.com/books/v1/volumes",
        Response::ok(r#"{"totalItems":0}"#),
    );
    let unknown = "Open Library does not know this book. Check the title and the author, or try \
                   another source. Google Books does not know this book. Check the title and the \
                   author, or try another source.";

    let lookup = env.core.lookup_metadata(&lib, BookId(1), None).unwrap_err();
    assert_eq!(lookup.message, unknown);
    assert_eq!(lookup.kind, ryn_api::ErrorKind::NotFound);
    let fetch = env.core.fetch_metadata(&lib, BookId(1)).unwrap_err();
    assert_eq!(fetch.message, unknown);
}
