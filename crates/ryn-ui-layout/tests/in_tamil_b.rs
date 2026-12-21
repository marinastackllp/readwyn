//! The buttons, the menus, the sheets, and the alerts in Tamil: a translation is often
//! longer than English, and the screen changes its layout for it (`docs/ui/text.md`, "The
//! check of the screens in each language"). A button shows its whole label inside it, and a
//! menu shows each item whole. The language of a process is set once, before its first
//! text, so these tests have a binary of their own.
//!
//! The text system of these tests gives each letter 0.6 em: a Tamil text is wider here than
//! in Noto Sans Tamil, as an English text is wider than in Geist.

mod common;

use std::collections::HashMap;
use std::path::PathBuf;

use common::*;
use gpui::accesskit::{Node, NodeId, Rect, Role};
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_text::text;
use ryn_ui::LibraryWindow;
use ryn_ui::window::Menu;

/// The app is in Tamil. The first call sets the language of the process; the next calls
/// do nothing.
fn in_tamil() {
    ryn_text::set_language(ryn_text::Decision {
        language: "ta".to_owned(),
        wanted: "ta".to_owned(),
    });
}

/// The width of `text` at `size` px in the text system of the tests.
fn width_of(text: &str, size: f64) -> f64 {
    text.chars().count() as f64 * 0.6 * size
}

fn inside(inner: Rect, outer: Rect) -> bool {
    inner.x0 >= outer.x0 - 0.5
        && inner.x1 <= outer.x1 + 0.5
        && inner.y0 >= outer.y0 - 0.5
        && inner.y1 <= outer.y1 + 0.5
}

fn rect(bounds: gpui::Bounds<gpui::Pixels>) -> Rect {
    Rect::new(
        f64::from(f(bounds.left())),
        f64::from(f(bounds.top())),
        f64::from(f(bounds.right())),
        f64::from(f(bounds.bottom())),
    )
}

/// The texts under each button whose name starts with `start` that run out of their
/// button, with the bounds of both. A button shows its whole label inside it.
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

/// The texts under the node `id` that run out of `bounds`.
fn texts_out_of(nodes: &HashMap<NodeId, Node>, id: NodeId, bounds: Rect) -> Vec<String> {
    under(nodes, id)
        .into_iter()
        .filter_map(|child| nodes.get(&child))
        .filter(|text| text.role() == Role::Label)
        .filter_map(|text| {
            let b = text.bounds()?;
            (!inside(b, bounds)).then(|| format!("{:?}: {b:?} out of {bounds:?}", text.value()))
        })
        .collect()
}

/// The texts of the menu items under the menu `menu` (its debug selector) that are cut, and
/// the items that are not inside the menu. A text of one line is cut if its box is narrower
/// than its letters at 12 px, the smallest size of the texts of an item.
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
        if !inside(item, menu) {
            // An item of another menu.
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
            if text.role() == Role::Label && one_line && b.x1 - b.x0 < width_of(value, 12.) - 0.5 {
                out.push(format!("{value:?}: {:.1} px wide", b.x1 - b.x0));
            }
        }
    }
    out
}

/// The Kobo Clara 2E is connected, and holds Middlemarch.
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

/// The page of Middlemarch with "More actions" open.
fn more_actions(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    in_tamil();
    let (view, vcx) = open_page(cx, on_the_kobo());
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::More, cx));
    settle(vcx);
    (view, vcx)
}

/// A library of four books with two of them selected: the selection bar shows.
fn selected(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    in_tamil();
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

/// The edit sheet of Middlemarch.
fn edit_sheet(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    in_tamil();
    let (view, vcx) = open_with(cx, middlemarch_on_shelves());
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    settle(vcx);
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    settle(vcx);
    (view, vcx)
}

/// The library of a guest of Sid's iMac, 1280 × 1400 px: the guest card shows in the
/// sidebar.
fn guest(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    in_tamil();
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
    };
    // A window of 1400 px: the letters of the tests are wider than Noto Sans Tamil, and the
    // card is higher than in the app.
    let (view, vcx) = open(cx, fake, Appearance::default(), 1280., 1400.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    (view, vcx)
}

/// T2: "Review changes" of the device card wraps its label inside the button.
#[test]
fn the_review_button_of_the_device_card_holds_its_label() {
    in_tamil();
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_library_with_review(&mut cx);
    settle(vcx);
    let out = texts_out_of_buttons(vcx, text!("window-device-review"));
    assert!(out.is_empty(), "{out:#?}");
}

/// T5: "Change cover" of the edit sheet wraps its label inside the button.
#[test]
fn the_change_cover_button_holds_its_label() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = edit_sheet(&mut cx);
    let out = texts_out_of_buttons(vcx, text!("edit-change-cover"));
    assert!(out.is_empty(), "{out:#?}");
}

