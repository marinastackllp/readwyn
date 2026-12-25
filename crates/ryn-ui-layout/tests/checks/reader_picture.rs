use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, Modifiers, Pixels, Point, TestAppContext, VisualTestContext, point, px};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::reader::layout::Rect;

const PLAN: &str = "Plan of the house";

fn picture(width: u32, height: u32, alt: &str, link: Option<LinkTarget>) -> RenderBlock {
    RenderBlock::Image(ImageBlock {
        path: "plan.png".into(),
        width: Some(width),
        height: Some(height),
        alt: Some(alt.into()),
        link: link.map(Into::into),
        ..ImageBlock::default()
    })
}

fn open_with(
    cx: &mut TestAppContext,
    picture: RenderBlock,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let mut chapter = chapter(PROSE, 40, vec![]);
    chapter.blocks.insert(0, picture);
    let book = reader_book("Middlemarch", &chapter, 3);
    let mut fake = middlemarch();
    fake.reader_settings.page_turn = PageTurn::None;
    fake.reader_settings.turn_on_side_click = true;
    let (view, vcx) = open_reader(cx, fake, book, chapter, 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    lay_out_or_stop(&view, vcx);
    (view, vcx)
}

fn middle_of_picture(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Point<Pixels> {
    read_reader(view, vcx, |r| {
        let (left, top) = r.text_origin(1280., 0)?;
        let rect = r.layout(0)?.pages[0].images[0].rect;
        Some(point(
            px(left + rect.x + rect.width / 2.),
            px(top + rect.y + rect.height / 2.),
        ))
    })
    .expect("the picture is on the first page")
}

fn shown(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<(f32, Rect)> {
    read_reader(view, vcx, |r| {
        let open = r.popovers.picture.open.as_ref()?;
        Some((open.zoom, open.rect()))
    })
}

fn click(vcx: &mut VisualTestContext, at: Point<Pixels>) {
    vcx.simulate_click(at, Modifiers::none());
    settle(vcx);
}

fn spread(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> usize {
    read_reader(view, vcx, |r| r.model.place.spread.page)
}

#[test]
fn a_click_on_a_picture_opens_it_over_the_window_and_escape_goes_back() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, picture(1600, 1200, PLAN, None));
    let at = middle_of_picture(&view, vcx);
    click(vcx, at);
    let (zoom, rect) = shown(&view, vcx).expect("the picture is open");
    assert_eq!(zoom, 1.0);
    assert!(rect.width > 900., "{rect:?}");
    let whole = bounds(vcx, "reader-picture");
    assert_eq!((f(whole.size.width), f(whole.size.height)), (1280., 800.));
    let drawn = bounds(vcx, "reader-picture-large");
    let width = f(drawn.size.width);
    assert!((width - rect.width).abs() <= 1., "{width} of {rect:?}");
    assert!(f(drawn.origin.y) >= 52., "under the top bar: {drawn:?}");

    let page = spread(&view, vcx);
    for key in ["right", "pagedown"] {
        press(vcx, key);
    }
    assert!(shown(&view, vcx).is_some_and(|(zoom, _)| zoom == 1.0));
    assert_eq!(
        spread(&view, vcx),
        page,
        "the page keys do not turn the page"
    );
    press(vcx, "space");
    settle(vcx);
    assert!(
        shown(&view, vcx).is_none(),
        "the focus is on the button that goes back"
    );
    assert_eq!(spread(&view, vcx), page);
    click(vcx, at);
    assert!(shown(&view, vcx).is_some());
    press(vcx, "escape");
    settle(vcx);
    assert!(shown(&view, vcx).is_none());
    assert_eq!(spread(&view, vcx), page);
    assert!(
        view.read_with(vcx, |v, _| v.reader.is_some()),
        "Escape closes the picture and not the book"
    );
}

#[test]
fn a_click_zooms_the_open_picture_a_drag_moves_it_and_a_click_beside_it_closes() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, picture(1600, 1200, PLAN, None));
    let at = middle_of_picture(&view, vcx);
    click(vcx, at);
    let (_, fitted) = shown(&view, vcx).expect("the picture is open");
    assert!(vcx.debug_bounds("reader-picture-zoom").is_none());

    let center = point(px(640.), px(420.));
    click(vcx, center);
    let (zoom, large) = shown(&view, vcx).expect("the picture stays open");
    assert!(zoom >= 2.0, "{zoom}");
    assert!(vcx.debug_bounds("reader-picture-zoom").is_some());

    vcx.simulate_mouse_down(center, gpui::MouseButton::Left, Modifiers::none());
    let to = point(px(700.), px(460.));
    vcx.simulate_mouse_move(to, gpui::MouseButton::Left, Modifiers::none());
    vcx.simulate_mouse_up(to, gpui::MouseButton::Left, Modifiers::none());
    settle(vcx);
    let (_, moved) = shown(&view, vcx).expect("a drag does not close the picture");
    assert!((moved.x - large.x - 60.).abs() < 0.5, "{large:?} {moved:?}");
    assert!((moved.y - large.y - 40.).abs() < 0.5, "{large:?} {moved:?}");

    press(vcx, "right");
    let (_, stepped) = shown(&view, vcx).expect("open");
    assert!(stepped.x < moved.x, "the arrow key moves the picture");

    let button = bounds(vcx, "reader-picture-zoom").center();
    click(vcx, button);
    assert_eq!(shown(&view, vcx), Some((1.0, fitted)));

    click(vcx, point(px(4.), px(420.)));
    assert!(shown(&view, vcx).is_none(), "a click beside the picture");
    assert_eq!(spread(&view, vcx), 0, "that click does not turn the page");
}

