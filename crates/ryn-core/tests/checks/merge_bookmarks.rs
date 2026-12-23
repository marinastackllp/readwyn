//! A merge of duplicates gives the kept book the bookmarks of a removed book at the places
//! of their text, also if the two files name their chapters alike and cut them at other
//! places.

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::health::{AddAction, AddChoice, BookMerge};
use ryn_api::{BookId, Bookmark, Format, LibraryId, Queued, ReadingPosition};
use ryn_core::reading_time::SessionOwner;
use ryn_fixtures::books::{self, BookSpec};
use support::Env;

/// Paragraphs that each have their own text.
fn paragraphs(name: &str, count: usize) -> Vec<String> {
    (1..=count)
        .map(|n| format!("The {name} number {n} stands on the quay, and its lamp burns until {n} boats are home."))
        .collect()
}

/// A book of `text` with `size` paragraphs in each chapter: `text/chapter1.xhtml` and so on.
fn added(env: &Env, lib: &LibraryId, title: &str, text: &[String], size: usize) -> BookId {
    let mut spec = BookSpec::new(title, "Mira Okafor");
    spec.chapters = text.chunks(size).map(<[String]>::to_vec).collect();
    let path = env.file(&format!("{title}.epub"), &books::epub(&spec));
    let report = env
        .core
        .add_books(lib, std::slice::from_ref(&path))
        .unwrap();
    if report.review.is_empty() {
        return report.added[0];
    }
    // A second copy of one text: the user adds it as a book of its own.
    let action = AddAction::NewBook;
    let choice = AddChoice { path, action };
    env.core.add_reviewed(lib, &[choice]).unwrap().added[0]
}

/// Marks the place `offset` of chapter `chapter` of `book`.
fn mark(env: &Env, lib: &LibraryId, book: BookId, chapter: usize, offset: u32) -> Bookmark {
    let reader = env.core.open_reader(lib, book).unwrap();
    let position = ReadingPosition {
        chapter: reader.chapters[chapter].clone(),
        offset,
    };
    let made = env.core.add_bookmark(lib, book, &position).unwrap();
    env.core.close_reader(lib, book).unwrap();
    made
}

fn merge(env: &Env, lib: &LibraryId, keep: BookId, other: BookId, epub_of: BookId) {
    env.core
        .merge_duplicates(
            lib,
            &BookMerge {
                keep,
                others: vec![other],
                files: vec![(Format::Epub, epub_of)],
            },
        )
        .unwrap();
}

/// The text of the file that the reader opens for `book` at the place of its bookmark
/// `id`, as a new bookmark there keeps it. `None` if the bookmark has no page.
fn text_at(env: &Env, lib: &LibraryId, book: BookId, id: &str) -> Option<String> {
    let reader = env.core.open_reader(lib, book).unwrap();
    let kept = reader.bookmarks.iter().find(|b| b.id == id);
    let position = kept.expect("the bookmark is in the list").position.clone();
    let text = reader.chapter_index(&position.chapter).map(|_| {
        let here = env.core.add_bookmark(lib, book, &position).unwrap();
        env.core.remove_bookmark(lib, book, &here.id).unwrap();
        here.text
    });
    env.core.close_reader(lib, book).unwrap();
    text
}

/// `there` is the text of the bookmark `made`. The end of a chapter ends such a text, so one
/// of the two can be the start of the other.
#[track_caller]
fn assert_same_text(there: Option<String>, made: &Bookmark) {
    let there = there.expect("the bookmark has a page");
    assert!(
        there.len() > 100 && made.text.len() > 100,
        "setup: {made:?}"
    );
    assert!(
        there.starts_with(&made.text) || made.text.starts_with(&there),
        "the bookmark of {:?} goes to {there:?}",
        made.text
    );
}

#[test]
fn a_bookmark_of_the_other_copy_goes_to_its_text_in_the_kept_file() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    let text = paragraphs("harbour house", 80);
    let kept = added(&env, &lib, "Harbour", &text, 8);
    let other = added(&env, &lib, "Harbour (1818)", &text, 2);
    let made = mark(&env, &lib, other, 4, 0);

    merge(&env, &lib, kept, other, kept);

    assert_same_text(text_at(&env, &lib, kept, &made.id), &made);
}

#[test]
fn a_bookmark_whose_text_is_not_in_the_kept_file_stays_in_the_list_without_a_page() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    let kept = added(&env, &lib, "Harbour", &paragraphs("harbour house", 20), 4);
    let other = added(&env, &lib, "Mountain", &paragraphs("mountain hut", 20), 4);
    let made = mark(&env, &lib, other, 1, 0);

    merge(&env, &lib, kept, other, kept);

    assert_eq!(text_at(&env, &lib, kept, &made.id), None);
    let bookmarks = env.core.book(&lib, kept).unwrap().bookmarks;
    assert_eq!(bookmarks.len(), 1);
    assert_eq!(
        (
            &bookmarks[0].title,
            &bookmarks[0].text,
            bookmarks[0].created
        ),
        (&made.title, &made.text, made.created),
        "the row of the list stays"
    );
}

/// The kept book gets the file of the other copy: its own bookmarks belong to the file
/// that goes.
#[test]
fn a_bookmark_of_the_kept_book_goes_to_its_text_in_the_new_file() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    let text = paragraphs("harbour house", 80);
    let kept = added(&env, &lib, "Harbour", &text, 8);
    let other = added(&env, &lib, "Harbour (1818)", &text, 2);
    let own = mark(&env, &lib, kept, 4, 0);
    let moved = mark(&env, &lib, other, 4, 30);

    merge(&env, &lib, kept, other, other);

    assert_same_text(text_at(&env, &lib, kept, &own.id), &own);
    assert_eq!(
        env.core
            .book(&lib, kept)
            .unwrap()
            .bookmarks
            .iter()
            .find(|b| b.id == moved.id),
        Some(&moved),
        "the kept book got the file of this bookmark"
    );
}

/// Another computer marked a place of the other copy offline, before the merge.
#[test]
fn a_bookmark_that_comes_after_the_merge_goes_to_its_text_in_the_kept_file() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    let text = paragraphs("harbour house", 80);
    let kept = added(&env, &lib, "Harbour", &text, 8);
    let other = added(&env, &lib, "Harbour (1818)", &text, 2);
    let made = mark(&env, &lib, other, 4, 0);
    env.core.remove_bookmark(&lib, other, &made.id).unwrap();

    merge(&env, &lib, kept, other, kept);
    let queued = Queued::Bookmark {
        library: lib.clone(),
        book: other,
        bookmark: made.clone(),
    };
    env.core
        .send_queued_for(&SessionOwner::Mac("laptop".into()), "1", &queued)
        .unwrap();

    assert_same_text(text_at(&env, &lib, kept, &made.id), &made);
}
