use crate::common;

use common::*;
use gpui::{Bounds, Modifiers, PaintQuad, Pixels, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::theme::{Rgba, Theme, color};
use ryn_view::state::Layout;

fn hover(vcx: &mut VisualTestContext, name: &'static str) {
    let at = bounds(vcx, name).center();
    vcx.simulate_mouse_move(at, None, Modifiers::none());
    settle(vcx);
}

fn edges(at: Bounds<Pixels>, out: f32) -> [f32; 4] {
    [
        f(at.left()) - out,
        f(at.top()) - out,
        f(at.right()) + out,
        f(at.bottom()) + out,
    ]
}

fn borders_round(quads: &[PaintQuad], at: Bounds<Pixels>, border: Rgba) -> Vec<&PaintQuad> {
    let near = |q: &PaintQuad| {
        let edges = edges(q.bounds, 0.).into_iter().zip(edges(at, 0.));
        edges.into_iter().all(|(a, b)| (a - b).abs() < 6.)
    };
    quads
        .iter()
        .filter(|q| q.border_color == color(border) && f(q.border_widths.left) > 0. && near(q))
        .collect()
}

pub fn has_ring(vcx: &mut VisualTestContext, name: &'static str, ring: Rgba) -> bool {
    let at = bounds(vcx, name);
    !borders_round(&vcx.painted_quads(), at, ring).is_empty()
}

/// The CSS of the boards: `0 0 0 2px GAP, 0 0 0 4px RING` round a picture with this radius.
pub fn assert_rings(
    vcx: &mut VisualTestContext,
    name: &'static str,
    [gap, ring]: [Rgba; 2],
    radius: f32,
) {
    let picture = bounds(vcx, name);
    let scale = vcx.update(|window, _| window.scale_factor());
    let quads = vcx.painted_quads();
    let same = |a: [f32; 4], b: [f32; 4]| {
        a.into_iter()
            .zip(b)
            .all(|(a, b)| ((a - b) * scale).abs() < 0.05)
    };
    assert!(
        quads.iter().any(
            |q| !q.background.is_transparent() && same(edges(q.bounds, 0.), edges(picture, 0.))
        ),
        "no fill of the size of {name} {picture:?}"
    );

    let gaps = borders_round(&quads, picture, gap);
    assert!(!gaps.is_empty(), "no gap round {name}");
    for border in &gaps {
        let width = f(border.border_widths.left);
        assert_eq!(width, 3., "2 px of gap, and 1 px under the ring");
        assert!(
            same(edges(border.bounds, -width), edges(picture, 0.)),
            "the inner edge of the gap {:?} is not the edge of {name} {picture:?} at {scale}",
            border.bounds
        );
        assert_eq!(f(border.corner_radii.top_left), radius + width, "the gap");
    }

    for (border, fill) in [(gap, "gap"), (ring, "ring")] {
        let clear = gpui::Background::from(color(border).opacity(0.));
        for quad in borders_round(&quads, picture, border) {
            assert_eq!(
                quad.background, clear,
                "the clear fill of the {fill} makes a fringe"
            );
        }
    }

    let rings = borders_round(&quads, picture, ring);
    assert!(!rings.is_empty(), "no ring round {name}");
    let place = |border: &PaintQuad| quads.iter().position(|q| std::ptr::eq(q, border));
    assert!(
        gaps.iter().map(|q| place(q)).max() < rings.iter().map(|q| place(q)).min(),
        "the gap covers the ring of {name}"
    );
    for border in rings {
        assert!(
            same(edges(border.bounds, 0.), edges(picture, 4.)),
            "the ring {:?} is not 4 px round {name} {picture:?} at {scale}",
            border.bounds
        );
        assert_eq!(f(border.border_widths.left), 2., "the ring");
        assert_eq!(f(border.corner_radii.top_left), radius + 4., "the ring");
    }
}

/// The scale of the display, and "Larger text", which stays on: it comes last.
const FRACTIONS: [(f32, LargerText); 3] = [
    (1.25, LargerText::Off),
    (1.5, LargerText::Off),
    (1., LargerText::Percent125),
];

fn show_at(vcx: &mut VisualTestContext, (display, larger): (f32, LargerText)) {
    vcx.simulate_scale_factor(display);
    if larger != LargerText::Off {
        vcx.update(|_, cx| ryn_ui::a11y::change(cx, |a| a.larger_text = larger));
    }
    settle(vcx);
}

pub fn light() -> &'static ryn_ui::theme::Colors {
    &Theme::of(false, Accent::default()).colors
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
    let colors = light();
    assert_rings(vcx, "tile-cover 2", [colors.win, colors.accent], 4.);
    for scale in FRACTIONS {
        show_at(vcx, scale);
        assert_rings(vcx, "tile-cover 2", [colors.win, colors.accent], 4.);
    }
}

