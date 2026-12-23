use super::*;

use std::sync::Arc;

use ryn_api::calls::*;
use ryn_fixtures::books::BookSpec;
use ryn_reading::reader::READER_PANICS;
use ryn_text::text;

fn core_with_a_book() -> (tempfile::TempDir, Core, LibraryId, BookId) {
    let dir = tempfile::tempdir().unwrap();
    let paths = crate::config::Paths::for_home(&dir.path().join("home"));
    let core = Core::new(
        paths,
        crate::Services {
            clock: Arc::new(ryn_store::SystemClock),
            secrets: Arc::new(crate::MemorySecrets::default()),
            http: Arc::new(ryn_http::FakeHttp::new()),
            metadata_sources: Vec::new(),
            sync_services: Vec::new(),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: Arc::new(ryn_speech::Silent),
        },
    )
    .unwrap();
    core.ensure_a_library().unwrap();
    let library = core.libraries().unwrap()[0].id.clone();
    let mut spec = BookSpec::new("Zoo Book", "Zoo Author");
    spec.chapters = vec![ryn_fixtures::books::paragraphs(3, 20, "word")];
    let file = dir.path().join("zoo.epub");
    std::fs::write(&file, ryn_fixtures::books::epub(&spec)).unwrap();
    let report = core.add_books(&library, &[file]).unwrap();
    assert_eq!(report.added.len(), 1);
    let book = report.added[0];
    (dir, core, library, book)
}

fn with_a_reader_that_panics<T>(call: impl FnOnce() -> T) -> std::thread::Result<T> {
    READER_PANICS.set(true);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(call));
    READER_PANICS.set(false);
    result
}

#[test]
fn a_panic_of_the_reader_in_the_open_of_a_book_is_an_error() {
    let (_dir, core, library, book) = core_with_a_book();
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
    let (_dir, core, library, book) = core_with_a_book();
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
    let (dir, core, _library, _book) = core_with_a_book();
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
