use crate::comic::{open_comic, update_comic};
use crate::common;
use crate::common::comic::comic;
use crate::common::voice_picker_closed::{CHOICE, open_book};

use common::*;
use gpui::{Bounds, Pixels, TestAppContext, VisualTestContext, px, size};
use ryn_api::ReadingDirection;
use ryn_view::reader::source::Notice;

const MARGIN: f32 = 16.;
/// 1280 × 800 with Larger text at 200 %.
const NARROW: (f32, f32) = (640., 400.);
const LONG: &str = "The page of Middlemarch: A Study of Provincial Life was not saved. The app has no access to the folder. Allow the access and turn the page again.";

fn resized(vcx: &mut VisualTestContext, (width, height): (f32, f32)) -> Bounds<Pixels> {
    vcx.simulate_resize(size(px(width), px(height)));
    settle(vcx);
    let (toast, text) = (
        bounds(vcx, "reader-toast"),
        bounds(vcx, "reader-toast-text"),
    );
    assert!(text.right() <= toast.right(), "{text:?} in {toast:?}");
    assert!(text.bottom() <= toast.bottom(), "{text:?} in {toast:?}");
    toast
}

fn keeps_a_margin(vcx: &mut VisualTestContext, window: (f32, f32)) {
    let toast = resized(vcx, window);
    assert_eq!(
        (f(toast.left()), f(toast.right())),
        (MARGIN, window.0 - MARGIN),
        "{toast:?}"
    );
}

#[test]
fn a_long_message_of_the_reader_keeps_a_margin_at_each_side_of_a_narrow_window() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 4, vec![]);
    let book = reader_book("Middlemarch", &chapter, 0);
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let (view, vcx) = open_reader(&mut cx, fake, book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, _, cx| {
        r.show_notice(Notice::failure(LONG), cx)
    });
    assert_eq!(f(resized(vcx, (1280., 800.)).size.width), 640.);
    keeps_a_margin(vcx, NARROW);
}

#[test]
fn a_long_message_of_the_comic_reader_keeps_a_margin_at_each_side_of_a_narrow_window() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = open_comic(&mut cx, comic(ReadingDirection::LeftToRight), 1280.);
    update_comic(&view, vcx, |c, _, cx| {
        c.show_notice(Notice::failure(LONG), cx)
    });
    keeps_a_margin(vcx, NARROW);
}

#[test]
fn a_message_over_the_voice_picker_keeps_a_margin_at_each_side_of_a_narrow_window() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_book(&mut cx, true);
    update_reader(&view, vcx, |r, _, cx| r.open_voice_picker(cx));
    (CHOICE.0)(vcx);
    // The message is short, so only a window of this width has no room for one line.
    keeps_a_margin(vcx, (320., 400.));
}
