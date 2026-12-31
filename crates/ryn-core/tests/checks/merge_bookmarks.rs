use crate::support::Env;
use crate::support::copies::paragraphs;
use ryn_api::calls::*;
use ryn_api::{BookId, Bookmark, Format, LibraryId, Queued, ReadingPosition};
use ryn_core::reading_time::SessionOwner;
use ryn_fixtures::books::{BookSpec, cover_jpeg};
use ryn_fixtures::plain_book;

fn mark(env: &Env, lib: &LibraryId, book: BookId, chapter: usize, offset: u32) -> Bookmark {
    let reader = env.core.open_reader(lib, book).unwrap();
    let position = ReadingPosition::new(reader.chapters[chapter].clone(), offset);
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

fn with_pictures(env: &Env, lib: &LibraryId, title: &str, first: &str, pictures: usize) -> BookId {
    let picture = "<div><img src=\"../images/page.jpg\" alt=\"\"/></div>".repeat(pictures);
    let mut spec = BookSpec::new(title, "Mira Okafor");
    let last = "The hut stands on the hill until the boats are home.";
    spec.chapters = vec![
        vec!["The lamp burns.".into()],
        vec![first.into(), last.into()],
    ];
    spec.blocks = vec![(1, 1, picture.clone()), (1, 2, picture)];
    let plate = cover_jpeg([200, 30, 30], [30, 30, 200]);
    spec.images = vec![("page.jpg".into(), plate)];
    env.add_new_book(lib, &format!("{title}.epub"), &spec)
}

#[test]
fn a_bookmark_at_a_picture_keeps_its_page_if_the_other_file_has_fewer_pictures() {
    let (short, long) = ("The tide.", "The tide comes in at night.");
    let after = |first: &str| first.chars().count() as u32 + 1;
    for file_of_other in [false, true] {
        let env = Env::new();
        let lib = env.home_library();
        let marked = with_pictures(&env, &lib, "Harbour", short, 4);
        let file = with_pictures(&env, &lib, "Harbour (1818)", long, 1);
        let reader = env.core.reader_book(&lib, marked).unwrap();
        let add = |offset, block| {
            let position = ReadingPosition {
                block,
                ..ReadingPosition::new(reader.chapters[1].clone(), offset)
            };
            env.core.add_bookmark(&lib, marked, &position).unwrap()
        };
        let before_text = add(after(short), 3);
        let after_text = add(reader.chapter_lengths[1] - 2, 0);
        assert!(before_text.text.starts_with("The hut"), "{before_text:?}");
        assert_eq!(after_text.text, "", "a precondition");

        let (kept, gone) = match file_of_other {
            true => (marked, file),
            false => (file, marked),
        };
        env.merge(&lib, kept, gone, Some((Format::Epub, file)));

        let bookmarks = env.core.book(&lib, kept).unwrap().bookmarks;
        let place = |made: &Bookmark| {
            let kept = bookmarks.iter().find(|b| b.id == made.id);
            kept.expect("the bookmark is in the list").position.clone()
        };
        assert_eq!(place(&after_text), after_text.position);
        let moved = ReadingPosition {
            offset: after(long),
            ..before_text.position.clone()
        };
        assert_eq!(place(&before_text), moved);
    }
}

/// `name`: of each chapter, before its number. A number gives a chapter of so many pictures.
fn with_plates(name: &str, chapters: &[Result<&str, usize>]) -> Vec<u8> {
    let page = |chapter: &Result<&str, usize>| match chapter {
        Ok(text) => format!("<p>{text}</p>"),
        Err(plates) => "<div><img src=\"plate.jpg\"/></div>".repeat(*plates),
    };
    let pages = chapters.iter().enumerate().map(|(number, chapter)| {
        let page = page(chapter);
        let html = format!("<html><body>{page}</body></html>");
        (format!("{name}{number}.xhtml"), html.into_bytes())
    });
    let plate = cover_jpeg([200, 30, 30], [30, 30, 200]);
    let mut files: Vec<(String, Vec<u8>)> = pages.collect();
    files.push(("plate.jpg".to_owned(), plate));
    plain_book::epub(&files)
}

#[test]
fn a_bookmark_in_a_chapter_of_pictures_goes_to_the_same_chapter_with_another_file_name() {
    let (lamp, hut) = (Ok("The lamp burns."), Ok("The hut stands."));
    let old = [lamp, Err(6), hut];
    let files = [
        (vec![lamp, Err(6), hut], "leaf1.xhtml"),
        (vec![lamp, Err(6), hut, hut], "part1.xhtml"),
        (vec![lamp, hut], "part1.xhtml"),
        (vec![lamp, Err(5), hut], "part1.xhtml"),
        (vec![lamp, Err(6), lamp], "part1.xhtml"),
        (vec![hut, Err(6), hut], "part1.xhtml"),
    ];
    for file_of_other in [false, true] {
        for (new, there) in &files {
            let env = Env::new();
            let lib = env.home_library();
            let marked = env.add_new_file(&lib, "Harbour.epub", &with_plates("part", &old));
            let file = env.add_new_file(&lib, "Leaves.epub", &with_plates("leaf", new));
            let reader = env.core.reader_book(&lib, marked).unwrap();
            let position = ReadingPosition {
                block: 4,
                ..ReadingPosition::new(reader.chapters[1].clone(), 3)
            };
            let made = env.core.add_bookmark(&lib, marked, &position).unwrap();
            assert_eq!(made.text, "", "a precondition");

            let (kept, gone) = match file_of_other {
                true => (marked, file),
                false => (file, marked),
            };
            env.merge(&lib, kept, gone, Some((Format::Epub, file)));

            let bookmarks = env.core.book(&lib, kept).unwrap().bookmarks;
            let moved = ReadingPosition {
                chapter: (*there).to_owned(),
                ..position
            };
            assert_eq!(bookmarks[0].position, moved, "{new:?}");
        }
    }
}
