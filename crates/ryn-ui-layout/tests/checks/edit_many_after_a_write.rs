use std::sync::Arc;
use std::time::Duration;

use crate::common;
use crate::edit_after_a_write::begin_write;
use crate::edit_again_after_a_save::{Load, TheLibrary, open_page_of};
use crate::edit_late_open::{
    HARMLESS_STEPS, HELD_KEY_OF_X11, bare_place, key_down, mouse_down, mouse_up, over_the_library,
    place_of, sheet_is_open,
};

use common::*;
use gpui::{Context, Entity, Modifiers, Role, TestAppContext, VisualTestContext, Window};
use ryn_api::*;
use ryn_ui::window::{LibraryWindow, Menu};
use ryn_view::edit::writes::{Writing, Written};
use ryn_view::many::ManyField;

fn select_both(v: &mut LibraryWindow) {
    for book in [1, 2] {
        v.state.selection.toggle(BookId(book));
    }
}

fn two_selected(
    cx: &mut TestAppContext,
) -> (
    Arc<TheLibrary>,
    Entity<LibraryWindow>,
    &mut VisualTestContext,
) {
    let (library, view, vcx) = open_page_of(cx);
    library.write(BookId(2), |detail| detail.tags = vec!["sea".into()]);
    over_the_library(&view, vcx);
    update(&view, vcx, |v, _, _| select_both(v));
    redraw(vcx);
    (library, view, vcx)
}

fn write_to_both(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Writing {
    view.read_with(vcx, |v, _| {
        let writes = &v.state.book.detail_writes;
        writes.begin(Written::Books(vec![BookId(1), BookId(2)]))
    })
}

fn tag_both(library: &TheLibrary, tag: &str) {
    for book in [1, 2] {
        library.write(BookId(book), |detail| detail.tags.push(tag.into()));
    }
}

fn tags_of(library: &TheLibrary, book: usize) -> Vec<String> {
    library.books.lock().unwrap()[book].tags.clone()
}

fn open_many(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, window, cx| v.open_edit(window, cx));
}

fn is_open(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> bool {
    view.read_with(vcx, |v, _| v.many_form().is_some())
}

fn tags_shown(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<String> {
    view.read_with(vcx, |v, _| v.many_form().map(|f| f.tags.names.join(", ")))
}

fn add_tag_and_save(
    v: &mut LibraryWindow,
    tag: &str,
    window: &mut Window,
    cx: &mut Context<LibraryWindow>,
) {
    let form = v.many_form_mut().expect("the sheet for many books");
    form.add_name(ManyField::Tags, tag);
    v.many_changed(cx);
    v.save_many(window, cx);
}

#[test]
fn a_sheet_for_many_books_keeps_what_a_running_write_stores() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = two_selected(&mut cx);
    let writing = write_to_both(&view, vcx);
    open_many(&view, vcx);
    tag_both(&library, "tea");
    drop(writing);
    settle(vcx);
    update(&view, vcx, |v, window, cx| {
        add_tag_and_save(v, "gulls", window, cx)
    });
    for book in [0, 1] {
        assert_eq!(tags_of(&library, book), ["sea", "tea", "gulls"]);
    }
}

#[test]
fn a_sheet_for_many_books_waits_for_the_write_of_each_of_its_books() {
    for book in [1, 2] {
        let mut cx = TestAppContext::single();
        let (library, view, vcx) = two_selected(&mut cx);
        let writing = begin_write(&view, vcx, book);
        open_many(&view, vcx);
        assert!(!is_open(&view, vcx), "{book}: the write still runs");
        library.write(BookId(book), |detail| detail.tags.push("tea".into()));
        drop(writing);
        settle(vcx);
        let shown = view.read_with(vcx, |v, _| {
            let form = v.many_form().expect("the sheet for many books");
            form.placeholder(ManyField::Tags)
        });
        assert_eq!(shown, "Mixed values", "{book}");
    }
}

#[test]
fn a_sheet_for_many_books_waits_only_for_the_writes_of_its_books() {
    let mut cx = TestAppContext::single();
    let (_library, view, vcx) = two_selected(&mut cx);
    let _writing = begin_write(&view, vcx, 3);
    open_many(&view, vcx);
    assert!(is_open(&view, vcx));
}

#[test]
fn a_sheet_for_many_books_loads_again_if_a_write_ended_during_its_load() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = two_selected(&mut cx);
    let writes = view.read_with(vcx, |v, _| v.state.book.detail_writes.clone());
    let written = library.clone();
    *library.during_load.lock().unwrap() = Some(Box::new(move || {
        let _writing = writes.begin(Written::Books(vec![BookId(2)]));
        tag_both(&written, "tea");
    }));
    open_many(&view, vcx);
    assert_eq!(tags_shown(&view, vcx).as_deref(), Some("sea, tea"));
    assert_eq!(*library.many_loads.lock().unwrap(), 2);
}

#[test]
fn an_import_blocks_no_sheet_for_many_books_for_longer_than_one_load() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = two_selected(&mut cx);
    let _import = view.read_with(vcx, |v, _| {
        v.state.book.detail_writes.begin(Written::AnyBook)
    });
    open_many(&view, vcx);
    assert!(is_open(&view, vcx));
    assert_eq!(*library.many_loads.lock().unwrap(), 1);
}

