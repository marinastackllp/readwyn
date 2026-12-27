use std::time::Duration;

use crate::common;
use crate::edit_after_a_write::begin_write;
use crate::edit_again_after_a_save::{TheLibrary, open_edit, open_page_of, save};
use crate::edit_late_open::*;

use common::*;
use gpui::accesskit::{Action, ActionRequest, TreeId};
use gpui::{
    AppContext as _, Context, Entity, EntityInputHandler as _, FocusHandle, IntoElement, Modifiers,
    MouseButton, Render, Role, TestAppContext, VisualTestContext, Window, div, prelude::*,
};
use ryn_api::*;
use ryn_ui::input::{self, TextInput};
use ryn_ui::window::LibraryWindow;
use ryn_view::state::BookTab;

type Act = fn(&Entity<LibraryWindow>, &mut VisualTestContext);

fn title_of_the_sheet(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<String> {
    view.read_with(vcx, |v, _| {
        v.edit_form().map(|form| form.values.title.clone())
    })
}

fn find_the_book(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    over_the_library(view, vcx);
    press(vcx, &shortcut("cmd-f"));
    vcx.simulate_input("Middlem");
    vcx.executor().advance_clock(Duration::from_secs(1));
    settle(vcx);
    let rows = view.read_with(vcx, |v, _| v.state.library.rows.len());
    assert_eq!(rows, 1);
    assert!(tab_to(vcx, "Middlemarch", 60), "{:?}", focused(vcx));
}

fn page_with_the_progress<'a>(
    library: &TheLibrary,
    view: &Entity<LibraryWindow>,
    vcx: &'a mut VisualTestContext,
) -> &'a mut VisualTestContext {
    library.write(BookId(1), |detail| detail.row.percent_read = Some(12.));
    update(view, vcx, |v, _, cx| v.refresh(cx));
    vcx
}

fn click_on_the_progress(vcx: &mut VisualTestContext) {
    let at = place_of(vcx, Role::Button, "12% read");
    vcx.simulate_click(at, Modifiers::none());
}

fn after_the_delay_of_the_focus(vcx: &mut VisualTestContext) {
    vcx.executor().advance_clock(Duration::from_millis(500));
    settle(vcx);
}

#[test]
fn a_late_sheet_opens_after_the_app_went_to_the_search_of_an_empty_list() {
    let requests: [Act; 2] = [
        |_, vcx| press(vcx, &shortcut("cmd-e")),
        |_, vcx| {
            press(vcx, "shift-f10");
            choose_with_the_keys(vcx, "Edit details");
        },
    ];
    for (index, request) in requests.into_iter().enumerate() {
        let mut cx = TestAppContext::single();
        let (library, view, vcx) = open_page_of(&mut cx);
        find_the_book(&view, vcx);
        let writing = begin_write(&view, vcx, 1);
        request(&view, vcx);
        library.write(BookId(1), |detail| detail.row.title = "Other".into());
        update(&view, vcx, |v, _, cx| v.refresh(cx));
        let rows = view.read_with(vcx, |v, _| v.state.library.rows.len());
        assert_eq!(rows, 0, "{index}");
        assert!(!sheet_is_open(&view, vcx), "{index}");
        end_of_the_write(&library, vcx, writing);
        let title = title_of_the_sheet(&view, vcx);
        assert_eq!(title.as_deref(), Some("Other"), "{index}");
    }
}

#[test]
fn the_edit_key_after_a_save_opens_the_sheet_until_the_search_loses_the_book() {
    for steps in 0.. {
        let mut cx = TestAppContext::single();
        let (_library, view, vcx) = open_page_of(&mut cx);
        find_the_book(&view, vcx);
        press(vcx, &shortcut("cmd-e"));
        view.update_in(vcx, |v, _, cx| {
            v.edit_form_mut().expect("the form").values.title = "Other".into();
            v.edit_changed(cx);
        });
        save(&view, vcx);
        for _ in 0..steps {
            vcx.executor().tick();
        }
        if view.read_with(vcx, |v, _| v.state.library.rows.is_empty()) {
            assert!(steps > 1);
            return;
        }
        key_down(vcx, &shortcut("cmd-e"), false);
        settle(vcx);
        let title = title_of_the_sheet(&view, vcx);
        assert_eq!(title.as_deref(), Some("Other"), "after {steps} steps");
    }
}

#[test]
fn a_late_sheet_opens_after_the_app_went_to_the_progress_of_an_earlier_click() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    let vcx = page_with_the_progress(&library, &view, vcx);
    click_on_the_progress(vcx);
    let writing = begin_write(&view, vcx, 1);
    press(vcx, &shortcut("cmd-e"));
    after_the_delay_of_the_focus(vcx);
    assert!(on_a_field(vcx), "{:?}", focused(vcx));
    end_of_the_write(&library, vcx, writing);
    assert!(sheet_is_open(&view, vcx));
}

