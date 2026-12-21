//! The notes of a book in the reader: the footnote dialog, Go to the note, and the printed
//! notes at the end of a chapter.

use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;

/// A run of text at `start`, with the link `link`.
fn run(text: &str, start: u32, link: Option<LinkTarget>) -> Inline {
    Inline::Text(StyledRun {
        text: text.into(),
        start,
        style: RunStyle {
            scale: 1.0,
            ..RunStyle::default()
        },
        link: link.map(std::sync::Arc::new),
        ..Default::default()
    })
}

/// The chapter prints its footnotes, and "Go to the note" goes to the printed note with the
/// caret of the screen reader on its first character. The place of the note is the start of
/// its `aside`, before its text: a caret there is in no run, and the document put it at the
/// start of the chapter.
#[test]
fn go_to_the_note_puts_the_caret_on_the_first_character_of_the_printed_note() {
    let mut cx = TestAppContext::single();
    let mut chapter = chapter(PROSE, 40, vec![]);
    let prose = PROSE.chars().count() as u32;
    let aside = chapter.length;
    let note = "The Via Sistina runs from the top of the Spanish Steps in Rome.";
    let start = aside + 1;
    let link = LinkTarget {
        chapter: 0,
        offset: aside,
        footnote: Some(note.into()),
        web: None,
    };
    if let RenderBlock::Text(block) = &mut chapter.blocks[0] {
        block.inlines.push(run("1", prose, Some(link)));
    }
    chapter.blocks.push(RenderBlock::Rule {
        offset: aside,
        width: None,
        space: None,
    });
    chapter.blocks.push(RenderBlock::Text(TextBlock {
        scale: 0.78,
        margin_left: 1.4,
        marker: Some("1".into()),
        inlines: vec![run(note, start, None)],
        ..TextBlock::default()
    }));
    chapter.length = start + note.chars().count() as u32;
    let book = reader_book("Middlemarch", &chapter, 3);
    let mut backend = middlemarch();
    backend.reader_settings.page_turn = PageTurn::None;
    let (view, vcx) = open_reader(&mut cx, backend, book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    for _ in 0..20_000 {
        if read_reader(&view, vcx, |r| r.layout(0).is_some_and(|l| l.complete)) {
            break;
        }
        vcx.executor()
            .advance_clock(std::time::Duration::from_millis(4));
        vcx.run_until_parked();
    }
    settle(vcx);
    update_reader(&view, vcx, |r, _, cx| {
        assert!(r.open_first_footnote(cx));
    });
    let go = bounds(vcx, "footnote-go");
    vcx.simulate_click(go.center(), gpui::Modifiers::none());
    settle(vcx);
    assert_eq!(
        caret(&view, vcx),
        Some((0, start)),
        "the caret is on the note"
    );
    let (spread, per, page) = read_reader(&view, vcx, |r| {
        (
            r.model.place.spread.page,
            r.pages_per_spread(),
            r.layout(0).map(|l| l.page_for_offset(start)),
        )
    });
    assert!(
        page.is_some_and(|p| (spread..spread + per).contains(&p)),
        "the spread {spread} shows the page {page:?} of the note"
    );
}

/// The note is a paragraph, for which Orca says no role: as a node of the role footnote,
/// Orca said "footnote." after the note, as a word of it.
#[test]
fn the_note_of_the_footnote_dialog_is_a_paragraph() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    let note = "The tide tables came from the harbour office twice a year.";
    update_reader(&view, vcx, |r, _, cx| {
        r.popovers.footnote = Some(note.to_owned());
        cx.notify();
    });
    settle(vcx);
    assert_eq!(focused(vcx), Some((Role::Paragraph, note.to_owned())));
    let nodes = tree(vcx);
    assert!(
        !nodes.values().any(|n| n.role() == Role::DocFootnote),
        "no node of the role footnote"
    );
}

const NOTE: &str = "The Via Sistina runs from the top of the Spanish Steps in Rome.";

