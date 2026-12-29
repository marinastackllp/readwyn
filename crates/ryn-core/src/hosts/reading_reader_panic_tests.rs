use super::*;

use std::sync::Arc;

use ryn_api::calls::*;
use ryn_fixtures::books::BookSpec;
use ryn_reading::reader::READER_PANICS;
use ryn_text::text;

use crate::test_support::core_with_a_book;

fn zoo_book() -> (tempfile::TempDir, Core, LibraryId, BookId) {
    let mut spec = BookSpec::new("Zoo Book", "Zoo Author");
    spec.chapters = vec![ryn_fixtures::books::paragraphs(3, 20, "word")];
    core_with_a_book(Arc::new(ryn_store::SystemClock), &spec)
}

fn with_a_reader_that_panics<T>(call: impl FnOnce() -> T) -> std::thread::Result<T> {
    READER_PANICS.set(true);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(call));
    READER_PANICS.set(false);
    result
}

#[test]
fn a_panic_of_the_reader_in_the_open_of_a_book_is_an_error() {
    let (_dir, core, library, book) = zoo_book();
    let opened = with_a_reader_that_panics(|| {
        ryn_reading::reader::doors::open_reader_book(core.as_reading(), &library, book)
    })
    .expect("the open of the book went up as a panic");
    let error = opened.expect_err("the open of a book whose reader panics works");
    assert_eq!(error.message, text!("core-reader-failed"));
    assert!(
        ryn_reading::reader::doors::open_reader_book(core.as_reading(), &library, book).is_ok()
    );
}

#[test]
fn a_panic_of_the_reader_in_the_build_of_a_chapter_is_an_error() {
    let (_dir, core, library, book) = zoo_book();
    ryn_reading::reader::doors::open_reader_book(core.as_reading(), &library, book).unwrap();
    let built = with_a_reader_that_panics(|| core.as_reading().render_chapter(&library, book, 0))
        .expect("the build of the chapter went up as a panic");
    let error = built.expect_err("the build of a chapter whose reader panics works");
    assert_eq!(error.message, text!("core-reader-failed"));
    assert!(ryn_reading::reader::doors::reader_has_open(
        core.as_reading(),
        &library,
        book
    ));
    assert!(core.as_reading().render_chapter(&library, book, 0).is_ok());
}

#[test]
fn a_panic_of_the_reader_in_a_chapter_of_an_opened_file_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let core = crate::test_support::core(&dir.path().join("home"));
    let file = dir.path().join("loose.epub");
    let spec = BookSpec::new("Loose Leaves", "Mary Shelley");
    std::fs::write(&file, ryn_fixtures::books::epub(&spec)).unwrap();
    let FileOpening::Outside(opened) = core.open_file(&file, None).unwrap() else {
        panic!("the file is in no library");
    };
    let built = with_a_reader_that_panics(|| core.file_chapter(opened.id, 0))
        .expect("the build of the chapter went up as a panic");
    let error = built.expect_err("the build of a chapter whose reader panics works");
    assert_eq!(error.message, text!("core-reader-failed"));
    assert!(core.file_chapter(opened.id, 0).is_ok());
}
