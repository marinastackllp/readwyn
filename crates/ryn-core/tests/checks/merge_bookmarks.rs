use crate::support::Env;
use crate::support::copies::paragraphs;
use ryn_api::calls::*;
use ryn_api::{BookId, Bookmark, Format, LibraryId, Queued, ReadingPosition};
use ryn_core::reading_time::SessionOwner;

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
    let lib = env.home_library();
    let text = paragraphs("harbour house", 24);
    let kept = env.added_text(&lib, "Harbour", &text, 4);
    let other = env.added_text(&lib, "Harbour (1818)", &text, 2);
    let made = mark(&env, &lib, other, 4, 0);

    env.merge(&lib, kept, other, Some((Format::Epub, kept)));

    assert_same_text(text_at(&env, &lib, kept, &made.id), &made);
}

#[test]
fn a_bookmark_whose_text_is_not_in_the_kept_file_stays_in_the_list_without_a_page() {
    let env = Env::new();
    let lib = env.home_library();
    let kept = env.added_text(&lib, "Harbour", &paragraphs("harbour house", 20), 4);
    let other = env.added_text(&lib, "Mountain", &paragraphs("mountain hut", 20), 4);
    let made = mark(&env, &lib, other, 1, 0);

    env.merge(&lib, kept, other, Some((Format::Epub, kept)));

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

#[test]
fn a_bookmark_of_the_kept_book_goes_to_its_text_in_the_new_file() {
    let env = Env::new();
    let lib = env.home_library();
    let text = paragraphs("harbour house", 24);
    let kept = env.added_text(&lib, "Harbour", &text, 4);
    let other = env.added_text(&lib, "Harbour (1818)", &text, 2);
    let own = mark(&env, &lib, kept, 4, 0);
    let moved = mark(&env, &lib, other, 4, 30);

    env.merge(&lib, kept, other, Some((Format::Epub, other)));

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

#[test]
fn a_bookmark_that_comes_after_the_merge_goes_to_its_text_in_the_kept_file() {
    let env = Env::new();
    let lib = env.home_library();
    let text = paragraphs("harbour house", 24);
    let kept = env.added_text(&lib, "Harbour", &text, 4);
    let other = env.added_text(&lib, "Harbour (1818)", &text, 2);
    let made = mark(&env, &lib, other, 4, 0);
    env.core.remove_bookmark(&lib, other, &made.id).unwrap();

    env.merge(&lib, kept, other, Some((Format::Epub, kept)));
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
