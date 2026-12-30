use crate::common;

use common::*;
use gpui::accesskit::Role;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::edit::Field;
use ryn_view::many::{ManyField, Mode};

fn window(cx: &mut TestAppContext, fake: Fake) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    open(cx, fake, Appearance::default(), 1280., 1100.)
}

fn sheet_of_one(cx: &mut TestAppContext) -> (Entity<LibraryWindow>, &mut VisualTestContext, Edits) {
    let fake = Fake::new(vec![detail(row(1, "Middlemarch", &["George Eliot"]))]);
    let edits = fake.edits.clone();
    let (view, vcx) = window(cx, fake);
    update(&view, vcx, |v, _, cx| v.select_book(BookId(1), cx));
    update(&view, vcx, |v, window, cx| v.open_edit(window, cx));
    (view, vcx, edits)
}

type Edits = std::sync::Arc<std::sync::Mutex<Vec<(BookId, BookEdit)>>>;

fn sheet_of_many(
    cx: &mut TestAppContext,
    fake: Fake,
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = window(cx, fake);
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(1));
        v.state.selection.toggle(BookId(2));
        cx.notify();
    });
    press(vcx, &shortcut("cmd-e"));
    assert!(view.read_with(vcx, |v, _| v.many_form().is_some()));
    (view, vcx)
}

fn type_in(vcx: &mut VisualTestContext, well: &'static str, name: &str) {
    click(vcx, well);
    type_text(vcx, name);
    settle(vcx);
}

fn click(vcx: &mut VisualTestContext, element: &'static str) {
    let at = bounds(vcx, element).center();
    vcx.simulate_click(at, Modifiers::none());
    settle(vcx);
}

#[test]
fn a_click_on_save_saves_the_typed_names_of_each_list() {
    let mut cx = TestAppContext::single();
    let (view, vcx, edits) = sheet_of_one(&mut cx);
    type_in(vcx, "edit-well Authors", "Mira");
    type_in(vcx, "edit-well Genres", "Epic");
    type_in(vcx, "edit-well Tags", "Tea");
    click(vcx, "edit-save");
    assert!(!view.read_with(vcx, |v, _| v.edit_open()));
    let edits = edits.lock().unwrap();
    assert_eq!(edits.len(), 1, "one save: {edits:?}");
    let last = |names: &Option<Vec<String>>| names.as_ref().and_then(|n| n.last().cloned());
    assert_eq!(last(&edits[0].1.authors).as_deref(), Some("Mira"));
    assert_eq!(last(&edits[0].1.tags).as_deref(), Some("Tea"));
    assert_eq!(last(&edits[0].1.genres).as_deref(), Some("Epic"));
}

#[test]
fn return_in_another_field_saves_the_typed_tag() {
    let mut cx = TestAppContext::single();
    let (view, vcx, edits) = sheet_of_one(&mut cx);
    type_in(vcx, "edit-well Tags", "Tea");
    update(&view, vcx, |v, window, cx| {
        let title = v.edit_input("title").expect("the field Title");
        window.focus(&gpui::Focusable::focus_handle(title.read(cx), cx));
    });
    press(vcx, "enter");
    let edits = edits.lock().unwrap();
    assert_eq!(edits.len(), 1, "one save: {edits:?}");
    assert_eq!(edits[0].1.tags, Some(vec!["Tea".to_owned()]));
}

#[test]
fn escape_with_a_typed_tag_asks_first_and_keep_editing_keeps_the_tag() {
    let mut cx = TestAppContext::single();
    let (view, vcx, edits) = sheet_of_one(&mut cx);
    type_in(vcx, "edit-well Tags", "Tea");
    press(vcx, "escape");
    view.read_with(vcx, |v, _| {
        assert!(v.edit_open(), "the sheet stays");
        assert!(v.discard_open(), "the alert asks");
    });
    press(vcx, "escape");
    view.read_with(vcx, |v, _| {
        assert!(v.edit_open() && !v.discard_open());
        let tags = v.edit_form().and_then(|form| form.names(&Field::Tags));
        assert_eq!(tags, Some(&["Tea".to_owned()][..]));
    });
    assert!(edits.lock().unwrap().is_empty());
}

#[test]
fn escape_with_spaces_in_the_tags_closes_the_sheet() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = sheet_of_one(&mut cx);
    type_in(vcx, "edit-well Tags", "  ");
    press(vcx, "escape");
    assert!(!view.read_with(vcx, |v, _| v.edit_open()));
}

fn drag_a_book(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update(view, vcx, |v, _, cx| {
        v.drag_files(vec!["/Downloads/Persuasion.epub".into()], cx)
    });
}

fn drop_refused(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> bool {
    view.read_with(vcx, |v, cx| v.drop_view(cx).expect("the overlay").refused)
}

#[test]
fn a_drop_of_books_does_not_close_the_sheet_with_a_typed_tag() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = sheet_of_one(&mut cx);
    type_in(vcx, "edit-well Tags", "Tea");
    drag_a_book(&view, vcx);
    let refused = drop_refused(&view, vcx);
    update(&view, vcx, |v, window, cx| v.drop_files(window, cx));
    assert!(view.read_with(vcx, |v, _| v.edit_open()), "the sheet stays");
    assert!(refused, "the overlay says that the drop adds nothing");
}

#[test]
fn details_that_come_during_a_drag_make_the_overlay_refuse_the_drop() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = sheet_of_one(&mut cx);
    drag_a_book(&view, vcx);
    assert!(!drop_refused(&view, vcx), "the sheet has no change yet");
    update(&view, vcx, |v, _, cx| {
        let lookup = MetadataLookup {
            page_count: Some(904),
            ..MetadataLookup::default()
        };
        let form = v.edit_form().expect("the sheet");
        let asked = form.edit_book();
        v.edit_fetched(&lookup, &asked, cx);
    });
    assert!(drop_refused(&view, vcx), "the sheet has a change now");
    update(&view, vcx, |v, window, cx| v.drop_files(window, cx));
    assert!(view.read_with(vcx, |v, _| v.edit_open()), "the sheet stays");
}

