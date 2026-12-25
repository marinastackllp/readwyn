use std::time::Duration;

use crate::common;

use common::*;
use gpui::accesskit::{Role, Toggled};
use gpui::{Bounds, Modifiers, Pixels, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::window::{LibraryWindow, Menu};
use ryn_view::state::{Layout, Screen};

fn click(vcx: &mut VisualTestContext, at: Bounds<Pixels>, modifiers: Modifiers) {
    vcx.simulate_click(at.center(), modifiers);
    settle(vcx);
}

fn selected(view: &gpui::Entity<ryn_ui::LibraryWindow>, vcx: &mut VisualTestContext) -> usize {
    view.read_with(vcx, |v, _| v.selection().len())
}

#[test]
fn cmd_click_shift_click_cmd_a_and_escape_select_books_in_the_grid() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        Fake::new(numbered_books(8)),
        Appearance::default(),
        1280.,
        800.,
    );
    let second = tile(vcx, 2);
    click(vcx, second, Modifiers::secondary_key());
    assert_eq!(selected(&view, vcx), 1);
    assert!(vcx.debug_bounds("pick-badge").is_some());
    assert!(vcx.debug_bounds("selection-bar").is_none());
    let fourth = tile(vcx, 4);
    click(vcx, fourth, Modifiers::secondary_key());
    assert_eq!(selected(&view, vcx), 2);
    let bar = bounds(vcx, "selection-bar");
    assert!((f(bar.bottom()) - (800. - 24.)).abs() < 0.5, "{bar:?}");
    let middle = 236. + (1280. - 236.) / 2.;
    assert!((f(bar.center().x) - middle).abs() < 1., "{bar:?}");
    let seventh = tile(vcx, 7);
    click(vcx, seventh, Modifiers::shift());
    view.read_with(vcx, |v, _| {
        let order: Vec<BookId> = (1..=8).map(BookId).collect();
        assert_eq!(
            v.selection().in_order(&order),
            [2, 4, 5, 6, 7].map(BookId).to_vec()
        );
    });
    let fifth = tile(vcx, 5);
    assert!(f(fifth.size.width) > 100., "{fifth:?}");
    vcx.simulate_keystrokes("escape");
    settle(vcx);
    assert_eq!(selected(&view, vcx), 0);
    vcx.simulate_keystrokes(&shortcut("cmd-a"));
    settle(vcx);
    assert_eq!(selected(&view, vcx), 8);
    let first = tile(vcx, 1);
    click(vcx, first, Modifiers::none());
    view.read_with(vcx, |v, _| {
        assert_eq!(v.state.screen, Screen::Book);
        assert!(v.selection().is_empty());
    });
}

#[test]
fn a_selected_row_of_the_list_shows_its_selection() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        Fake::new(numbered_books(4)),
        Appearance::default(),
        1280.,
        800.,
    );
    update(&view, vcx, |v, _, cx| {
        v.state.library.layout = Layout::List;
        v.state.selection.toggle(BookId(2));
        v.state.selection.toggle(BookId(3));
        cx.notify();
    });
    let row = bounds(vcx, "picked-row 2");
    assert!(f(row.size.width) > 900., "{row:?}");
    assert!(vcx.debug_bounds("picked-row 1").is_none());
    assert!(vcx.debug_bounds("selection-bar").is_some());
}