#[test]
fn a_sheet_for_many_books_whose_load_fails_does_not_open_later() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = two_selected(&mut cx);
    let writing = write_to_both(&view, vcx);
    open_many(&view, vcx);
    library.loads(Load::Fails);
    drop(writing);
    settle(vcx);
    assert!(!is_open(&view, vcx));
    assert!(view.read_with(vcx, |v, _| v.state.notices.is_error));
    library.loads(Load::Answers);
    update(&view, vcx, |v, _, cx| v.refresh(cx));
    assert!(!is_open(&view, vcx));
    open_many(&view, vcx);
    assert!(is_open(&view, vcx));
}

#[test]
fn a_sheet_for_many_books_opened_again_during_its_save_has_the_saved_tags() {
    let mut cx = TestAppContext::single();
    let (_library, view, vcx) = two_selected(&mut cx);
    open_many(&view, vcx);
    let rows = view.read_with(vcx, |v, _| v.state.library.rows.clone());
    view.update_in(vcx, |v, window, cx| {
        add_tag_and_save(v, "tea", window, cx);
        let writes = &v.state.book.detail_writes;
        assert!([1, 2].into_iter().all(|book| writes.runs(BookId(book))));
        // A switch of the library closes the sheet while its save runs.
        v.select_library(LibraryId("work".into()), cx);
        v.select_library(LibraryId("home".into()), cx);
        v.state.library.rows = rows.clone();
        select_both(v);
        v.open_edit(window, cx);
    });
    settle(vcx);
    assert_eq!(tags_shown(&view, vcx).as_deref(), Some("sea, tea"));
}

type Do = fn(&Entity<LibraryWindow>, &mut VisualTestContext);

fn to_the_bar(_: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    a11y_focus_on(vcx, "Edit details");
}

fn opens_after_each_harmless_step(to_the_control: Do, key: &str) {
    let key = shortcut(key);
    let mut cx = TestAppContext::single();
    let (_library, view, vcx) = two_selected(&mut cx);
    for (what, step) in HARMLESS_STEPS {
        for writes in [true, false] {
            if !writes && what != HELD_KEY_OF_X11 {
                continue;
            }
            if is_open(&view, vcx) {
                press(vcx, "escape");
            }
            assert!(!is_open(&view, vcx), "{what}, a write runs: {writes}");
            view.update(vcx, |v, _| assert_eq!(v.state.selection.len(), 2));
            to_the_control(&view, vcx);
            let writing = writes.then(|| write_to_both(&view, vcx));
            key_down(vcx, &key, false);
            if writes {
                assert!(!is_open(&view, vcx), "{what}");
            }
            step(vcx, &key, false);
            drop(writing);
            settle(vcx);
            let opens = is_open(&view, vcx);
            assert!(opens, "{what}, a write runs: {writes}");
        }
    }
}

#[test]
fn a_late_sheet_for_many_books_of_the_bar_opens_after_each_harmless_step() {
    opens_after_each_harmless_step(to_the_bar, "enter");
}

#[test]
fn a_late_sheet_for_many_books_of_the_edit_key_opens_after_each_harmless_step() {
    opens_after_each_harmless_step(|_, _| {}, "cmd-e");
}

#[test]
fn a_late_sheet_for_many_books_opens_if_a_refresh_drops_its_books_from_the_list() {
    let mut cx = TestAppContext::single();
    let (library, view, vcx) = two_selected(&mut cx);
    update(&view, vcx, |v, window, cx| v.focus_search(window, cx));
    vcx.simulate_input("e");
    vcx.executor().advance_clock(Duration::from_secs(1));
    settle(vcx);
    to_the_bar(&view, vcx);
    let writing = write_to_both(&view, vcx);
    press(vcx, "enter");
    for book in [1, 2] {
        library.write(BookId(book), |detail| detail.row.title = "Now".into());
    }
    update(&view, vcx, |v, _, cx| v.refresh(cx));
    let selected = view.read_with(vcx, |v, _| v.state.selected_books());
    assert_eq!(selected, []);
    drop(writing);
    settle(vcx);
    let books = view.read_with(vcx, |v, _| v.many_form().map(|form| form.books.len()));
    assert_eq!(books, Some(2));
}

fn does_not_open_over(works: [(&str, Do); 2]) {
    for (what, work) in works {
        let mut cx = TestAppContext::single();
        let (_library, view, vcx) = two_selected(&mut cx);
        to_the_bar(&view, vcx);
        let writing = write_to_both(&view, vcx);
        press(vcx, "enter");
        work(&view, vcx);
        drop(writing);
        settle(vcx);
        assert!(!is_open(&view, vcx), "{what}");
    }
}

#[test]
fn a_late_sheet_for_many_books_does_not_open_over_a_search() {
    does_not_open_over([
        ("a search", |view, vcx| {
            update(view, vcx, |v, window, cx| v.focus_search(window, cx));
            type_text(vcx, "mid");
        }),
        ("a search that the user left", |_, vcx| {
            press(vcx, &shortcut("cmd-f"));
            press(vcx, "tab");
        }),
    ]);
}

