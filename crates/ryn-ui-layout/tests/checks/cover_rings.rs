use crate::common;

use common::*;
use gpui::{Modifiers, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_view::state::Layout;

fn hover(vcx: &mut VisualTestContext, name: &'static str) {
    let at = bounds(vcx, name).center();
    vcx.simulate_mouse_move(at, None, Modifiers::none());
    settle(vcx);
}

fn assert_rings_round(vcx: &mut VisualTestContext, cover: &'static str) {
    let cover = bounds(vcx, cover);
    let gap = bounds(vcx, "cover-ring-gap");
    let ring = bounds(vcx, "cover-ring");
    assert_eq!(f(cover.left() - gap.left()), 2., "{gap:?} round {cover:?}");
    assert_eq!(
        f(gap.bottom() - cover.bottom()),
        2.,
        "{gap:?} round {cover:?}"
    );
    assert_eq!(f(cover.top() - ring.top()), 4., "{ring:?} round {cover:?}");
    assert_eq!(
        f(ring.right() - cover.right()),
        4.,
        "{ring:?} round {cover:?}"
    );
}

#[test]
fn a_new_book_has_the_gap_and_the_accent_ring_round_its_cover() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, two_books(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.state
            .show_added(vec![BookId(2)], "Added 1 book to Home library.".into());
        v.refresh(cx);
    });
    assert_rings_round(vcx, "tile-cover 2");
}

#[test]
fn the_cover_under_the_pointer_rises_3_px_with_a_ring() {
    let mut cx = TestAppContext::single();
    let (_, vcx) = open(&mut cx, two_books(), Appearance::default(), 1280., 800.);
    let rest = bounds(vcx, "tile-cover 2");
    assert!(vcx.debug_bounds("cover-ring").is_none());

    hover(vcx, "tile 2");
    let risen = bounds(vcx, "tile-cover 2");
    assert_eq!(f(rest.top() - risen.top()), 3., "{risen:?} from {rest:?}");
    assert_eq!(risen.size, rest.size);
    let other = bounds(vcx, "tile-cover 1");
    assert_eq!(
        f(other.top() - risen.top()),
        3.,
        "{risen:?} beside {other:?}"
    );
    assert_rings_round(vcx, "tile-cover 2");
}

#[test]
fn a_new_book_in_the_list_has_the_accent_ring_round_its_cover() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, two_books(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.set_layout(Layout::List, cx));
    settle(vcx);
    assert!(vcx.debug_bounds("cover-ring").is_none());
    update(&view, vcx, |v, _, cx| {
        v.state
            .show_added(vec![BookId(2)], "Added 1 book to Home library.".into());
        v.refresh(cx);
    });
    settle(vcx);
    let ring = bounds(vcx, "cover-ring");
    let gap = bounds(vcx, "cover-ring-gap");
    assert_eq!(f(ring.size.width), 30. + 2. * 4., "{ring:?}");
    assert_eq!(f(gap.size.width), 30. + 2. * 2., "{gap:?}");
    let title = bounds(vcx, "list-title 2");
    assert!(
        ring.top() < title.center().y && title.center().y < ring.bottom(),
        "{ring:?} beside {title:?}"
    );
    assert!(ring.right() < title.left(), "{ring:?} beside {title:?}");
}
