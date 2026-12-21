//! A series of calls on one book opens its file once, and a call on one highlight reads
//! one row of the highlights (`docs/security.md`). A paired Mac makes 5,000 highlights of
//! one book without opening the reader. A core that opened the book file for each call, or
//! read every highlight of the book for each call, spent seconds for each hundred
//! highlights.

use super::*;

use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{HighlightChange, HighlightColor, NewHighlight};
use ryn_fixtures::books::BookSpec;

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
    spec.chapters = vec![ryn_fixtures::books::paragraphs(20, 100, "word")];
    let file = dir.path().join("zoo.epub");
    std::fs::write(&file, ryn_fixtures::books::epub(&spec)).unwrap();
    let report = core.add_books(&library, &[file]).unwrap();
    assert_eq!(report.added.len(), 1);
    let book = report.added[0];
    (dir, core, library, book)
}

#[test]
fn sec_calls_on_one_book_open_its_file_once() {
    let (_dir, core, library, book) = core_with_a_book();
    let (first, hash) =
        ryn_reading::reader::doors::open_doc_recent(core.as_reading(), &library, book).unwrap();
    let (second, again) =
        ryn_reading::reader::doors::open_doc_recent(core.as_reading(), &library, book).unwrap();
    assert!(
        Arc::ptr_eq(&first, &second),
        "the second call opened the book file again"
    );
    assert_eq!(hash, again);
    // The book is not open in the reader: only the reader's open call puts it there.
    assert!(!ryn_reading::reader::doors::reader_has_open(
        core.as_reading(),
        &library,
        book
    ));
    // The reader's open takes the book that a call opened before.
    core.open_reader(&library, book).unwrap();
    assert!(ryn_reading::reader::doors::reader_has_open(
        core.as_reading(),
        &library,
        book
    ));
    let (open, _) = core.as_reading().open_doc(&library, book).unwrap();
    assert!(Arc::ptr_eq(&first, &open));
}

#[test]
fn sec_each_highlight_of_another_mac_is_the_highlight_of_the_book() {
    let (_dir, core, library, book) = core_with_a_book();
    // The chapter with the most text, and its first word.
    let (chapter, start) = {
        let (doc, _) = core.as_reading().open_doc(&library, book).unwrap();
        let doc = doc.lock();
        let lengths = doc.chapter_lengths();
        let chapter = (0..lengths.len()).max_by_key(|i| lengths[*i]).unwrap();
        let text = doc.chapter_text(chapter).unwrap().text();
        let start = text.chars().position(|c| c == 'w').unwrap();
        (chapter as u32, start as u32)
    };
    let mut made = Vec::new();
    for _ in 0..200 {
        let highlight = NewHighlight {
            chapter,
            start,
            end: start + 4,
            color: HighlightColor::Yellow,
            note: None,
        };
        made.push(core.create_highlight(&library, book, &highlight).unwrap());
    }
    let detail = core.book(&library, book).unwrap();
    assert_eq!(detail.annotations.len(), 200);
    for annotation in &made {
        assert_eq!(annotation.text, "word");
        let shown = detail.annotations.iter().find(|a| a.id == annotation.id);
        assert_eq!(shown, Some(annotation));
    }
    // A change and a delete find their highlight among the others.
    core.update_highlight(
        &library,
        book,
        &made[100].id,
        &HighlightChange::both(Some("A note".into()), HighlightColor::Blue),
    )
    .unwrap();
    core.delete_highlight(&library, book, &made[0].id).unwrap();
    let detail = core.book(&library, book).unwrap();
    assert_eq!(detail.annotations.len(), 199);
    let changed = detail
        .annotations
        .iter()
        .find(|a| a.id == made[100].id)
        .unwrap();
    assert_eq!(changed.note.as_deref(), Some("A note"));
    assert_eq!(changed.color, HighlightColor::Blue);
}

#[test]
fn sec_a_book_on_many_shelves_changes_one_shelf_at_a_time() {
    // One book on many shelves: each `set_shelf` reads the one row of its shelf.
    let (_dir, core, library, book) = core_with_a_book();
    for i in 0..300 {
        core.set_shelf(&library, book, &format!("Shelf {i}"), true)
            .unwrap();
    }
    // A second add and a removal of a shelf that the book is not on change nothing.
    core.set_shelf(&library, book, "Shelf 7", true).unwrap();
    core.set_shelf(&library, book, "Shelf 300", false).unwrap();
    core.set_shelf(&library, book, "Shelf 8", false).unwrap();
    let shelves = core.book(&library, book).unwrap().row.shelves;
    assert_eq!(shelves.len(), 299);
    assert!(shelves.iter().any(|s| s == "Shelf 7"));
    assert!(!shelves.iter().any(|s| s == "Shelf 8"));
    let missing = core.set_shelf(&library, BookId(book.0 + 1), "Shelf 1", true);
    assert_eq!(missing.unwrap_err().kind, ryn_api::ErrorKind::NotFound);
}

/// The close of the libraries empties the reader (`ReadingFields::empty_reader`): the next
/// open of the reader reads the book file again.
#[test]
fn the_close_of_the_libraries_empties_the_reader() {
    let (_dir, core, library, book) = core_with_a_book();
    core.open_reader(&library, book).unwrap();
    let has_open =
        || ryn_reading::reader::doors::reader_has_open(core.as_reading(), &library, book);
    assert!(has_open());
    core.close_all();
    assert!(!has_open(), "the reader kept the book after the close");
}
