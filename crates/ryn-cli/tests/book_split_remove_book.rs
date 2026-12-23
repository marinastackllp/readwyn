//! `book split --remove-book`: the source book goes with its reading data only with `--yes`,
//! and the answer names the words that go into no new book.

mod common;

use common::{Home, moby};
use serde_json::json;

#[test]
fn a_split_that_removes_the_book_needs_yes() {
    let home = Home::new();
    let book = home.add(&moby()).to_string();
    home.run(&["book", "rate", &book, "4"]).json();
    let split = [
        "book",
        "split",
        &book,
        "--part",
        "0",
        "--part",
        "1",
        "--remove-book",
    ];

    // The preview changes nothing, so it needs no `--yes`.
    let preview = home.run(&split).json();
    assert_eq!(preview["applied"], false);
    assert_eq!(preview["remove_book"], true);

    let refused = home.run(&[&split[..], &["--apply"]].concat());
    assert_eq!(refused.code, 2, "{}{}", refused.stdout, refused.stderr);
    let message = refused.error()["error"]["message"].to_string();
    assert!(message.contains("--yes"), "{message}");
    assert_eq!(home.run(&["books"]).json()["total"], 1);
    assert_eq!(home.run(&["book", "show", &book]).code, 0);

    let applied = home.run(&[&split[..], &["--apply", "--yes"]].concat());
    assert_eq!(applied.json()["books"].as_array().unwrap().len(), 2);
    assert_eq!(home.run(&["books"]).json()["total"], 2);
    assert_eq!(home.run(&["book", "show", &book]).code, 3);
}

#[test]
fn a_split_names_the_words_that_go_into_no_new_book() {
    let home = Home::new();
    let book = home.add(&moby()).to_string();
    let outline = home.run(&["book", "split", &book]).json();
    let before = &outline["entries"][1]["words_before"];
    assert!(before.as_u64().unwrap() > 0, "{outline}");

    let part = ["book", "split", &book, "--part", "2", "--part", "1"];
    let preview = home.run(&part).json();
    assert_eq!(&preview["words_in_no_new_book"], before, "{preview}");
    let applied = home.run(&[&part[..], &["--apply"]].concat()).json();
    assert_eq!(&applied["words_in_no_new_book"], before, "{applied}");

    let whole = home.run(&["book", "split", &book, "--part", "0"]).json();
    assert_eq!(whole["words_in_no_new_book"], json!(0), "{whole}");
}