#[test]
fn the_sheet_for_many_books_saves_one_edit_for_the_books_in_the_order_of_the_list() {
    let mut cx = TestAppContext::single();
    let mut details = numbered_books(4);
    details[0].tags = vec!["book club".into()];
    details[1].tags = vec!["book club".into()];
    details[2].tags = vec!["book club".into()];
    details[0].publisher = Some("Penguin".into());
    let fake = Fake::new(details);
    let edits = fake.book_edits.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        for id in [3, 1, 2] {
            v.state.selection.toggle(BookId(id));
        }
        cx.notify();
    });
    vcx.simulate_keystrokes(&shortcut("cmd-e"));
    settle(vcx);
    let sheet = bounds(vcx, "many-sheet");
    assert_eq!(f(sheet.size.width), 840.);
    view.read_with(vcx, |v, _| {
        let form = v.many_form().expect("the sheet is open");
        assert_eq!(form.title(), "Edit details of 3 books");
        assert_eq!(form.tags.names, ["book club"]);
        assert_eq!(
            form.placeholder(ryn_view::many::ManyField::Publisher),
            "Mixed values"
        );
    });
    update(&view, vcx, |v, _, cx| {
        let form = v.many_form_mut().unwrap();
        form.set_mode(ryn_view::many::ManyField::Tags, ryn_view::many::Mode::Add);
        form.tags.names.push("To sort".into());
        v.many_changed(cx);
    });
    assert!(vcx.debug_bounds("many-was Tags").is_some());
    update(&view, vcx, |v, window, cx| v.save_many(window, cx));
    assert!(view.read_with(vcx, |v, _| v.many_form().is_none()));
    let edits = edits.lock().unwrap();
    assert_eq!(edits.len(), 1);
    assert_eq!(edits[0].0, [1, 2, 3].map(BookId).to_vec());
    assert_eq!(
        edits[0].1.tags,
        Some(NamesChange::Add(vec!["To sort".into()]))
    );
    assert_eq!(edits[0].1.publisher, None);
}

fn bar_width(connection: Option<Connection>) -> (f32, bool) {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(numbered_books(3));
    if let Some(connection) = connection {
        fake.connection = connection;
    }
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(1));
        v.state.selection.toggle(BookId(2));
        cx.notify();
    });
    let bar = bounds(vcx, "selection-bar");
    assert_eq!(f(bar.size.height), 44.);
    vcx.simulate_keystrokes(&shortcut("cmd-e"));
    settle(vcx);
    let opened = view.read_with(vcx, |v, _| v.many_form().is_some());
    (f(bar.size.width), opened)
}

#[test]
fn a_reading_mac_sees_no_edit_and_no_remove_in_the_bar() {
    let (admin, admin_opens) = bar_width(None);
    let (reading, reading_opens) = bar_width(Some(Connection {
        target: Target::AnotherMac {
            address: "192.168.1.20:7461".into(),
        },
        state: LinkState::Connected,
        name: "Sid’s iMac".into(),
        level: Some(Level::Reading),
        message: None,
        asked_for: None,
        headless: false,
        pairing_number: None,
        sent_nothing: false,
        refused_pin: None,
        guest_sees: Default::default(),
    }));
    assert!(reading + 100. < admin, "{reading} and {admin}");
    assert!(admin_opens);
    assert!(!reading_opens);
}

#[test]
fn a_switch_of_library_drops_the_selection_and_the_remove_alert() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(numbered_books(3));
    fake.libraries.push(library("work", "Work library"));
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, window, cx| {
        v.state.selection.toggle(BookId(1));
        v.state.selection.toggle(BookId(2));
        v.ask_remove_selection(window, cx);
    });
    assert!(view.read_with(vcx, |v, _| v.many_remove_open()));
    update(&view, vcx, |v, _, cx| {
        v.select_library(LibraryId("work".into()), cx)
    });
    view.read_with(vcx, |v, _| {
        assert!(v.selection().is_empty());
        assert!(!v.many_remove_open());
    });
}

#[test]
fn the_note_of_number_in_order_shows_before_the_box_is_ticked() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        Fake::new(numbered_books(3)),
        Appearance::default(),
        1280.,
        800.,
    );
    update(&view, vcx, |v, _, cx| {
        for id in [1, 2, 3] {
            v.state.selection.toggle(BookId(id));
        }
        cx.notify();
    });
    vcx.simulate_keystrokes(&shortcut("cmd-e"));
    settle(vcx);
    assert!(vcx.debug_bounds("many-number-note").is_some());
    assert!(vcx.debug_bounds("many-was Number").is_none());
    update(&view, vcx, |v, _, cx| {
        v.many_form_mut().unwrap().number_in_order = true;
        v.many_changed(cx);
    });
    settle(vcx);
    assert!(vcx.debug_bounds("many-was Number").is_some());
    update(&view, vcx, |v, _, _| {
        assert!(
            v.many_form_mut()
                .unwrap()
                .was(ryn_view::many::ManyField::Number)
                .is_some()
        );
    });
}

