use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, KeyDownEvent, Keystroke, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::state::Screen;

fn keys_after(vcx: &mut VisualTestContext) {
    press(vcx, "enter");
    vcx.simulate_event(KeyDownEvent {
        keystroke: Keystroke::parse("enter").unwrap(),
        is_held: true,
    });
    settle(vcx);
    type_text(vcx, "z");
}

fn on_the_dialog(vcx: &mut VisualTestContext) {
    let now = focused(vcx);
    assert_eq!(now.as_ref().map(|(role, _)| *role), Some(Role::Dialog));
}

fn tab_goes_on_to(vcx: &mut VisualTestContext, name: &str) {
    press(vcx, "tab");
    assert_eq!(focused(vcx).map(|(_, name)| name).as_deref(), Some(name));
}

fn smart_sheet_with_rules(
    cx: &mut TestAppContext,
    more: usize,
) -> (
    Entity<LibraryWindow>,
    &mut VisualTestContext,
    impl Fn() -> usize + use<>,
) {
    let fake = crate::smart_shelves::library();
    let saved = fake.smart_saved.clone();
    let (view, vcx) = open_with(cx, fake);
    update(&view, vcx, |v, _, cx| {
        v.edit_smart_shelf(&crate::common::smart_shelves::short_reads(), cx);
    });
    for index in 1..=more {
        update(&view, vcx, |v, _, cx| {
            v.add_smart_rule(cx);
            v.set_smart_value(index, "to-read", cx);
        });
    }
    (view, vcx, move || saved.lock().unwrap().len())
}

fn rules(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Option<usize> {
    view.read_with(vcx, |v, _| v.smart_form().map(|f| f.rules.rules.len()))
}

fn the_keys_after_remove_rule_change_nothing(name: &str, next: &str) {
    let mut cx = TestAppContext::single();
    let (view, vcx, saved) = smart_sheet_with_rules(&mut cx, 2);
    a11y_focus_on(vcx, name);
    press(vcx, "enter");
    assert_eq!(rules(&view, vcx), Some(2));
    on_the_dialog(vcx);
    keys_after(vcx);
    assert_eq!(rules(&view, vcx), Some(2), "{name}");
    assert_eq!(saved(), 0, "{name}");
    if !next.is_empty() {
        tab_goes_on_to(vcx, next);
    }
}

#[test]
fn the_keys_after_the_last_rule_goes_change_nothing() {
    the_keys_after_remove_rule_change_nothing("Remove rule 3", "Add a rule");
}

#[test]
fn the_keys_after_the_first_rule_goes_change_nothing() {
    the_keys_after_remove_rule_change_nothing("Remove rule 1", "");
}

fn click_in_row(vcx: &mut VisualTestContext, row: &'static str, x: f32) {
    let row = bounds(vcx, row);
    let at = gpui::point(row.left() + gpui::px(x), row.center().y);
    vcx.simulate_click(at, gpui::Modifiers::none());
    settle(vcx);
}

const TWISTY: f32 = 18.;
const TICK: f32 = 44.;
const LABEL: f32 = 60.;

fn the_split_sheet_takes_the_focus_of_a_part_that_goes(case: &str) {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(numbered_books(2));
    fake.outline = Some(crate::omnibus::outline());
    let splits = fake.splits.clone();
    let (view, vcx) = open_a11y(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, _, cx| v.open_split(cx));
    match case {
        "title" => {
            assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::TextInput));
            click_in_row(vcx, "split-row Book One", TICK);
        }
        "label" => {
            click_in_row(vcx, "split-row Book Two", TWISTY);
            a11y_focus_on_role(vcx, Role::Button, "Prelude");
            click_in_row(vcx, "split-row Prelude", TICK);
        }
        _ => {
            click_in_row(vcx, "split-row Book Two", TWISTY);
            a11y_focus_on_role(vcx, Role::Button, "Chapter 2");
            click_in_row(vcx, "split-row Book Two", TWISTY);
        }
    }
    on_the_dialog(vcx);
    let titles = |vcx: &mut VisualTestContext| {
        view.read_with(vcx, |v, _| {
            let form = v.split_form().expect("the sheet stays open");
            (form.titles.clone(), form.checked.clone())
        })
    };
    let before = titles(vcx);
    keys_after(vcx);
    assert_eq!(titles(vcx), before, "{case}");
    assert!(splits.lock().unwrap().is_empty(), "{case}");
}

#[test]
fn the_title_of_an_unticked_part_gives_the_focus_to_the_split_sheet() {
    the_split_sheet_takes_the_focus_of_a_part_that_goes("title");
}

