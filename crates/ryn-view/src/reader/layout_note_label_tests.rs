//! The label of a printed note (`ReaderFootnoteEnd.dc.html`, `.fnote .lb`): a label of the
//! note, not a list marker. The page draws it in the UI face, weight 600, in accent-ink,
//! 12 px of the board, at the left of the room of the label.

use super::tests::{FakeMeasure, paragraph, run};
use super::*;
use ryn_api::LinkTarget;

fn chapter(blocks: Vec<RenderBlock>) -> RenderChapter {
    RenderChapter {
        index: 0,
        path: "c.xhtml".into(),
        blocks,
        length: 1000,
        ..Default::default()
    }
}

/// A paragraph with the reference "1" to the note at `note`, the rule and the printed note
/// with its label as `ryn-reader` gives them, then a list item with the marker "1.".
fn notes_chapter() -> RenderChapter {
    let mut reference = paragraph("The keeper checked them every morning.", 0);
    if let Inline::Text(mut note) = run("1", 38) {
        note.link = Some(std::sync::Arc::new(LinkTarget {
            chapter: 0,
            offset: 40,
            footnote: Some("The tide tables.".into()),
            ..LinkTarget::default()
        }));
        reference.inlines.push(Inline::Text(note));
    }
    chapter(vec![
        RenderBlock::Text(reference),
        RenderBlock::Rule {
            offset: 40,
            width: None,
            space: None,
        },
        // The `aside` starts before its text.
        RenderBlock::Text(TextBlock {
            marker: Some("1".into()),
            margin_left: 1.4,
            scale: 14.5 / 18.5,
            ..paragraph("The tide tables.", 42)
        }),
        RenderBlock::Text(TextBlock {
            marker: Some("1.".into()),
            margin_left: 1.4,
            role: ryn_api::BlockRole::ListItem,
            ..paragraph("A list item.", 60)
        }),
    ])
}

fn marker_of(page: &Page, start: u32) -> Marker {
    page.lines
        .iter()
        .find(|line| line.fragments.first().is_some_and(|f| f.start == start))
        .and_then(|line| line.marker.clone())
        .expect("a line with a marker")
}

#[test]
fn the_label_of_a_printed_note_is_a_note_label_at_the_left_of_its_room() {
    // The size of the text of the board: 1 px of the board is 1 px.
    let config = LayoutConfig {
        width: 400.0,
        height: 2000.0,
        font_size: 18.5,
        line_spacing: 1.5,
        hyphenate: false,
    };
    let layout = paginate(&notes_chapter(), &config, &FakeMeasure);
    let page = &layout.pages[0];
    let label = marker_of(page, 42);
    assert_eq!(label.text, "1");
    assert!(label.note, "the label of a printed note");
    assert_eq!(label.x, 0.0, "at the left of the column");
    assert!(
        (label.size - 12.0).abs() < 0.01,
        "12 px of the board: {}",
        label.size
    );
    // A list marker stays a marker of the text, before its item.
    let item = marker_of(page, 60);
    assert!(!item.note, "a list marker");
    assert!((item.size - 18.5).abs() < 0.01);
}

#[test]
fn the_label_of_a_printed_note_scales_with_the_text() {
    let config = LayoutConfig {
        width: 400.0,
        height: 2000.0,
        font_size: 37.0,
        line_spacing: 1.5,
        hyphenate: false,
    };
    let layout = paginate(&notes_chapter(), &config, &FakeMeasure);
    let label = marker_of(&layout.pages[0], 42);
    assert!(label.note);
    assert!((label.size - 24.0).abs() < 0.01, "{}", label.size);
}
