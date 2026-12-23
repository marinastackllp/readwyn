use crate::common;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use common::*;
use gpui::accesskit::Role;
use gpui::{
    Context, DispatchPhase, HitboxBehavior, InteractiveElement, IntoElement, MouseDownEvent,
    ParentElement, Pixels, Point, Render, ResizeEdge, StatefulInteractiveElement, Styled,
    TestAppContext, Tiling, Window, canvas, div, point, px,
};
use ryn_ui::chrome::{self, Chrome};
use ryn_ui::theme::Theme;

struct Card {
    card: Rc<Cell<u32>>,
    eject: Rc<Cell<u32>>,
    eject_rows: (f32, f32),
}

impl Render for Card {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (card, eject) = (self.card.clone(), self.eject.clone());
        let (top, height) = self.eject_rows;
        div()
            .size_full()
            .relative()
            .child(
                div()
                    .id("card")
                    .a11y(gpui::A11y::labeled(gpui::Role::Button, "Card"))
                    .absolute()
                    .left(px(20.))
                    .top(px(20.))
                    .w(px(200.))
                    .h(px(40.))
                    .on_click(move |_, _, _| card.set(card.get() + 1))
                    .child(
                        div()
                            .id("eject")
                            .a11y(gpui::A11y::labeled(gpui::Role::Button, "Eject"))
                            .absolute()
                            .right(px(0.))
                            .top(px(top))
                            .w(px(30.))
                            .h(px(height))
                            .on_click(move |_, _, cx| {
                                eject.set(eject.get() + 1);
                                cx.stop_propagation();
                            }),
                    ),
            )
            .child(
                div()
                    .id("toast")
                    .absolute()
                    .left(px(0.))
                    .top(px(0.))
                    .w(px(180.))
                    .h(px(100.))
                    .occlude(),
            )
    }
}

fn press_card(eject_rows: (f32, f32)) -> (u32, u32) {
    let mut cx = TestAppContext::single();
    let (card, eject) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(0)));
    let (card_clicks, eject_clicks) = (card.clone(), eject.clone());
    let (_view, vcx) = cx.add_window_view(move |_, _| Card {
        card,
        eject,
        eject_rows,
    });
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    let nodes = tree(vcx);
    let id = nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Button && n.label() == Some("Card"))
        .map(|(id, _)| *id)
        .expect("the card");
    a11y_press(vcx, id);
    (card_clicks.get(), eject_clicks.get())
}

#[test]
fn a_press_clicks_the_control_and_not_a_control_in_it() {
    assert_eq!(press_card((12., 16.)), (1, 0), "(card, Eject)");
}

#[test]
fn a_press_does_nothing_if_only_a_control_in_the_control_is_in_reach() {
    assert_eq!(press_card((0., 40.)), (0, 0), "(card, Eject)");
}

struct Column {
    clicks: Rc<RefCell<Vec<&'static str>>>,
}

impl Render for Column {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let button = |name: &'static str| {
            let clicks = self.clicks.clone();
            div()
                .id(name)
                .a11y(gpui::A11y::labeled(gpui::Role::Button, name))
                .h(px(40.))
                .on_click(move |_, _, _| clicks.borrow_mut().push(name))
        };
        div().size_full().child(
            div()
                .id("column")
                .h(px(100.))
                .overflow_y_scroll()
                .child(button("In sight"))
                .child(div().h(px(300.)))
                .child(button("First out of sight"))
                .child(button("Second out of sight")),
        )
    }
}

#[test]
fn the_presses_of_one_batch_click_in_their_order() {
    let mut cx = TestAppContext::single();
    let clicks = Rc::new(RefCell::new(Vec::new()));
    let seen = clicks.clone();
    let (_view, vcx) = cx.add_window_view(move |_, _| Column { clicks });
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    let nodes = tree(vcx);
    let find = |label: &str| {
        nodes
            .iter()
            .find(|(_, n)| n.role() == Role::Button && n.label() == Some(label))
            .map(|(id, _)| *id)
            .unwrap_or_else(|| panic!("the button {label}"))
    };
    let presses = [
        find("First out of sight"),
        find("In sight"),
        find("Second out of sight"),
    ];
    vcx.update(|window, cx| {
        for id in presses {
            window.a11y_perform(
                gpui::accesskit::ActionRequest {
                    action: gpui::accesskit::Action::Click,
                    target_tree: gpui::accesskit::TreeId::ROOT,
                    target_node: id,
                    data: None,
                },
                cx,
            );
        }
    });
    for _ in 0..12 {
        settle(vcx);
    }
    assert_eq!(
        *seen.borrow(),
        ["First out of sight", "In sight", "Second out of sight"]
    );
}

