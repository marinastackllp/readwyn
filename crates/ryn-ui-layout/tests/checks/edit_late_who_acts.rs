use std::time::Duration;

use crate::edit_after_a_write::begin_write;
use crate::edit_again_after_a_save::{TheLibrary, open_edit, open_page_of, save};
use crate::edit_late_open::*;
use crate::{common, library_series};

use common::*;
use gpui::{
    AppContext as _, Bounds, Context, Entity, EntityInputHandler as _, FocusHandle, IntoElement,
    Modifiers, MouseButton, Pixels, Point, Render, Role, TestAppContext, VisualTestContext, Window,
    div, prelude::*,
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
    type_text(vcx, "Mid");
    vcx.executor().advance_clock(Duration::from_secs(1));
    settle(vcx);
    let rows = view.read_with(vcx, |v, _| v.state.library.rows.len());
    assert_eq!(rows, 1);
    a11y_focus_on(vcx, "Middlemarch");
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

/// The save gives the found book a title that the search does not match.
fn found_book_after_a_save(
    cx: &mut TestAppContext,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (_library, view, vcx) = open_page_of(cx);
    find_the_book(&view, vcx);
    press(vcx, &shortcut("cmd-e"));
    view.update_in(vcx, |v, _, cx| {
        v.edit_form_mut().expect("the form").values.title = "Other".into();
        v.edit_changed(cx);
    });
    save(&view, vcx);
    (view, vcx)
}

fn the_edit_key_opens_the_saved_book(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    let shown = view.read_with(vcx, |v, _| v.state.library.rows.len());
    assert_eq!(shown, 1, "the search did not lose the book yet");
    key_down(vcx, &shortcut("cmd-e"), false);
    settle(vcx);
    let title = title_of_the_sheet(view, vcx);
    assert_eq!(title.as_deref(), Some("Other"));
}

#[test]
fn the_edit_key_directly_after_a_save_opens_the_sheet() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = found_book_after_a_save(&mut cx);
    the_edit_key_opens_the_saved_book(&view, vcx);
}

#[test]
fn the_edit_key_opens_the_sheet_just_before_the_search_loses_the_saved_book() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = found_book_after_a_save(&mut cx);
    let mut steps = 0;
    while view.read_with(vcx, |v, _| !v.state.library.rows.is_empty()) {
        assert!(vcx.executor().tick(), "the search keeps the book");
        steps += 1;
    }
    assert!(steps > 1);

    let mut cx = TestAppContext::single();
    let (view, vcx) = found_book_after_a_save(&mut cx);
    for _ in 1..steps {
        vcx.executor().tick();
    }
    the_edit_key_opens_the_saved_book(&view, vcx);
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

/// Each write ends right after its act, while the review still has the focus that it had at the
/// request.
fn ends_after(acts: &[(&str, Act)]) {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = page_with_the_review(&mut cx);
    update(&view, vcx, |v, window, cx| v.focus_review(window, cx));
    vcx.simulate_input("b ");
    for (what, act) in acts {
        let writing = begin_write(&view, vcx, 1);
        press(vcx, &shortcut("cmd-e"));
        act(&view, vcx);
        end_of_the_write(&library, vcx, writing);
        assert!(!sheet_is_open(&view, vcx), "{what}");
    }
}

#[test]
fn a_late_sheet_ends_after_a_key_or_a_press_in_the_field() {
    ends_after(&[
        ("a key", |_, vcx| vcx.simulate_input("b")),
        ("Backspace", |_, vcx| press(vcx, "backspace")),
        ("a press in the field", |_, vcx| {
            let at = bounds(vcx, "book-review").origin + gpui::point(gpui::px(20.), gpui::px(20.));
            vcx.simulate_click(at, Modifiers::none());
        }),
    ]);
}

