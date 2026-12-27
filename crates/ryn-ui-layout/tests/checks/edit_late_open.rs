use std::sync::Arc;
use std::time::Duration;

use crate::edit_after_a_write::{OPENS, begin_write};
use crate::edit_again_after_a_save::{TheLibrary, open_edit, open_page_of, tags_of_the_sheet};
use crate::library_book_menu::right_click;
use crate::{common, health};

use common::*;
use gpui::{
    Entity, Focusable, KeyDownEvent, Keystroke, Modifiers, PlatformInput, Role, TestAppContext,
    VisualTestContext,
};
use ryn_api::health::{Check, FixRequest};
use ryn_api::*;
use ryn_ui::window::{LibraryWindow, Menu};
use ryn_view::edit::writes::{DetailWrites, Writing};
use ryn_view::health::EditFrom;
use ryn_view::state::{BookTab, Screen};

fn end_of_the_write(library: &TheLibrary, vcx: &mut VisualTestContext, writing: Writing) {
    library.write(BookId(1), |detail| detail.tags.push("tea".into()));
    drop(writing);
    settle(vcx);
}

fn sheet_is_open(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> bool {
    view.read_with(vcx, |v, _| v.edit_open())
}

#[test]
fn a_sheet_that_waits_does_not_take_the_text_of_the_review() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    update(&view, vcx, |v, window, cx| {
        v.set_book_tab(BookTab::Review, window, cx)
    });
    let writing = begin_write(&view, vcx, 1);
    open_edit(&view, vcx);
    update(&view, vcx, |v, window, cx| v.focus_review(window, cx));
    vcx.simulate_input("A fine ");
    end_of_the_write(&library, vcx, writing);
    vcx.simulate_input("book");
    settle(vcx);
    assert!(!sheet_is_open(&view, vcx));
    update(&view, vcx, |v, _, cx| v.save_review(cx));
    assert_eq!(library.book_now().review.as_deref(), Some("A fine book"));
}

#[test]
fn a_sheet_that_waits_does_not_take_the_text_of_the_field_that_had_the_focus_at_the_request() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    update(&view, vcx, |v, window, cx| {
        v.set_book_tab(BookTab::Review, window, cx)
    });
    update(&view, vcx, |v, window, cx| v.focus_review(window, cx));
    let writing = begin_write(&view, vcx, 1);
    open_edit(&view, vcx);
    vcx.simulate_input("A fine ");
    end_of_the_write(&library, vcx, writing);
    vcx.simulate_input("book");
    settle(vcx);
    assert!(!sheet_is_open(&view, vcx));
    update(&view, vcx, |v, _, cx| v.save_review(cx));
    assert_eq!(library.book_now().review.as_deref(), Some("A fine book"));
}

#[test]
fn a_book_of_the_library_that_waits_for_its_sheet_does_not_take_the_text_of_the_search() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    update(&view, vcx, |v, _, cx| v.go(Screen::Library, cx));
    assert!(tab_to(vcx, "Middlemarch", 60), "{:?}", focused(vcx));
    let writing = begin_write(&view, vcx, 1);
    press(vcx, &shortcut("cmd-e"));
    update(&view, vcx, |v, window, cx| v.focus_search(window, cx));
    vcx.simulate_input("mid");
    end_of_the_write(&library, vcx, writing);
    vcx.simulate_input("dle");
    settle(vcx);
    assert!(!sheet_is_open(&view, vcx));
    view.read_with(vcx, |v, cx| {
        assert_eq!(v.state.screen, Screen::Library);
        assert_eq!(v.search_text(cx), "middle");
    });
}

fn click_on_a_bare_place(vcx: &mut VisualTestContext) {
    let bare = gpui::point(gpui::px(1270.), gpui::px(790.));
    vcx.simulate_click(bare, Modifiers::none());
}

fn key_down(vcx: &mut VisualTestContext, key: &str, is_held: bool) {
    let keystroke = Keystroke::parse(key).unwrap();
    vcx.update(|window, cx| {
        let down = KeyDownEvent { keystroke, is_held };
        window.dispatch_event(PlatformInput::KeyDown(down), cx);
    });
}