/// T29: the default button of the alert "Send to device again" wraps its label inside the
/// button.
#[test]
fn the_buttons_of_the_send_again_alert_hold_their_labels() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = more_actions(&mut cx);
    let item = bounds(vcx, "send-to-device-item");
    vcx.simulate_click(item.center(), Modifiers::none());
    settle(vcx);
    assert!(vcx.debug_bounds("send-again-alert").is_some(), "the alert");
    let out = texts_out_of_buttons(vcx, text!("book-send-again-sync-first"));
    assert!(out.is_empty(), "{out:#?}");
}

/// T8 and T11: "More actions" of a book shows each item whole, inside the menu and the
/// window.
#[test]
fn more_actions_shows_each_item_whole() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = more_actions(&mut cx);
    let menu = bounds(vcx, "more-menu");
    assert!(f(menu.bottom()) <= 800. - 8., "{menu:?}");
    let out = cut_items(vcx, "more-menu");
    assert!(out.is_empty(), "{out:#?}");
}

/// T45: the rating submenu of "More actions" shows each rating whole.
#[test]
fn the_rating_submenu_shows_each_rating_whole() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = more_actions(&mut cx);
    let item = bounds(vcx, "more-rating");
    vcx.simulate_click(item.center(), Modifiers::none());
    settle(vcx);
    let out = cut_items(vcx, "more-rating-menu");
    assert!(out.is_empty(), "{out:#?}");
}

/// T48: the menu of the arrow of "Add books" shows each item whole.
#[test]
fn the_add_books_menu_shows_each_item_whole() {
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

/// T61: the "…" menu of the selection bar shows each item whole.
#[test]
fn the_more_menu_of_the_selection_bar_shows_each_item_whole() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = selected(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.toggle_menu(Menu::SelectionMore, cx)
    });
    settle(vcx);
    let out = cut_items(vcx, "selection-more-menu");
    assert!(out.is_empty(), "{out:#?}");
}

/// T28: the menu of "Change cover" of the edit sheet shows each item whole.
#[test]
fn the_cover_and_spine_menus_show_each_item_whole() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = edit_sheet(&mut cx);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Cover, cx));
    settle(vcx);
    // "Change spine" shows its menu in "More details": the same change of the width.
    let out = cut_items(vcx, "cover-menu");
    assert!(out.is_empty(), "{out:#?}");
    // The menu opens under the button, whose label wraps on two lines.
    let button = rect(bounds(vcx, "change-cover"));
    let menu = rect(bounds(vcx, "cover-menu"));
    assert!(menu.y0 >= button.y1, "{menu:?} under {button:?}");
}

/// T12: the selection bar stays inside the window, and each of its buttons inside the bar.
#[test]
fn the_selection_bar_stays_inside_the_window() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = selected(&mut cx);
    let bar = rect(bounds(vcx, "selection-bar"));
    assert!(
        inside(bar, Rect::new(0., 0., 1280., 800.)),
        "{bar:?} in the window"
    );
    let nodes = tree(vcx);
    let out: Vec<String> = nodes
        .values()
        .filter(|n| n.role() == Role::Button)
        .filter_map(|n| Some((n, n.bounds()?)))
        .filter(|(_, b)| b.y0 >= bar.y0 - 0.5 && b.x1 > 236.)
        .filter(|(_, b)| !inside(*b, bar))
        .map(|(n, b)| format!("{:?}: {b:?}", name(&nodes, n)))
        .collect();
    assert!(out.is_empty(), "out of {bar:?}: {out:#?}");
}

/// T37: the button of the guest card holds its label inside the card. The badge of T36
/// cannot show here: its letters are apart by hair spaces (`theme::tracked`), and the text
/// system of these tests gives each of them 0.6 em.
#[test]
fn the_button_of_the_guest_card_holds_its_label() {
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
    assert!(inside(b, card), "{b:?} in {card:?}");
    let label = name(&nodes, ask);
    let out = texts_out_of_buttons(vcx, &label);
    assert!(out.is_empty(), "{out:#?}");
}

/// T12: the status menu of the selection bar grows to its widest label, and a second line
/// wraps: the long line of "No status" makes the menu wider only up to
/// `ui::SECOND_LINE_MAX`.
#[test]
fn a_long_second_line_wraps_in_the_status_menu() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = selected(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.toggle_menu(Menu::SelectionStatus, cx)
    });
    settle(vcx);
    let menu = rect(bounds(vcx, "selection-status-menu"));
    let line = width_of(text!("many-no-status-line"), 12.);
    assert!(
        menu.x1 - menu.x0 < line,
        "{menu:?} is as wide as the line of {line} px"
    );
    let out = cut_items(vcx, "selection-status-menu");
    assert!(out.is_empty(), "{out:#?}");
}