/// An input method and an action of the menu bar press no key.
#[test]
fn a_late_sheet_ends_after_a_change_of_the_text_without_a_key() {
    ends_after(&[
        ("Undo", |_, vcx| vcx.dispatch_action(input::Undo)),
        ("an input method", |view, vcx| {
            let field = view.read_with(vcx, |v, _| v.shelf_name_input());
            field.update_in(vcx, |field, window, cx| {
                field.replace_and_mark_text_in_range(None, "か", None, window, cx)
            })
        }),
        ("Cut", |_, vcx| {
            vcx.dispatch_action(input::SelectAll);
            vcx.dispatch_action(input::Cut);
        }),
        ("Paste", |_, vcx| {
            vcx.write_to_clipboard(gpui::ClipboardItem::new_string("book".into()));
            vcx.dispatch_action(input::Paste);
        }),
    ]);
}

#[test]
fn a_late_sheet_opens_if_the_user_went_to_the_field_only_before_the_request() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = page_with_the_review(&mut cx);
    let field = bounds(vcx, "book-review").center();
    vcx.simulate_click(field, Modifiers::none());
    vcx.simulate_input("b");
    let writing = begin_write(&view, vcx, 1);
    press(vcx, &shortcut("cmd-e"));
    press(vcx, "left");
    end_of_the_write(&library, vcx, writing);
    assert!(sheet_is_open(&view, vcx));
}

fn opens_after_the_way_to_a_field(go: Act) -> bool {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    over_the_library(&view, vcx);
    let writing = begin_write(&view, vcx, 1);
    press(vcx, &shortcut("cmd-e"));
    go(&view, vcx);
    assert!(on_a_field(vcx), "{:?}", focused(vcx));
    end_of_the_write(&library, vcx, writing);
    sheet_is_open(&view, vcx)
}

#[test]
fn a_late_sheet_ends_after_each_way_of_the_user_to_a_field() {
    let ways: [(&str, Act); 3] = [
        ("Shift-Tab", |_, vcx| {
            assert!(move_to(vcx, "shift-tab", 90, |role, _| {
                role == Role::TextInput || role == Role::MultilineTextInput
            }))
        }),
        ("a screen reader", |_, vcx| a11y_focus_on(vcx, "Search")),
        ("the menu bar", |_, vcx| {
            vcx.dispatch_action(ryn_ui::FocusSearch);
            settle(vcx);
        }),
    ];
    for (what, go) in ways {
        assert!(!opens_after_the_way_to_a_field(go), "{what}");
    }
}