type Do = fn(&Entity<LibraryWindow>, &mut VisualTestContext);

struct Way {
    to_the_control: Do,
    key: &'static str,
    /// The control of a menu stays in its menu, and a click outside closes the menu.
    in_a_menu: bool,
    opens_at_once: bool,
}

fn over_the_library(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| v.go(Screen::Library, cx));
    assert!(tab_to(vcx, "Middlemarch", 60), "{:?}", focused(vcx));
}

fn to_the_item(vcx: &mut VisualTestContext) {
    let on_it = |role, name: &str| role == Role::MenuItem && name.starts_with(ITEMS[0]);
    assert!(move_to(vcx, "down", 30, on_it), "{:?}", focused(vcx));
}

fn to_a_finding(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext, button: &str) {
    health::checks_of(view, vcx, Check::SmallCover);
    let on_it = |role, name: &str| role == Role::Button && name.starts_with(button);
    assert!(move_to(vcx, "tab", 90, on_it), "{:?}", focused(vcx));
}

fn opens_after_each_harmless_step(way: &Way) {
    type Step = fn(&mut VisualTestContext, &str);
    let steps: [(&str, Step); 5] = [
        ("nothing", |_, _| {}),
        ("the held key", |vcx, key| {
            key_down(vcx, key, true);
            key_down(vcx, key, true);
        }),
        ("the held key of X11", |vcx, key| {
            key_down(vcx, key, false);
            key_down(vcx, key, false);
        }),
        ("the key Down", |vcx, _| key_down(vcx, "down", false)),
        ("a click on a bare place", |vcx, _| {
            click_on_a_bare_place(vcx)
        }),
    ];
    let mut lost = Vec::new();
    let key = shortcut(way.key);
    for (what, step) in steps {
        for writes in [true, false] {
            if (way.in_a_menu && what == "a click on a bare place")
                || (way.opens_at_once && !writes)
            {
                continue;
            }
            let mut cx = TestAppContext::single();
            let (library, view, vcx) = open_page_of(&mut cx);
            (way.to_the_control)(&view, vcx);
            let writing = writes.then(|| begin_write(&view, vcx, 1));
            key_down(vcx, &key, false);
            assert!(!sheet_is_open(&view, vcx), "{what}");
            step(vcx, &key);
            match writing {
                Some(writing) => end_of_the_write(&library, vcx, writing),
                None => settle(vcx),
            }
            if !sheet_is_open(&view, vcx) {
                lost.push(format!("{what}, a write runs: {writes}"));
            }
        }
    }
    assert!(lost.is_empty(), "{lost:#?}");
}

#[test]
fn a_late_sheet_of_the_edit_key_of_the_page_opens_after_each_harmless_step() {
    opens_after_each_harmless_step(&Way {
        to_the_control: |_, _| {},
        key: "cmd-e",
        in_a_menu: false,
        opens_at_once: true,
    });
}

#[test]
fn a_late_sheet_of_more_of_the_page_opens_after_each_harmless_step() {
    opens_after_each_harmless_step(&Way {
        to_the_control: |_, vcx| {
            press_button(vcx, "More");
            to_the_item(vcx);
        },
        key: "enter",
        in_a_menu: true,
        opens_at_once: true,
    });
}

#[test]
fn a_late_sheet_of_the_edit_key_of_the_library_opens_after_each_harmless_step() {
    opens_after_each_harmless_step(&Way {
        to_the_control: over_the_library,
        key: "cmd-e",
        in_a_menu: false,
        opens_at_once: true,
    });
}

#[test]
fn a_late_sheet_of_the_menu_of_a_book_of_the_library_opens_after_each_harmless_step() {
    opens_after_each_harmless_step(&Way {
        to_the_control: |view, vcx| {
            over_the_library(view, vcx);
            press(vcx, "shift-f10");
            to_the_item(vcx);
        },
        key: "enter",
        in_a_menu: true,
        opens_at_once: true,
    });
}

