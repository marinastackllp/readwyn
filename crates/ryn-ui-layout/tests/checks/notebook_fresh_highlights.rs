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

fn bring(details: &Shared<BookDetail>, mark: Annotation) {
    details.lock().unwrap()[0].annotations.push(mark);
}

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
fn a_search_finds_the_highlights_that_came_after_it() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![book(1, "Moby-Dick", vec![marked("a", "The whale")])]);
    let details = fake.details.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    update(&view, vcx, |v, _, cx| v.set_notebook_query("harpoon", cx));
    assert!(view.read_with(vcx, |v, _| v.state.notebook.no_hits().is_some()));

    update(&view, vcx, |v, _, cx| v.go(Screen::Library, cx));
    bring(&details, marked("b", "A harpoon"));
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    assert_eq!(shown(&view, vcx), ["b"]);
    view.read_with(vcx, |v, _| {
        assert_eq!(v.state.notebook.no_hits(), None);
        assert_eq!(v.state.notebook.book_row_count(), 1);
    });
}

#[test]
fn a_search_finds_the_highlight_that_the_user_made_in_the_reader() {
    let mut cx = TestAppContext::single();
    let mut fake = Fake::new(vec![book(1, "Moby-Dick", vec![marked("a", "The whale")])]);
    let chapter = chapter(PROSE, 10, vec![]);
    fake.reader = Some((reader_book("Moby-Dick", &chapter, 3), chapter));
    let details = fake.details.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    update(&view, vcx, |v, _, cx| v.set_notebook_query("whale", cx));
    assert_eq!(shown(&view, vcx), ["a"]);

    update(&view, vcx, |v, _, cx| v.open_book_at(BookId(1), None, cx));
    settle(vcx);
    assert!(view.read_with(vcx, |v, _| v.reader.is_some()));
    bring(&details, marked("b", "A white whale"));
    update_reader(&view, vcx, |r, _, cx| r.close_book(cx));
    settle(vcx);
    assert_eq!(shown(&view, vcx), ["a", "b"]);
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

#[test]
fn a_repeated_search_that_fails_leaves_the_toast_and_the_hits() {
    let mut cx = TestAppContext::single();
    let marks = vec![marked("a", "The whale"), marked("b", "A white whale")];
    let fake = Fake::new(vec![book(1, "Moby-Dick", marks)]);
    let fails = fake.search_fails.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    update(&view, vcx, |v, _, cx| v.set_notebook_query("whale", cx));
    *fails.lock().unwrap() = true;
    update(&view, vcx, |v, _, cx| v.delete_annotation(0, cx));
    settle(vcx);
    assert_eq!(shown(&view, vcx), ["b"]);
    assert!(!view.read_with(vcx, |v, _| v.state.notices.is_error));
    assert!(vcx.debug_bounds("undo-delete").is_some(), "the Undo shows");
}

fn open_walden_after_a_search(
    walden: Vec<Annotation>,
    query: &str,
    then: fn(&mut Vec<BookDetail>),
) {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![
        book(1, "Moby-Dick", vec![marked("a", "The ocean")]),
        book(2, "Walden", walden),
    ]);
    let details = fake.details.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    vcx.update(|window, _| window.set_a11y_forced(true));
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    update(&view, vcx, |v, _, cx| v.set_notebook_query(query, cx));
    settle(vcx);
    assert!(shows_words(vcx, query), "the field shows the search");

    update(&view, vcx, |v, _, cx| v.go(Screen::Library, cx));
    then(&mut details.lock().unwrap());
    update(&view, vcx, |v, window, cx| {
        v.open_in_notebook(BookId(2), window, cx)
    });
    settle(vcx);
    let book = view.read_with(vcx, |v, _| v.state.notebook.book);
    assert_eq!(book, Some(BookId(2)));
    assert_eq!(shown(&view, vcx), ["b"]);
    assert_eq!(
        view.read_with(vcx, |v, _| v.state.notebook.book_row_count()),
        2,
        "the list shows each book again"
    );
    assert!(!shows_words(vcx, query), "the field is empty");
}

#[test]
fn open_in_notebook_ends_a_search_without_a_hit_in_the_book() {
    open_walden_after_a_search(vec![marked("b", "The pond")], "ocean", |_| {});
}

#[test]
fn open_in_notebook_ends_a_search_whose_last_hit_in_the_book_went() {
    let walden = vec![marked("b", "The pond"), marked("c", "An ocean of ice")];
    open_walden_after_a_search(walden, "ocean", |details| {
        details[1].annotations.pop();
    });
}

#[test]
fn open_in_notebook_ends_a_search_that_now_has_its_first_hit_in_another_book() {
    open_walden_after_a_search(vec![marked("b", "The pond")], "harpoon", |details| {
        details[0].annotations.push(marked("d", "A harpoon"));
    });
}
