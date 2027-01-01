//! On Linux, a sign-out ends the app without an answer to "Discard changes?".

use crate::common;

use std::sync::{Arc, Mutex};

use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;

use crate::quit_with_unsaved_details::{TYPED, asks_first, click, type_description};

type View = Entity<LibraryWindow>;

/// The disk of the computer and its library, which stay after the app ends.
#[derive(Default)]
struct Computer {
    typed: common::Shared<TypedDetails>,
    edits: common::Shared<(BookId, BookEdit)>,
    edits_of_many: common::Shared<(Vec<BookId>, BooksEdit)>,
    libraries: Vec<LibraryInfo>,
    is_full: Arc<Mutex<bool>>,
    unreadable_library: Option<LibraryId>,
}

impl Computer {
    fn start<'a>(&self, cx: &'a mut TestAppContext) -> (View, &'a mut VisualTestContext) {
        let mut fake = Fake::new(numbered_books(3));
        fake.typed_details = self.typed.clone();
        fake.edits = self.edits.clone();
        fake.book_edits = self.edits_of_many.clone();
        fake.typed_details_fail = self.is_full.clone();
        fake.unreadable_library = self.unreadable_library.clone();
        if !self.libraries.is_empty() {
            fake.libraries = self.libraries.clone();
        }
        open(cx, fake, Appearance::default(), 1280., 1100.)
    }

    fn kept(&self) -> usize {
        self.typed.lock().unwrap().len()
    }
}

fn open_book(view: &View, vcx: &mut VisualTestContext, book: u64) {
    update(view, vcx, |v, _, cx| v.select_book(BookId(book), cx));
    update(view, vcx, |v, window, cx| v.open_edit(window, cx));
}

/// The system asks the app to quit, and ends it while the question shows.
fn sign_out(view: View, vcx: &mut VisualTestContext) {
    assert!(!vcx.simulate_system_quit(), "the app did not ask");
    settle(vcx);
    end(view, vcx);
}

fn end(view: View, vcx: &mut VisualTestContext) {
    drop(view);
    // A clone: the quit frees `vcx`.
    let app = vcx.cx.clone();
    app.quit();
}

#[test]
fn the_next_start_shows_the_typed_details_again_and_stores_them_only_at_a_save() {
    let computer = Computer::default();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    open_book(&view, vcx, 2);
    type_description(&view, vcx);
    click(vcx, "edit-well Tags");
    vcx.simulate_input("Tea");
    sign_out(view, vcx);
    assert!(computer.edits.lock().unwrap().is_empty(), "not saved");

    // The second sign-out comes before the user looks at the sheet.
    for _ in 0..2 {
        let mut cx = TestAppContext::single();
        let (view, vcx) = computer.start(&mut cx);
        view.read_with(vcx, |v, _| {
            let form = v.edit_form().expect("the sheet opens at the start");
            assert_eq!(form.book, BookId(2));
            assert_eq!(form.values.description, TYPED);
            assert_eq!(form.values.tags, ["Tea"]);
            assert_eq!(form.changes(), 2);
        });
        sign_out(view, vcx);
        assert!(computer.edits.lock().unwrap().is_empty(), "not saved");
    }

    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    click(vcx, "edit-save");
    let edits = computer.edits.lock().unwrap().clone();
    assert_eq!(edits.len(), 1);
    assert_eq!(edits[0].0, BookId(2));
    assert_eq!(edits[0].1.description, Some(Some(TYPED.to_owned())));
    assert_eq!(computer.kept(), 0, "the book has the changes now");
    assert!(!view.read_with(vcx, |v, _| v.edit_open()));
}

#[test]
fn discarded_details_do_not_come_back() {
    let computer = Computer::default();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    open_book(&view, vcx, 1);
    type_description(&view, vcx);
    assert!(!vcx.simulate_system_quit());
    settle(vcx);
    asks_first(&view, vcx);
    assert_eq!(computer.kept(), 1, "the system can end the app now");
    click(vcx, "discard-changes");
    assert_eq!(computer.kept(), 0);
    end(view, vcx);

    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    assert!(!view.read_with(vcx, |v, _| v.edit_open()));
}

#[test]
fn the_disk_has_what_the_user_types_after_the_question() {
    let computer = Computer::default();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    open_book(&view, vcx, 1);
    type_description(&view, vcx);
    assert!(!vcx.simulate_system_quit());
    settle(vcx);
    press(vcx, "escape");
    update(&view, vcx, |v, _, cx| {
        v.edit_form_mut().expect("the sheet").values.title = "Later".into();
        v.edit_changed(cx);
    });
    settle(vcx);

    // No quit: the system ended the process.
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    view.read_with(vcx, |v, _| {
        let form = v.edit_form().expect("the sheet");
        assert_eq!(form.values.title, "Later");
        assert_eq!(form.values.description, TYPED);
    });
}

