//! Menus fit in the window and keep their counts.
//!
//! The keyboard and a screen reader in a menu: the items and their places, Home and End,
//! the menus inside a dialog, and the focus after a menu closes.

use crate::common;

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use common::*;
use gpui::accesskit::{Node, NodeId, Role, Toggled};
use gpui::{Entity, TestAppContext, VisualTestContext, px, size};
use ryn_api::*;
use ryn_ui::settings::{SettingsMenu, SettingsWindow};
use ryn_ui::window::Menu;
use ryn_view::settings::state::Tab;

#[test]
fn the_libraries_menu_of_30_libraries_fits_in_the_window_and_scrolls() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.libraries = (1..=30)
        .map(|n| {
            library(
                &format!("lib{n}"),
                &format!("Library number {n} with a rather long name for the menu"),
            )
        })
        .collect();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 960., 640.);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Libraries, cx));
    // The menu hangs under the switcher of the sidebar (`LibrarySwitcher.dc.html`): 12 px
    // from the left, 102 px from the top, 300 px wide. More libraries scroll.
    let menu = bounds(vcx, "libraries-menu");
    assert_eq!((f(menu.left()), f(menu.top())), (12., 102.), "{menu:?}");
    assert!(f(menu.bottom()) <= 640., "{menu:?}");
    assert!(f(menu.size.height) <= 480., "{menu:?}");
    assert!(f(menu.size.width) >= 300., "{menu:?}");
    // A long name ends with "…": only the lines of the UI widen the menu (a translation),
    // not the names. The characters of the test text system are wider than in a font:
    // "Use the libraries on another computer…" makes the menu wider than 300 px here.
    update(&view, vcx, |v, _, cx| {
        for library in &mut v.state.library.libraries {
            library.name = "Kids".into();
        }
        cx.notify();
    });
    settle(vcx);
    let short = bounds(vcx, "libraries-menu");
    assert_eq!(
        f(short.size.width),
        f(menu.size.width),
        "{short:?} {menu:?}"
    );
}

#[test]
fn a_long_author_in_the_filter_menu_keeps_its_count() {
    let mut cx = TestAppContext::single();
    let long = "Gabriel José de la Concordia García Márquez and Translators";
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &[long]))]);
    fake.facets.authors = vec![FacetValue {
        value: long.into(),
        count: 12,
    }];
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    let menu = bounds(vcx, "filter-menu");
    let count = vcx
        .debug_bounds(Box::leak(format!("filter-count {long}").into_boxed_str()))
        .expect("the count is drawn");
    assert!(count.right() <= menu.right(), "{count:?} in {menu:?}");
    assert!(f(count.size.width) > 0.);
}

#[test]
fn the_filter_panel_hangs_24_px_from_the_right_under_the_controls() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.facets.shelves = vec![FacetValue {
        value: "Victorian".into(),
        count: 18,
    }];
    // The bar is one row at 1280 px with the real faces (`FAKE_TEXT_EXCESS`).
    let width = 1280. + FAKE_TEXT_EXCESS;
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), width, 800.);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Filter, cx));
    // `LibraryFilter.dc.html`: `.fp` is 360 px wide, 24 px from the right and 98 px
    // from the top of the window.
    let menu = bounds(vcx, "filter-menu");
    assert_eq!(f(menu.size.width), 360., "{menu:?}");
    assert_eq!(f(menu.right()), width - 24., "{menu:?}");
    assert_eq!(f(menu.top()), 98., "{menu:?}");
}

#[test]
fn a_chosen_shelf_shows_a_chip_under_the_controls() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.facets.shelves = vec![FacetValue {
        value: "Victorian".into(),
        count: 18,
    }];
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    assert!(vcx.debug_bounds("filter-chips").is_none());
    update(&view, vcx, |v, _, cx| {
        v.toggle_facet(ryn_view::state::FacetKind::Shelf, "Victorian", cx)
    });
    let chips = bounds(vcx, "filter-chips");
    let bar = bounds(vcx, "status-tabs");
    // 16 px under the row of controls.
    assert!(
        f(chips.top()) >= f(bar.bottom()) + 16.,
        "{chips:?} under {bar:?}"
    );
}

