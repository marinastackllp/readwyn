use std::collections::HashMap;
use std::path::PathBuf;

use crate::common::*;
use gpui::accesskit::{Node, NodeId, Rect, Role};
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_text::text;
use ryn_ui::LibraryWindow;
use ryn_ui::window::Menu;

fn texts_out_of_buttons(vcx: &mut VisualTestContext, start: &str) -> Vec<String> {
    let nodes = tree(vcx);
    let mut out = Vec::new();
    let mut found = false;
    for (id, node) in &nodes {
        if node.role() != Role::Button || !name(&nodes, node).starts_with(start) {
            continue;
        }
        let Some(button) = node.bounds() else {
            continue;
        };
        found = true;
        out.extend(texts_out_of(&nodes, *id, button));
    }
    assert!(
        found,
        "no button {start:?}: {:?}",
        names_of(&nodes, Role::Button)
    );
    out
}

fn texts_out_of(nodes: &HashMap<NodeId, Node>, id: NodeId, bounds: Rect) -> Vec<String> {
    under(nodes, id)
        .into_iter()
        .filter_map(|child| nodes.get(&child))
        .filter(|text| text.role() == Role::Label)
        .filter_map(|text| {
            let b = text.bounds()?;
            (!rect_inside(b, bounds))
                .then(|| format!("{:?}: {b:?} out of {bounds:?}", text.value()))
        })
        .collect()
}

fn cut_items(vcx: &mut VisualTestContext, menu: &'static str) -> Vec<String> {
    let menu = rect(bounds(vcx, menu));
    let nodes = tree(vcx);
    let mut out = Vec::new();
    for (id, node) in &nodes {
        if !matches!(
            node.role(),
            Role::MenuItem | Role::MenuItemRadio | Role::MenuItemCheckBox
        ) {
            continue;
        }
        let Some(item) = node.bounds() else {
            continue;
        };
        if !rect_inside(item, menu) {
            if item.x0 >= menu.x1 || item.x1 <= menu.x0 {
                continue;
            }
            out.push(format!(
                "{:?}: {item:?} out of {menu:?}",
                name(&nodes, node)
            ));
            continue;
        }
        for child in under(&nodes, *id) {
            let Some(text) = nodes.get(&child) else {
                continue;
            };
            let (Some(value), Some(b)) = (text.value(), text.bounds()) else {
                continue;
            };
            let one_line = b.y1 - b.y0 <= 20.5;
            if text.role() == Role::Label
                && one_line
                && b.x1 - b.x0 < f64::from(width_of(value, 12.)) - 0.5
            {
                out.push(format!("{value:?}: {:.1} px wide", b.x1 - b.x0));
            }
        }
    }
    out
}

fn on_the_kobo() -> Fake {
    let mut books = middlemarch_on_shelves();
    books.devices = vec![DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: PathBuf::from("/Volumes/KOBOeReader"),
        model: Some("Kobo Clara 2E".into()),
        key: Some("kobo:1".into()),
        ..Default::default()
    }];
    books.contents = Some(DeviceContents {
        in_library: vec![BookId(1)],
        ..Default::default()
    });
    books
}

fn more_actions(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    in_language("ta");
    let (view, vcx) = open_page(cx, on_the_kobo());
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::More, cx));
    settle(vcx);
    (view, vcx)
}

fn selected(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    in_language("ta");
    let (view, vcx) = open(
        cx,
        Fake::new(numbered_books(4)),
        Appearance::default(),
        1280.,
        800.,
    );
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(2));
        v.state.selection.toggle(BookId(3));
        cx.notify();
    });
    settle(vcx);
    (view, vcx)
}

fn edit_sheet(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    in_language("ta");
    let (view, vcx) = open_with(cx, middlemarch_on_shelves());
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    settle(vcx);
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    settle(vcx);
    (view, vcx)
}

pub fn guest(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    in_language("ta");
    let mut fake = middlemarch_on_shelves();
    fake.connection = Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7461".into(),
        },
        state: LinkState::Connected,
        name: "Sid’s iMac".into(),
        level: Some(Level::Guest),
        message: None,
        asked_for: None,
        headless: false,
        pairing_number: None,
        sent_nothing: false,
        refused_pin: None,
        guest_sees: Default::default(),
    };
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 1400.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    (view, vcx)
}

#[test]
fn the_review_button_of_the_device_card_holds_its_label() {
    ryn_test_rules::own_process!();
    in_language("ta");
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_library_with_review(&mut cx);
    settle(vcx);
    let out = texts_out_of_buttons(vcx, text!("window-device-review"));
    assert!(out.is_empty(), "{out:#?}");
}

#[test]
fn the_change_cover_button_holds_its_label_on_one_line() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let (_view, vcx) = edit_sheet(&mut cx);
    let label = text!("edit-change-cover");
    let out = texts_out_of_buttons(vcx, label);
    assert!(out.is_empty(), "{out:#?}");
    let button = find_node(vcx, Role::Button, label).and_then(|n| n.bounds());
    let button = button.expect("the bounds of the button");
    assert!(button.y1 - button.y0 <= 28.5, "{label}: {button:?}");
    let sheet = bounds(vcx, "edit-sheet");
    assert!(rect_inside(button, rect(sheet)), "{button:?} in {sheet:?}");
}