#[test]
fn merge_with_other_books_shows_the_library_and_the_bar_with_the_hint() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        Fake::new(numbered_books(8)),
        Appearance::default(),
        1280.,
        800.,
    );
    update(&view, vcx, |v, _, cx| v.select_book(BookId(2), cx));
    settle(vcx);
    update(&view, vcx, |v, _, cx| v.merge_with_others(cx));
    settle(vcx);
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
    assert_eq!(selected(&view, vcx), 1);
    let bar = bounds(vcx, "selection-bar");
    let hint = bounds(vcx, "selection-merge-hint");
    assert!(
        hint.left() >= bar.left() && hint.right() <= bar.right(),
        "{hint:?} in {bar:?}"
    );
    assert!((f(bar.bottom()) - (800. - 24.)).abs() < 0.5, "{bar:?}");

    let fourth = tile(vcx, 4);
    click(vcx, fourth, Modifiers::secondary_key());
    assert_eq!(selected(&view, vcx), 2);
    assert!(vcx.debug_bounds("selection-bar").is_some());
    assert!(!view.read_with(vcx, |v, _| v.state.selection_shows_merge_hint()));
}

#[test]
fn the_note_of_number_in_order_wraps_in_its_column() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open(
        &mut cx,
        Fake::new(numbered_books(12)),
        Appearance::default(),
        1280.,
        800.,
    );
    update(&view, vcx, |v, _, cx| {
        for id in 1..=12 {
            v.state.selection.toggle(BookId(id));
        }
        cx.notify();
    });
    vcx.simulate_keystrokes(&shortcut("cmd-e"));
    settle(vcx);
    update(&view, vcx, |v, _, cx| {
        v.many_form_mut().unwrap().order = "Last read, Newest first".into();
        v.many_changed(cx);
    });
    settle(vcx);
    let sheet = bounds(vcx, "many-sheet");
    let note = bounds(vcx, "many-number-note");
    assert!(note.right() <= sheet.right(), "{note:?} leaves {sheet:?}");
    assert!(f(note.size.height) >= 32., "one line: {note:?}");
    update(&view, vcx, |v, _, cx| {
        v.many_form_mut().unwrap().number_in_order = true;
        v.many_changed(cx);
    });
    settle(vcx);
    let was = bounds(vcx, "many-was Number");
    assert!(was.right() <= sheet.right(), "{was:?} leaves {sheet:?}");
    assert!(f(was.size.height) >= 32., "one line: {was:?}");
    let undo = bounds(vcx, "many-undo Number");
    assert!(
        (f(undo.right()) - f(was.right())).abs() < 0.5,
        "{undo:?} {was:?}"
    );
    assert!(
        (f(undo.center().y) - f(was.center().y)).abs() < 0.5,
        "{undo:?} {was:?}"
    );
}

#[test]
fn the_count_of_the_selection_is_spoken() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_victorian_library(&mut cx);
    assert!(tab_to(vcx, "Middlemarch", 60));
    press(vcx, &shortcut("cmd-a"));
    assert!(
        said(vcx).contains(&ryn_view::many::bar_label(2)),
        "{:?}",
        said(vcx)
    );
}

#[test]
fn the_key_of_the_menu_with_books_selected_goes_to_the_actions_of_the_selection() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    assert!(tab_to(vcx, "Middlemarch", 60));
    press(vcx, &shortcut("cmd-a"));
    press(vcx, "shift-f10");
    settle(vcx);
    assert_eq!(view.read_with(vcx, |v, _| v.state.screen), Screen::Library);
    assert_eq!(view.read_with(vcx, |v, _| v.desk.menu), None);
    let action = focused(vcx);
    assert!(
        action.as_ref().is_some_and(|(r, n)| *r == Role::Button
            && ["Edit details…", "Add to shelf", "Clear"].contains(&n.as_str())),
        "{action:?}"
    );
    let nodes = tree(vcx);
    assert!(
        with_role(&nodes, Role::Toolbar)
            .iter()
            .any(|(n, _)| n.label() == Some("Actions for the 2 books selected")),
        "{:?}",
        with_role(&nodes, Role::Toolbar)
    );
}