/// The reader of a long chapter of Middlemarch whose first paragraph has the footnote
/// reference "1", and that prints the note after its text, under the rule of the notes, as
/// `ryn-reader` builds it. 1280 × 800 px, the tree for screen readers, no animation of a
/// turn. It returns the offset of the first character of the note.
fn open_with_note(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext, u32) {
    let mut chapter = chapter(PROSE, 40, vec![]);
    let prose = PROSE.chars().count() as u32;
    let aside = chapter.length;
    let start = aside + 1;
    let link = LinkTarget {
        chapter: 0,
        offset: aside,
        footnote: Some(NOTE.into()),
        web: None,
    };
    if let RenderBlock::Text(block) = &mut chapter.blocks[0] {
        block.inlines.push(run("1", prose, Some(link)));
    }
    chapter.blocks.push(RenderBlock::Rule {
        offset: aside,
        width: None,
        space: None,
    });
    chapter.blocks.push(RenderBlock::Text(TextBlock {
        scale: 0.78,
        margin_left: 1.4,
        marker: Some("1".into()),
        inlines: vec![run(NOTE, start, None)],
        ..TextBlock::default()
    }));
    chapter.length = start + NOTE.chars().count() as u32;
    let book = reader_book("Middlemarch", &chapter, 3);
    let mut backend = middlemarch();
    backend.reader_settings.page_turn = PageTurn::None;
    let (view, vcx) = open_reader(cx, backend, book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    lay_out_or_stop(&view, vcx);
    (view, vcx, start)
}

/// Item 4 of the wrap-up (`ReaderFootnoteEnd.dc.html`): the notes of a chapter start with a
/// short rule at the left of the column and the heading "Notes", which is no text of the
/// book.
#[test]
fn the_printed_notes_start_with_a_rule_at_the_left_and_the_heading_notes() {
    let mut cx = TestAppContext::single();
    let (view, vcx, start) = open_with_note(&mut cx);
    let (rule, heading, note_top) = read_reader(&view, vcx, |r| {
        let layout = r.layout(0)?;
        let page = layout.pages.get(layout.page_for_offset(start))?;
        let heading = page
            .lines
            .iter()
            .find(|line| line.fragments.is_empty() && line.marker.is_some())?;
        let note = page
            .lines
            .iter()
            .find(|line| line.fragments.first().is_some_and(|f| f.start == start))?;
        Some((
            page.rules.first().copied()?,
            (heading.top, heading.marker.as_ref().map(|m| m.text.clone())),
            note.top,
        ))
    })
    .expect("the rule, the heading, and the note on the page of the note");
    assert_eq!(rule.x, 0.0, "the rule is at the left of the column");
    assert!(
        rule.width > 60.0 && rule.width < 200.0,
        "the short rule: {}",
        rule.width
    );
    assert_eq!(heading.1.as_deref(), Some("Notes"));
    assert!(rule.y < heading.0 && heading.0 < note_top);
}

/// Item 4 of the wrap-up (`ReaderFootnoteEnd.dc.html`, `.fnote.go`): the note that "Go to
/// the note" reached has the accent wash, until a click on the page or a turn.
#[test]
fn go_to_the_note_washes_the_note_until_a_click_on_the_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx, start) = open_with_note(&mut cx);
    update_reader(&view, vcx, |r, _, cx| {
        assert!(r.open_first_footnote(cx));
    });
    let go = bounds(vcx, "footnote-go");
    vcx.simulate_click(go.center(), gpui::Modifiers::none());
    settle(vcx);
    let end = start + NOTE.chars().count() as u32;
    assert_eq!(
        read_reader(&view, vcx, |r| r.model.place.note_wash.clone()),
        Some((0, start..end)),
        "the note has the wash"
    );
    // A click on the page ends it.
    let page = bounds(vcx, "reader-spread");
    vcx.simulate_click(page.center(), gpui::Modifiers::none());
    settle(vcx);
    assert_eq!(
        read_reader(&view, vcx, |r| r.model.place.note_wash.clone()),
        None
    );
}
