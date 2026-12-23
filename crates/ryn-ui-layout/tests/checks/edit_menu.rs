//! The Edit menu and a text field: Copy and Select All act on the field that has the
//! focus, and the field undoes and redoes its edits with the keys and with the menu
//! (`docs/features.md`, "The menu bar").

use crate::common;

use common::*;
use gpui::{Action, Entity, TestAppContext, VisualTestContext};
use ryn_ui::LibraryWindow;

/// The action of the item `name` of the Edit menu, as the menu bar sends it.
fn edit_item(name: &str) -> Box<dyn Action> {
    let menus = ryn_ui::menus::menus();
    let edit = menus
        .iter()
        .find(|m| m.name.as_ref() == "Edit")
        .expect("the Edit menu");
    edit.items
        .iter()
        .find_map(|item| match item {
            gpui::MenuItem::Action {
                name: item, action, ..
            } if item.as_ref() == name => Some(action.boxed_clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no item {name} in the Edit menu"))
}

/// Chooses the item `name` of the Edit menu, as a click in the menu bar does.
fn choose(vcx: &mut VisualTestContext, name: &str) {
    let action = edit_item(name);
    vcx.update(|window, cx| window.dispatch_action(action, cx));
    settle(vcx);
}

/// The menu bar shows the item `name` enabled: the focus has a handler of its action.
fn enabled(vcx: &mut VisualTestContext, name: &str) -> bool {
    let action = edit_item(name);
    settle(vcx);
    vcx.update(|window, cx| window.is_action_available(action.as_ref(), cx))
}

/// The text of the search of the library.
pub(crate) fn search_text(
    view: &Entity<LibraryWindow>,
    vcx: &mut VisualTestContext,
) -> Option<String> {
    view.read_with(vcx, |v, _| v.state.library.query.filter.text.clone())
}

/// The library of two books, with the focus in its search and `text` typed there.
pub(crate) fn typed_in_search<'a>(
    cx: &'a mut TestAppContext,
    text: &str,
) -> (Entity<LibraryWindow>, &'a mut VisualTestContext) {
    let (view, vcx) = open_two_books(cx);
    update(&view, vcx, |v, window, cx| v.focus_search(window, cx));
    vcx.simulate_input(text);
    settle(vcx);
    (view, vcx)
}

#[test]
fn edit_copy_copies_the_selection_of_the_focused_field() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = typed_in_search(&mut cx, "Middle");
    press(vcx, &shortcut("cmd-a"));
    assert!(enabled(vcx, "Copy"), "Copy is enabled in a text field");
    choose(vcx, "Copy");
    let copied = vcx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("Middle"));
}

#[test]
fn edit_select_all_selects_the_text_of_the_focused_field_not_the_books() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = typed_in_search(&mut cx, "Middle");
    choose(vcx, "Select All");
    assert!(
        view.read_with(vcx, |v, _| v.state.selection.is_empty()),
        "no book is selected"
    );
    // The whole text is selected: the next letter replaces it.
    vcx.simulate_input("E");
    settle(vcx);
    assert_eq!(search_text(&view, vcx).as_deref(), Some("E"));
}

#[test]
fn edit_select_all_selects_the_books_when_a_book_has_the_focus() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    // Down in the empty search goes to the books.
    update(&view, vcx, |v, window, cx| v.focus_search(window, cx));
    press(vcx, "down");
    assert!(
        focused(vcx).is_some_and(|(_, name)| name.contains(", by ")),
        "a book has the focus: {:?}",
        focused(vcx)
    );
    choose(vcx, "Select All");
    assert_eq!(view.read_with(vcx, |v, _| v.state.selection.len()), 2);
}

#[test]
fn undo_and_redo_are_disabled_in_a_field_without_edits() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_two_books(&mut cx);
    update(&view, vcx, |v, window, cx| v.focus_search(window, cx));
    assert!(!enabled(vcx, "Undo"), "nothing to undo");
    assert!(!enabled(vcx, "Redo"), "nothing to redo");
}

#[test]
fn a_text_field_undoes_and_redoes_its_typing_with_the_keys() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = typed_in_search(&mut cx, "Middle");
    assert!(enabled(vcx, "Undo"));
    assert!(!enabled(vcx, "Redo"));
    press(vcx, &shortcut("cmd-z"));
    assert_eq!(search_text(&view, vcx), None, "the typing goes");
    assert!(!enabled(vcx, "Undo"));
    assert!(enabled(vcx, "Redo"));
    press(vcx, &shortcut("cmd-shift-z"));
    assert_eq!(search_text(&view, vcx).as_deref(), Some("Middle"));
    assert!(!enabled(vcx, "Redo"));
}

#[test]
fn edit_undo_and_redo_act_on_the_focused_field() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = typed_in_search(&mut cx, "Middle");
    // A paste is a step of its own.
    vcx.write_to_clipboard(gpui::ClipboardItem::new_string("march".into()));
    press(vcx, &shortcut("cmd-v"));
    assert_eq!(search_text(&view, vcx).as_deref(), Some("Middlemarch"));
    choose(vcx, "Undo");
    assert_eq!(search_text(&view, vcx).as_deref(), Some("Middle"));
    choose(vcx, "Redo");
    assert_eq!(search_text(&view, vcx).as_deref(), Some("Middlemarch"));
    choose(vcx, "Undo");
    choose(vcx, "Undo");
    assert_eq!(search_text(&view, vcx), None);
}