#[test]
fn the_next_start_shows_the_typed_details_of_many_books_again() {
    let computer = Computer::default();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.state.selection.toggle(BookId(1));
        v.state.selection.toggle(BookId(3));
        cx.notify();
    });
    press(vcx, &shortcut("cmd-e"));
    click(vcx, "many-well Tags");
    vcx.simulate_input("Tea");
    settle(vcx);
    sign_out(view, vcx);

    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    view.read_with(vcx, |v, _| {
        let form = v.many_form().expect("the sheet opens at the start");
        assert_eq!(form.books, [BookId(1), BookId(3)]);
        assert_eq!(form.tags.names, ["Tea"]);
    });
    update(&view, vcx, |v, window, cx| v.save_many(window, cx));
    let edits = computer.edits_of_many.lock().unwrap().clone();
    assert_eq!(edits.len(), 1);
    assert_eq!(edits[0].0, [BookId(1), BookId(3)]);
    assert_eq!(
        edits[0].1.tags,
        Some(NamesChange::Replace(vec!["Tea".into()]))
    );
    assert_eq!(computer.kept(), 0);
}

fn library_shown(view: &View, vcx: &mut VisualTestContext) -> LibraryId {
    view.read_with(vcx, |v, _| v.state.library.current.clone().unwrap())
}

/// The app ended with changes of a book of the library "work". A start shows the library "home".
fn typed_in_the_second_library() -> Computer {
    let library = |id: &str| LibraryInfo {
        id: LibraryId(id.into()),
        name: id.to_owned(),
        ..Fake::new(Vec::new()).libraries[0].clone()
    };
    let computer = Computer {
        libraries: vec![library("home"), library("work")],
        ..Computer::default()
    };
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    update(&view, vcx, |v, _, cx| {
        v.select_library(LibraryId("work".into()), cx)
    });
    open_book(&view, vcx, 1);
    type_description(&view, vcx);
    sign_out(view, vcx);
    computer
}

#[test]
fn the_next_start_goes_to_the_library_of_the_typed_details() {
    let computer = typed_in_the_second_library();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    settle(vcx);
    assert_eq!(library_shown(&view, vcx).0, "work");
    view.read_with(vcx, |v, _| {
        let form = v.edit_form().expect("the sheet opens at the start");
        assert_eq!(form.values.description, TYPED);
    });
}

#[test]
fn a_library_that_does_not_read_leaves_the_user_in_the_other_one() {
    let mut computer = typed_in_the_second_library();
    computer.unreadable_library = Some(LibraryId("work".into()));
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    settle(vcx);
    assert_eq!(library_shown(&view, vcx).0, "home");
    for id in ["work", "home"] {
        update(&view, vcx, |v, _, cx| {
            v.select_library(LibraryId(id.into()), cx)
        });
        settle(vcx);
        assert_eq!(library_shown(&view, vcx).0, id, "the choice of the user");
    }
    assert_eq!(computer.kept(), 1);
}

#[test]
fn a_start_does_not_switch_the_library_for_a_book_that_is_gone() {
    let computer = typed_in_the_second_library();
    computer.typed.lock().unwrap()[0].sheet.books = vec![BookId(99)];
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    settle(vcx);
    assert_eq!(library_shown(&view, vcx).0, "home");
    assert!(!view.read_with(vcx, |v, _| v.edit_open()));
    assert_eq!(computer.kept(), 1, "the library can get the book back");
}

#[test]
fn a_second_question_writes_what_a_full_disk_refused() {
    let computer = Computer::default();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    open_book(&view, vcx, 1);
    type_description(&view, vcx);
    *computer.is_full.lock().unwrap() = true;
    assert!(!vcx.simulate_system_quit());
    settle(vcx);
    press(vcx, "escape");
    assert_eq!(computer.kept(), 0, "the disk is full");

    *computer.is_full.lock().unwrap() = false;
    assert!(!vcx.simulate_system_quit());
    settle(vcx);
    assert_eq!(computer.kept(), 1, "the system can end the app now");
}

#[test]
fn a_sheet_without_a_change_leaves_nothing_on_the_disk() {
    let computer = Computer::default();
    let mut cx = TestAppContext::single();
    let (view, vcx) = computer.start(&mut cx);
    open_book(&view, vcx, 1);
    end(view, vcx);
    assert_eq!(computer.kept(), 0);
}