#[test]
fn a_late_sheet_of_edit_details_of_library_health_opens_after_each_harmless_step() {
    opens_after_each_harmless_step(&Way {
        to_the_control: |view, vcx| to_a_finding(view, vcx, "Edit"),
        key: "enter",
        in_a_menu: false,
        opens_at_once: false,
    });
}

#[test]
fn a_late_sheet_of_a_found_cover_of_library_health_opens_after_each_harmless_step() {
    opens_after_each_harmless_step(&Way {
        to_the_control: |view, vcx| to_a_finding(view, vcx, "Fetch"),
        key: "enter",
        in_a_menu: false,
        opens_at_once: false,
    });
}

#[test]
fn a_late_sheet_opens_after_the_app_moved_the_focus() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    let stars = bounds(vcx, "book-rating").center();
    vcx.simulate_click(stars, Modifiers::none());
    settle(vcx);
    let writing = begin_write(&view, vcx, 1);
    press(vcx, &shortcut("cmd-e"));
    let before = focused(vcx);
    vcx.executor().advance_clock(Duration::from_millis(500));
    settle(vcx);
    assert_ne!(focused(vcx), before, "the app moves the focus to the stars");
    end_of_the_write(&library, vcx, writing);
    assert!(sheet_is_open(&view, vcx));
}

#[test]
fn a_late_sheet_waits_until_the_user_leaves_what_came_after_the_request() {
    let covers: [(&str, Option<Screen>, Do, Do); 5] = [
        (
            "the search",
            None,
            |view, vcx| update(view, vcx, |v, window, cx| v.focus_search(window, cx)),
            |view, vcx| {
                update(view, vcx, |_, window, cx| {
                    window.blur();
                    cx.notify();
                })
            },
        ),
        (
            "More of the page",
            Some(Screen::Book),
            |_, vcx| press_button(vcx, "More"),
            |_, vcx| press(vcx, "escape"),
        ),
        (
            "the alert of Remove book",
            Some(Screen::Book),
            |view, vcx| {
                update(view, vcx, |v, _, cx| {
                    v.state.book.confirm_remove = true;
                    cx.notify();
                })
            },
            |_, vcx| press(vcx, "escape"),
        ),
        (
            "the sheet of a fix",
            Some(Screen::Health),
            |view, vcx| {
                update(view, vcx, |v, _, cx| {
                    v.open_fix(FixRequest::Case { book: None }, cx)
                })
            },
            |view, vcx| update(view, vcx, |v, _, cx| v.close_health_sheet(cx)),
        ),
        (
            "the sidebar of a narrow window",
            None,
            |view, vcx| {
                update(view, vcx, |v, _, cx| {
                    v.desk.sidebar_open = true;
                    cx.notify();
                })
            },
            |view, vcx| {
                update(view, vcx, |v, _, cx| {
                    v.desk.sidebar_open = false;
                    cx.notify();
                })
            },
        ),
    ];
    for (open_from, screen, open) in OPENS {
        for (what, only, begin, end) in covers {
            if only.is_some_and(|only| only != screen) {
                continue;
            }
            let mut cx = TestAppContext::single();
            let (library, view, vcx) = open_page_of(&mut cx);
            if what == "the sidebar of a narrow window" {
                vcx.simulate_resize(gpui::size(gpui::px(700.), gpui::px(800.)));
            }
            update(&view, vcx, |v, _, cx| v.go(screen, cx));
            let writing = begin_write(&view, vcx, 1);
            update(&view, vcx, open);
            begin(&view, vcx);
            end_of_the_write(&library, vcx, writing);
            assert!(!sheet_is_open(&view, vcx), "{open_from}: {what}");
            end(&view, vcx);
            settle(vcx);
            let shown = tags_of_the_sheet(&view, vcx);
            assert_eq!(shown.as_deref(), Some("sea, tea"), "{open_from}: {what}");
        }
    }
}