#[test]
fn the_cover_under_the_pointer_rises_3_px_with_a_ring() {
    let mut cx = TestAppContext::single();
    let (_, vcx) = open(&mut cx, two_books(), Appearance::default(), 1280., 800.);
    let colors = light();
    let rest = bounds(vcx, "tile-cover 2");
    assert!(!has_ring(vcx, "tile-cover 2", colors.ctrl_line));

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
    assert_rings(vcx, "tile-cover 2", [colors.win, colors.ctrl_line], 4.);
}

#[test]
fn a_new_book_in_the_list_has_the_accent_ring_round_its_cover() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(&mut cx, two_books(), Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.set_layout(Layout::List, cx));
    settle(vcx);
    let colors = light();
    assert!(!has_ring(vcx, "list-cover 2", colors.accent));
    update(&view, vcx, |v, _, cx| {
        v.state
            .show_added(vec![BookId(2)], "Added 1 book to Home library.".into());
        v.refresh(cx);
    });
    settle(vcx);
    let cover = bounds(vcx, "list-cover 2");
    let quads = vcx.painted_quads();
    assert!(!borders_round(&quads, cover, colors.win).is_empty());
    let ring = borders_round(&quads, cover, colors.accent)[0].bounds;
    assert_eq!(f(ring.size.width), 30. + 2. * 4., "{ring:?}");
    let title = bounds(vcx, "list-title 2");
    assert!(
        ring.top() < title.center().y && title.center().y < ring.bottom(),
        "{ring:?} beside {title:?}"
    );
    assert!(ring.right() < title.left(), "{ring:?} beside {title:?}");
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
    let colors = [light().panel, light().accent];
    assert_rings(vcx, "edit-cover-picture", colors, 4.);
    for scale in FRACTIONS {
        show_at(vcx, scale);
        assert_rings(vcx, "edit-cover-picture", colors, 4.);
    }
}

/// `design/quire/EditDetailsSpineDark.dc.html`: a spine of radius 2 px.
fn the_ring_of_a_new_spine_is_round(scale: (f32, LargerText)) {
    let mut cx = TestAppContext::single();
    let (view, vcx) = edit_sheet(&mut cx, Scheme::Dark);
    update(&view, vcx, |v, window, cx| {
        v.toggle_edit_more(window, cx);
        v.load_spine(SpineSource::File("/images/spine.png".into()), cx);
    });
    let colors = &Theme::of(true, Accent::default()).colors;
    show_at(vcx, scale);
    update(&view, vcx, |v, _, cx| {
        v.scroll_edit_to_end();
        cx.notify();
    });
    assert_rings(vcx, "edit-spine-picture", [colors.panel, colors.accent], 2.);
}

#[test]
fn the_ring_of_a_new_spine_is_round_at_125_percent() {
    the_ring_of_a_new_spine_is_round(FRACTIONS[0]);
}

#[test]
fn the_ring_of_a_new_spine_is_round_at_150_percent() {
    the_ring_of_a_new_spine_is_round(FRACTIONS[1]);
}

#[test]
fn the_ring_of_a_new_spine_is_round_with_larger_text() {
    the_ring_of_a_new_spine_is_round(FRACTIONS[2]);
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
        ("reader-choice Page 2", "reader-page-sample 2"),
        ("reader-choice Page 4", "reader-page-sample 4"),
    ] {
        let before = bounds(vcx, sample);
        let tile = bounds(vcx, choice).center();
        vcx.simulate_click(tile, Modifiers::none());
        settle(vcx);
        assert_eq!(bounds(vcx, sample), before, "{choice}");
        let theme = read_reader(&view, vcx, |r| r.theme());
        assert_rings(vcx, sample, [theme.colors.panel, theme.colors.accent], 9.);
    }
    for scale in FRACTIONS {
        show_at(vcx, scale);
        let theme = read_reader(&view, vcx, |r| r.theme());
        let colors = [theme.colors.panel, theme.colors.accent];
        assert_rings(vcx, "reader-page-sample 4", colors, 9.);
    }
}