/// Each library of the libraries menu shows its key, the open library too
/// (`LibrarySwitcher.dc.html`).
#[test]
fn the_libraries_menu_shows_the_key_of_the_open_library_too() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    fake.libraries = vec![
        library("home", "Home library"),
        library("fiction", "Fiction archive"),
    ];
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 960., 640.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Libraries, cx));
    // Each text of the tree: a run of text (a label on macOS) or the name of a node.
    let texts: Vec<String> = vcx
        .update(|window, _| window.a11y_nodes())
        .into_iter()
        .flat_map(|(_, n)| [n.label().map(str::to_owned), n.value().map(str::to_owned)])
        .flatten()
        .collect();
    for key in ["⌘1", "⌘2"] {
        let label = ryn_ui::keys::label(key);
        assert!(
            texts.iter().any(|t| t.contains(&label)),
            "{label}: {texts:?}"
        );
    }
}

/// Presses Tab until the focus is on a node that `want` takes, at most `most` times.
fn tab_until_match(
    vcx: &mut VisualTestContext,
    want: impl Fn(Role, &str) -> bool,
    most: usize,
) -> bool {
    for _ in 0..most {
        press(vcx, "tab");
        if focused_with_id(vcx).is_some_and(|(_, role, name)| want(role, &name)) {
            return true;
        }
    }
    false
}

/// Return on "Pages" in the field menu of a rule of a new smart shelf closes the menu. If
/// the focused item left the tree in the same update as the focus moved to the field
/// button, Orca 46 would take the gone item as no focus: it would say "Readwyn" and "New
/// smart shelf dialog" with the text of the dialog before the button. The closed menu stays
/// in the dialog for the screen reader a short time after the focus left it, so that Orca
/// finds the dialog as the ancestor that the item and the button share. Then it leaves.
#[test]
fn the_closed_field_menu_stays_in_the_dialog_while_the_focus_goes_back() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.new_smart_shelf(cx);
        v.add_smart_rule(cx);
    });
    settle(vcx);
    assert!(
        tab_until_match(
            vcx,
            |r, n| r == Role::Button && n.starts_with("Rule 1, field"),
            20
        ),
        "Tab reaches the field of the rule: {:?}",
        focused_with_id(vcx)
    );
    let (button, _, _) = focused_with_id(vcx).expect("the focus on the field");
    press(vcx, "enter");
    assert!(
        update(&view, vcx, |v, _, _| v.desk.menu
            == Some(Menu::SmartField(0))),
        "the field menu is open"
    );
    press(vcx, "down");
    let (item, role, _) = focused_with_id(vcx).expect("the focus in the menu");
    assert_eq!(role, Role::MenuItemRadio);
    press(vcx, "enter");
    assert!(
        update(&view, vcx, |v, _, _| v.desk.menu.is_none()),
        "the menu closed"
    );
    let (now, role, words) = focused_with_id(vcx).expect("the focus after the menu");
    assert_eq!(
        now, button,
        "the focus is back on the field: {role:?} {words}"
    );
    let nodes = tree(vcx);
    assert!(!nodes.contains_key(&item), "the frame has no menu");
    let (parent, kept) = vcx
        .update(|window, _| window.a11y_lingering())
        .expect("the closed menu stays for the screen reader");
    assert!(
        kept.contains(&item),
        "the item of the focus stays: {kept:?}"
    );
    assert_eq!(
        nodes.get(&parent).map(Node::role),
        Some(Role::Dialog),
        "the closed menu stays in the dialog"
    );
    // Later, the closed menu leaves the tree.
    vcx.executor().advance_clock(Duration::from_secs(2));
    settle(vcx);
    assert!(
        vcx.update(|window, _| window.a11y_lingering()).is_none(),
        "the closed menu left"
    );
    assert_eq!(focused_with_id(vcx).map(|(id, _, _)| id), Some(button));
}

