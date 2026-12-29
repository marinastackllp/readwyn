use crate::common;

use common::Shared;
use common::*;
use gpui::accesskit::Role;
use gpui::{TestAppContext, VisualTestContext};
use ryn_api::*;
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

fn shown(vcx: &mut VisualTestContext) -> Vec<String> {
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    let nodes = tree(vcx);
    let mut rows: Vec<(Option<usize>, String)> = with_role(&nodes, Role::ListItem)
        .into_iter()
        .filter(|(node, _)| {
            node.description()
                .is_some_and(|words| words.starts_with("Yellow highlight"))
        })
        .map(|(node, text)| (node.position_in_set(), text))
        .collect();
    rows.sort();
    rows.into_iter().map(|(_, text)| text).collect()
}

#[test]
fn the_notebook_that_opens_shows_what_a_sync_changed_in_its_book() {
    let mut cx = TestAppContext::single();
    let fake = Fake::new(vec![book(1, "Moby-Dick", vec![marked("a", "Ishmael")])]);
    let details = fake.details.clone();
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), 1280., 800.);
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    assert_eq!(shown(vcx), ["Ishmael"]);

    update(&view, vcx, |v, _, cx| v.go(Screen::Library, cx));
    bring(&details, marked("b", "Queequeg"));
    details.lock().unwrap()[0].annotations[0].note = Some("From the Kobo".into());
    update(&view, vcx, |v, _, cx| v.go(Screen::Notebook, cx));
    assert_eq!(shown(vcx), ["Ishmael", "Queequeg"]);
    assert!(shows_words(vcx, "From the Kobo"), "the note shows");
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
    assert_eq!(shown(vcx), ["A harpoon"]);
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
    assert_eq!(shown(vcx), ["The whale"]);

    update(&view, vcx, |v, _, cx| v.open_book_at(BookId(1), None, cx));
    assert!(view.read_with(vcx, |v, _| v.reader.is_some()));
    bring(&details, marked("b", "A white whale"));
    update_reader(&view, vcx, |r, _, cx| r.close_book(cx));
    assert_eq!(shown(vcx), ["The whale", "A white whale"]);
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
    vcx.update(|window, _| window.set_a11y_forced(true));
    settle(vcx);
    press_button(vcx, "Walden");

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
    press_button(vcx, "Walden");
    assert_eq!(shown(vcx), ["The pond"]);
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
    assert_eq!(shown(vcx), ["A white whale"]);
    assert!(!view.read_with(vcx, |v, _| v.state.notices.is_error));
    let buttons = names_of_role(vcx, Role::Button);
    assert!(
        buttons.iter().any(|b| b.starts_with("Undo")),
        "the Undo shows: {buttons:?}"
    );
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
    assert!(shows_words(vcx, query), "the field shows the search");

    update(&view, vcx, |v, _, cx| v.go(Screen::Library, cx));
    then(&mut details.lock().unwrap());
    update(&view, vcx, |v, window, cx| {
        v.open_in_notebook(BookId(2), window, cx)
    });
    let book = view.read_with(vcx, |v, _| v.state.notebook.book);
    assert_eq!(book, Some(BookId(2)));
    assert_eq!(shown(vcx), ["The pond"]);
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
