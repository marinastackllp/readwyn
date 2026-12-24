use crate::common;

use std::path::PathBuf;

use common::*;
use gpui::{ExternalPaths, FileDropEvent, Modifiers, TestAppContext, point, px};

#[test]
fn after_escape_a_drag_without_an_end_shows_no_overlay_and_a_click_adds_nothing() {
    let mut cx = TestAppContext::single();
    let fake = two_books();
    let added = fake.added.clone();
    let (view, vcx) = open_with(&mut cx, fake);
    let at = point(px(640.), px(780.));
    vcx.simulate_event(FileDropEvent::Entered {
        position: at,
        paths: ExternalPaths::for_test([PathBuf::from("/books/walden.epub")]),
    });
    settle(vcx);
    view.read_with(vcx, |v, _| assert!(v.drop_open(), "precondition"));

    press(vcx, "escape");
    view.read_with(vcx, |v, _| assert!(!v.drop_open()));

    vcx.simulate_mouse_move(at, None, Modifiers::none());
    settle(vcx);
    view.read_with(vcx, |v, _| assert!(!v.drop_open(), "the overlay is back"));
    vcx.simulate_click(at, Modifiers::none());
    settle(vcx);
    assert!(added.lock().unwrap().is_empty(), "the click added the file");
}
