use crate::common;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use common::{Shared, *};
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

/// If a late answer shows, the test of the notebook fails only in its seventh round.
const ROUNDS: usize = 12;

type Open = fn(&mut LibraryWindow, &mut Context<LibraryWindow>);

fn close_reader(view: &Entity<LibraryWindow>, vcx: &mut VisualTestContext) {
    update_reader(view, vcx, |r, _, cx| r.close_book(cx));
    assert!(view.read_with(vcx, |v, _| v.reader.is_none()));
}

type Files = HashMap<PathBuf, FileOpening>;

/// The first open of a file changes its next answer: each round starts with the first answers.
fn answers(fake: &Fake) -> (Arc<Mutex<Files>>, Files) {
    let files = fake.files.clone();
    let answers = files.lock().unwrap().clone();
    (files, answers)
}

/// The app of the test runs the background calls in a random order, so each round has its own
/// order. `closed` gives what the backend released, and forgets it.
fn assert_the_next_book_stays<T: PartialEq + std::fmt::Debug>(
    fake: Fake,
    first: Open,
    closed: impl Fn() -> Vec<T>,
    released: &[T],
) {
    let mut cx = TestAppContext::single();
    let (files, answers) = answers(&fake);
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), WIDTH, HEIGHT);
    for round in 0..ROUNDS {
        *files.lock().unwrap() = answers.clone();
        update(&view, vcx, |v, _, cx| {
            first(v, cx);
            read(v, NEXT, cx);
        });
        assert!(
            view.read_with(vcx, |v, _| v.comic.is_none()),
            "round {round}"
        );
        let shown = read_reader(&view, vcx, |r| r.model.doc.book.book);
        assert_eq!(shown, NEXT, "round {round}");
        assert_eq!(closed(), released, "round {round}: the backend releases it");
        close_reader(&view, vcx);
        closed();
    }
}

fn taken<T>(list: &Shared<T>) -> impl Fn() -> Vec<T> + use<T> {
    let list = list.clone();
    move || std::mem::take(&mut *list.lock().unwrap())
}

#[test]
fn a_book_that_opens_late_does_not_replace_the_next_book() {
    let fake = two_opens();
    let closed = taken(&fake.closed_books);
    assert_the_next_book_stays(fake, |v, cx| read(v, SLOW, cx), closed, &[SLOW]);
}

#[test]
fn a_book_that_opens_late_from_the_notebook_does_not_replace_the_next_book() {
    let fake = two_opens();
    let closed = taken(&fake.closed_books);
    let from_the_notebook: Open = |v, cx| v.open_book_at(SLOW, None, cx);
    assert_the_next_book_stays(fake, from_the_notebook, closed, &[SLOW]);
}

#[test]
fn a_comic_that_opens_late_does_not_cover_the_next_book() {
    let mut fake = two_opens();
    fake.details.lock().unwrap()[0].row.formats = vec![Format::Cbz];
    fake.comic = Some(one_page_comic());
    let closed = taken(&fake.closed_books);
    assert_the_next_book_stays(fake, |v, cx| read(v, SLOW, cx), closed, &[SLOW]);
}

#[test]
fn a_second_open_of_the_same_book_keeps_the_book_open() {
    let fake = two_opens();
    let closed = taken(&fake.closed_books);
    assert_the_next_book_stays(fake, |v, cx| read(v, NEXT, cx), closed, &[]);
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

fn assert_the_file_shows<T: PartialEq + std::fmt::Debug>(
    fake: Fake,
    file: FileId,
    opens: Open,
    closed: impl Fn() -> Vec<T>,
    released: &[T],
) {
    let mut cx = TestAppContext::single();
    let (files, answers) = answers(&fake);
    let (view, vcx) = open(&mut cx, fake, Appearance::default(), WIDTH, HEIGHT);
    for round in 0..ROUNDS {
        *files.lock().unwrap() = answers.clone();
        update(&view, vcx, |v, _, cx| opens(v, cx));
        let shows = read_reader(&view, vcx, |r| r.shows_file(file));
        assert!(shows, "round {round}");
        assert_eq!(closed(), released, "round {round}: the backend releases it");
        close_reader(&view, vcx);
        closed();
    }
}

#[test]
fn a_file_that_opens_late_does_not_replace_the_next_book() {
    let fake = with_files();
    let closed = taken(&fake.files_closed);
    let open_first: Open = |v, cx| open_file(v, FRANKENSTEIN, cx);
    assert_the_next_book_stays(fake, open_first, closed, &[FILE]);
}

#[test]
fn a_book_that_opens_late_does_not_replace_a_file() {
    let fake = with_files();
    let closed = taken(&fake.closed_books);
    let opens: Open = |v, cx| {
        read(v, SLOW, cx);
        open_file(v, FRANKENSTEIN, cx);
    };
    assert_the_file_shows(fake, FILE, opens, closed, &[SLOW]);
}

#[test]
fn a_file_that_opens_late_does_not_replace_the_next_file() {
    let fake = with_files();
    let closed = taken(&fake.files_closed);
    let opens: Open = |v, cx| {
        open_file(v, FRANKENSTEIN, cx);
        open_file(v, DRACULA, cx);
    };
    assert_the_file_shows(fake, DRACULA_FILE, opens, closed, &[FILE]);
}

#[test]
fn a_second_double_click_on_a_file_that_opens_shows_the_file() {
    let opens: Open = |v, cx| {
        open_file(v, FRANKENSTEIN, cx);
        open_file(v, FRANKENSTEIN, cx);
    };
    assert_the_file_shows(with_files(), FILE, opens, Vec::<FileId>::new, &[]);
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