fn mouse_downs(downs: Rc<RefCell<Vec<Point<Pixels>>>>) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |_, _, window, _| {
            window.on_mouse_event(move |event: &MouseDownEvent, phase, _, _| {
                if phase == DispatchPhase::Capture {
                    downs.borrow_mut().push(event.position);
                }
            });
        },
    )
    .absolute()
    .size_0()
}

fn press_row<V: Render>(view: impl FnOnce(Rc<Cell<u32>>) -> V + 'static) -> u32 {
    let mut cx = TestAppContext::single();
    let row = Rc::new(Cell::new(0));
    let clicks = row.clone();
    let (_view, vcx) = cx.add_window_view(move |_, _| view(row));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    let nodes = tree(vcx);
    let id = nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Button && n.label() == Some("Row"))
        .map(|(id, _)| *id)
        .expect("the button Row");
    a11y_press(vcx, id);
    clicks.get()
}

struct RowUnderEdge {
    row: Rc<Cell<u32>>,
    downs: Rc<RefCell<Vec<Point<Pixels>>>>,
    middle: Rc<Cell<Option<Point<Pixels>>>>,
}

impl Render for RowUnderEdge {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let row = self.row.clone();
        let top = f32::from(window.viewport_size().height) - 23.;
        self.middle.set(Some(point(px(120.), px(top + 20.))));
        div()
            .size_full()
            .relative()
            .child(mouse_downs(self.downs.clone()))
            .child(
                div()
                    .id("row")
                    .a11y(gpui::A11y::labeled(gpui::Role::Button, "Row"))
                    .absolute()
                    .left(px(20.))
                    .top(px(top))
                    .w(px(200.))
                    .h(px(40.))
                    .on_click(move |_, _, _| row.set(row.get() + 1)),
            )
            .child(
                div()
                    .id("scrim")
                    .a11y(gpui::A11y::new(gpui::Role::GenericContainer))
                    .absolute()
                    .top_0()
                    .left_0()
                    .size_full()
                    .occlude(),
            )
            .children(chrome::edges(
                Theme::default_theme(),
                Chrome::client(Tiling::default()),
                true,
            ))
    }
}

#[test]
fn a_press_never_resizes_the_window_at_an_edge_over_the_control() {
    let downs = Rc::new(RefCell::new(Vec::new()));
    let middle = Rc::new(Cell::new(None));
    let (seen, at) = (downs.clone(), middle.clone());
    let clicks = press_row(move |row| RowUnderEdge { row, downs, middle });
    let middle = at.get().expect("the middle of Row");
    let size = gpui::size(px(1920.), middle.y + px(3.));
    assert_eq!(
        chrome::resize_edge_at(middle, size, Tiling::default()),
        Some(ResizeEdge::Bottom),
        "the middle of Row is on the resize edge"
    );
    assert_eq!(clicks, 0, "the clicks of Row");
    assert_eq!(*seen.borrow(), [], "the mouse downs of the press");
}

struct RowUnderStrip {
    row: Rc<Cell<u32>>,
    strip: Rc<Cell<u32>>,
}

impl Render for RowUnderStrip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (row, strip) = (self.row.clone(), self.strip.clone());
        div()
            .size_full()
            .relative()
            .child(
                div()
                    .id("row")
                    .a11y(gpui::A11y::labeled(gpui::Role::Button, "Row"))
                    .absolute()
                    .left(px(20.))
                    .top(px(20.))
                    .w(px(200.))
                    .h(px(40.))
                    .on_click(move |_, _, _| row.set(row.get() + 1)),
            )
            .child(
                canvas(
                    |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
                    move |_, hitbox, window, _| {
                        window.a11y_control_hitbox(&hitbox);
                        window.on_mouse_event(move |_: &MouseDownEvent, phase, window, _| {
                            if phase == DispatchPhase::Bubble && hitbox.is_hovered(window) {
                                strip.set(strip.get() + 1);
                            }
                        });
                    },
                )
                .absolute()
                .left(px(20.))
                .top(px(28.))
                .w(px(200.))
                .h(px(24.)),
            )
    }
}

#[test]
fn a_press_does_not_click_through_a_control_of_a_custom_element() {
    let strip = Rc::new(Cell::new(0));
    let taken = strip.clone();
    let clicks = press_row(move |row| RowUnderStrip { row, strip });
    assert_eq!((clicks, taken.get()), (1, 0), "(Row, the custom element)");
}
