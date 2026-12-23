//! ⌘E (Ctrl+E) while a sheet "Edit details" is open: the sheet stays as it is, with what
//! the user typed. The same for the sheet of many books.

use crate::common;

use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_ui::LibraryWindow;
use ryn_view::many::ManyText;

fn title(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> String {
    view.read_with(vcx, |v, _| {
        v.edit_form().expect("the sheet").values.title.clone()
    })
}

#[test]
fn the_edit_key_in_the_open_sheet_keeps_the_typed_changes() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_page(&mut cx, middlemarch_on_shelves());
    press(vcx, &shortcut("cmd-e"));
    vcx.simulate_input(", again");
    settle(vcx);
    let typed = title(&view, vcx);
    assert!(typed.contains(", again"), "{typed:?}");

    press(vcx, &shortcut("cmd-e"));
    assert_eq!(title(&view, vcx), typed);
    assert!(!view.read_with(vcx, |v, _| v.discard_open()));

    // The alert "Discard 1 change?" keeps its question and the changes behind it.
    press(vcx, "escape");
    assert!(view.read_with(vcx, |v, _| v.discard_open()));
    press(vcx, &shortcut("cmd-e"));
    assert_eq!(title(&view, vcx), typed);
    assert!(view.read_with(vcx, |v, _| v.discard_open()));
}

fn publisher(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> String {
    view.read_with(vcx, |v, _| {
        let form = v.many_form().expect("the sheet for many books");
        form.text(ManyText::Publisher).to_owned()
    })
}

fn set_publisher(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| {
        let form = v.many_form_mut().expect("the sheet for many books");
        form.set_text(ManyText::Publisher, "Blackwood".into());
        v.many_changed(cx);
    });
    settle(vcx);
}

#[test]
fn the_edit_key_in_the_open_sheet_for_many_books_keeps_the_changes() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = with_selection(&mut cx);
    press(vcx, &shortcut("cmd-e"));
    set_publisher(&view, vcx);
    press(vcx, &shortcut("cmd-e"));
    assert_eq!(publisher(&view, vcx), "Blackwood");
}

/// Two presses of the key ask for the details of the books two times. The second answer
/// comes while the sheet of the first one is open and has a change.
#[test]
fn a_late_answer_for_many_books_keeps_the_changes_of_the_open_sheet() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = with_selection(&mut cx);
    press(vcx, &shortcut("cmd-e"));
    let mut changed = view
        .read_with(vcx, |v, _| v.many_form().cloned())
        .expect("the sheet for many books");
    changed.set_text(ManyText::Publisher, "Blackwood".into());
    press(vcx, "escape");
    assert!(view.read_with(vcx, |v, _| v.many_form().is_none()));
    update(&view, vcx, |v, _, cx| {
        v.open_edit_many(cx);
        v.open_many_with(changed, cx);
    });
    settle(vcx);
    assert_eq!(publisher(&view, vcx), "Blackwood");
}
