//! "Export" of the highlights of a book writes a highlight that is not in this copy of the
//! book (another edition) under "Not found in this copy", as the list of the app shows it,
//! not under the heading of the last chapter (`docs/features.md` row 10).

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{
    Annotation, AnnotationKind, BookId, ExportFormat, HighlightColor, PageNumber, export_highlights,
};
use support::Env;

const DUNE: BookId = BookId(1);

fn annotation(id: &str, source: &str, text: &str) -> Annotation {
    Annotation {
        id: id.to_owned(),
        source: source.to_owned(),
        kind: AnnotationKind::Highlight,
        color: HighlightColor::Yellow,
        text: text.to_owned(),
        note: None,
        chapter_title: None,
        chapter_index: None,
        chapter_progress: 0.0,
        created: None,
        modified: None,
        context: None,
        anchor: None,
        location: None,
        page: None,
    }
}

#[test]
fn an_export_writes_a_highlight_that_is_not_in_this_copy_under_no_chapter_of_the_book() {
    let env = Env::new();
    let lib = env.imported();
    let mut detail = env.core.book(&lib, DUNE).unwrap();

    // A highlight of the last chapter, in this copy of the book.
    let mut placed = annotation("mac-1", "mac", "The spice must flow.");
    placed.chapter_title = Some("The Desert".to_owned());
    placed.chapter_index = Some(1);
    placed.chapter_progress = 0.5;
    placed.page = Some(PageNumber::Print("212".to_owned()));
    // A highlight from `My Clippings.txt` of the Kindle whose text this copy does not
    // have: no anchor, no page, no context, and no chapter (`docs/features.md` row 10,
    // "Not found in this copy"). The cache lists it last.
    let unplaced = annotation(
        "kindle-1",
        "kindle",
        "A line that only the other edition has.",
    );
    assert!(unplaced.is_unplaced() && !placed.is_unplaced());
    detail.annotations = vec![placed, unplaced];

    let export = export_highlights(&detail, ExportFormat::Markdown);
    let at = export
        .text
        .find("A line that only the other edition has.")
        .expect("the export has the highlight");
    // The heading that the highlight stands under: the last heading line before it.
    let heading = export.text[..at]
        .lines()
        .rfind(|line| line.starts_with("## "));
    assert_ne!(
        heading,
        Some("## The Desert"),
        "the highlight that is not in this copy of the book is written under the chapter \
         \"The Desert\":\n{}",
        export.text
    );
}
