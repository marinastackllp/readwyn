//! The shapes of the pages near the spread (`ryn_ui::reader::shapes`): a page turn paints
//! the shapes that the reader made between frames.

use crate::common;

use common::*;
use gpui::{SharedString, TestAppContext, TextRun, font, px, rgb};
use ryn_ui::reader::shapes::{PREPARE_DELAY, Shapes};
use ryn_view::reader::pages::spread_need;

fn run(text: &str) -> TextRun {
    TextRun {
        len: text.len(),
        font: font("Helvetica"),
        color: rgb(0x222222).into(),
        background_color: None,
        underline: None,
        strikethrough: None,
    }
}

#[test]
fn a_shape_is_kept_while_it_is_used_and_goes_after_three_preparations_without_use() {
    let mut cx = TestAppContext::single();
    let window = cx.add_empty_window();
    window.update(|window, _| {
        let mut shapes = Shapes::default();
        let text = SharedString::from("The quick fox");
        let first = shapes.shape(text.clone(), px(19.), run(&text), window);
        let again = shapes.shape(text.clone(), px(19.), run(&text), window);
        assert_eq!(shapes.len(), 1, "the second request takes the kept shape");
        assert_eq!(first.width, again.width);
        // Another size is another shape.
        shapes.shape(text.clone(), px(24.), run(&text), window);
        assert_eq!(shapes.len(), 2);
        // A shape that a paint uses in each preparation stays.
        for _ in 0..5 {
            shapes.next_generation();
            shapes.shape(text.clone(), px(19.), run(&text), window);
        }
        assert_eq!(
            shapes.len(),
            1,
            "the unused shape went; the used one stayed"
        );
        for _ in 0..4 {
            shapes.next_generation();
        }
        assert!(shapes.is_empty(), "a shape that nothing uses goes");
    });
}

/// A turn to the next spread lays out the pages up to the spread after it
/// (`spread_need`). The preparation between frames lays them out first, so the first
/// frame of the turn paginates nothing. It starts `PREPARE_DELAY` after the frame that
/// asked for it: the frame that shows a new spread does not wait for it (`docs/reading/reader.md`,
/// "The shapes of the pages").
#[test]
fn the_preparation_lays_out_the_pages_that_a_turn_to_the_next_spread_needs() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 200, vec![]);
    let book = reader_book("Middlemarch", &chapter, 3);
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (view, vcx) = open_reader(&mut cx, fake, book, chapter, 1280., 800.);
    settle(vcx);
    let state = |vcx: &mut gpui::VisualTestContext| {
        read_reader(&view, vcx, |r| {
            let per = r.model.pages.pages_per_spread();
            let next = r.model.next_spread().expect("a next spread");
            let layout = r.layout(0).expect("the layout of the chapter");
            (layout.complete, layout.has(spread_need(next, per)))
        })
    };
    let (complete, ready) = state(vcx);
    assert!(!complete, "the chapter is longer than the pages laid out");
    assert!(!ready, "the preparation waits until the frame is out");
    vcx.executor().advance_clock(PREPARE_DELAY);
    settle(vcx);
    let (_, ready) = state(vcx);
    assert!(
        ready,
        "the pages of the turn to the next spread are laid out"
    );
}

/// A spread at the end of a chapter: the next spread is in the next chapter. The
/// preparation asks for that chapter, and lays it out when it arrives, so the first frame
/// of the turn into it paginates nothing (`docs/reading/reader.md`, "The shapes of the
/// pages"). The counting of the pages starts at chapter 0: it reaches chapter 301 much
/// later.
#[test]
fn the_preparation_lays_out_the_next_chapter_at_the_end_of_a_chapter() {
    let mut cx = TestAppContext::single();
    // One paragraph: each chapter has one page.
    let chapter = chapter(PROSE, 1, vec![]);
    let mut book = reader_book("Middlemarch", &chapter, 3);
    book.chapters = (0..400).map(|c| format!("c{c}.xhtml")).collect();
    book.chapter_lengths = vec![chapter.length; 400];
    book.position = Some(ryn_api::ReadingPosition {
        chapter: "c300.xhtml".into(),
        offset: 0,
    });
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.reader = Some((book, chapter));
    let (view, vcx) = open(&mut cx, fake, ryn_api::Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.select_book(ryn_api::BookId(1), cx));
    update(&view, vcx, |v, w, cx| v.open_reader(w, cx));
    settle(vcx);
    let next_ready = |vcx: &mut gpui::VisualTestContext| {
        read_reader(&view, vcx, |r| {
            let per = r.model.pages.pages_per_spread();
            let next = r.model.next_spread().expect("a next spread");
            assert_eq!(next.chapter, 301, "the next spread is in the next chapter");
            r.layout(301).is_some_and(|l| l.has(spread_need(next, per)))
        })
    };
    assert!(
        !next_ready(vcx),
        "the preparation waits until the frame is out"
    );
    // The first preparation asks for chapter 31; the second one lays it out.
    for _ in 0..2 {
        vcx.executor().advance_clock(PREPARE_DELAY);
        settle(vcx);
    }
    assert!(
        next_ready(vcx),
        "the next chapter is laid out before the turn"
    );
}