/// A menu outside a dialog (the menu Sort of the library) does not stay when it closes:
/// Orca 46 says the window before the control there in every case.
#[test]
fn a_closed_menu_at_the_root_leaves_at_once() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    assert!(
        tab_until_match(vcx, |r, n| r == Role::Button && n.starts_with("Sort"), 40),
        "Tab reaches Sort"
    );
    press(vcx, "enter");
    assert!(
        update(&view, vcx, |v, _, _| v.desk.menu == Some(Menu::Sort)),
        "the menu Sort is open"
    );
    press(vcx, "escape");
    assert!(
        update(&view, vcx, |v, _, _| v.desk.menu.is_none()),
        "the menu closed"
    );
    assert!(vcx.update(|window, _| window.a11y_lingering()).is_none());
}

/// The settings window on `tab`, with the tree for screen readers.
fn open_settings(
    cx: &mut TestAppContext,
    tab: Tab,
) -> (Entity<SettingsWindow>, &mut VisualTestContext) {
    cx.update(|cx| {
        ryn_ui::install(cx);
        ryn_ui::theme::apply(Appearance::default(), cx);
    });
    let backend = Arc::new(victorian_shelf());
    let (view, vcx) =
        cx.add_window_view(move |window, cx| SettingsWindow::new(backend, tab, window, cx));
    vcx.simulate_resize(size(px(780.), px(1000.)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    (view, vcx)
}

/// The nodes under `id`, in the order of the tree.
fn descendants<'a>(nodes: &'a HashMap<NodeId, Node>, id: NodeId, out: &mut Vec<&'a Node>) {
    let Some(node) = nodes.get(&id) else {
        return;
    };
    for child in node.children() {
        if let Some(c) = nodes.get(child) {
            out.push(c);
        }
        descendants(nodes, *child, out);
    }
}

/// In a menu of choices (for example the page turn), each choice is a radio menu item, and
/// only the chosen one is on. If only the chosen item were a radio menu item, Orca would
/// say the others ("Flip.") with no role and no state.
#[test]
fn each_choice_of_a_menu_of_choices_is_a_radio_menu_item() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_settings(&mut cx, Tab::Reading);
    view.update_in(vcx, |v, _, cx| v.toggle_menu(SettingsMenu::PageTurn, cx));
    settle(vcx);
    assert_eq!(
        focused(vcx),
        Some((Role::MenuItemRadio, PageTurn::Curl.label().to_owned()))
    );
    let nodes = tree(vcx);
    let menu = nodes
        .iter()
        .find(|(_, n)| n.role() == Role::Menu)
        .map(|(id, _)| *id)
        .expect("the menu of the page turn");
    let mut items = Vec::new();
    descendants(&nodes, menu, &mut items);
    let plain: Vec<String> = items
        .iter()
        .filter(|n| n.role() == Role::MenuItem)
        .map(|n| name(&nodes, n))
        .collect();
    assert!(plain.is_empty(), "plain menu items: {plain:?}");
    let radios: Vec<&&Node> = items
        .iter()
        .filter(|n| n.role() == Role::MenuItemRadio)
        .collect();
    assert_eq!(radios.len(), PageTurn::ALL.len());
    let on: Vec<String> = radios
        .iter()
        .filter(|n| n.toggled() == Some(Toggled::True))
        .map(|n| name(&nodes, n))
        .collect();
    assert_eq!(on, [PageTurn::Curl.label().to_owned()]);
    assert!(
        radios
            .iter()
            .filter(|n| n.toggled() != Some(Toggled::True))
            .all(|n| n.toggled() == Some(Toggled::False)),
        "every other choice says that it is off"
    );
    press(vcx, "down");
    let next = focused_node(vcx).expect("the focus");
    assert_eq!(next.role(), Role::MenuItemRadio);
    assert_eq!(next.toggled(), Some(Toggled::False));
}