#[test]
fn a_late_sheet_for_many_books_does_not_open_for_another_selection() {
    does_not_open_over([
        ("Escape, which clears the selection", |_, vcx| {
            press(vcx, "escape")
        }),
        ("a click that takes a book out", |view, vcx| {
            update(view, vcx, |v, _, cx| {
                v.click_book(BookId(2), Modifiers::secondary_key(), cx)
            })
        }),
    ]);
}

#[test]
fn a_late_sheet_for_many_books_does_not_open_over_a_menu_or_an_alert() {
    does_not_open_over([
        ("an open menu of the bar", |view, vcx| {
            update(view, vcx, |v, _, cx| {
                v.toggle_menu(Menu::SelectionStatus, cx)
            })
        }),
        ("the alert of Remove", |view, vcx| {
            update(view, vcx, |v, window, cx| {
                v.ask_remove_selection(window, cx)
            })
        }),
    ]);
}

#[test]
fn a_late_sheet_for_many_books_does_not_open_over_another_place() {
    does_not_open_over([
        ("the page of a book", |view, vcx| {
            update(view, vcx, |v, _, cx| v.select_book(BookId(1), cx))
        }),
        ("another library", |view, vcx| {
            update(view, vcx, |v, _, cx| {
                v.select_library(LibraryId("work".into()), cx)
            })
        }),
    ]);
}

#[test]
fn a_late_sheet_for_many_books_never_opens_for_books_that_the_user_removed() {
    let mut cx = TestAppContext::single();
    let (_library, view, vcx) = two_selected(&mut cx);
    let writing = write_to_both(&view, vcx);
    open_many(&view, vcx);
    update(&view, vcx, |v, window, cx| {
        v.ask_remove_selection(window, cx)
    });
    press_button(vcx, "Remove 2 books");
    assert!(!view.read_with(vcx, |v, _| v.many_remove_open()));
    drop(writing);
    vcx.run_until_parked();
    assert!(!is_open(&view, vcx));
}

#[test]
fn a_menu_of_the_bar_closes_in_the_frame_that_shows_the_sheet_for_many_books() {
    let mut cx = TestAppContext::single();
    let (_library, view, vcx) = two_selected(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.toggle_menu(Menu::SelectionStatus, cx)
    });
    let writing = write_to_both(&view, vcx);
    let before = focused(vcx);
    press(vcx, &shortcut("cmd-e"));
    assert_eq!(focused(vcx), before);
    drop(writing);
    while !is_open(&view, vcx) {
        let nodes = tree(vcx);
        assert!(!names_of(&nodes, Role::MenuItemRadio).is_empty());
        assert!(vcx.executor().tick(), "the sheet does not open");
    }
    let nodes = tree(vcx);
    assert_eq!(names_of(&nodes, Role::MenuItemRadio), [""; 0]);
    let _ = dialog_of_sheet(&nodes);
}

#[test]
fn a_click_during_which_the_write_ends_goes_to_its_control_and_not_to_the_sheet() {
    for (on_clear, opens) in [(true, false), (false, true)] {
        let mut cx = TestAppContext::single();
        let (_library, view, vcx) = two_selected(&mut cx);
        let writing = write_to_both(&view, vcx);
        press(vcx, &shortcut("cmd-e"));
        let at = if on_clear {
            place_of(vcx, Role::Button, "Clear")
        } else {
            bare_place()
        };
        mouse_down(vcx, at);
        drop(writing);
        settle(vcx);
        assert!(!is_open(&view, vcx), "on Clear: {on_clear}");
        mouse_up(vcx, at);
        assert_eq!(is_open(&view, vcx), opens, "on Clear: {on_clear}");
        let cleared = view.read_with(vcx, |v, _| v.selection().is_empty());
        assert_eq!(cleared, on_clear, "the selection is empty");
    }
}

#[test]
fn only_the_sheet_that_the_user_asked_for_last_opens() {
    for many_is_last in [true, false] {
        let mut cx = TestAppContext::single();
        let (_library, view, vcx) = two_selected(&mut cx);
        update(&view, vcx, |v, _, _| v.state.selection.clear());
        redraw(vcx);
        let writing = write_to_both(&view, vcx);
        let one: Do = |_, vcx| press(vcx, &shortcut("cmd-e"));
        let many: Do = |view, vcx| {
            update(view, vcx, |v, _, _| select_both(v));
            redraw(vcx);
            press(vcx, &shortcut("cmd-e"));
        };
        if many_is_last {
            one(&view, vcx);
            many(&view, vcx);
        } else {
            many(&view, vcx);
            update(&view, vcx, |v, _, _| v.state.selection.clear());
            redraw(vcx);
            one(&view, vcx);
        }
        drop(writing);
        settle(vcx);
        let open = (is_open(&view, vcx), sheet_is_open(&view, vcx));
        let wanted = (many_is_last, !many_is_last);
        assert_eq!(open, wanted, "the sheets of many books and of one book");
    }
}
