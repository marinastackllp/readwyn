#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{BookId, LibraryId, MergeRequest};
use ryn_fixtures::books::{self, BookSpec};
use support::Env;

fn library(env: &Env) -> (LibraryId, BookId, BookId) {
    let lib = env.core.create_library("Main").unwrap().id;
    let mut first = BookSpec::new("Leviathan Wakes", "James S. A. Corey");
    first.cover = Some(books::cover_jpeg([200, 30, 30], [60, 10, 10]));
    let second = BookSpec::new("Caliban's War", "James S. A. Corey");
    let files = [
        env.file("a.epub", &books::epub(&first)),
        env.file("b.epub", &books::epub(&second)),
    ];
    let added = env.core.add_books(&lib, &files).unwrap().added;
    let cover = env.core.book(&lib, added[0]).unwrap().row.cover_path;
    std::fs::remove_file(cover.unwrap()).unwrap();
    (lib, added[0], added[1])
}

fn merge(cover_of_first: bool, cover_pages: bool) {
    let env = Env::new();
    let (lib, a, b) = library(&env);
    let request = MergeRequest {
        books: vec![a, b],
        title: "The Expanse".into(),
        authors: vec!["James S. A. Corey".into()],
        series: None,
        cover: cover_of_first.then_some(a),
        cover_pages,
        remove_books: true,
    };
    let result = env.core.merge_books(&lib, &request);
    assert!(
        result.is_err(),
        "the merge reported success without the cover: {result:?}"
    );
    assert!(env.core.book(&lib, a).is_ok());
    assert!(env.core.book(&lib, b).is_ok());
    assert!(env.core.book(&lib, BookId(b.0 + 1)).is_err());
}

#[test]
fn a_merge_whose_new_cover_does_not_read_stops_and_keeps_the_books() {
    merge(true, false);
}

#[test]
fn a_merge_whose_cover_page_does_not_read_stops_and_keeps_the_books() {
    merge(false, true);
}
