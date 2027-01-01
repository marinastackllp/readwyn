use crate::common;
use crate::common::quit_over_other_views::*;

use common::*;
use gpui::accesskit::Role;
use gpui::{Context, Entity, Focusable, TestAppContext, VisualTestContext};
use ryn_api::BookId;
use ryn_ui::LibraryWindow;

use crate::quit_while_importing::alert_open;

fn asks(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    assert!(alert_open(view, vcx), "the quit did not ask");
    for _ in 0..3 {
        settle(vcx);
        assert_eq!(
            focused(vcx),
            Some((Role::Button, "Keep importing".to_owned())),
            "the alert has the focus"
        );
    }
}

fn quit_and_close_ask(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    let before = focused(vcx);
    vcx.dispatch_action(ryn_ui::Quit);
    settle(vcx);
    asks(view, vcx);
    press(vcx, "escape");
    assert!(!alert_open(view, vcx), "Escape closes the alert");
    assert_eq!(focused(vcx), before, "the focus goes back");

    let goes_on = update(view, vcx, |v, window, cx| v.close_may_go_on(window, cx));
    assert!(!goes_on, "the window closed in the middle of the import");
    asks(view, vcx);
    press(vcx, "escape");
    assert!(!alert_open(view, vcx), "Escape closes the alert");
    assert_eq!(focused(vcx), before, "the focus goes back");
}

#[test]
fn a_quit_asks_over_a_book() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = in_a_book(&mut cx);
    quit_and_close_ask(&view, vcx);
    let reader = view.read_with(vcx, |v, _| v.reader.clone());
    let reader = reader.expect("the book stays open");
    assert!(
        reader.update_in(vcx, |r, window, cx| r.focus_handle(cx).is_focused(window)),
        "the pages have the keys again"
    );
}

#[test]
fn a_quit_asks_over_a_comic() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = in_a_comic(&mut cx);
    quit_and_close_ask(&view, vcx);
    assert!(
        view.read_with(vcx, |v, _| v.comic.is_some()),
        "the comic stays open"
    );
}

#[test]
fn a_quit_asks_over_the_story() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = in_the_story(&mut cx);
    quit_and_close_ask(&view, vcx);
    assert!(story_shows(&view, vcx), "the story stays open");
}

#[test]
fn a_quit_asks_over_the_3d_library_and_frees_the_pointer() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = in_the_3d_library(&mut cx);
    quit_and_close_ask(&view, vcx);
    let l3d = view.read_with(vcx, |v, _| v.library3d.clone());
    let l3d = l3d.expect("the 3D library stays open");
    l3d.update(vcx, |l, cx| l.lock_pointer(cx));
    settle(vcx);
    assert!(
        l3d.read_with(vcx, |l, _| l.pointer_locked()),
        "the mouse look"
    );
    vcx.dispatch_action(ryn_ui::Quit);
    settle(vcx);
    asks(&view, vcx);
    assert!(
        !l3d.read_with(vcx, |l, _| l.pointer_locked()),
        "no pointer for the buttons of the alert"
    );
}

#[test]
fn the_wait_of_stop_and_quit_shows_over_a_book() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = in_a_book(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.state.quit.stopping = true;
        v.state.begin_call(Some(app_step("Stopping the import")));
        cx.notify();
    });
    let nodes = tree(vcx);
    assert!(
        with_role(&nodes, Role::Status)
            .iter()
            .any(|(_, name)| name == "Stopping the import…"),
        "the busy line"
    );
}

type Change = fn(&mut LibraryWindow, &mut Context<LibraryWindow>);

fn quit_with_a_refused_rating(cx: &mut TestAppContext, fake: Fake) -> Opened<'_> {
    let words = "was not saved. The disk is full.";
    quit_with_a_refused(cx, fake, |v, cx| v.set_rating(Some(4), cx), words)
}

fn quit_with_a_refused<'a>(
    cx: &'a mut TestAppContext,
    fake: Fake,
    change: Change,
    words: &str,
) -> Opened<'a> {
    let saves_fail = fake.saves_fail.clone();
    let (view, vcx) = open_with(cx, fake);
    open_first_book(&view, vcx);
    *saves_fail.lock().unwrap() = true;
    // Not `update`: it lets the call run.
    view.update_in(vcx, |v, _, cx| change(v, cx));
    vcx.executor().set_block_on_ticks(1000..=1000);
    vcx.dispatch_action(ryn_ui::Quit);
    settle(vcx);
    assert_eq!(vcx.cx.quits(), 0);
    let nodes = tree(vcx);
    let shown = with_role(&nodes, Role::Alert);
    assert!(
        shown.iter().any(|(_, name)| name.contains(words)),
        "{shown:?}"
    );
    (view, vcx)
}

