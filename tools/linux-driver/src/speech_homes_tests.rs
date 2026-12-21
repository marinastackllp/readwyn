//! The saved homes of the seats (`guest/speech-homes.sh`): the home `base` holds one reader
//! session of The Keeper's Almanac, so that its cache keeps the page starts of the book.

use super::HOMES;

/// The body of the shell function `name` of the script of the homes.
fn function(name: &str) -> &'static str {
    let head = format!("\n{name}() {{\n");
    let start = HOMES
        .find(&head)
        .unwrap_or_else(|| panic!("no function {name} in speech-homes.sh"))
        + head.len();
    let end = HOMES[start..]
        .find("\n}\n")
        .unwrap_or_else(|| panic!("no end of the function {name}"));
    &HOMES[start..start + end]
}

/// The place of each text in `body`, in order; a panic names the first text that is
/// missing or out of order.
fn in_order(body: &str, texts: &[&str]) {
    let mut from = 0;
    for text in texts {
        match body[from..].find(text) {
            Some(at) => from += at + text.len(),
            None => panic!("no {text:?} after byte {from} in:\n{body}"),
        }
    }
}

#[test]
fn the_base_home_reads_the_keeper_s_almanac_once_after_its_books_and_voices() {
    let base = function("base");
    in_order(
        base,
        &["check import-into 'My library'", "voices", "keeper_session"],
    );
    assert_eq!(base.matches("keeper_session").count(), 1);
}

#[test]
fn the_session_opens_the_book_in_the_reader_with_the_keys_of_a_reader() {
    let session = function("keeper_session");
    in_order(
        session,
        &[
            // No ryn-check holds the libraries when the app starts.
            "pkill -u \"$user\" -x ryn-check",
            "\"$seat\" start",
            "\"$seat\" type home/keeper/1 \"$from\" Keeper",
            "\"$seat\" key home/keeper/2 \"$from\" Return",
            "\"$seat\" key home/keeper/3 \"$from\" Return",
            // The reader counts the book, then the page of the book shows again.
            "kept \"$file\"",
            "\"$seat\" key home/keeper/4 \"$from\" Escape",
            "kept \"$file\"",
            "\"$seat\" key home/keeper/5 \"$from\" ctrl+q",
        ],
    );
}

#[test]
fn the_home_fails_without_the_kept_page_starts_of_the_book() {
    let session = function("keeper_session");
    // The file of the cache of "My library" for the book (docs/storage.md).
    in_order(
        session,
        &[
            "id=$(book \"$title\")",
            "select(.name == \"My library\")",
            "file=$home/.cache/readwyn/$library/page-starts/$id.json",
        ],
    );
    // The last wait for the file fails the home: `return 1` under `set -e`.
    in_order(session, &["if ! kept \"$file\" 60; then", "return 1", "fi"]);
    assert!(HOMES.contains("set -euo pipefail"));
    // The file must hold JSON, not only exist.
    in_order(
        function("kept"),
        &["jq -e . \"$file\"", "return 0", "return 1"],
    );
}

#[test]
fn the_session_leaves_the_status_of_the_book_as_it_was() {
    let session = function("keeper_session");
    in_order(
        session,
        &[
            "status=$(check books",
            "\"$seat\" start",
            "after=$(check books",
            "check set-status \"$id\" \"$status\"",
        ],
    );
}
