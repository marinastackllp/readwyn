use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, KeyDownEvent, Keystroke, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;

const REPEATS: usize = 2;

fn hold(vcx: &mut VisualTestContext, key: &str) {
    for repeat in 0..=REPEATS {
        vcx.simulate_event(KeyDownEvent {
            keystroke: Keystroke::parse(key).unwrap(),
            is_held: repeat > 0,
        });
        settle(vcx);
    }
}

fn name_and_hold_return(vcx: &mut VisualTestContext, well: &'static str, name: &str) {
    click_on(vcx, well);
    type_text(vcx, name);
    hold(vcx, "enter");
}

fn select_two(v: &mut LibraryWindow) {
    v.state.selection.toggle(BookId(2));
    v.state.selection.toggle(BookId(3));
}

fn edit_sheet(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open_a11y(cx, middlemarch(), Appearance::default(), 1280., 1100.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    (view, vcx)
}

fn the_held_return_only_adds_the_name_to_the_details(well: &'static str) {
    let mut cx = TestAppContext::single();
    let (view, vcx) = edit_sheet(&mut cx);
    name_and_hold_return(vcx, well, "Zadie");
    assert!(view.read_with(vcx, |v, _| v.edit_open()), "{well}");
    view.update(vcx, |v, _| {
        let values = &v.edit_form_mut().expect("the sheet").values;
        let names = [&values.authors, &values.genres, &values.tags];
        let added = names.iter().any(|names| names.contains(&"Zadie".into()));
        assert!(added, "{well}");
    });
}

#[test]
fn a_held_return_adds_the_author_and_does_not_save_the_details() {
    the_held_return_only_adds_the_name_to_the_details("edit-well Authors");
}

#[test]
fn a_held_return_adds_the_genre_and_does_not_save_the_details() {
    the_held_return_only_adds_the_name_to_the_details("edit-well Genres");
}

#[test]
fn a_held_return_adds_the_tag_and_does_not_save_the_details() {
    the_held_return_only_adds_the_name_to_the_details("edit-well Tags");
}

fn the_held_return_only_adds_the_name_to_many_books(well: &'static str) {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(numbered_books(4));
    let (view, vcx) = open_a11y(&mut cx, fake, Appearance::default(), 1280., 1100.);
    update(&view, vcx, |v, _, _| select_two(v));
    press(vcx, &shortcut("cmd-e"));
    name_and_hold_return(vcx, well, "Zadie");
    view.read_with(vcx, |v, _| {
        let form = v.many_form().unwrap_or_else(|| panic!("{well} saved"));
        let lists = [&form.authors, &form.genres, &form.tags];
        let added = lists
            .iter()
            .any(|list| list.names.contains(&"Zadie".into()));
        assert!(added, "{well}");
    });
}

#[test]
fn a_held_return_adds_the_author_and_does_not_save_many_books() {
    the_held_return_only_adds_the_name_to_many_books("many-well Authors");
}

#[test]
fn a_held_return_adds_the_genre_and_does_not_save_many_books() {
    the_held_return_only_adds_the_name_to_many_books("many-well Genres");
}

#[test]
fn a_held_return_adds_the_tag_and_does_not_save_many_books() {
    the_held_return_only_adds_the_name_to_many_books("many-well Tags");
}

#[test]
fn a_held_return_adds_an_author_and_does_not_merge() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(numbered_books(4));
    let merges = fake.merges.clone();
    let (view, vcx) = open_a11y(&mut cx, fake, Appearance::default(), 1280., 880.);
    update(&view, vcx, |v, _, cx| {
        select_two(v);
        v.open_merge(cx);
    });
    name_and_hold_return(vcx, "merge-authors", "Zadie");
    assert!(merges.lock().unwrap().is_empty());
    let authors = view.read_with(vcx, |v, _| v.merge_form().map(|f| f.authors.clone()));
    assert!(authors.is_some_and(|authors| authors.contains(&"Zadie".into())));
}

fn text_area(vcx: &mut VisualTestContext) -> String {
    let nodes = tree(vcx);
    let mut areas = nodes
        .values()
        .filter(|node| node.role() == Role::MultilineTextInput);
    let area = areas.next().expect("a text area");
    area.value().unwrap_or_default().to_owned()
}

#[test]
fn a_held_return_breaks_a_line_in_the_description_at_each_repeat() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = edit_sheet(&mut cx);
    a11y_focus_on(vcx, "Description");
    let lines = |vcx: &mut VisualTestContext| text_area(vcx).matches('\n').count();
    let before = lines(vcx);
    hold(vcx, "enter");
    assert_eq!(lines(vcx), before + 1 + REPEATS);
}

#[test]
fn a_held_shift_return_breaks_a_line_in_the_description_and_a_held_backspace_takes_it_back() {
    let mut cx = TestAppContext::single();
    let (_view, vcx) = edit_sheet(&mut cx);
    a11y_focus_on(vcx, "Description");
    let lines = |vcx: &mut VisualTestContext| text_area(vcx).matches('\n').count();
    let before = lines(vcx);
    hold(vcx, "shift-enter");
    assert_eq!(lines(vcx), before + 1 + REPEATS);
    hold(vcx, "backspace");
    assert_eq!(lines(vcx), before);
}

#[test]
fn a_held_return_in_the_find_bar_goes_from_match_to_match() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    press(vcx, &shortcut("cmd-f"));
    let field = focused(vcx);
    assert_eq!(field.as_ref().map(|(role, _)| *role), Some(Role::TextInput));
    let mut find = ryn_view::reader::find::Find::new();
    find.query = "discouragement".into();
    let matches = 0..10;
    find.matches = matches
        .map(|index| BookMatch {
            chapter: 0,
            start: index * 20,
            end: index * 20 + 14,
        })
        .collect();
    find.current = Some(0);
    find.shown = true;
    update_reader(&view, vcx, |r, _, cx| {
        r.model.find = Some(find);
        cx.notify();
    });
    hold(vcx, "enter");
    let current = read_reader(&view, vcx, |r| {
        r.model.find.as_ref().and_then(|f| f.current)
    });
    assert_eq!(current, Some(1 + REPEATS));
    assert_eq!(focused(vcx), field);
}

#[test]
fn only_a_held_shift_return_breaks_a_line_in_a_review_at_each_repeat() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_a11y(&mut cx, middlemarch(), Appearance::default(), 1280., 1100.);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.focus_review(window, cx));
    type_text(vcx, "A calm book.");
    hold(vcx, "shift-enter");
    let breaks = "\n".repeat(1 + REPEATS);
    assert_eq!(text_area(vcx), format!("A calm book.{breaks}"));
    vcx.simulate_event(KeyDownEvent {
        keystroke: Keystroke::parse("enter").unwrap(),
        is_held: true,
    });
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.state.book.editing_review));
    assert_eq!(text_area(vcx), format!("A calm book.{breaks}"));
}

#[test]
fn a_held_space_goes_on_turning_the_pages() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = open_laid_out(&mut cx);
    let spread = |vcx: &mut VisualTestContext| read_reader(&view, vcx, |r| r.model.place.spread);
    let start = spread(vcx);
    press(vcx, "space");
    let once = spread(vcx);
    press(vcx, "shift-space");
    hold(vcx, "space");
    let held = spread(vcx);
    assert!(held != start && held != once, "{held:?}");
}