#[test]
fn a_save_of_many_books_saves_the_typed_tag() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(numbered_books(2));
    let edits = fake.book_edits.clone();
    let (view, vcx) = sheet_of_many(&mut cx, fake);
    type_in(vcx, "many-well Tags", "Tea");
    update(&view, vcx, |v, window, cx| v.save_many(window, cx));
    assert!(view.read_with(vcx, |v, _| v.many_form().is_none()));
    let edits = edits.lock().unwrap();
    assert_eq!(edits.len(), 1, "one save: {edits:?}");
    let tags = format!("{:?}", edits[0].1.tags);
    assert!(tags.contains("Tea"), "{tags}");
}

#[test]
fn return_in_an_empty_field_of_authors_saves_many_books() {
    return_in_the_empty_field_saves("many-well Authors");
}

#[test]
fn return_in_an_empty_field_of_genres_saves_many_books() {
    return_in_the_empty_field_saves("many-well Genres");
}

#[test]
fn return_in_an_empty_field_of_tags_saves_many_books() {
    return_in_the_empty_field_saves("many-well Tags");
}

fn return_in_the_empty_field_saves(well: &'static str) {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(numbered_books(2));
    let edits = fake.book_edits.clone();
    let (view, vcx) = sheet_of_many(&mut cx, fake);
    type_in(vcx, well, "Ox");
    press(vcx, "enter");
    assert!(view.read_with(vcx, |v, _| v.many_form().is_some()));
    assert!(edits.lock().unwrap().is_empty());
    press(vcx, "enter");
    assert!(view.read_with(vcx, |v, _| v.many_form().is_none()));
    assert_eq!(edits.lock().unwrap().len(), 1);
}

#[test]
fn escape_with_a_typed_tag_for_many_books_asks_first() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = sheet_of_many(&mut cx, Fake::new(numbered_books(2)));
    type_in(vcx, "many-well Tags", "Tea");
    press(vcx, "escape");
    view.read_with(vcx, |v, _| {
        let form = v.many_form().expect("the sheet stays");
        assert_eq!(form.tags.names.last().map(String::as_str), Some("Tea"));
    });
    bounds(vcx, "many-discard-alert");
}

#[test]
fn escape_reaches_the_sheet_of_many_books_after_the_keyboard_removes_a_name() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = sheet_of_many(&mut cx, Fake::new(numbered_books(4)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    type_in(vcx, "many-well Tags", "Tea");
    press(vcx, "enter");
    a11y_focus_on(vcx, "Remove Tea");
    press(vcx, "enter");
    assert_eq!(focused(vcx).map(|(role, _)| role), Some(Role::Dialog));
    press(vcx, "escape");
    view.read_with(vcx, |v, _| {
        assert!(v.many_form().is_none() || v.discard_open());
    });
}

fn library_with_kafka() -> Fake {
    let mut fake = Fake::new(vec![
        detail(row(1, "Persuasion", &["Jane Austen"])),
        detail(row(2, "Klara and the Sun", &["Kazuo Ishiguro"])),
        detail(row(3, "The Trial", &["Franz Kafka"])),
    ]);
    fake.facets.authors = [
        ("Franz Kafka", 4),
        ("Jane Austen", 1),
        ("Kazuo Ishiguro", 3),
    ]
    .map(|(name, count)| FacetValue {
        value: name.into(),
        count,
    })
    .into();
    fake
}

fn authors_of_many(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Vec<String> {
    view.read_with(vcx, |v, _| v.many_form().unwrap().authors.names.clone())
}

#[test]
fn typing_an_author_of_many_books_opens_the_menu_of_the_library() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = sheet_of_many(&mut cx, library_with_kafka());
    type_in(vcx, "many-well Authors", "ka");
    let well = bounds(vcx, "many-well Authors");
    let menu = vcx
        .debug_bounds("author-menu")
        .expect("no menu of the matching authors");
    assert!(menu.top() >= well.bottom(), "{menu:?} under {well:?}");
    press(vcx, "enter");
    assert_eq!(authors_of_many(&view, vcx), ["Franz Kafka"]);

    type_in(vcx, "many-well Authors", "a");
    press(vcx, "down");
    press(vcx, "enter");
    assert_eq!(authors_of_many(&view, vcx), ["Franz Kafka", "a"]);

    type_in(vcx, "many-well Authors", "ka");
    press(vcx, "escape");
    press(vcx, "enter");
    assert!(
        view.read_with(vcx, |v, _| v.many_form().is_none()),
        "Escape closes the menu and empties the field, then Return saves"
    );
}

#[test]
fn the_authors_to_remove_from_many_books_are_the_authors_of_these_books() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = sheet_of_many(&mut cx, library_with_kafka());
    update(&view, vcx, |v, _, cx| {
        let form = v.many_form_mut().unwrap();
        form.set_mode(ManyField::Authors, Mode::Remove);
        v.many_changed(cx);
    });
    type_in(vcx, "many-well Authors", "ka");
    press(vcx, "enter");
    assert_eq!(authors_of_many(&view, vcx), ["Kazuo Ishiguro"]);

    type_in(vcx, "many-well Authors", "franz");
    press(vcx, "enter");
    assert_eq!(
        authors_of_many(&view, vcx),
        ["Kazuo Ishiguro"],
        "no chosen book has this author"
    );
}