/// An input method and a paste from the menu bar press no key.
#[test]
fn a_late_sheet_does_not_open_after_text_that_came_without_a_key() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    update(&view, vcx, |v, window, cx| {
        v.set_book_tab(BookTab::Review, window, cx)
    });
    update(&view, vcx, |v, window, cx| v.focus_review(window, cx));
    let writing = begin_write(&view, vcx, 1);
    open_edit(&view, vcx);
    vcx.write_to_clipboard(gpui::ClipboardItem::new_string("A fine ".into()));
    vcx.dispatch_action(ryn_ui::input::Paste);
    end_of_the_write(&library, vcx, writing);
    assert!(!sheet_is_open(&view, vcx));
}

#[test]
fn a_late_sheet_never_opens_for_the_book_of_another_library_with_the_same_number() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    over_the_library(&view, vcx);
    let writing = begin_write(&view, vcx, 1);
    press(vcx, &shortcut("cmd-e"));
    update(&view, vcx, |v, _, cx| {
        v.select_library(LibraryId("work".into()), cx)
    });
    end_of_the_write(&library, vcx, writing);
    assert!(!sheet_is_open(&view, vcx));
}

#[test]
fn a_found_cover_that_waits_never_goes_to_the_book_of_another_library() {
    let mut cx = TestAppContext::single();
    let (_library, view, vcx) = open_page_of(&mut cx);
    update(&view, vcx, |v, _, cx| v.go(Screen::Health, cx));
    update(&view, vcx, |v, window, cx| {
        v.edit_from_health(BookId(1), EditFrom::FetchCover, window, cx);
        v.focus_search(window, cx);
    });
    update(&view, vcx, |v, window, cx| {
        v.select_library(LibraryId("work".into()), cx);
        v.state.screen = Screen::Health;
        window.blur();
    });
    settle(vcx);
    assert!(!sheet_is_open(&view, vcx));
}

#[test]
fn a_late_sheet_opens_after_the_user_closed_a_menu_that_did_not_ask_for_it() {
    let closes: [(&str, Do, Do); 2] = [
        (
            "the menu Status was open",
            |view, vcx| update(view, vcx, |v, _, cx| v.toggle_menu(Menu::Status, cx)),
            |_, vcx| press(vcx, "escape"),
        ),
        (
            "a click outside closes More with its submenu",
            |_, _| {},
            |view, vcx| {
                press_button(vcx, "More");
                update(view, vcx, |v, _, cx| v.open_more_status(cx));
                click_on_a_bare_place(vcx);
                settle(vcx);
            },
        ),
    ];
    for (what, before, during) in closes {
        let mut cx = TestAppContext::single();
        let (library, view, vcx) = open_page_of(&mut cx);
        before(&view, vcx);
        let writing = begin_write(&view, vcx, 1);
        press(vcx, &shortcut("cmd-e"));
        during(&view, vcx);
        assert_eq!(names_of_role(vcx, Role::MenuItem), [""; 0], "{what}");
        end_of_the_write(&library, vcx, writing);
        assert!(sheet_is_open(&view, vcx), "{what}");
    }
}

#[test]
fn a_late_sheet_does_not_open_after_the_sheet_of_many_books() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    over_the_library(&view, vcx);
    let writing = begin_write(&view, vcx, 1);
    press(vcx, &shortcut("cmd-e"));
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(1));
        v.state.selection.toggle(BookId(2));
        v.open_edit_many(cx);
    });
    assert!(view.read_with(vcx, |v, _| v.many_form().is_some()));
    end_of_the_write(&library, vcx, writing);
    update(&view, vcx, |v, window, cx| v.cancel_many(window, cx));
    assert!(view.read_with(vcx, |v, _| v.many_form().is_none()));
    assert!(!sheet_is_open(&view, vcx));
}

#[test]
fn a_late_sheet_waits_while_the_user_starts_a_search_of_the_library() {
    let starts: [Do; 2] = [
        |_, vcx| press(vcx, &shortcut("cmd-f")),
        |_, vcx| {
            let nodes = tree(vcx);
            let (id, _) = find_with_id(&nodes, Role::TextInput, "Search").expect("the search");
            let (x, y) = placed(&nodes, id).expect("its place");
            let at = gpui::point(gpui::px(x as f32 + 5.), gpui::px(y as f32 + 5.));
            vcx.simulate_click(at, Modifiers::none());
        },
    ];
    for start in starts {
        let mut cx = TestAppContext::single();
        let (library, view, vcx) = open_page_of(&mut cx);
        over_the_library(&view, vcx);
        let writing = begin_write(&view, vcx, 1);
        press(vcx, &shortcut("cmd-e"));
        start(&view, vcx);
        end_of_the_write(&library, vcx, writing);
        assert!(!sheet_is_open(&view, vcx));
        assert!(on_a_field(vcx), "{:?}", focused(vcx));
    }
}