#[test]
fn a_late_sheet_ends_if_the_user_asks_for_the_progress_after_it() {
    let asks: [Act; 2] = [
        |_, vcx| click_on_the_progress(vcx),
        |view, vcx| {
            let more = place_of(vcx, Role::Button, "More");
            vcx.simulate_click(more, Modifiers::none());
            settle(vcx);
            assert!(!sheet_is_open(view, vcx));
            choose_with_the_keys(vcx, "Set progress");
        },
    ];
    for (index, ask) in asks.into_iter().enumerate() {
        let mut cx = TestAppContext::single();
        let (library, view, vcx) = open_page_of(&mut cx);
        let vcx = page_with_the_progress(&library, &view, vcx);
        let writing = begin_write(&view, vcx, 1);
        press(vcx, &shortcut("cmd-e"));
        ask(&view, vcx);
        end_of_the_write(&library, vcx, writing);
        after_the_delay_of_the_focus(vcx);
        assert!(!sheet_is_open(&view, vcx), "{index}");
        assert!(on_a_field(vcx), "{index}: {:?}", focused(vcx));
    }
}

#[test]
fn a_late_sheet_opens_after_the_text_of_another_device_came_into_the_field() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = page_with_the_review(&mut cx);
    update(&view, vcx, |v, window, cx| v.focus_review(window, cx));
    let writing = begin_write(&view, vcx, 1);
    press(vcx, &shortcut("cmd-e"));
    library.write(BookId(1), |detail| {
        detail.review = Some("From the phone".into())
    });
    end_of_the_write(&library, vcx, writing);
    assert!(sheet_is_open(&view, vcx), "the review");

    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    let vcx = page_with_the_progress(&library, &view, vcx);
    click_on_the_progress(vcx);
    after_the_delay_of_the_focus(vcx);
    assert!(on_a_field(vcx), "{:?}", focused(vcx));
    let writing = begin_write(&view, vcx, 1);
    press(vcx, &shortcut("cmd-e"));
    library.write(BookId(1), |detail| detail.row.percent_read = Some(30.));
    end_of_the_write(&library, vcx, writing);
    assert!(sheet_is_open(&view, vcx), "the progress");
}

/// The write ends right after the act, while the review still has the focus that it had at the
/// request.
fn ends_after(what: &str, act: Act) {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = page_with_the_review(&mut cx);
    update(&view, vcx, |v, window, cx| v.focus_review(window, cx));
    vcx.simulate_input("fine ");
    let writing = begin_write(&view, vcx, 1);
    press(vcx, &shortcut("cmd-e"));
    act(&view, vcx);
    end_of_the_write(&library, vcx, writing);
    assert!(!sheet_is_open(&view, vcx), "{what}");
}

#[test]
fn a_late_sheet_ends_after_each_way_to_change_the_text_of_the_field() {
    let acts: [(&str, Act); 7] = [
        ("a key", |_, vcx| vcx.simulate_input("b")),
        ("an input method", |view, vcx| {
            let field = view.read_with(vcx, |v, _| v.shelf_name_input());
            field.update_in(vcx, |field, window, cx| {
                field.replace_and_mark_text_in_range(None, "か", None, window, cx)
            })
        }),
        ("Backspace", |_, vcx| press(vcx, "backspace")),
        ("Cut", |_, vcx| {
            vcx.dispatch_action(input::SelectAll);
            vcx.dispatch_action(input::Cut);
        }),
        ("Paste", |_, vcx| {
            vcx.write_to_clipboard(gpui::ClipboardItem::new_string("book".into()));
            vcx.dispatch_action(input::Paste);
        }),
        ("Undo", |_, vcx| vcx.dispatch_action(input::Undo)),
        ("a press in the field", |_, vcx| {
            let at = bounds(vcx, "book-review").origin + gpui::point(gpui::px(20.), gpui::px(20.));
            vcx.simulate_click(at, Modifiers::none());
        }),
    ];
    for (what, act) in acts {
        ends_after(what, act);
    }
}

#[test]
fn a_late_sheet_opens_if_the_user_went_to_the_field_only_before_the_request() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = page_with_the_review(&mut cx);
    let field = bounds(vcx, "book-review").center();
    vcx.simulate_click(field, Modifiers::none());
    vcx.simulate_input("fine");
    let writing = begin_write(&view, vcx, 1);
    press(vcx, &shortcut("cmd-e"));
    press(vcx, "left");
    end_of_the_write(&library, vcx, writing);
    assert!(sheet_is_open(&view, vcx));
}

fn focus_with_a_screen_reader(vcx: &mut VisualTestContext, role: Role, name: &str) {
    let nodes = tree(vcx);
    let (target_node, _) = find_with_id(&nodes, role, name).expect(name);
    vcx.update(|window, cx| {
        window.a11y_perform(
            ActionRequest {
                action: Action::Focus,
                target_tree: TreeId::ROOT,
                target_node,
                data: None,
            },
            cx,
        )
    });
    settle(vcx);
}