/// Up in the field of a new shelf goes to the last shelf, so that the arrow keys go back
/// from the field to the shelves.
#[test]
fn up_in_the_field_of_a_new_shelf_goes_back_to_the_shelves() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_victorian_shelf(&mut cx);
    assert!(tab_to(vcx, "Middlemarch", 60), "Tab reaches Middlemarch");
    press(vcx, "enter");
    assert!(tab_to(vcx, "Add to shelf", 40), "Tab reaches Add to shelf");
    press(vcx, "enter");
    assert_eq!(
        focused(vcx),
        Some((Role::MenuItemCheckBox, "Victorian".to_owned()))
    );
    press(vcx, "tab");
    let field = focused(vcx);
    assert!(
        field.as_ref().is_some_and(|(r, _)| *r == Role::TextInput),
        "Tab reaches the field of a new shelf: {field:?}"
    );
    press(vcx, "up");
    assert_eq!(
        focused(vcx),
        Some((Role::MenuItemCheckBox, "Victorian".to_owned()))
    );
}

/// A menu item with a second line is named by its two lines joined with a comma, and the
/// drawn lines are hidden. Otherwise Orca makes the name from the drawn texts, with no
/// pause between them ("Fetch metadata From Open Library and Google Books").
#[test]
fn a_menu_item_with_a_second_line_says_its_two_lines_with_a_pause() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_middlemarch_page(&mut cx);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::More, cx));
    settle(vcx);
    let nodes = tree(vcx);
    let line = ryn_text::text!("book-fetch-metadata-line");
    let name = ryn_text::text!(
        "ui-menu-item-lines-spoken",
        text = ryn_text::text!("book-fetch-metadata"),
        line = line
    );
    assert_eq!(name, "Fetch details, From Open Library and Google Books");
    let items: Vec<&Node> = nodes
        .values()
        .filter(|n| n.role() == Role::MenuItem && n.label() == Some(name.as_str()))
        .collect();
    assert_eq!(items.len(), 1, "the item Fetch details");
    let loose: Vec<&str> = nodes
        .values()
        .filter(|n| n.role() != Role::MenuItem)
        .filter_map(|n| n.label().or(n.value()))
        .filter(|w| w.contains(line))
        .collect();
    assert!(loose.is_empty(), "the drawn second line is read: {loose:?}");
}

/// The nodes that hold `id`, from its parent to the root.
fn ancestors(nodes: &HashMap<NodeId, Node>, id: NodeId) -> Vec<NodeId> {
    let mut parents: HashMap<NodeId, NodeId> = HashMap::new();
    for (parent, node) in nodes {
        for child in node.children() {
            parents.insert(*child, *parent);
        }
    }
    let mut out = Vec::new();
    let mut at = id;
    while let Some(parent) = parents.get(&at) {
        if out.contains(parent) {
            break;
        }
        out.push(*parent);
        at = *parent;
    }
    out
}

/// The roles of the nodes that hold the open menu, from its parent to the root. It
/// panics if no menu or more than one menu is open.
fn roles_above_the_menu(vcx: &mut VisualTestContext) -> Vec<Role> {
    let nodes = tree(vcx);
    let menus: Vec<NodeId> = nodes
        .iter()
        .filter(|(_, n)| n.role() == Role::Menu)
        .map(|(id, _)| *id)
        .collect();
    assert_eq!(menus.len(), 1, "one open menu");
    ancestors(&nodes, menus[0])
        .into_iter()
        .filter_map(|id| nodes.get(&id))
        .map(Node::role)
        .collect()
}

/// The field menu of a rule of a smart shelf is in the dialog. A menu that is a node of the
/// root, outside the dialog, makes Orca enter the dialog again when it closes and read "New
/// smart shelf dialog", its text, and its description before the button.
#[test]
fn the_field_menu_of_a_smart_rule_is_in_the_dialog() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.new_smart_shelf(cx);
        v.add_smart_rule(cx);
    });
    settle(vcx);
    update(&view, vcx, |v, _, cx| {
        v.toggle_menu(Menu::SmartField(0), cx)
    });
    settle(vcx);
    let roles = roles_above_the_menu(vcx);
    assert!(
        roles.contains(&Role::Dialog),
        "the menu is in the dialog: {roles:?}"
    );
}

