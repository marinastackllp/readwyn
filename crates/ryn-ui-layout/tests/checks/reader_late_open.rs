use crate::common;

use std::path::PathBuf;

use common::*;
use gpui::{Context, Entity, TestAppContext, VisualTestContext};
use ryn_api::*;
use ryn_ui::LibraryWindow;

const SLOW: BookId = BookId(1);
const NEXT: BookId = BookId(2);
const FILE: FileId = FileId(7);

fn two_opens() -> Fake {
    let mut fake = Fake::new(vec![
        detail(row(SLOW.0, "Middlemarch", &["George Eliot"])),
        detail(row(NEXT.0, "Persuasion", &["Jane Austen"])),
    ]);
    let chapter = chapter(PROSE, 4, Vec::new());
    fake.reader = Some((reader_book("A book", &chapter, 1), chapter));
    fake
}

fn read(view: &mut LibraryWindow, book: BookId, cx: &mut Context<LibraryWindow>) {
    view.select_book(book, cx);
    view.open_reader_as(false, cx);
}

fn read_next_after(
    cx: &mut TestAppContext,
    fake: Fake,
    first: impl FnOnce(&mut LibraryWindow, &mut Context<LibraryWindow>),
) -> (Entity<LibraryWindow>, &mut VisualTestContext) {
    let (view, vcx) = open(cx, fake, Appearance::default(), WIDTH, HEIGHT);
    update(&view, vcx, |v, _, cx| {
        first(v, cx);
        read(v, NEXT, cx);
    });
    assert!(view.read_with(vcx, |v, _| v.comic.is_none()));
    assert_eq!(read_reader(&view, vcx, |r| r.model.doc.book.book), NEXT);
    (view, vcx)
}

type Open = fn(&mut LibraryWindow, &mut Context<LibraryWindow>);

/// Fewer than five orders give no late answer from the notebook.
#[gpui::test(iterations = 5)]
fn a_book_that_opens_late_does_not_replace_the_next_book(
    library: &mut TestAppContext,
    notebook: &mut TestAppContext,
) {
    let ways: [(&str, &mut TestAppContext, Open); 2] = [
        ("from the library", library, |v, cx| read(v, SLOW, cx)),
        ("from the notebook", notebook, |v, cx| {
            v.open_book_at(SLOW, None, cx)
        }),
    ];
    for (way, cx, open_slow) in ways {
        let fake = two_opens();
        let closed = fake.closed_books.clone();
        read_next_after(cx, fake, open_slow);
        assert_eq!(
            *closed.lock().unwrap(),
            [SLOW],
            "{way}: the backend releases it"
        );
    }
}

#[gpui::test(iterations = 8)]
fn a_comic_that_opens_late_does_not_cover_the_next_book(cx: &mut TestAppContext) {
    let mut fake = two_opens();
    fake.details.lock().unwrap()[0].row.formats = vec![Format::Cbz];
    fake.comic = Some(one_page_comic());
    let closed = fake.closed_books.clone();
    read_next_after(cx, fake, |v, cx| read(v, SLOW, cx));
    assert_eq!(*closed.lock().unwrap(), [SLOW], "the backend releases it");
}

#[gpui::test(iterations = 8)]
fn a_second_open_of_the_same_book_keeps_the_book_open(cx: &mut TestAppContext) {
    let fake = two_opens();
    let closed = fake.closed_books.clone();
    read_next_after(cx, fake, |v, cx| read(v, NEXT, cx));
    assert_eq!(*closed.lock().unwrap(), []);
}

const FRANKENSTEIN: &str = "/Downloads/Frankenstein.epub";
const DRACULA: &str = "/Downloads/Dracula.epub";
const DRACULA_FILE: FileId = FileId(8);

fn open_file(view: &mut LibraryWindow, path: &str, cx: &mut Context<LibraryWindow>) {
    view.open_book_files(vec![PathBuf::from(path)], cx);
}

fn with_files() -> Fake {
    let fake = two_opens();
    let (book, _) = fake.reader.clone().unwrap();
    for (id, path) in [(FILE, FRANKENSTEIN), (DRACULA_FILE, DRACULA)] {
        let file = OpenFile {
            id,
            copy: PathBuf::from(format!("/cache/opened-files/{}/book.epub", id.0)),
            content: FileContent::Book(ReaderBook {
                book: BookId(0),
                ..book.clone()
            }),
        };
        let answer = FileOpening::Outside(Box::new(file));
        fake.files.lock().unwrap().insert(path.into(), answer);
    }
    fake
}

fn file_shows_after(
    cx: &mut TestAppContext,
    fake: Fake,
    file: FileId,
    opens: impl FnOnce(&mut LibraryWindow, &mut Context<LibraryWindow>),
) {
    let (view, vcx) = open(cx, fake, Appearance::default(), WIDTH, HEIGHT);
    update(&view, vcx, |v, _, cx| opens(v, cx));
    assert!(read_reader(&view, vcx, |r| r.shows_file(file)));
}

#[gpui::test(iterations = 8)]
fn a_file_that_opens_late_does_not_replace_the_next_book(cx: &mut TestAppContext) {
    let fake = with_files();
    let closed = fake.files_closed.clone();
    read_next_after(cx, fake, |v, cx| open_file(v, FRANKENSTEIN, cx));
    assert_eq!(*closed.lock().unwrap(), [FILE], "the backend releases it");
}

#[gpui::test(iterations = 8)]
fn a_book_that_opens_late_does_not_replace_a_file(cx: &mut TestAppContext) {
    let fake = with_files();
    let closed = fake.closed_books.clone();
    file_shows_after(cx, fake, FILE, |v, cx| {
        read(v, SLOW, cx);
        open_file(v, FRANKENSTEIN, cx);
    });
    assert_eq!(*closed.lock().unwrap(), [SLOW], "the backend releases it");
}

#[gpui::test(iterations = 8)]
fn a_file_that_opens_late_does_not_replace_the_next_file(cx: &mut TestAppContext) {
    let fake = with_files();
    let closed = fake.files_closed.clone();
    file_shows_after(cx, fake, DRACULA_FILE, |v, cx| {
        open_file(v, FRANKENSTEIN, cx);
        open_file(v, DRACULA, cx);
    });
    assert_eq!(*closed.lock().unwrap(), [FILE], "the backend releases it");
}

#[gpui::test(iterations = 8)]
fn a_second_double_click_on_a_file_that_opens_shows_the_file(cx: &mut TestAppContext) {
    file_shows_after(cx, with_files(), FILE, |v, cx| {
        open_file(v, FRANKENSTEIN, cx);
        open_file(v, FRANKENSTEIN, cx);
    });
}

#[test]
fn a_second_double_click_that_answers_first_keeps_the_file_open() {
    let mut cx = TestAppContext::single();
    let fake = with_files();
    let (slow, closed) = (fake.on_library_stats.clone(), fake.files_closed.clone());
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), WIDTH, HEIGHT);
    let others = vcx.executor();
    *slow.lock().unwrap() = Some(Box::new(move || others.run_until_parked()));
    update(&view, vcx, |v, _, cx| {
        open_file(v, FRANKENSTEIN, cx);
        open_file(v, FRANKENSTEIN, cx);
    });
    assert!(read_reader(&view, vcx, |r| r.shows_file(FILE)));
    assert_eq!(*closed.lock().unwrap(), [], "the reader still reads it");
}