#[test]
fn the_shelves_of_the_selection_say_their_state_and_a_new_shelf_is_said() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    assert!(tab_to(vcx, "Middlemarch", 60));
    press(vcx, &shortcut("cmd-a"));
    update(&view, vcx, |v, _, cx| {
        v.toggle_menu(Menu::SelectionShelves, cx)
    });
    let nodes = tree(vcx);
    let (victorian, _) = with_role(&nodes, Role::MenuItemCheckBox)
        .into_iter()
        .find(|(_, n)| n == "Victorian")
        .expect("the shelf is a check box of the menu");
    assert_eq!(victorian.toggled(), Some(Toggled::Mixed));
    let mut field = false;
    for _ in 0..10 {
        if focused(vcx).is_some_and(|(r, _)| r == Role::TextInput) {
            field = true;
            break;
        }
        press(vcx, "tab");
    }
    assert!(field, "Tab reaches the field of a new shelf");
    vcx.simulate_input("Saga");
    press(vcx, "enter");
    settle(vcx);
    assert!(
        said(vcx).iter().any(|s| s == "Added 2 books to Saga"),
        "{:?}",
        said(vcx)
    );
}

fn new_shelf_saga(vcx: &mut VisualTestContext, view: &gpui::Entity<LibraryWindow>) {
    type_shelf_saga(vcx, view);
    assert!(says_saga(vcx), "{:?}", said(vcx));
}

fn type_shelf_saga(vcx: &mut VisualTestContext, view: &gpui::Entity<LibraryWindow>) {
    update(view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(1));
        v.state.selection.toggle(BookId(2));
        v.toggle_menu(Menu::SelectionShelves, cx);
    });
    assert!(
        move_to(vcx, "tab", 10, |role, _| role == Role::TextInput),
        "Tab reaches the field of a new shelf"
    );
    vcx.simulate_input("Saga");
    press(vcx, "enter");
}

fn says_saga(vcx: &mut VisualTestContext) -> bool {
    said(vcx).iter().any(|s| s == "Added 2 books to Saga")
}

#[test]
fn a_shelf_that_the_library_refuses_is_not_said_as_added() {
    let mut cx = TestAppContext::single();
    let fake = victorian_library();
    *fake.saves_fail.lock().unwrap() = true;
    let (view, vcx) = open_with(&mut cx, fake);
    type_shelf_saga(vcx, &view);
    settle(vcx);
    let message = view.read_with(vcx, |v, _| v.state.notices.message.clone());
    assert_eq!(message.as_deref(), Some("The disk is full."));
    assert!(!says_saga(vcx), "{:?}", said(vcx));
}

#[test]
fn a_new_selection_does_not_say_the_new_shelf_of_the_books_before_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_victorian_library(&mut cx);
    new_shelf_saga(vcx, &view);
    vcx.executor().advance_clock(Duration::from_secs(6));
    settle(vcx);
    update(&view, vcx, |v, _, cx| {
        v.clear_selection(cx);
        v.clear_selection(cx);
    });
    assert_eq!(selected(&view, vcx), 0);
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(1));
        v.state.selection.toggle(BookId(2));
        cx.notify();
    });
    assert!(vcx.debug_bounds("selection-bar").is_some());
    assert!(!says_saga(vcx), "{:?}", said(vcx));
}

#[test]
fn a_switch_of_library_drops_the_words_of_the_new_shelf() {
    let mut cx = TestAppContext::single();
    let mut fake = two_books_counted();
    fake.libraries.push(library("work", "Work library"));
    let (view, vcx) = open_with(&mut cx, fake);
    new_shelf_saga(vcx, &view);
    update(&view, vcx, |v, _, cx| {
        v.select_library(LibraryId("work".into()), cx)
    });
    settle(vcx);
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(1));
        v.state.selection.toggle(BookId(2));
        cx.notify();
    });
    assert!(vcx.debug_bounds("selection-bar").is_some());
    assert!(!says_saga(vcx), "{:?}", said(vcx));
}