#[test]
fn a_late_sheet_waits_for_the_end_of_the_menu_of_the_text_field() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    update(&view, vcx, |v, window, cx| {
        v.set_book_tab(BookTab::Review, window, cx)
    });
    update(&view, vcx, |v, window, cx| v.focus_review(window, cx));
    let writing = begin_write(&view, vcx, 1);
    open_edit(&view, vcx);
    let field = bounds(vcx, "book-review").center();
    right_click(vcx, field);
    end_of_the_write(&library, vcx, writing);
    assert!(!sheet_is_open(&view, vcx));
    let text = bounds(vcx, "book-review").origin + gpui::point(gpui::px(20.), gpui::px(20.));
    vcx.simulate_click(text, Modifiers::none());
    settle(vcx);
    assert!(sheet_is_open(&view, vcx));
}

#[test]
fn a_sheet_that_waits_does_not_open_beside_an_alert_of_the_same_frame() {
    let mut cx = TestAppContext::single();
    let (_library, view, vcx) = open_page_of(&mut cx);
    let _writing = begin_write(&view, vcx, 1);
    open_edit(&view, vcx);
    update(&view, vcx, |v, _, cx| {
        v.state.book.detail_writes = DetailWrites::default();
        v.state.book.confirm_remove = true;
        cx.notify();
    });
    view.read_with(vcx, |v, _| {
        assert!(!v.edit_open());
        assert!(v.state.book.confirm_remove);
    });
}

#[test]
fn a_found_cover_waits_for_the_end_of_the_typing_and_is_not_lost() {
    let mut cx = TestAppContext::single();
    let (_library, view, vcx) = open_page_of(&mut cx);
    update(&view, vcx, |v, _, cx| v.go(Screen::Health, cx));
    view.update_in(vcx, |v, window, cx| {
        v.edit_from_health(BookId(1), EditFrom::FetchCover, window, cx);
        v.focus_search(window, cx);
    });
    settle(vcx);
    assert!(!sheet_is_open(&view, vcx));
    update(&view, vcx, |_, window, cx| {
        window.blur();
        cx.notify();
    });
    settle(vcx);
    let line = view.read_with(vcx, |v, _| v.edit_form().and_then(|form| form.cover_line()));
    assert!(line.is_some_and(|line| line.starts_with("New cover")));
}

const ITEMS: [&str; 2] = ["Edit details", "Fetch details"];

fn open_menu_of_a_library_book(
    cx: &mut TestAppContext,
) -> (
    Arc<TheLibrary>,
    Entity<LibraryWindow>,
    &mut VisualTestContext,
) {
    let (library, view, vcx) = open_page_of(cx);
    update(&view, vcx, |v, _, cx| v.go(Screen::Library, cx));
    assert!(tab_to(vcx, "Middlemarch", 60), "{:?}", focused(vcx));
    press(vcx, "shift-f10");
    (library, view, vcx)
}

fn is_on_the_item(vcx: &mut VisualTestContext, item: &str) -> bool {
    focused(vcx).is_some_and(|(role, name)| role == Role::MenuItem && name.starts_with(item))
}

fn choose_with_the_keys(vcx: &mut VisualTestContext, item: &str) {
    for _ in 0..30 {
        if is_on_the_item(vcx, item) {
            press(vcx, "enter");
            return;
        }
        press(vcx, "down");
    }
    panic!("the arrows do not reach {item}: {:?}", focused(vcx));
}

