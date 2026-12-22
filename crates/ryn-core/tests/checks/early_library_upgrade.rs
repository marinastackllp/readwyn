//! The app opens a library of an early test build (before 2026-12-18) with the ratings and the
//! reader settings that the user gave it (`ryn_store::upgrade`).

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{BookId, LibraryId, ReaderFont};
use support::Env;

/// The log of an early build: a book, and its rating of 4 stars as 8 half stars.
const LOG: &str = r#"{"rec":{"seq":1,"ts":1796000000000,"v":1,"by":"5f0c7a3e9d2b4c1e8a6f1b2d3c4e5f60","event":{"type":"book_added","book":1,"title":"Dracula","authors":["Bram Stoker"],"added_at":1}},"sum":"31dfc41e"}
{"rec":{"seq":2,"ts":1796000000000,"v":1,"by":"5f0c7a3e9d2b4c1e8a6f1b2d3c4e5f60","event":{"type":"rating_set","book":1,"rating":8,"at":1}},"sum":"d76bfc42"}
"#;

#[test]
fn an_early_library_opens_with_its_ratings_and_the_reader_with_its_font() {
    let mut env = Env::new();
    let library: LibraryId = env.core.create_library("Novels").unwrap().id;
    let data = env.paths.libraries_root.join("Novels");
    std::fs::create_dir_all(data.join("log")).unwrap();
    std::fs::write(data.join("log").join("000001.jsonl"), LOG).unwrap();
    std::fs::write(
        env.paths.settings_file(),
        r#"{"reader": {"font": "Georgia"}}"#,
    )
    .unwrap();
    env.restart();

    // 4 stars, not 2.
    let rating = |env: &Env| env.core.book(&library, BookId(1)).unwrap().row.rating;
    assert_eq!(rating(&env), Some(16));
    assert_eq!(
        env.core.reader_settings().unwrap().font,
        ReaderFont::Georgia
    );
    let backups = env.paths.upgrade_backups_folder();
    let copy = backups.join("Novels").join("log").join("000001.jsonl");
    assert_eq!(std::fs::read_to_string(copy).unwrap(), LOG);

    env.restart();
    assert_eq!(rating(&env), Some(16));
}