#[test]
fn the_label_of_a_ticked_part_gives_the_focus_to_the_split_sheet() {
    the_split_sheet_takes_the_focus_of_a_part_that_goes("label");
}

#[test]
fn a_part_whose_parent_closes_gives_the_focus_to_the_split_sheet() {
    the_split_sheet_takes_the_focus_of_a_part_that_goes("closed parent");
}

#[test]
fn return_on_the_label_of_a_part_ticks_it_and_a_second_return_splits_nothing() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(numbered_books(2));
    fake.outline = Some(crate::omnibus::outline());
    let splits = fake.splits.clone();
    let (view, vcx) = open_a11y(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, _, cx| v.open_split(cx));
    a11y_focus_on_role(vcx, Role::Button, "Prelude");
    press(vcx, "enter");
    let form = |vcx: &mut VisualTestContext| {
        view.read_with(vcx, |v, _| {
            let form = v.split_form().expect("the sheet stays open");
            (form.titles.clone(), form.checked.clone())
        })
    };
    let ticked = form(vcx);
    assert!(ticked.1[0]);
    let place = Some((Role::Group, "Prelude".to_owned()));
    assert_eq!(focused(vcx), place);
    keys_after(vcx);
    assert_eq!(focused(vcx), place);
    assert_eq!(form(vcx), ticked);
    assert!(splits.lock().unwrap().is_empty());
    press(vcx, "tab");
    type_text(vcx, "z");
    assert!(form(vcx).0[0].contains('z'), "Tab goes on to the title");
}

#[test]
fn a_click_on_the_label_of_a_part_puts_the_cursor_into_its_title() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(numbered_books(2));
    fake.outline = Some(crate::omnibus::outline());
    let (view, vcx) = open_a11y(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, _, cx| v.open_split(cx));
    let title = |vcx: &mut VisualTestContext| {
        view.read_with(vcx, |v, _| {
            v.split_form().expect("the sheet").titles[0].clone()
        })
    };
    click_in_row(vcx, "split-row Prelude", LABEL);
    type_text(vcx, "z");
    assert!(title(vcx).contains('z'));
    click_in_row(vcx, "split-row Prelude", TICK);
    a11y_focus_on_role(vcx, Role::Button, "Prelude");
    press(vcx, "enter");
    let field = bounds(vcx, "split-title Prelude");
    let edge = gpui::point(field.left() + gpui::px(4.), field.center().y);
    vcx.simulate_click(edge, gpui::Modifiers::none());
    settle(vcx);
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::TextInput));
}

fn books_of_two_authors() -> Fake {
    let book = |id| detail(row(id, &format!("Book {id}"), &["Anon", "Ann"]));
    Fake::new(vec![book(2), book(3)])
}

fn remove_the_first_author_of_a_merge(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_a11y(cx, fake, Appearance::default(), 1280., 880.);
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(2));
        v.state.selection.toggle(BookId(3));
        v.open_merge(cx);
    });
    a11y_focus_on(vcx, "Remove Anon");
    press(vcx, "enter");
    on_the_dialog(vcx);
    (view, vcx)
}

#[test]
fn the_keys_after_remove_author_do_not_merge() {
    let mut cx = TestAppContext::single();
    let fake = books_of_two_authors();
    let merges = fake.merges.clone();
    let (view, vcx) = remove_the_first_author_of_a_merge(&mut cx, fake);
    keys_after(vcx);
    assert!(merges.lock().unwrap().is_empty());
    let authors = view.read_with(vcx, |v, _| v.merge_form().map(|f| f.authors.clone()));
    assert_eq!(authors, Some(vec!["Ann".to_owned()]));
}

#[test]
fn tab_after_remove_author_of_a_merge_goes_on_to_the_next_author() {
    let mut cx = TestAppContext::single();
    let fake = books_of_two_authors();
    let (_view, vcx) = remove_the_first_author_of_a_merge(&mut cx, fake);
    tab_goes_on_to(vcx, "Remove Ann");
}

fn tagged(id: u64) -> BookDetail {
    let mut book = detail(row(id, "Middlemarch", &["George Eliot", "Mary Evans"]));
    book.tags = vec!["one".into(), "two".into(), "three".into()];
    book
}

fn the_keys_after_a_removed_name_do_not_save_the_details(name: &str, next: &str) {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, Fake::new(vec![tagged(1)]));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    a11y_focus_on(vcx, name);
    press(vcx, "enter");
    on_the_dialog(vcx);
    let names = |vcx: &mut VisualTestContext| {
        view.update(vcx, |v, _| {
            let values = &v.edit_form_mut().expect("the sheet stays open").values;
            (values.authors.len(), values.tags.len())
        })
    };
    let before = names(vcx);
    assert_eq!(before.0 + before.1, 4, "{name}");
    keys_after(vcx);
    assert_eq!(names(vcx), before, "{name}");
    assert!(view.read_with(vcx, |v, _| v.edit_open()), "{name}");
    tab_goes_on_to(vcx, next);
}