#[test]
fn escape_says_that_the_selection_is_cleared() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(1));
        v.state.selection.toggle(BookId(2));
        cx.notify();
    });
    assert!(tab_to(vcx, "Middlemarch", 60), "Tab reaches the books");
    assert!(
        !said(vcx).iter().any(|w| w == "Selection cleared"),
        "{:?}",
        said(vcx)
    );
    press(vcx, "escape");
    settle(vcx);
    assert!(
        view.read_with(vcx, |v, _| v.state.selection.is_empty()),
        "Escape drops the selection"
    );
    assert!(
        said(vcx).iter().any(|w| w == "Selection cleared"),
        "{:?}",
        said(vcx)
    );
}

#[test]
fn escape_without_a_selection_says_nothing() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_two_books(&mut cx);
    assert!(tab_to(vcx, "Middlemarch", 60), "Tab reaches the books");
    press(vcx, "escape");
    settle(vcx);
    assert!(
        !said(vcx).iter().any(|w| w == "Selection cleared"),
        "{:?}",
        said(vcx)
    );
}

#[test]
fn escape_in_the_selection_bar_gives_the_focus_to_the_book() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(1));
        v.state.selection.toggle(BookId(2));
        cx.notify();
    });
    assert!(tab_to(vcx, "Middlemarch", 60), "Tab reaches the books");
    press(vcx, "shift-f10");
    let bar = focused(vcx);
    assert!(
        bar.as_ref().is_some_and(|(_, n)| !n.contains(", by ")),
        "the bar takes the focus: {bar:?}"
    );
    press(vcx, "escape");
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.state.selection.is_empty()));
    let book = focused(vcx);
    assert!(
        book.as_ref()
            .is_some_and(|(r, n)| *r == Role::Button && n.starts_with("Middlemarch, by ")),
        "{book:?}"
    );
}

#[test]
fn the_shelves_of_the_selection_open_on_the_first_shelf() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, shelves_fake());
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(1));
        v.state.selection.toggle(BookId(2));
        cx.notify();
    });
    update(&view, vcx, |v, _, cx| {
        v.toggle_menu(Menu::SelectionShelves, cx)
    });
    settle(vcx);
    let first = focused(vcx);
    assert!(
        first
            .as_ref()
            .is_some_and(|(r, n)| *r == Role::MenuItemCheckBox && n == "Alpha"),
        "{first:?}"
    );
    press(vcx, "down");
    let next = focused(vcx);
    assert!(
        next.as_ref()
            .is_some_and(|(r, n)| *r == Role::MenuItemCheckBox && n == "Beta"),
        "{next:?}"
    );
}

#[test]
fn shelf_and_status_of_the_selection_say_that_their_menu_is_open() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books_counted());
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(1));
        v.state.selection.toggle(BookId(2));
        cx.notify();
    });
    for (menu, button) in [
        (Menu::SelectionShelves, ryn_text::text!("many-bar-shelf")),
        (Menu::SelectionStatus, ryn_text::text!("many-bar-status")),
    ] {
        assert_eq!(button_expanded(vcx, button), Some(false), "{button}");
        update(&view, vcx, |v, _, cx| v.toggle_menu(menu, cx));
        assert_eq!(button_expanded(vcx, button), Some(true), "{button}");
        update(&view, vcx, |v, _, cx| v.close_menu(cx));
    }
}

#[test]
fn the_status_of_the_selection_says_the_change() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books_counted());
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(1));
        v.state.selection.toggle(BookId(2));
        cx.notify();
    });
    update(&view, vcx, |v, _, cx| {
        v.toggle_menu(Menu::SelectionStatus, cx)
    });
    let item = focused(vcx);
    assert!(
        item.as_ref().is_some_and(|(r, _)| matches!(
            r,
            Role::MenuItem | Role::MenuItemCheckBox | Role::MenuItemRadio
        )),
        "the menu takes the focus: {item:?}"
    );
    press(vcx, "down");
    press(vcx, "enter");
    let heard = said(vcx);
    assert!(
        heard
            .iter()
            .any(|w| w.starts_with("Status of 2 books set to ")),
        "{heard:?}"
    );
}