#[test]
fn a_late_sheet_opens_after_the_app_went_to_a_field() {
    assert!(opens_after_the_way_to_a_field(|view, vcx| {
        update(view, vcx, |v, window, cx| v.focus_search(window, cx))
    }));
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

type Place = fn(Bounds<Pixels>) -> Point<Pixels>;

/// The icon or the padding on the left.
const LEFT_OF_THE_TEXT: [Place; 2] = [
    |area| gpui::point(area.left() + gpui::px(14.), area.center().y),
    |area| gpui::point(area.left() + gpui::px(4.), area.center().y),
];
const ABOVE_THE_TEXT_AND_RIGHT_OF_IT: [Place; 2] = [
    |area| gpui::point(area.center().x, area.top() + gpui::px(3.)),
    |area| gpui::point(area.right() - gpui::px(6.), area.center().y),
];

type Typed = fn(&TheLibrary, &Entity<LibraryWindow>, &mut VisualTestContext) -> Option<String>;

fn press_goes_to_the_field(places: [Place; 2], name: &'static str, go: Act, typed: Typed) {
    for (index, place) in places.into_iter().enumerate() {
        let what = format!("{name}, place {index}");
        let mut cx = TestAppContext::single();
        let (library, view, vcx) = page_with_the_review(&mut cx);
        go(&view, vcx);
        let writing = begin_write(&view, vcx, 1);
        press(vcx, &shortcut("cmd-e"));
        let at = place(bounds(vcx, name));
        vcx.simulate_click(at, Modifiers::none());
        end_of_the_write(&library, vcx, writing);
        assert!(!sheet_is_open(&view, vcx), "{what}");
        type_text(vcx, "mid");
        let typed = typed(&library, &view, vcx).unwrap_or_default();
        assert!(typed.contains("mid"), "{what}: {typed:?}");
    }
}

fn press_goes_to_the_search(places: [Place; 2]) {
    press_goes_to_the_field(
        places,
        "library-search",
        over_the_library,
        |_, view, vcx| Some(view.read_with(vcx, |v, cx| v.search_text(cx))),
    );
}

#[test]
fn a_press_left_of_the_text_of_the_search_goes_to_the_search_and_ends_a_late_sheet() {
    press_goes_to_the_search(LEFT_OF_THE_TEXT);
}

#[test]
fn a_press_above_or_right_of_the_text_of_the_search_goes_to_the_search_and_ends_a_late_sheet() {
    press_goes_to_the_search(ABOVE_THE_TEXT_AND_RIGHT_OF_IT);
}

fn press_goes_to_the_review(places: [Place; 2]) {
    press_goes_to_the_field(
        places,
        "book-review",
        |_, _| {},
        |library, view, vcx| {
            update(view, vcx, |v, _, cx| v.save_review(cx));
            library.book_now().review
        },
    );
}

#[test]
fn a_press_left_of_the_text_of_the_review_goes_to_the_review_and_ends_a_late_sheet() {
    press_goes_to_the_review(LEFT_OF_THE_TEXT);
}

#[test]
fn a_press_above_or_right_of_the_text_of_the_review_goes_to_the_review_and_ends_a_late_sheet() {
    press_goes_to_the_review(ABOVE_THE_TEXT_AND_RIGHT_OF_IT);
}

#[test]
fn a_press_beside_the_text_of_the_search_of_a_page_goes_to_the_search_once() {
    let pages: [Act; 2] = [
        |view, vcx| update(view, vcx, |v, _, cx| v.select_book(BookId(1), cx)),
        |view, vcx| {
            update(view, vcx, |v, _, cx| {
                v.open_series(library_series::SERIES, cx)
            })
        },
    ];
    for (index, page) in pages.into_iter().enumerate() {
        let mut cx = TestAppContext::single();
        let mut fake = library_series::grouped_library(3);
        fake.series_page = library_series::page();
        let (view, vcx) = open_with(&mut cx, fake);
        page(&view, vcx);
        settle(vcx);
        let text = place_of(vcx, Role::TextInput, "Search");
        let icon = gpui::point(text.x - gpui::px(20.), text.y);
        vcx.simulate_click(icon, Modifiers::none());
        settle(vcx);
        let by_user = vcx.update(|window, _| window.focus_by_user());
        assert!(by_user.is_some(), "{index}");
        type_text(vcx, "mid");
        let typed = view.read_with(vcx, |v, cx| v.search_text(cx));
        assert_eq!(typed, "mid", "{index}");
    }
}

#[test]
fn a_late_sheet_ends_if_the_user_clears_the_search() {
    let clears: [Act; 3] = [
        |_, vcx| {
            let at = place_of(vcx, Role::Button, "Clear search");
            vcx.simulate_click(at, Modifiers::none());
        },
        |_, vcx| {
            a11y_focus_on(vcx, "Clear search");
            press(vcx, "enter");
        },
        |_, vcx| {
            let nodes = tree(vcx);
            let (id, _) = find_with_id(&nodes, Role::Button, "Clear search").expect("the button");
            a11y_press(vcx, id);
        },
    ];
    for (index, clear) in clears.into_iter().enumerate() {
        let mut cx = TestAppContext::single();
        let (library, view, vcx) = open_page_of(&mut cx);
        find_the_book(&view, vcx);
        let writing = begin_write(&view, vcx, 1);
        press(vcx, &shortcut("cmd-e"));
        clear(&view, vcx);
        end_of_the_write(&library, vcx, writing);
        assert!(!sheet_is_open(&view, vcx), "{index}");
        type_text(vcx, "Mid");
        assert_eq!(
            view.read_with(vcx, |v, cx| v.search_text(cx)),
            "Mid",
            "{index}"
        );
    }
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