#[test]
fn a_late_sheet_ends_after_each_way_of_the_user_to_a_field_and_not_after_the_way_of_the_app() {
    let ways: [(&str, Act, bool); 4] = [
        (
            "Shift-Tab",
            |_, vcx| {
                assert!(move_to(vcx, "shift-tab", 90, |role, _| {
                    role == Role::TextInput || role == Role::MultilineTextInput
                }))
            },
            false,
        ),
        (
            "a screen reader",
            |_, vcx| focus_with_a_screen_reader(vcx, Role::TextInput, "Search"),
            false,
        ),
        (
            "the menu bar",
            |_, vcx| {
                vcx.dispatch_action(ryn_ui::FocusSearch);
                settle(vcx);
            },
            false,
        ),
        (
            "the app",
            |view, vcx| update(view, vcx, |v, window, cx| v.focus_search(window, cx)),
            true,
        ),
    ];
    for (what, go, opens) in ways {
        let mut cx = TestAppContext::single();
        let (library, view, vcx) = open_page_of(&mut cx);
        over_the_library(&view, vcx);
        let writing = begin_write(&view, vcx, 1);
        press(vcx, &shortcut("cmd-e"));
        go(&view, vcx);
        assert!(on_a_field(vcx), "{what}: {:?}", focused(vcx));
        end_of_the_write(&library, vcx, writing);
        assert_eq!(sheet_is_open(&view, vcx), opens, "{what}");
    }
}

#[test]
fn a_late_sheet_opens_after_the_user_typed_in_another_window() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    let other = vcx.update(|_, cx| {
        cx.open_window(Default::default(), |_, cx| {
            cx.new(|cx| TextInput::new("Name", cx))
        })
        .expect("a window")
    });
    let writing = begin_write(&view, vcx, 1);
    open_edit(&view, vcx);
    vcx.update(|_, cx| {
        other.update(cx, |field, window, cx| {
            field.replace_text_in_range(None, "a", window, cx)
        })
    })
    .expect("the window");
    end_of_the_write(&library, vcx, writing);
    assert!(sheet_is_open(&view, vcx));
}

#[test]
fn a_late_sheet_waits_until_no_button_of_the_mouse_is_down() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    let writing = begin_write(&view, vcx, 1);
    open_edit(&view, vcx);
    let at = place_of(vcx, Role::Tab, "Highlights");
    mouse_down(vcx, at);
    vcx.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    vcx.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    end_of_the_write(&library, vcx, writing);
    assert!(!sheet_is_open(&view, vcx), "the left button is down");
    mouse_up(vcx, at);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.state.shown_book_tab(), BookTab::Highlights);
    });
    assert!(sheet_is_open(&view, vcx));
}

struct TakesTheFocus {
    of_the_app: FocusHandle,
    of_the_key: FocusHandle,
    draws_take_it: bool,
}

impl Render for TakesTheFocus {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if std::mem::take(&mut self.draws_take_it) {
            window.focus(&self.of_the_app);
        }
        div()
            .size_full()
            .on_key_down(cx.listener(|this, _, window, _| window.focus(&this.of_the_key)))
            .child(div().track_focus(&self.of_the_app))
            .child(div().track_focus(&self.of_the_key))
    }
}

#[test]
fn the_focus_of_a_frame_that_a_key_draws_is_not_a_focus_of_the_user() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = cx.add_window_view(|_, cx| TakesTheFocus {
        of_the_app: cx.focus_handle(),
        of_the_key: cx.focus_handle(),
        draws_take_it: false,
    });
    let up = |vcx: &mut VisualTestContext| {
        vcx.update(|window, cx| {
            view.update(cx, |view, _| view.draws_take_it = true);
            window.refresh();
            let keystroke = gpui::Keystroke::parse("a").unwrap();
            window.dispatch_event(
                gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
                cx,
            );
            assert!(view.read(cx).of_the_app.is_focused(window));
            window.focus_by_user()
        })
    };
    assert_eq!(up(vcx), None);
    vcx.simulate_keystrokes("a");
    let first = vcx.update(|window, _| window.focus_by_user());
    assert!(first.is_some());
    vcx.simulate_keystrokes("a");
    assert!(vcx.update(|window, _| window.focus_by_user()) > first);
    assert_eq!(up(vcx), None);
    let back = view.read_with(vcx, |view, _| view.of_the_key.clone());
    vcx.update(|window, _| window.focus(&back));
    assert_eq!(vcx.update(|window, _| window.focus_by_user()), None);

    // The key can start a binding of two keys, so GPUI gives it to the element only later.
    vcx.update(|_, cx| cx.bind_keys([gpui::KeyBinding::new("a b", input::Copy, None)]));
    vcx.simulate_keystrokes("a");
    assert_eq!(vcx.update(|window, _| window.focus_by_user()), None);
    vcx.executor().advance_clock(Duration::from_secs(1));
    vcx.run_until_parked();
    assert!(vcx.update(|window, _| window.focus_by_user()) > first);
}
