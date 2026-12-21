//! The fonts that the reader adds, in a test binary of its own: the app keeps them for the
//! process, so a tile of this test would move the rows of the other tests of the panel.

mod common;

use common::*;
use gpui::{Modifiers, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::reader::ReaderPanel;

#[test]
fn an_added_font_shows_as_a_tile_and_a_failed_file_gives_a_message() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 40, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (view, vcx) = open_reader(&mut cx, fake, book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_panel(ReaderPanel::Settings, cx)
    });
    click(vcx, "reader-customize".into());
    let before = read_reader(&view, vcx, |r| r.model.doc.settings);

    update_reader(&view, vcx, |r, _, cx| {
        r.add_font_files(vec!["/tmp/notes.ttf".into()], cx)
    });
    let message = read_reader(&view, vcx, |r| r.model.doc.font_error.clone()).unwrap();
    assert_eq!(
        message,
        "Could not add “notes.ttf”. This file is not a font."
    );
    assert_eq!(read_reader(&view, vcx, |r| r.model.doc.settings), before);
    assert!(drawn(vcx, "reader-font-help".into()));

    update_reader(&view, vcx, |r, _, cx| {
        r.add_font_files(vec!["/tmp/booker.ttf".into()], cx)
    });
    assert_eq!(
        read_reader(&view, vcx, |r| r.model.doc.font_error.clone()),
        None
    );
    let font = read_reader(&view, vcx, |r| r.model.doc.settings.font);
    assert_eq!(font, ReaderFont::Added(77));
    assert_eq!(read_reader(&view, vcx, |r| r.family()), "Booker");
    let index = ReaderFont::ALL.len();
    assert!(drawn(vcx, format!("reader-choice Font {index}")));

    click(vcx, format!("reader-font-remove {index}"));
    let settings = read_reader(&view, vcx, |r| r.model.doc.settings);
    assert_eq!(settings.font, ReaderFont::Literata, "the font of the style");
    assert_eq!(settings.selected_style(), Some(ReaderStyle::Classic));
    assert!(!ryn_ui::fonts::added().contains(&font));
}

fn click(vcx: &mut VisualTestContext, selector: String) {
    let at = bounds(vcx, leak(selector)).center();
    vcx.simulate_click(at, Modifiers::none());
    settle(vcx);
}
