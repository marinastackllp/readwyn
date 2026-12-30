use crate::common;

use common::*;
use gpui::{Bounds, Corners, Edges, Modifiers, PaintQuad, Pixels, TestAppContext, px};
use gpui::{Hsla, VisualTestContext};
use ryn_api::*;
use ryn_ui::theme::{Colors, Theme, color};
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

fn borders_at(quads: &[PaintQuad], at: Bounds<Pixels>, border: Hsla) -> Vec<&PaintQuad> {
    let near = |a: Pixels, b: Pixels| (f(a) - f(b)).abs() < 0.01;
    quads
        .iter()
        .filter(|q| {
            q.border_color == border
                && near(q.bounds.left(), at.left())
                && near(q.bounds.top(), at.top())
                && near(q.bounds.right(), at.right())
                && near(q.bounds.bottom(), at.bottom())
        })
        .collect()
}

fn assert_round_rings(
    vcx: &mut VisualTestContext,
    name: &'static str,
    colors: &Colors,
    [gap_radius, ring_radius]: [f32; 2],
) {
    let ringed = bounds(vcx, name);
    let quads = vcx.painted_quads();
    for (part, out, radius, fill) in [
        ("gap", 2., gap_radius, colors.panel),
        ("ring", 4., ring_radius, colors.accent),
    ] {
        let borders = borders_at(&quads, ringed.dilate(px(out)), color(fill));
        assert!(
            !borders.is_empty(),
            "no {part} {out} px round {name} {ringed:?}"
        );
        for border in borders {
            assert_eq!(
                (border.corner_radii, border.border_widths),
                (Corners::all(px(radius)), Edges::all(px(2.))),
                "the {part} round {name}"
            );
        }
    }
}

fn edit_sheet(
    cx: &mut TestAppContext,
    scheme: Scheme,
) -> (gpui::Entity<ryn_ui::LibraryWindow>, &mut VisualTestContext) {
    let mut fake = two_books();
    fake.spine_preview = Some(SpinePreview {
        bytes: Vec::new(),
        extension: "png".into(),
        width: 96,
        height: 480,
        origin: SpineOrigin::Chosen,
    });
    let appearance = Appearance {
        scheme,
        ..Appearance::default()
    };
    let (view, vcx) = open(cx, fake, appearance, 1280., 800.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    (view, vcx)
}

/// `design/quire/EditDetailsFetched.dc.html`: a cover of radius 4 px.
#[test]
fn the_ring_of_a_new_cover_shows_a_round_gap_inside_the_accent_and_moves_nothing() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = edit_sheet(&mut cx, Scheme::Light);
    let before = bounds(vcx, "edit-cover-picture");
    update(&view, vcx, |v, _, cx| v.set_cover(None, None, cx));
    settle(vcx);
    assert_eq!(bounds(vcx, "edit-cover-picture"), before);
    let colors = &Theme::of(false, Accent::default()).colors;
    assert_round_rings(vcx, "edit-cover-picture", colors, [6., 8.]);
}

/// `design/quire/EditDetailsSpineDark.dc.html`: a spine of radius 2 px.
#[test]
fn the_ring_of_a_new_spine_is_round() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = edit_sheet(&mut cx, Scheme::Dark);
    update(&view, vcx, |v, window, cx| v.toggle_edit_more(window, cx));
    update(&view, vcx, |v, _, cx| {
        v.load_spine(SpineSource::File("/images/spine.png".into()), cx);
        v.scroll_edit_to_end();
    });
    redraw(vcx);
    let colors = &Theme::of(true, Accent::default()).colors;
    assert_round_rings(vcx, "edit-spine-picture", colors, [4., 6.]);
}

/// `design/quire/ReaderHighContrast.dc.html`: a tile of radius 9 px.
#[test]
fn the_ring_of_the_chosen_page_colour_is_round_and_moves_nothing() {
    let mut cx = TestAppContext::single();
    let chapter = chapter(PROSE, 1, vec![]);
    let book = reader_book("Middlemarch", &chapter, 1);
    let (view, vcx) = open_reader(&mut cx, middlemarch(), book, chapter, 1280., 800.);
    update_reader(&view, vcx, |r, _, cx| {
        r.toggle_panel(ryn_ui::reader::ReaderPanel::Settings, cx)
    });
    for (choice, sample) in [
        ("reader-choice Page 0", "reader-page-sample 0"),
        ("reader-choice Page 4", "reader-page-sample 4"),
    ] {
        let before = bounds(vcx, sample);
        let tile = bounds(vcx, choice).center();
        vcx.simulate_click(tile, Modifiers::none());
        settle(vcx);
        assert_eq!(bounds(vcx, sample), before, "{choice}");
        let theme = read_reader(&view, vcx, |r| r.theme());
        assert_round_rings(vcx, sample, &theme.colors, [11., 13.]);
    }
}
