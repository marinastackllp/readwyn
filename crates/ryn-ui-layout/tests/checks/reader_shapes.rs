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
        shapes.shape(text.clone(), px(24.), run(&text), window);
        assert_eq!(shapes.len(), 2);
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

/// The counting of the pages also lays out a chapter. The counts are known here, as in a book that
/// was open before, so only the preparation lays the next chapter out.
#[test]
fn the_preparation_lays_out_the_next_chapter_at_the_end_of_a_chapter() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 1, vec![]);
    let mut book = reader_book("Middlemarch", &chapter, 3);
    book.chapters = (0..2).map(|c| format!("c{c}.xhtml")).collect();
    book.chapter_lengths = vec![chapter.length; 2];
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.reader = Some((book, chapter));
    let (view, vcx) = open(&mut cx, fake, ryn_api::Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.select_book(ryn_api::BookId(1), cx));
    update(&view, vcx, |v, w, cx| v.open_reader(w, cx));
    settle(vcx);
    update_reader(&view, vcx, |r, _, _| {
        r.model.pages.counts = [(0, 1), (1, 1)].into();
    });
    redraw(vcx);
    let next_ready = |vcx: &mut gpui::VisualTestContext| {
        read_reader(&view, vcx, |r| {
            let per = r.model.pages.pages_per_spread();
            let next = r.model.next_spread().expect("a next spread");
            assert_eq!(next.chapter, 1, "the next spread is in the next chapter");
            r.layout(1).is_some_and(|l| l.has(spread_need(next, per)))
        })
    };
    assert!(
        !next_ready(vcx),
        "the preparation waits until the frame is out"
    );
    for _ in 0..2 {
        vcx.executor().advance_clock(PREPARE_DELAY);
        settle(vcx);
    }
    assert!(
        next_ready(vcx),
        "the next chapter is laid out before the turn"
    );
}
