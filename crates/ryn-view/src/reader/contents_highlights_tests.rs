//! The tab Highlights of the contents panel (`ReaderHighlights.dc.html`): the rows, their
//! order, their words for a screen reader, and the load of the highlights.

use ryn_api::{
    AnnotationAnchor, AnnotationKind, ApiError, BookId, LibraryId, ReaderBook, ReaderSettings,
};

use super::super::source::Source;
use super::*;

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

/// A highlight of a Kobo that this copy of the book does not have.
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
    // Without a title of its own, the row takes the entry of the contents that holds it;
    // without page counts, it has no page.
    let second = &rows[1];
    assert_eq!(second.chapter, "Book II");
    assert_eq!(second.page, None);
    assert_eq!(
        second.spoken,
        "Yellow highlight, Book II: The words of later"
    );
}

#[test]
fn an_estimated_page_says_about() {
    assert_eq!(RowPage::About(196).label(), "~p. 196");
    assert_eq!(
        spoken_highlight_row(
            HighlightColor::Blue,
            "Book II · Chapter XX",
            Some(&RowPage::About(196)),
            "As it is, the quickest of us walk about well wadded with stupidity.",
            Some("The joke lands harder on the second read."),
        ),
        "Blue highlight, Book II · Chapter XX, page about 196: As it is, the quickest of us walk \
         about well wadded with stupidity. Note: The joke lands harder on the second read."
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
    model.place.target = Some(30);
    assert_eq!(model.highlight_row_here(&rows), Some(2));
    model.place.target = Some(95);
    assert_eq!(
        model.highlight_row_here(&rows),
        Some(2),
        "else the last row"
    );
    model.place.spread.chapter = 0;
    model.place.target = Some(0);
    assert_eq!(model.highlight_row_here(&rows), Some(0));
    assert_eq!(model.highlight_row_here(&[]), None);
}

#[test]
fn a_book_of_a_library_has_the_tab_and_a_book_without_a_library_has_none() {
    assert!(model().has_highlights_tab());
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
    let second = tab.request(Some(target)).expect("a request");
    assert_eq!(
        tab.apply(&first, Err(ApiError::other("late"))),
        HighlightsApplied::Stale
    );
    assert!(tab.waits());
    assert_eq!(
        tab.apply(&second, Err(ApiError::other("gone"))),
        HighlightsApplied::Failed("gone".into())
    );
    assert!(!tab.waits(), "a failed load ends the wait");
    assert!(tab.annotations().is_empty());
}

/// A highlight of a chapter whose pages are not counted yet gives the estimate of the
/// library ("~p. 196"), as the Highlights tab of the book page does. It gave no page, and a
/// highlight at the start of a laid-out chapter said "p. 1" after "p. 3" and "p. 7"
/// (`ReaderHighlights.dc.html`).
#[test]
fn a_highlight_of_a_chapter_without_counted_pages_gives_the_estimate_of_the_library() {
    let model = model();
    let mut wadded = highlight("wadded", "two", 50);
    wadded.chapter_title = Some("Book II · Chapter XX".into());
    wadded.page = Some(PageNumber::Estimated { page: 196, of: 880 });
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
        "Yellow highlight, Book II · Chapter XX, page about 196: The words of wadded"
    );
}
