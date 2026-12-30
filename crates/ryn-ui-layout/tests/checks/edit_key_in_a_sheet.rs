use std::time::Duration;

use crate::common;

use common::*;
use gpui::{Entity, Modifiers, Role, TestAppContext, VisualTestContext, point, px};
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
    vcx.simulate_input("!");
    settle(vcx);
    let typed = title(&view, vcx);
    assert!(typed.contains("!"), "{typed:?}");

    press(vcx, &shortcut("cmd-e"));
    assert_eq!(title(&view, vcx), typed);
    assert!(!view.read_with(vcx, |v, _| v.discard_open()));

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
    update(&view, vcx, |v, window, cx| {
        v.open_edit_many(window, cx);
        v.open_many_with(changed, cx);
    });
    assert_eq!(publisher(&view, vcx), "Blackwood");
}

type Open = fn(&Entity<LibraryWindow>, &mut VisualTestContext);

#[test]
fn the_progress_of_the_page_does_not_take_the_focus_from_what_opened_after_the_click_on_it() {
    what_opens_later_keeps_the_focus("book-stats");
}

#[test]
fn the_rating_of_the_page_does_not_take_the_focus_from_what_opened_after_the_click_on_it() {
    what_opens_later_keeps_the_focus("book-rating");
}

fn focused_after_the_delay(vcx: &mut VisualTestContext) -> Option<(Role, String)> {
    vcx.executor().advance_clock(Duration::from_secs(1));
    settle(vcx);
    focused(vcx)
}

fn what_opens_later_keeps_the_focus(figure: &'static str) {
    let opened: [(&str, Open); 3] = [
        ("Edit details", |_, vcx| press(vcx, &shortcut("cmd-e"))),
        ("the alert of Remove book", |view, vcx| {
            update(view, vcx, |v, _, cx| {
                v.state.book.confirm_remove = true;
                cx.notify();
            })
        }),
        ("the menu More", |_, vcx| press_button(vcx, "More")),
    ];
    for (what, open) in opened {
        let mut cx = TestAppContext::single();
        let (view, vcx) = open_page(&mut cx, middlemarch_on_shelves());
        click_on_figure(vcx, figure);
        open(&view, vcx);
        let before = focused(vcx);
        assert!(before.is_some(), "{what} takes the focus");
        assert_eq!(focused_after_the_delay(vcx), before, "{what}");
    }
}

#[test]
fn a_click_on_a_figure_of_the_page_gives_the_focus_to_its_control_after_a_delay() {
    for (figure, role, name) in [
        ("book-stats", Role::TextInput, "Progress, in percent"),
        ("book-rating", Role::Slider, "Your rating"),
    ] {
        let mut cx = TestAppContext::single();
        let (_view, vcx) = open_page(&mut cx, middlemarch_on_shelves());
        click_on_figure(vcx, figure);
        let now = focused_after_the_delay(vcx).expect("the focus");
        assert!(now.0 == role && now.1.starts_with(name), "{now:?}");
    }
}

pub fn click_on_figure(vcx: &mut VisualTestContext, figure: &'static str) {
    let area = bounds(vcx, figure);
    let at = area.origin + point(px(12.), area.size.height / 2.);
    vcx.simulate_click(at, Modifiers::none());
    settle(vcx);
}
