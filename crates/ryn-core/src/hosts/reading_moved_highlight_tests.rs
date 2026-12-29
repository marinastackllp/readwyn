use super::*;

use std::sync::Arc;

use ryn_api::{Annotation, AnnotationAnchor, HighlightColor, NewHighlight};
use ryn_fixtures::books::BookSpec;

use crate::store_error;
use crate::test_support::core_with_a_book;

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
    let mut spec = BookSpec::new("Tide Book", "Tide Author");
    spec.chapters = vec![ryn_fixtures::books::prose(1, 6, 4)];
    let (_dir, core, library, book) = core_with_a_book(Arc::new(ryn_store::SystemClock), &spec);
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
        .put_highlight(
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
    assert_eq!(now.text, made.text);
    assert_eq!(now.modified, made.modified);
    assert_eq!(now.color, made.color);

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