#[test]
fn the_menu_of_a_book_of_the_library_stays_open_until_its_sheet_opens() {
    for item in ITEMS {
        let mut cx = TestAppContext::single();
        let (library, view, vcx) = open_menu_of_a_library_book(&mut cx);
        let writing = begin_write(&view, vcx, 1);
        choose_with_the_keys(vcx, item);
        assert!(!sheet_is_open(&view, vcx), "{item}");
        assert!(is_on_the_item(vcx, item), "{item}: {:?}", focused(vcx));
        end_of_the_write(&library, vcx, writing);
        let shown = tags_of_the_sheet(&view, vcx);
        assert_eq!(shown.as_deref(), Some("sea, tea"), "{item}");
        assert_eq!(names_of_role(vcx, Role::MenuItem), [""; 0], "{item}");
        let title = (Role::TextInput, "Title".to_owned());
        assert_eq!(focused(vcx), Some(title), "{item}");
    }
}

#[test]
fn escape_in_the_menu_ends_the_wait_for_the_sheet() {
    for item in ITEMS {
        let mut cx = TestAppContext::single();
        let (library, view, vcx) = open_menu_of_a_library_book(&mut cx);
        let writing = begin_write(&view, vcx, 1);
        choose_with_the_keys(vcx, item);
        press(vcx, "escape");
        assert_eq!(names_of_role(vcx, Role::MenuItem), [""; 0], "{item}");
        end_of_the_write(&library, vcx, writing);
        assert!(!sheet_is_open(&view, vcx), "{item}");
        let screen = view.read_with(vcx, |v, _| v.state.screen);
        assert_eq!(screen, Screen::Library, "{item}");
    }
}

#[test]
fn a_second_press_of_the_item_keeps_the_menu_and_opens_the_sheet_once() {
    for (lookups, item) in ITEMS.into_iter().enumerate() {
        let mut cx = TestAppContext::single();
        let (library, view, vcx) = open_menu_of_a_library_book(&mut cx);
        let writing = begin_write(&view, vcx, 1);
        choose_with_the_keys(vcx, item);
        press(vcx, "enter");
        assert!(is_on_the_item(vcx, item), "{item}: {:?}", focused(vcx));
        end_of_the_write(&library, vcx, writing);
        let shown = tags_of_the_sheet(&view, vcx);
        assert_eq!(shown.as_deref(), Some("sea, tea"), "{item}");
        assert_eq!(*library.lookups.lock().unwrap(), lookups as u32, "{item}");
        update(&view, vcx, |v, window, cx| v.close_edit(window, cx));
        assert!(!sheet_is_open(&view, vcx), "{item}");
    }
}

#[test]
fn the_edit_key_in_an_open_menu_keeps_the_menu_until_the_sheet_opens() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_menu_of_a_library_book(&mut cx);
    let writing = begin_write(&view, vcx, 1);
    let before = focused(vcx);
    press(vcx, &shortcut("cmd-e"));
    assert!(!sheet_is_open(&view, vcx));
    assert_eq!(focused(vcx), before);
    end_of_the_write(&library, vcx, writing);
    let shown = tags_of_the_sheet(&view, vcx);
    assert_eq!(shown.as_deref(), Some("sea, tea"));
    assert_eq!(names_of_role(vcx, Role::MenuItem), [""; 0]);
}

#[test]
fn the_more_menu_of_the_page_stays_open_until_its_sheet_opens() {
    for item in ITEMS {
        let mut cx = TestAppContext::single();
        let (library, view, vcx) = open_page_of(&mut cx);
        press_button(vcx, "More");
        let writing = begin_write(&view, vcx, 1);
        choose_with_the_keys(vcx, item);
        assert!(!sheet_is_open(&view, vcx), "{item}");
        assert!(is_on_the_item(vcx, item), "{item}: {:?}", focused(vcx));
        end_of_the_write(&library, vcx, writing);
        let shown = tags_of_the_sheet(&view, vcx);
        assert_eq!(shown.as_deref(), Some("sea, tea"), "{item}");
        assert_eq!(names_of_role(vcx, Role::MenuItem), [""; 0], "{item}");
    }
}