#[test]
fn the_keys_after_a_removed_author_do_not_save_the_details() {
    the_keys_after_a_removed_name_do_not_save_the_details(
        "Remove George Eliot",
        "Remove Mary Evans",
    );
}

#[test]
fn the_keys_after_a_removed_tag_do_not_save_the_details() {
    the_keys_after_a_removed_name_do_not_save_the_details("Remove two", "Remove three");
}

#[test]
fn the_keys_after_the_last_tag_goes_do_not_save_the_details() {
    the_keys_after_a_removed_name_do_not_save_the_details("Remove three", "Add tag");
}

#[test]
fn the_keys_after_a_removed_name_do_not_save_many_books() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, Fake::new(vec![tagged(1), tagged(2)]));
    update(&view, vcx, |v, _, _| {
        v.state.selection.toggle(BookId(1));
        v.state.selection.toggle(BookId(2));
    });
    press(vcx, &shortcut("cmd-e"));
    click_on(vcx, "many-well Tags");
    for tag in ["Tea", "Milk"] {
        type_text(vcx, tag);
        press(vcx, "enter");
    }
    let tags = |vcx: &mut VisualTestContext| {
        view.read_with(vcx, |v, _| v.many_form().map(|f| f.tags.names.clone()))
    };
    a11y_focus_on(vcx, "Remove Tea");
    press(vcx, "enter");
    on_the_dialog(vcx);
    let before = tags(vcx);
    assert!(
        before
            .as_ref()
            .is_some_and(|tags| tags.contains(&"Milk".to_owned()))
    );
    keys_after(vcx);
    assert_eq!(tags(vcx), before);
}

#[test]
fn return_after_not_duplicates_does_not_answer_for_the_next_group() {
    let mut cx = TestAppContext::single();
    let mut fake = crate::common::health::panel();
    let health = fake.health.as_mut().expect("the health of the library");
    let mut next = health.duplicates[0].clone();
    for (book, id) in next.books.iter_mut().zip([2, 3]) {
        book.row.id = BookId(id);
    }
    let stored = fake.stored_changes.clone();
    let (view, vcx) = open_with(&mut cx, fake);
    update(&view, vcx, |v, _, cx| v.go(Screen::Health, cx));
    a11y_focus_on(vcx, "Not duplicates");
    press(vcx, "enter");
    let answers = stored.lock().unwrap().clone();
    assert!(!answers.is_empty());
    // The fake library gives the answered group again.
    update(&view, vcx, |v, _, cx| {
        let health = v.state.health.health.as_mut().expect("the health");
        health.duplicates = vec![next];
        cx.notify();
    });
    keys_after(vcx);
    assert_eq!(*stored.lock().unwrap(), answers);
}

#[test]
fn a_held_return_does_not_press_the_control_that_the_press_went_to() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_with(&mut cx, middlemarch());
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, _, cx| {
        v.state.book.ask_removal();
        cx.notify();
    });
    let hold = |vcx: &mut VisualTestContext, is_held| {
        let keystroke = Keystroke::parse("enter").unwrap();
        vcx.simulate_event(KeyDownEvent { keystroke, is_held });
        settle(vcx);
    };
    assert!(tab_to_named(vcx, "Cancel", 6));
    hold(vcx, false);
    assert!(!view.read_with(vcx, |v, _| v.state.book.confirm_remove));
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::TextInput));
    hold(vcx, true);
    assert!(view.read_with(vcx, |v, _| v.edit_open()));
    hold(vcx, false);
    assert!(!view.read_with(vcx, |v, _| v.edit_open()));
}

#[test]
fn return_removes_one_of_two_equal_names() {
    let mut cx = TestAppContext::single();
    let mut book = tagged(1);
    book.tags = vec!["one".into(), "one".into(), "one".into()];
    let (view, vcx) = open_with(&mut cx, Fake::new(vec![book]));
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    click_on(vcx, "edit-well Tags");
    assert!(press_to(vcx, "shift-tab", 3, Role::Button, "Remove one"));
    press(vcx, "enter");
    on_the_dialog(vcx);
    keys_after(vcx);
    let left = view.update(vcx, |v, _| v.edit_form_mut().map(|f| f.values.tags.len()));
    assert_eq!(left, Some(2));
}