#[test]
fn the_buttons_of_the_send_again_alert_hold_their_labels_on_one_line() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let (_view, vcx) = more_actions(&mut cx);
    click_on(vcx, "send-to-device-item");
    let alert = rect(bounds(vcx, "send-again-alert"));
    for label in [
        text!("book-send-again-sync-first"),
        text!("book-send-again-now"),
        text!("book-cancel"),
    ] {
        let out = texts_out_of_buttons(vcx, label);
        assert!(out.is_empty(), "{out:#?}");
        let button = find_node(vcx, Role::Button, label).and_then(|n| n.bounds());
        let button = button.expect("the bounds of the button");
        assert!(button.y1 - button.y0 <= 32.5, "{label}: {button:?}");
        assert!(
            rect_inside(button, alert),
            "{label}: {button:?} in {alert:?}"
        );
    }
}

#[test]
fn more_actions_and_its_ratings_show_each_item_whole() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let (_view, vcx) = more_actions(&mut cx);
    let menu = bounds(vcx, "more-menu");
    assert!(f(menu.bottom()) <= 800. - 8., "{menu:?}");
    let out = cut_items(vcx, "more-menu");
    assert!(out.is_empty(), "{out:#?}");
    click_on(vcx, "more-rating");
    let out = cut_items(vcx, "more-rating-menu");
    assert!(out.is_empty(), "{out:#?}");
}

#[test]
fn the_add_books_menu_shows_each_item_whole() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let (view, vcx) = selected(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.state.selection.clear();
        v.toggle_menu(Menu::AddBooks, cx);
    });
    settle(vcx);
    let out = cut_items(vcx, "add-books-menu");
    assert!(out.is_empty(), "{out:#?}");
}

#[test]
fn the_more_menu_of_the_selection_bar_shows_each_item_whole() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let (view, vcx) = selected(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.toggle_menu(Menu::SelectionMore, cx)
    });
    settle(vcx);
    let out = cut_items(vcx, "selection-more-menu");
    assert!(out.is_empty(), "{out:#?}");
}

#[test]
fn the_cover_menu_shows_each_item_whole_and_leaves_its_button_clear() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let (view, vcx) = edit_sheet(&mut cx);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Cover, cx));
    settle(vcx);
    let out = cut_items(vcx, "cover-menu");
    assert!(out.is_empty(), "{out:#?}");
    let button = rect(bounds(vcx, "change-cover"));
    let menu = rect(bounds(vcx, "cover-menu"));
    assert!(menu.y0 >= button.y1, "{menu:?} under {button:?}");
    assert!(menu.y1 <= 800., "{menu:?} ends in the window");
}

#[test]
fn the_selection_bar_stays_inside_the_window() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let (_view, vcx) = selected(&mut cx);
    let bar = rect(bounds(vcx, "selection-bar"));
    assert!(
        rect_inside(bar, Rect::new(0., 0., 1280., 800.)),
        "{bar:?} in the window"
    );
    let nodes = tree(vcx);
    let out: Vec<String> = nodes
        .values()
        .filter(|n| n.role() == Role::Button)
        .filter_map(|n| Some((n, n.bounds()?)))
        .filter(|(_, b)| b.y0 >= bar.y0 - 0.5 && b.x1 > 236.)
        .filter(|(_, b)| !rect_inside(*b, bar))
        .map(|(n, b)| format!("{:?}: {b:?}", name(&nodes, n)))
        .collect();
    assert!(out.is_empty(), "out of {bar:?}: {out:#?}");
}

#[test]
fn the_button_of_the_guest_card_holds_its_label() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let (_view, vcx) = guest(&mut cx);
    let card = rect(bounds(vcx, "role-card"));
    let nodes = tree(vcx);
    let ask = nodes
        .values()
        .filter(|n| n.role() == Role::Button)
        .find(|n| {
            n.bounds()
                .is_some_and(|b| b.y0 >= card.y0 && b.y1 <= card.y1)
        })
        .unwrap_or_else(|| {
            let all: Vec<_> = nodes
                .values()
                .filter(|n| n.role() == Role::Button)
                .map(|n| (name(&nodes, n), n.bounds()))
                .collect();
            panic!("no button in {card:?}: {all:#?}")
        });
    let b = ask.bounds().unwrap();
    assert!(rect_inside(b, card), "{b:?} in {card:?}");
    let label = name(&nodes, ask);
    let out = texts_out_of_buttons(vcx, &label);
    assert!(out.is_empty(), "{out:#?}");
}

#[test]
fn a_long_second_line_wraps_in_the_status_menu() {
    ryn_test_rules::own_process!();
    let mut cx = TestAppContext::single();
    let (view, vcx) = selected(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.toggle_menu(Menu::SelectionStatus, cx)
    });
    settle(vcx);
    let menu = rect(bounds(vcx, "selection-status-menu"));
    let line = f64::from(width_of(text!("many-no-status-line"), 12.));
    assert!(
        menu.x1 - menu.x0 < line,
        "{menu:?} is as wide as the line of {line} px"
    );
    let out = cut_items(vcx, "selection-status-menu");
    assert!(out.is_empty(), "{out:#?}");
}