/// The menu of "Change cover" of the sheet Edit details is in the dialog too.
#[test]
fn the_cover_menu_of_edit_details_is_in_the_dialog() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    settle(vcx);
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Cover, cx));
    settle(vcx);
    let roles = roles_above_the_menu(vcx);
    assert!(
        roles.contains(&Role::Dialog),
        "the menu is in the dialog: {roles:?}"
    );
}

/// A menu outside a dialog (the menu Sort of the library) stays a node of the root: the
/// change moves only the menus of a dialog.
#[test]
fn a_menu_outside_a_dialog_stays_at_the_root() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Sort, cx));
    settle(vcx);
    let roles = roles_above_the_menu(vcx);
    assert!(
        !roles.contains(&Role::Dialog),
        "the menu is in no dialog: {roles:?}"
    );
    assert_eq!(roles.last(), Some(&Role::Window), "{roles:?}");
}

/// The open menu that holds the focus, and its items in their order.
fn open_menu(vcx: &mut VisualTestContext) -> (Node, Vec<NodeId>) {
    fn items(nodes: &HashMap<NodeId, Node>, id: NodeId, out: &mut Vec<NodeId>) {
        let Some(node) = nodes.get(&id) else {
            return;
        };
        for child in node.children() {
            match nodes.get(child).map(Node::role) {
                Some(Role::MenuItem | Role::MenuItemCheckBox | Role::MenuItemRadio) => {
                    out.push(*child)
                }
                Some(Role::Menu) | None => {}
                Some(_) => items(nodes, *child, out),
            }
        }
    }
    let nodes = tree(vcx);
    let focus = vcx
        .update(|window, _| window.a11y_focus())
        .expect("a focused node");
    let (id, menu) = nodes
        .iter()
        .find(|(id, n)| n.role() == Role::Menu && under(&nodes, **id).contains(&focus))
        .expect("the focus is in a menu");
    let mut out = Vec::new();
    items(&nodes, *id, &mut out);
    (menu.clone(), out)
}

/// The node of the window, the root of the tree.
fn window_node(vcx: &mut VisualTestContext) -> NodeId {
    tree(vcx)
        .into_iter()
        .find(|(_, n)| n.role() == Role::Window)
        .map(|(id, _)| id)
        .expect("the window")
}

/// A menu of choices opens with the focus on its chosen item, and the item says that it is
/// chosen, so that the reader hears which choice is on.
#[test]
fn a_menu_opens_on_its_chosen_item() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books());
    // Not the first sort of the menu: the first item would have the focus anyway.
    update(&view, vcx, |v, _, cx| {
        v.state.library.query.sort = SortKey::Title;
        cx.notify();
    });
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Sort, cx));
    settle(vcx);
    assert_eq!(
        focused(vcx),
        Some((Role::MenuItemRadio, SortKey::Title.label().to_owned()))
    );
    let item = focused_node(vcx).expect("the focused item");
    assert_eq!(item.toggled(), Some(Toggled::True));
}

/// Each item has its place among the items of the menu, and the menu has its heading as its
/// name and the count of its items. Otherwise Orca counts the heading and the rules of the
/// menu as items and says "2 of 5" for the first of 4 items.
#[test]
fn a_menu_gives_each_item_its_place_among_the_items() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books());
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Sort, cx));
    settle(vcx);
    let (menu, items) = open_menu(vcx);
    let count = items.len();
    assert!(
        count > 3,
        "the sorts, the directions, and the switch: {count}"
    );
    assert_eq!(menu.label(), Some("Sort by"));
    assert_eq!(menu.size_of_set(), Some(count));
    let nodes = tree(vcx);
    for (place, id) in items.iter().enumerate() {
        let item = nodes.get(id).expect("the item");
        assert_eq!(
            (item.position_in_set(), item.size_of_set()),
            (Some(place), Some(count)),
            "the item {:?}",
            name(&nodes, item)
        );
    }
}

