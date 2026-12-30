use std::sync::Arc;

use ryn_api::{
    AnnotationAnchor, AnnotationKind, ApiError, BookId, FileId, LibraryId, ReaderBook,
    ReaderSettings,
};

use super::super::source::{OutsideFile, Source};
use super::*;
use crate::book::tests::middlemarch;
use crate::reader::layout::{ChapterLayout, Page};

fn model() -> ReaderModel {
    ReaderModel::new(
        Source::Library(LibraryId("a".into())),
        ReaderBook {
            book: BookId(1),
            title: "Middlemarch".into(),
            chapters: vec!["one".into(), "two".into()],
            chapter_lengths: vec![100, 200],
            toc: vec![TocEntry {
                title: "Book II".into(),
                depth: 0,
                chapter: 1,
                offset: 0,
            }],
            position: None,
            language: None,
            bookmarks: vec![],
            opened_from_device: None,
        },
        ReaderSettings::default(),
    )
}

fn highlight(id: &str, chapter: &str, start: u32) -> Annotation {
    Annotation {
        id: id.into(),
        source: "mac".into(),
        kind: AnnotationKind::Highlight,
        color: HighlightColor::Yellow,
        text: format!("The words of {id}"),
        note: None,
        chapter_title: None,
        chapter_index: None,
        chapter_progress: 0.0,
        created: None,
        modified: None,
        context: None,
        anchor: Some(AnnotationAnchor {
            chapter: chapter.into(),
            start,
            end: start + 10,
            ..AnnotationAnchor::default()
        }),
        location: None,
        page: None,
    }
}

fn unplaced(id: &str) -> Annotation {
    Annotation {
        anchor: None,
        ..highlight(id, "one", 0)
    }
}

#[test]
fn the_rows_are_the_placed_highlights_in_reading_order() {
    let model = model();
    let mut prelude = highlight("prelude", "one", 40);
    prelude.chapter_title = Some("Prelude".into());
    prelude.page = Some(PageNumber::Print("3".into()));
    prelude.note = Some("The whole book in one sentence.".into());
    prelude.color = HighlightColor::Pink;
    let later = highlight("later", "two", 50);
    let rows = model.highlight_rows(&[later.clone(), unplaced("kobo"), prelude.clone()]);
    assert_eq!(
        rows.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
        ["prelude", "later"]
    );
    let first = &rows[0];
    assert_eq!(first.chapter, "Prelude");
    assert_eq!(first.page.as_deref(), Some("p. 3"));
    assert_eq!((first.chapter_index, first.offset), (0, 40));
    assert_eq!(
        first.spoken,
        "Pink highlight, Prelude, page 3: The words of prelude. Note: The whole book in one sentence."
    );
    assert_eq!(
        first.placed,
        Some(PlacedHighlight {
            id: "prelude".into(),
            start: 40,
            end: 50,
            color: HighlightColor::Pink,
            note: Some("The whole book in one sentence.".into()),
        })
    );
    let second = &rows[1];
    assert_eq!(second.chapter, "Book II");
    assert_eq!(second.page, None);
    assert_eq!(
        second.spoken,
        "Yellow highlight, Book II: The words of later"
    );
}

#[test]
fn the_focus_goes_to_the_first_highlight_at_or_after_the_reading_place() {
    let mut model = model();
    let rows = model.highlight_rows(&[
        highlight("a", "one", 10),
        highlight("b", "two", 20),
        highlight("c", "two", 90),
    ]);
    model.place.spread.chapter = 1;
    model.place.held.wait_for(Some(30));
    assert_eq!(model.highlight_row_here(&rows), Some(2));
    model.place.held.wait_for(Some(20));
    assert_eq!(model.highlight_row_here(&rows), Some(1), "at the place");
    model.place.held.wait_for(Some(95));
    assert_eq!(
        model.highlight_row_here(&rows),
        Some(2),
        "else the last row"
    );
    model.place.spread.chapter = 0;
    model.place.held.wait_for(Some(0));
    assert_eq!(model.highlight_row_here(&rows), Some(0));
    assert_eq!(model.highlight_row_here(&[]), None);
}

#[test]
fn a_book_of_a_library_has_the_tab_and_a_book_without_a_library_has_none() {
    assert!(model().has_highlights_tab());

    let mut opened = model();
    opened.doc.file = Some(OutsideFile::new(
        FileId(1),
        "/cache/copy.epub".into(),
        Vec::new(),
    ));
    assert!(!opened.has_highlights_tab(), "an opened file");
}

#[test]
fn a_reply_of_an_earlier_load_changes_nothing() {
    let target = BookTarget {
        library: LibraryId("a".into()),
        book: BookId(1),
    };
    let mut tab = HighlightsTab::default();
    assert!(tab.waits());
    assert_eq!(tab.request(None), None);
    let first = tab.request(Some(target.clone())).expect("a request");
    let second = tab.request(Some(target.clone())).expect("a request");
    assert_eq!(
        tab.apply(&first, Err(ApiError::other("late"))),
        HighlightsApplied::Stale
    );
    assert!(tab.waits());
    assert_eq!(
        tab.apply(&second, Err(ApiError::other("gone"))),
        HighlightsApplied::Failed(ApiError::other("gone"))
    );
    assert!(!tab.waits(), "a failed load ends the wait");
    assert_eq!(tab.not_loaded(), Some("gone"));
    assert!(tab.annotations().is_empty());

    let again = tab.request(Some(target)).expect("a request");
    assert_eq!(tab.not_loaded(), None, "\"Try again\" ends the error");
    assert!(tab.waits());
    let mut detail = middlemarch();
    detail.annotations = vec![highlight("h", "one", 10)];
    let shown = detail.annotations.clone();
    assert_eq!(tab.apply(&again, Ok(detail)), HighlightsApplied::Shown);
    assert_eq!(tab.annotations(), shown);
}

#[test]
fn a_highlight_of_a_chapter_without_counted_pages_gives_the_estimate_of_the_library() {
    let model = model();
    let mut wadded = highlight("wadded", "two", 50);
    wadded.chapter_title = Some("Book II · Chapter XX".into());
    wadded.page = Some(PageNumber::Estimated { page: 196, of: 880 });
    wadded.note = Some("The joke lands harder on the second read.".into());
    let mut kobo = Annotation {
        anchor: None,
        chapter_index: Some(1),
        chapter_progress: 0.5,
        ..highlight("kobo", "two", 0)
    };
    kobo.page = Some(PageNumber::Estimated { page: 201, of: 880 });
    let rows = model.highlight_rows(&[wadded, kobo]);
    assert_eq!(
        rows.iter().map(|r| r.page.as_deref()).collect::<Vec<_>>(),
        [Some("~p. 196"), Some("~p. 201")]
    );
    assert_eq!(
        rows[0].spoken,
        "Yellow highlight, Book II · Chapter XX, page about 196: The words of wadded. \
         Note: The joke lands harder on the second read."
    );
    let mut counted = self::model();
    let page = |start: u32| {
        Arc::new(Page {
            start,
            end: start + 50,
            ..Page::default()
        })
    };
    counted.pages.layouts.insert(
        0,
        Arc::new(ChapterLayout {
            pages: vec![page(0), page(50)],
            complete: true,
        }),
    );
    counted.pages.counts.insert(0, 2);
    let mut known = highlight("known", "one", 60);
    known.page = Some(PageNumber::Estimated { page: 9, of: 880 });
    let rows = counted.highlight_rows(&[known]);
    assert_eq!(rows[0].page.as_deref(), Some("p. 2"));
}
