//! "Import from calibre" keeps a plain-text Goodreads review as it is: a "<" that does not
//! start a tag is text.
//!
//! calibre keeps the text of a comments column as given: HTML, or plain text.

use std::sync::Arc;

use ryn_api::BookId;
use ryn_fixtures::calibre::{self, CustomValue};
use ryn_store::{Store, SystemClock};

const REVIEW: &str = "Plot <3, characters <3, pacing > everything else.";

#[test]
fn a_plain_text_goodreads_review_keeps_every_word() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("Calibre Library");
    let mut books = calibre::standard_books();
    let dune = books
        .iter_mut()
        .find(|b| b.id == 1)
        .expect("the standard library has Dune");
    for (label, value) in &mut dune.custom {
        if label == "goodreads_review" {
            *value = CustomValue::Text(REVIEW.to_owned());
        }
    }
    calibre::write_library(&source, &calibre::standard_columns(), &books);

    let mut store = Store::open(
        &dir.path().join("data"),
        &dir.path().join("cache/index.db"),
        Arc::new(SystemClock),
        "owner-1",
    )
    .unwrap();
    ryn_importer::import_library(&source, &mut store).unwrap();

    let dune = store
        .cache()
        .book(BookId(1), store.blobs())
        .unwrap()
        .expect("Dune was imported");
    assert_eq!(
        dune.review.as_deref(),
        Some(REVIEW),
        "the importer read the plain-text review as HTML and cut the words from the first \
         \"<\" to the next \">\" out of the reader's review"
    );
}