#[test]
fn the_arrow_keys_move_in_the_selection_bar() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, two_books_counted());
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(1));
        v.state.selection.toggle(BookId(2));
        cx.notify();
    });
    assert!(tab_to(vcx, "Middlemarch", 60), "Tab reaches the books");
    press(vcx, "shift-f10");
    let on = |vcx: &mut VisualTestContext, start: &str| {
        focused(vcx).is_some_and(|(r, n)| r == Role::Button && n.starts_with(start))
    };
    assert!(on(vcx, "Edit details"), "{:?}", focused(vcx));
    press(vcx, "right");
    assert!(on(vcx, "Add to shelf"), "{:?}", focused(vcx));
    press(vcx, "left");
    assert!(on(vcx, "Edit details"), "{:?}", focused(vcx));
    press(vcx, "left");
    assert!(
        on(vcx, "Edit details"),
        "the first action stays: {:?}",
        focused(vcx)
    );
    press(vcx, "end");
    assert!(on(vcx, "Clear"), "{:?}", focused(vcx));
    press(vcx, "right");
    assert!(
        on(vcx, "Clear"),
        "the last action stays: {:?}",
        focused(vcx)
    );
    press(vcx, "home");
    assert!(on(vcx, "Edit details"), "{:?}", focused(vcx));
}

#[test]
fn a_select_of_all_keeps_the_description_of_the_focused_book() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_with(&mut cx, two());
    assert!(
        key_to(vcx, "tab", "Middlemarch", 60),
        "Tab reaches the books: {:?}",
        focused(vcx)
    );
    let before = focused_description(vcx).unwrap_or_default();
    assert!(!before.starts_with("selected"), "{before:?}");
    press(vcx, &shortcut("cmd-a"));
    assert!(
        said(vcx).contains(&ryn_view::many::bar_label(2)),
        "the count of the selection is said: {:?}",
        said(vcx)
    );
    assert_eq!(focused_description(vcx).as_deref(), Some(before.as_str()));
    press(vcx, "right");
    let next = focused(vcx);
    assert!(
        next.as_ref()
            .is_some_and(|(_, n)| n.starts_with("Persuasion, by ")),
        "{next:?}"
    );
    let words = focused_description(vcx).unwrap_or_default();
    assert!(words.starts_with("selected, "), "{words:?}");
}

fn open_many(cx: &mut TestAppContext) -> (gpui::Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = with_selection(cx);
    vcx.simulate_keystrokes(&shortcut("cmd-e"));
    settle(vcx);
    assert!(
        view.read_with(vcx, |v, _| v.many_form().is_some()),
        "the sheet for many books is open"
    );
    (view, vcx)
}

#[test]
fn the_sheet_for_many_books_says_its_books_and_no_loose_texts() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_many(&mut cx);
    let nodes = tree(vcx);
    let (_, node) = dialog_of_sheet(&nodes);
    assert_eq!(node.label(), Some("Edit details of 3 books"));
    let books = node.description().unwrap_or_default();
    for title in ["Book 1", "Book 2", "Book 3"] {
        assert!(books.contains(title), "{books:?}");
    }
    assert!(books.contains(", "), "the titles are apart: {books:?}");
    let loose = loose_texts_of_dialog(&nodes);
    assert!(loose.is_empty(), "loose texts: {loose:?}");
}

#[test]
fn the_sheet_for_many_books_opens_on_the_field_of_the_authors() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_many(&mut cx);
    assert_eq!(
        focused(vcx),
        Some((Role::TextInput, "Add author".to_owned()))
    );
}

#[test]
fn a_field_of_many_books_says_its_label_and_no_placeholder_of_no_value() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_many(&mut cx);
    let nodes = tree(vcx);
    let fields = in_dialog(&nodes, &[Role::TextInput]);
    let names: Vec<&str> = fields.iter().map(|(_, n)| n.as_str()).collect();
    for wanted in [
        "Series",
        "Publisher, mixed values",
        "Published",
        "First number (1 if you leave it empty)",
        "Add author",
        "Add genre",
        "Add tag",
    ] {
        assert!(names.contains(&wanted), "{wanted} in {names:?}");
    }
    let placeholders: Vec<&str> = fields
        .iter()
        .filter_map(|(node, _)| node.placeholder())
        .collect();
    for sample in ["None", "–", "1", "Mixed values"] {
        assert!(!placeholders.contains(&sample), "{placeholders:?}");
    }
}

