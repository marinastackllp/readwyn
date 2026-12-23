//! The Notebook shows the highlights that the library has now, of the book that its header
//! names: after a change from another place, during a search, and after a load that fails.

use crate::common;

use common::Shared;
use common::*;
use gpui::{Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;
use ryn_view::state::Screen;

fn marked(id: &str, text: &str) -> Annotation {
    let mut mark = highlight(id, "One");
    mark.text = text.into();
    mark
}

fn book(id: u64, title: &str, marks: Vec<Annotation>) -> BookDetail {
    let mut row = row(id, title, &["Herman Melville"]);
    row.highlights = marks.len() as u32;
    let mut book = detail(row);
    book.annotations = marks;
    book
}

/// The library gets `mark` in its first book from another place, for example from a sync.
fn bring(details: &Shared<BookDetail>, mark: Annotation) {
    details.lock().unwrap()[0].annotations.push(mark);
}

/// The ids of the highlights that the page shows, in their order.
fn shown(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) -> Vec<String> {
    view.read_with(vcx, |v, _| {
        let state = &v.state;
        let book = state.notebook.book.expect("the Notebook shows a book");
        let marks = state.book.loaded_annotations(book).unwrap_or_default();
        let search = Some((&state.notebook.search, book));
        let sections = ryn_view::book::highlight_sections(marks, search, &state.notebook);
        let placed = sections.placed.iter().map(|placed| placed.index);
        placed
            .chain(sections.unplaced.iter().copied())
            .map(|index| marks[index].id.clone())
            .collect()
    })
}

#[test]
fn the_notebook_that_opens_shows_what_a_sync_changed_in_its_book() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![book(1, "Moby-Dick", vec![marked("a", "Ishmael")])]);
    let details = fake.details.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    assert_eq!(shown(&view, vcx), ["a"]);

    update(&view, vcx, |v, _, cx| v.go(Screen::Library, cx));
    bring(&details, marked("b", "Queequeg"));
    details.lock().unwrap()[0].annotations[0].note = Some("From the Kobo".into());
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    assert_eq!(shown(&view, vcx), ["a", "b"]);
    let note = view.read_with(vcx, |v, _| {
        v.state
            .book
            .dialog_annotation(0)
            .and_then(|a| a.note.clone())
    });
    assert_eq!(note.as_deref(), Some("From the Kobo"));
}

#[test]
fn a_book_that_does_not_load_shows_no_highlights_of_the_book_before_it() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![
        book(1, "Moby-Dick", vec![marked("a", "The whale")]),
        book(2, "Walden", vec![marked("b", "The pond")]),
    ]);
    let details = fake.details.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    let walden = details.lock().unwrap().pop().expect("the second book");
    update(&view, vcx, |v, _, cx| v.select_notebook_book(BookId(2), cx));

    let (named, listed, error) = view.read_with(vcx, |v, _| {
        let state = &v.state;
        (
            state.notebook.book,
            state.book.highlights_book(),
            state.notices.is_error,
        )
    });
    assert!(error, "the toast says why");
    assert_eq!(named, listed, "the header names the book of the highlights");
    update(&view, vcx, |v, _, cx| v.copy_all_annotations(cx));
    let copied = vcx
        .read_from_clipboard()
        .and_then(|item| item.text())
        .expect("Copy all copies the shown book");
    assert!(copied.contains("Moby-Dick"), "{copied}");

    details.lock().unwrap().push(walden);
    update(&view, vcx, |v, _, cx| v.select_notebook_book(BookId(2), cx));
    assert_eq!(shown(&view, vcx), ["b"]);
}