#[test]
fn home_and_end_go_to_the_ends_of_a_menu() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books());
    update(&view, vcx, |v, _, cx| {
        v.state.library.query.sort = SortKey::Title;
        cx.notify();
    });
    update(&view, vcx, |v, _, cx| v.toggle_menu(Menu::Sort, cx));
    settle(vcx);
    let (_, items) = open_menu(vcx);
    let (first, last) = (items[0], items[items.len() - 1]);
    let focus = |vcx: &mut VisualTestContext| vcx.update(|window, _| window.a11y_focus());
    assert_ne!(focus(vcx), Some(last), "the menu opens on its chosen sort");
    press(vcx, "end");
    assert_eq!(focus(vcx), Some(last), "{:?}", focused(vcx));
    press(vcx, "home");
    assert_eq!(focus(vcx), Some(first), "{:?}", focused(vcx));
}

/// The focus goes from a closing menu straight to the control that opened it. If the frame
/// in which the menu goes sent the focus to the window, Orca would say "Readwyn frame."
/// before the control.
#[test]
fn a_menu_that_closes_gives_the_focus_back_without_the_window_between() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books());
    assert!(tab_until_match(
        vcx,
        |r, n| r == Role::Button && n.starts_with("Sort"),
        40
    ));
    let opener = vcx
        .update(|window, _| window.a11y_focus())
        .expect("the focus on Sort");
    press(vcx, "enter");
    let (_, items) = open_menu(vcx);
    assert!(!items.is_empty(), "the menu Sort is open");
    let root = window_node(vcx);
    vcx.update(|window, _| window.a11y_take_focus_moves());
    press(vcx, "escape");
    let moves = vcx.update(|window, _| window.a11y_take_focus_moves());
    assert!(
        !moves.contains(&root),
        "the focus went to the window on its way back: {moves:?}"
    );
    assert_eq!(moves.last(), Some(&opener), "{:?}", focused(vcx));
    assert!(
        update(&view, vcx, |v, _, _| v.desk.menu.is_none()),
        "the menu closed"
    );
}

/// With a menu open, a screen reader presses the button of that menu (expanded): the press
/// closes the menu, as a click of the mouse on the button does. The backdrop of the menu
/// covers the window and blocks the mouse, so no point of the button takes the click: the
/// click at the middle of the button reaches the backdrop, and the backdrop closes the
/// menu. The Sort menu of the library and the Status menu of the page of a book.
#[test]
fn a_press_of_its_open_menu_button_closes_the_menu() {
    for (menu, on_page) in [(Menu::Sort, false), (Menu::Status, true)] {
        let mut cx = TestAppContext::single();
        let books = Fake::new(vec![
            detail(row(1, "Middlemarch", &["George Eliot"])),
            detail(row(2, "Persuasion", &["Jane Austen"])),
        ]);
        let (view, vcx) = open(&mut cx, books, Appearance::default(), 1280., 800.);
        vcx.update(|window, _| window.set_a11y_forced(true));
        if on_page {
            update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
            settle(vcx);
        }
        update(&view, vcx, |v, _, cx| v.toggle_menu(menu, cx));
        settle(vcx);
        assert_eq!(view.read_with(vcx, |v, _| v.desk.menu), Some(menu));
        let nodes = tree(vcx);
        let button = nodes
            .iter()
            .find(|(_, n)| n.role() == Role::Button && n.is_expanded() == Some(true))
            .map(|(id, _)| *id)
            .unwrap_or_else(|| panic!("the expanded button of {menu:?}"));
        a11y_press(vcx, button);
        assert_eq!(
            view.read_with(vcx, |v, _| v.desk.menu),
            None,
            "the press of the button of {menu:?} closes the menu"
        );
    }
}