#[test]
fn each_menu_of_the_sheet_for_many_books_says_its_field() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_many(&mut cx);
    let nodes = tree(vcx);
    let buttons = in_dialog(&nodes, &[Role::Button]);
    assert!(
        buttons.iter().any(|(_, n)| n.starts_with("Language: ")),
        "{buttons:?}"
    );
    assert!(
        buttons
            .iter()
            .any(|(_, n)| n.starts_with("Section in the 3D library: ")),
        "{buttons:?}"
    );
    for (menu, name) in [
        (Menu::Language, "Language"),
        (Menu::Section, "Section in the 3D library"),
    ] {
        update(&view, vcx, move |v, _, cx| v.toggle_menu(menu, cx));
        settle(vcx);
        let nodes = tree(vcx);
        let menus: Vec<Option<String>> = nodes
            .values()
            .filter(|n| n.role() == Role::Menu)
            .map(|n| n.label().map(str::to_owned))
            .collect();
        assert_eq!(menus, vec![Some(name.to_owned())], "{menu:?}");
        update(&view, vcx, move |v, _, cx| v.toggle_menu(menu, cx));
        settle(vcx);
    }
}

#[test]
fn a_chip_of_many_books_says_its_name_once_on_its_button() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_many(&mut cx);
    let nodes = tree(vcx);
    let labels: Vec<String> = in_dialog(&nodes, &[Role::Label])
        .into_iter()
        .map(|(_, words)| words)
        .collect();
    assert!(
        !labels.iter().any(|l| l == "book club"),
        "the chip is a loose text: {labels:?}"
    );
    let buttons = in_dialog(&nodes, &[Role::Button]);
    let (remove, _) = buttons
        .iter()
        .find(|(_, n)| n == "Remove book club")
        .expect("the button of the chip says the name");
    assert_eq!(remove.description(), Some("Tag 1 of 1"));
}

#[test]
fn number_in_order_is_a_check_box_with_its_state() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = open_many(&mut cx);
    let nodes = tree(vcx);
    let boxes = in_dialog(&nodes, &[Role::CheckBox]);
    let (check, _) = boxes
        .iter()
        .find(|(_, n)| n == "Number in order")
        .expect("the check box Number in order");
    assert!(matches!(
        check.toggled(),
        Some(Toggled::True | Toggled::False)
    ));
}

#[test]
fn the_menus_of_the_selection_are_named_by_their_heading() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = with_selection(&mut cx);
    for (menu, name) in [
        (Menu::SelectionStatus, "Status of 3 books"),
        (Menu::SelectionShelves, "Add 3 books to a shelf"),
    ] {
        update(&view, vcx, move |v, _, cx| v.toggle_menu(menu, cx));
        settle(vcx);
        let nodes = tree(vcx);
        let (id, label) = nodes
            .iter()
            .find(|(_, n)| n.role() == Role::Menu)
            .map(|(id, n)| (*id, n.label().map(str::to_owned)))
            .expect("the menu is open");
        assert_eq!(label.as_deref(), Some(name), "{menu:?}");
        let heading = subtree(&nodes, id)
            .iter()
            .skip(1)
            .filter_map(|c| nodes.get(c))
            .any(|n| n.role() == Role::Label && n.label() == Some(name));
        assert!(!heading, "the heading is an item of {menu:?}");
        update(&view, vcx, move |v, _, cx| v.toggle_menu(menu, cx));
        settle(vcx);
    }
}