#[test]
fn the_keyboard_opens_zooms_and_closes_a_picture_and_gets_its_place_back() {
    use ryn_ui::menus::{DefaultSize, ZoomIn};
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, picture(1600, 1200, PLAN, None));
    let size = read_reader(&view, vcx, |r| r.font_size());
    assert!(tab_to_node(vcx, (Role::Button, PLAN), 80));
    let node = focused_node(vcx).expect("the picture");
    assert_eq!(
        node.description(),
        Some("Opens the picture in the whole window")
    );
    press(vcx, "enter");
    settle(vcx);
    assert!(shown(&view, vcx).is_some(), "Return opens the picture");
    let dialog = tree(vcx)
        .into_values()
        .find(|n| n.role() == Role::Dialog)
        .expect("the view is a dialog");
    assert_eq!(dialog.label(), Some(PLAN));
    assert!(
        dialog
            .description()
            .is_some_and(|d| d.starts_with("Escape goes back to the page."))
    );
    for _ in 0..4 {
        press(vcx, "tab");
        let name = focused(vcx).map(|(_, name)| name);
        assert_eq!(name.as_deref(), Some("Back to the page"));
    }
    let choose = |vcx: &mut VisualTestContext, action: &dyn gpui::Action| {
        vcx.update(|window, cx| window.dispatch_action(action.boxed_clone(), cx));
        settle(vcx);
    };
    choose(vcx, &ZoomIn);
    assert!(shown(&view, vcx).is_some_and(|(zoom, _)| zoom > 1.0));
    choose(vcx, &DefaultSize);
    assert!(shown(&view, vcx).is_some_and(|(zoom, _)| zoom == 1.0));
    assert_eq!(
        read_reader(&view, vcx, |r| r.font_size()),
        size,
        "the zoom of the picture does not change the text"
    );
    press(vcx, "escape");
    settle(vcx);
    assert!(shown(&view, vcx).is_none());
    assert_eq!(focused(vcx), Some((Role::Button, PLAN.to_owned())));
}

#[test]
fn find_leaves_the_picture_and_opens_over_the_page() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, picture(1600, 1200, PLAN, None));
    let at = middle_of_picture(&view, vcx);
    click(vcx, at);
    assert!(shown(&view, vcx).is_some());
    press(vcx, &shortcut("cmd-f"));
    settle(vcx);
    assert!(shown(&view, vcx).is_none());
    assert!(read_reader(&view, vcx, |r| r.model.find.is_some()));
}

#[test]
fn a_whole_picture_and_a_linked_picture_do_not_open() {
    let link = LinkTarget {
        offset: 3000,
        ..LinkTarget::default()
    };
    for (picture, what) in [
        (picture(200, 150, PLAN, None), "a picture in its own size"),
        (picture(1600, 1200, PLAN, Some(link)), "a link"),
    ] {
        let mut cx = TestAppContext::single();
        let (view, vcx) = open_with(&mut cx, picture);
        let at = middle_of_picture(&view, vcx);
        click(vcx, at);
        assert!(shown(&view, vcx).is_none(), "{what}");
        let names = tree(vcx);
        let opens = |n: &gpui::accesskit::Node| {
            n.role() == Role::Button && n.label().is_some_and(|label| label == PLAN)
        };
        assert!(!names.values().any(opens), "{what}");
    }
}