#[test]
fn the_menu_of_a_right_click_stays_open_until_its_sheet_opens() {
    for item in ITEMS {
        let mut cx = TestAppContext::single();
        let (library, view, vcx) = open_page_of(&mut cx);
        update(&view, vcx, |v, _, cx| v.go(Screen::Library, cx));
        let book = tile(vcx, 1).center();
        right_click(vcx, book);
        let writing = begin_write(&view, vcx, 1);
        let nodes = tree(vcx);
        let (id, _) = find_with_id(&nodes, Role::MenuItem, item).expect("the item");
        a11y_press(vcx, id);
        assert!(!sheet_is_open(&view, vcx), "{item}");
        assert_ne!(names_of_role(vcx, Role::MenuItem), [""; 0], "{item}");
        end_of_the_write(&library, vcx, writing);
        let shown = tags_of_the_sheet(&view, vcx);
        assert_eq!(shown.as_deref(), Some("sea, tea"), "{item}");
        assert_eq!(names_of_role(vcx, Role::MenuItem), [""; 0], "{item}");
    }
}

#[test]
fn a_sheet_that_waits_does_not_open_after_the_page_showed_another_book() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    let writing = begin_write(&view, vcx, 1);
    open_edit(&view, vcx);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(2), cx));
    end_of_the_write(&library, vcx, writing);
    let shown = view.read_with(vcx, |v, _| v.state.book.detail.as_ref().map(|d| d.row.id));
    assert_eq!(shown, Some(BookId(2)));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    assert!(!sheet_is_open(&view, vcx));
}

#[test]
fn the_menu_closes_in_the_frame_that_shows_the_sheet() {
    let mut cx = TestAppContext::single();
    let (_library, view, vcx) = open_menu_of_a_library_book(&mut cx);
    let writing = begin_write(&view, vcx, 1);
    choose_with_the_keys(vcx, "Edit details");
    drop(writing);
    while !sheet_is_open(&view, vcx) {
        let nodes = tree(vcx);
        assert!(!names_of(&nodes, Role::MenuItem).is_empty());
        assert!(vcx.executor().tick(), "the sheet does not open");
    }
    let nodes = tree(vcx);
    assert_eq!(names_of(&nodes, Role::MenuItem), [""; 0]);
    let _ = dialog_of_sheet(&nodes);
}

#[test]
fn a_late_sheet_waits_until_the_submenu_that_the_user_opened_closes() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_menu_of_a_library_book(&mut cx);
    let writing = begin_write(&view, vcx, 1);
    choose_with_the_keys(vcx, ITEMS[0]);
    update(&view, vcx, |v, _, cx| v.open_more_status(cx));
    end_of_the_write(&library, vcx, writing);
    assert!(!sheet_is_open(&view, vcx));
    press(vcx, "left");
    assert!(sheet_is_open(&view, vcx));
}

#[test]
fn a_late_sheet_does_not_open_after_the_menu_of_another_book() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    over_the_library(&view, vcx);
    let writing = begin_write(&view, vcx, 1);
    press(vcx, &shortcut("cmd-e"));
    let other = tile(vcx, 2).center();
    right_click(vcx, other);
    press(vcx, "escape");
    assert_eq!(names_of_role(vcx, Role::MenuItem), [""; 0]);
    end_of_the_write(&library, vcx, writing);
    assert!(!sheet_is_open(&view, vcx));
}

#[test]
fn a_late_sheet_opens_over_a_text_that_the_user_can_only_read() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = open_page_of(&mut cx);
    library.write(BookId(1), |detail| {
        detail.annotations = vec![highlight("a", "One")]
    });
    update(&view, vcx, |v, _, cx| v.refresh(cx));
    update(&view, vcx, |v, window, cx| {
        v.set_book_tab(BookTab::Highlights, window, cx)
    });
    let writing = begin_write(&view, vcx, 1);
    press(vcx, &shortcut("cmd-e"));
    let quote = view.read_with(vcx, |v, _| v.annotation_input(0).expect("the quote"));
    update(&view, vcx, |_, window, cx| {
        window.focus(&quote.focus_handle(cx))
    });
    end_of_the_write(&library, vcx, writing);
    assert!(sheet_is_open(&view, vcx));
}
