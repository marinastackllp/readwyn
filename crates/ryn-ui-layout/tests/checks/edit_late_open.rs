use std::sync::Arc;

use crate::common;
use crate::edit_after_a_write::{Act, OPENS, begin_write};
use crate::edit_again_after_a_save::{TheLibrary, open_edit, open_page_of, tags_of_the_sheet};
use crate::library_book_menu::right_click;

use common::*;
use gpui::{Entity, Modifiers, Role, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::window::LibraryWindow;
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
    settle(vcx);
}

#[test]
fn a_sheet_that_waits_does_not_open_after_the_user_did_something_else() {
    type Else = fn(&Entity<LibraryWindow>, &mut VisualTestContext);
    let cases: [(&str, Else); 5] = [
        ("a key", |_, vcx| press(vcx, "down")),
        ("a press of the mouse", |_, vcx| click_on_a_bare_place(vcx)),
        ("another focus", |view, vcx| {
            update(view, vcx, |v, window, cx| v.focus_search(window, cx))
        }),
        ("a menu", |_, vcx| press_button(vcx, "More")),
        ("the alert of Remove book", |view, vcx| {
            update(view, vcx, |v, _, cx| {
                v.state.book.confirm_remove = true;
                cx.notify();
            })
        }),
    ];
    for (open_from, screen, open) in OPENS {
        for (what, something_else) in cases {
            if screen != Screen::Book && matches!(what, "a menu" | "the alert of Remove book") {
                continue;
            }
            let mut cx = TestAppContext::single();
            let (library, view, vcx) = open_page_of(&mut cx);
            update(&view, vcx, |v, _, cx| v.go(screen, cx));
            // A click on a bare place then changes nothing else.
            click_on_a_bare_place(vcx);
            let writing = begin_write(&view, vcx, 1);
            update(&view, vcx, open);
            something_else(&view, vcx);
            end_of_the_write(&library, vcx, writing);
            assert!(!sheet_is_open(&view, vcx), "{open_from}: {what}");
        }
    }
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
fn a_found_cover_opens_no_sheet_after_the_user_did_something_else() {
    let mut cx = TestAppContext::single();
    let (_library, view, vcx) = open_page_of(&mut cx);
    update(&view, vcx, |v, _, cx| v.go(Screen::Health, cx));
    let ask: Act = |v, window, cx| v.edit_from_health(BookId(1), EditFrom::FetchCover, window, cx);
    view.update_in(vcx, ask);
    vcx.simulate_keystrokes("down");
    settle(vcx);
    assert!(!sheet_is_open(&view, vcx));
    update(&view, vcx, ask);
    assert!(sheet_is_open(&view, vcx));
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