#[test]
fn the_first_shelf_of_the_selection_says_what_comes_after_the_shelves() {
    let mut cx = TestAppContext::single();
    let mut middlemarch = row(1, "Middlemarch", &["George Eliot"]);
    middlemarch.shelves = vec!["Victorian".into()];
    let mut persuasion = row(2, "Persuasion", &["Jane Austen"]);
    persuasion.shelves = vec!["Regency".into()];
    let mut books = Fake::new(vec![detail(middlemarch), detail(persuasion)]);
    books.facets.total = 2;
    let (view, vcx) = open(&mut cx, books, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    assert!(tab_to(vcx, "Middlemarch", 60));
    press(vcx, &shortcut("cmd-a"));
    update(&view, vcx, |v, _, cx| {
        v.toggle_menu(Menu::SelectionShelves, cx)
    });
    let nodes = tree(vcx);
    let mut said: Vec<&str> = nodes
        .values()
        .filter(|n| {
            n.role() == Role::MenuItemCheckBox && matches!(n.label(), Some("Victorian" | "Regency"))
        })
        .map(|n| n.description().unwrap_or_default())
        .collect();
    said.sort_unstable();
    assert_eq!(
        said,
        [
            "1 of the 2 books",
            "1 of the 2 books. After the shelves: New shelf, a field for the name of a new \
             shelf, and then Add. Down after the last shelf goes to the field.",
        ],
        "only the first shelf says what comes after the shelves"
    );
}

#[test]
fn undo_stands_after_a_note_and_a_mixed_field_of_names_is_as_high_as_a_text_field() {
    let mut cx = TestAppContext::single();
    let mut details = numbered_books(2);
    details[0].tags = vec!["one".into()];
    details[1].tags = vec!["two".into()];
    let (view, vcx) = open(
        &mut cx,
        Fake::new(details),
        Appearance::default(),
        1280.,
        800.,
    );
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(1));
        v.state.selection.toggle(BookId(2));
        cx.notify();
    });
    vcx.simulate_keystrokes(&shortcut("cmd-e"));
    settle(vcx);
    let well = bounds(vcx, "many-well Tags");
    assert_eq!(f(well.size.height), 32., "{well:?}");
    update(&view, vcx, |v, _, cx| {
        let form = v.many_form_mut().unwrap();
        form.set_mode(ryn_view::many::ManyField::Tags, ryn_view::many::Mode::Add);
        form.tags.names.push("To sort".into());
        v.many_changed(cx);
    });
    settle(vcx);
    let was = bounds(vcx, "many-was Tags");
    let undo = bounds(vcx, "many-undo Tags");
    assert!(
        f(undo.right()) < f(was.right()) - 40.,
        "Undo at the end of the row: {undo:?} in {was:?}"
    );
}

fn admin_of(address: &str, state: LinkState) -> Connection {
    Connection {
        target: Target::AnotherMac {
            address: address.into(),
        },
        state,
        level: Some(Level::Admin),
        ..Connection::this_mac("Sid’s iMac")
    }
}

#[test]
fn a_server_that_comes_back_keeps_the_sheet_and_the_selection() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(numbered_books(3));
    fake.connection = admin_of("192.168.1.20:7313", LinkState::Connected);
    let next = fake.next_connection.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(1));
        v.state.selection.toggle(BookId(2));
        cx.notify();
    });
    vcx.simulate_keystrokes(&shortcut("cmd-e"));
    settle(vcx);
    update(&view, vcx, |v, _, cx| {
        let form = v.many_form_mut().expect("the sheet is open");
        form.set_mode(ryn_view::many::ManyField::Tags, ryn_view::many::Mode::Add);
        form.tags.names.push("To sort".into());
        v.many_changed(cx);
    });
    let mut check = |address: &str, state: LinkState| {
        *next.lock().unwrap() = Some(admin_of(address, state.clone()));
        for _ in 0..4 {
            vcx.executor().advance_clock(Duration::from_secs(1));
            vcx.run_until_parked();
        }
        settle(vcx);
        view.read_with(vcx, |v, _| {
            assert_eq!(v.state.server.connection.state, state);
            let typed = v.many_form().map(|form| form.tags.names.clone());
            (typed, v.selection().len())
        })
    };
    let kept = (Some(vec!["To sort".to_owned()]), 2);
    assert_eq!(check("192.168.1.20:7313", LinkState::Unreachable), kept);
    assert_eq!(check("192.168.1.20:7313", LinkState::Connected), kept);
    assert_eq!(check("192.168.1.30:7313", LinkState::Connected), (None, 0));
}
