//! A name that is typed in a list of names of the edit sheet (Authors, Genres, Tags), and
//! that no Return or Tab put into its list yet: a save adds it, and a close asks first. The
//! same for the sheet of many books.

use crate::common;

use common::*;
use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::edit::Field;

/// A window with room for all the fields of a sheet: a click reaches each field.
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

/// Clicks in the element `well` and types `name`, without Return or Tab.
fn type_in(vcx: &mut VisualTestContext, well: &'static str, name: &str) {
    click(vcx, well);
    vcx.simulate_input(name);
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
    type_in(vcx, "edit-well Genres", "Classics");
    type_in(vcx, "edit-well Tags", "Victorian");
    click(vcx, "edit-save");
    assert!(!view.read_with(vcx, |v, _| v.edit_open()));
    let edits = edits.lock().unwrap();
    assert_eq!(edits.len(), 1, "one save: {edits:?}");
    let last = |names: &Option<Vec<String>>| names.as_ref().and_then(|n| n.last().cloned());
    assert_eq!(last(&edits[0].1.authors).as_deref(), Some("Mira"));
    assert_eq!(last(&edits[0].1.tags).as_deref(), Some("Victorian"));
    assert_eq!(last(&edits[0].1.genres).as_deref(), Some("Classics"));
}

/// Return in the title saves the sheet too.
#[test]
fn return_in_another_field_saves_the_typed_tag() {
    let mut cx = TestAppContext::single();
    let (view, vcx, edits) = sheet_of_one(&mut cx);
    type_in(vcx, "edit-well Tags", "Victorian");
    update(&view, vcx, |v, window, cx| {
        let title = v.edit_input("title").expect("the field Title");
        window.focus(&gpui::Focusable::focus_handle(title.read(cx), cx));
    });
    press(vcx, "enter");
    let edits = edits.lock().unwrap();
    assert_eq!(edits.len(), 1, "one save: {edits:?}");
    assert_eq!(edits[0].1.tags, Some(vec!["Victorian".to_owned()]));
}

#[test]
fn escape_with_a_typed_tag_asks_first_and_keep_editing_keeps_the_tag() {
    let mut cx = TestAppContext::single();
    let (view, vcx, edits) = sheet_of_one(&mut cx);
    type_in(vcx, "edit-well Tags", "Victorian");
    press(vcx, "escape");
    view.read_with(vcx, |v, _| {
        assert!(v.edit_open(), "the sheet stays");
        assert!(v.discard_open(), "the alert asks");
    });
    press(vcx, "escape");
    view.read_with(vcx, |v, _| {
        assert!(v.edit_open() && !v.discard_open());
        let tags = v.edit_form().and_then(|form| form.names(&Field::Tags));
        assert_eq!(tags, Some(&["Victorian".to_owned()][..]));
    });
    assert!(edits.lock().unwrap().is_empty());
}

/// Spaces alone are no name: Escape closes the sheet without a question.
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

/// A drop of books closes the edit sheet, so a sheet with a typed name refuses the drop.
#[test]
fn a_drop_of_books_does_not_close_the_sheet_with_a_typed_tag() {
    let mut cx = TestAppContext::single();
    let (view, vcx, _) = sheet_of_one(&mut cx);
    type_in(vcx, "edit-well Tags", "Victorian");
    drag_a_book(&view, vcx);
    let refused = drop_refused(&view, vcx);
    update(&view, vcx, |v, window, cx| v.drop_files(window, cx));
    assert!(view.read_with(vcx, |v, _| v.edit_open()), "the sheet stays");
    assert!(refused, "the overlay says that the drop adds nothing");
}

/// The reply of "Fetch details" can come while the files are over the window: the overlay
/// then says that the drop adds nothing, as the drop does.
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
        let asked = ryn_view::edit::EditBook {
            library: form.library.clone(),
            book: form.book,
        };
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
    type_in(vcx, "many-well Tags", "Victorian");
    update(&view, vcx, |v, window, cx| v.save_many(window, cx));
    assert!(view.read_with(vcx, |v, _| v.many_form().is_none()));
    let edits = edits.lock().unwrap();
    assert_eq!(edits.len(), 1, "one save: {edits:?}");
    let tags = format!("{:?}", edits[0].1.tags);
    assert!(tags.contains("Victorian"), "{tags}");
}

#[test]
fn escape_with_a_typed_tag_for_many_books_asks_first() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = sheet_of_many(&mut cx, Fake::new(numbered_books(2)));
    type_in(vcx, "many-well Tags", "Victorian");
    press(vcx, "escape");
    view.read_with(vcx, |v, _| {
        let form = v.many_form().expect("the sheet stays");
        assert_eq!(
            form.tags.names.last().map(String::as_str),
            Some("Victorian")
        );
    });
    bounds(vcx, "many-discard-alert");
}

/// The button of a name goes away with the name: the focus goes to the field of the list,
/// as in the sheet for one book, and Escape still reaches the sheet.
#[test]
fn escape_reaches_the_sheet_of_many_books_after_the_keyboard_removes_a_name() {
    let mut cx = TestAppContext::single();
    let (view, vcx) = sheet_of_many(&mut cx, Fake::new(numbered_books(4)));
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    type_in(vcx, "many-well Tags", "Victorian");
    press(vcx, "enter");
    assert!(tab_to(vcx, "Remove Victorian", 60));
    press(vcx, "enter");
    assert!(on_a_field(vcx), "{:?}", focused(vcx));
    press(vcx, "escape");
    view.read_with(vcx, |v, _| {
        assert!(v.many_form().is_none() || v.discard_open());
    });
}