#[test]
fn the_keyboard_dismisses_a_change_refused_at_a_quit_over_a_book_and_a_comic() {
    for fake in [shelf_with_a_book_to_read(), shelf_with_a_comic()] {
        let mut cx = TestAppContext::single();
        let (view, vcx) = quit_with_a_refused_rating(&mut cx, fake);
        the_keyboard_dismisses_the_message(&view, vcx);
    }
}

#[test]
fn a_change_refused_at_a_quit_stays_over_a_book_with_a_later_failure_after_it() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = quit_with_a_refused_rating(&mut cx, shelf_with_a_book_to_read());
    let refused = view.read_with(vcx, |v, _| v.state.notices.message.clone());
    update(&view, vcx, |v, _, cx| {
        v.state.notices.error("The services did not load.");
        cx.notify();
    });
    let both = format!("{} The services did not load.", refused.expect("a refusal"));
    assert!(find_node(vcx, Role::Alert, &both).is_some(), "{both}");
    the_keyboard_dismisses_the_message(&view, vcx);
}

fn the_keyboard_dismisses_the_message(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    let is_open = |v: &LibraryWindow| v.reader.is_some() || v.comic.is_some();
    assert!(view.read_with(vcx, |v, _| is_open(v)));
    let before = focused(vcx);
    for key in ["shift-tab", "tab"] {
        assert!(
            press_until(vcx, key, 40, |_, name| name == "Dismiss"),
            "{key} does not reach the button"
        );
        settle(vcx);
        let now = focused(vcx).expect("a focus");
        assert_eq!(now, (Role::Button, "Dismiss".to_owned()));
    }
    press(vcx, "enter");
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.notices.message.clone()),
        None
    );
    assert!(view.read_with(vcx, |v, _| is_open(v)), "the book stays");
    assert_eq!(focused(vcx), before, "the book has the keys again");
}

#[test]
fn the_book_has_the_keys_after_an_information_covers_a_change_refused_at_a_quit() {
    for fake in [shelf_with_a_book_to_read(), shelf_with_a_comic()] {
        let mut cx = TestAppContext::single();
        let (view, vcx) = quit_with_a_refused_rating(&mut cx, fake);
        assert!(press_until(vcx, "tab", 40, |_, name| name == "Dismiss"));
        settle(vcx);
        view.update_in(vcx, |v, _, cx| {
            v.state.notices.info("Copied.");
            cx.notify();
        });
        // Not `settle`: a second frame can hide the fault.
        vcx.run_until_parked();
        vcx.simulate_keystrokes("escape");
        vcx.run_until_parked();
        assert!(
            view.read_with(vcx, |v, _| v.reader.is_none() && v.comic.is_none()),
            "Escape closes the book"
        );
    }
}

#[test]
fn the_keyboard_dismisses_a_shelf_of_many_books_refused_at_a_quit_over_a_book() {
    let mut cx = TestAppContext::single();
    let add: Change = |v, cx| {
        v.state.selection.select_all(&[BookId(1), BookId(2)]);
        v.set_selection_shelf("To sort".into(), true, None, cx);
    };
    let words = "The books were not added to To sort. The disk is full.";
    let (view, vcx) = quit_with_a_refused(&mut cx, shelf_with_a_book_to_read(), add, words);
    the_keyboard_dismisses_the_message(&view, vcx);
}

#[test]
fn the_keyboard_dismisses_a_removal_refused_at_a_quit_over_a_book() {
    let mut cx = TestAppContext::single();
    let remove: Change = |v, cx| v.hold_book_removal(BookId(2), cx);
    let words = "The book was not removed. The disk is full.";
    let (view, vcx) = quit_with_a_refused(&mut cx, shelf_with_a_book_to_read(), remove, words);
    the_keyboard_dismisses_the_message(&view, vcx);
}

#[test]
fn a_change_refused_at_a_quit_leaves_the_keys_to_the_book() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = quit_with_a_refused_rating(&mut cx, shelf_with_a_book_to_read());
    press(vcx, &shortcut("cmd-f"));
    settle(vcx);
    vcx.simulate_input("a");
    settle(vcx);
    let (role, _) = focused(vcx).expect("a focus");
    assert_eq!(role, Role::TextInput, "the field to find a text");
    press(vcx, "escape");
    press(vcx, "escape");
    assert!(
        view.read_with(vcx, |v, _| v.reader.is_none()),
        "Escape closes the book"
    );
}
