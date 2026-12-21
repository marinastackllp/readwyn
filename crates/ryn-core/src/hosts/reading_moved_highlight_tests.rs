// A highlight that the reader finds again after a change of the book file is stored at
// its new place (`docs/storage.md`, "Highlight anchors"). Before the fix, the reader
// showed the highlight at its new place, and the store kept the old anchor: each build of
// the chapter searched for it again, and the lists of the highlights ("Show in book", the
// contents panel) used the old offsets.

use super::*;

use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{Annotation, AnnotationAnchor, HighlightColor, NewHighlight};
use ryn_fixtures::books::BookSpec;

use crate::store_error;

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
    let mut spec = BookSpec::new("Tide Book", "Tide Author");
    spec.chapters = vec![ryn_fixtures::books::prose(1, 6, 4)];
    let file = dir.path().join("tide.epub");
    std::fs::write(&file, ryn_fixtures::books::epub(&spec)).unwrap();
    let report = core.add_books(&library, &[file]).unwrap();
    assert_eq!(report.added.len(), 1);
    let book = report.added[0];
    (dir, core, library, book)
}

fn stored(core: &Core, library: &LibraryId, book: BookId, id: &str) -> Annotation {
    core.with_store(library, |store| {
        store
            .cache()
            .annotation(book, id)
            .map_err(store_error)
            .map(|a| a.expect("the highlight is stored"))
    })
    .unwrap()
}

#[test]
fn a_highlight_found_at_a_new_place_is_stored_there() {
    let (_dir, core, library, book) = core_with_a_book();
    // A highlight in the middle of the chapter with the most text.
    let (chapter, start) = {
        let (doc, _) = core.as_reading().open_doc(&library, book).unwrap();
        let doc = doc.lock();
        let lengths = doc.chapter_lengths();
        let chapter = (0..lengths.len()).max_by_key(|i| lengths[*i]).unwrap();
        (chapter as u32, lengths[chapter] / 2)
    };
    let made = core
        .as_reading()
        .make_highlight(
            &library,
            book,
            &NewHighlight {
                chapter,
                start,
                end: start + 12,
                color: HighlightColor::Yellow,
                note: None,
            },
        )
        .unwrap();
    let anchor = made
        .anchor
        .clone()
        .expect("a highlight of the reader has an anchor");
    // The highlight of an older edition of the book: another file, other offsets.
    let old = AnnotationAnchor {
        book_hash: "an-older-edition".to_owned(),
        start: anchor.start + 40,
        end: anchor.end + 40,
        ..anchor.clone()
    };
    core.as_reading()
        .remove_highlight(&library, book, &made.id)
        .unwrap();
    core.as_reading()
        .put_back_highlight(
            &library,
            book,
            &Annotation {
                anchor: Some(old),
                ..made.clone()
            },
        )
        .unwrap();

    let render = core
        .as_reading()
        .render_chapter(&library, book, chapter)
        .unwrap();
    let placed = render
        .highlights
        .iter()
        .find(|h| h.id == made.id)
        .expect("the reader finds the highlight");
    assert_eq!((placed.start, placed.end), (anchor.start, anchor.end));
    let now = stored(&core, &library, book, &made.id);
    assert_eq!(
        now.anchor.as_ref(),
        Some(&anchor),
        "the store keeps the anchor of the older edition"
    );
    // The fields of the user stay.
    assert_eq!(now.text, made.text);
    assert_eq!(now.modified, made.modified);
    assert_eq!(now.color, made.color);

    // The next build places the highlight by its stored anchor, and writes nothing.
    let before = core
        .with_store(&library, |store| Ok(store.version()))
        .unwrap();
    core.as_reading()
        .render_chapter(&library, book, chapter)
        .unwrap();
    let after = core
        .with_store(&library, |store| Ok(store.version()))
        .unwrap();
    assert_eq!(before, after, "a build of the chapter wrote a record");
}
