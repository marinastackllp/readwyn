use crate::support::Env;
use crate::support::copies::paragraphs;
use ryn_api::calls::*;
use ryn_api::reading_place::share_at;
use ryn_api::{BookId, Format, LibraryId, ReadingPosition};

fn opened(env: &Env, lib: &LibraryId, book: BookId) -> (Option<ReadingPosition>, f32) {
    let reader = env.core.open_reader(lib, book).unwrap();
    env.core.close_reader(lib, book).unwrap();
    let percent = reader.position.as_ref().map_or(0.0, |place| {
        let chapter = reader.chapter_index(&place.chapter).unwrap() as u32;
        share_at(&reader.chapter_lengths, chapter, place.offset) * 100.0
    });
    (reader.position, percent)
}

fn two_books(env: &Env) -> (LibraryId, BookId, BookId) {
    let lib = env.home_library();
    let kept = env.added_text(&lib, "Persuasion", &paragraphs("lighthouse", 12), 3);
    let other = env.added_text(
        &lib,
        "Persuasion (1818)",
        &paragraphs("mountain hut", 12),
        3,
    );
    (lib, kept, other)
}

fn two_cuts(env: &Env) -> (LibraryId, BookId, BookId) {
    let lib = env.home_library();
    let text = paragraphs("lighthouse", 80);
    let kept = env.added_text(&lib, "Persuasion", &text, 8);
    let other = env.added_text(&lib, "Persuasion (1818)", &text, 2);
    (lib, kept, other)
}

#[test]
fn a_merge_keeps_the_reading_place_of_the_removed_book() {
    let env = Env::new();
    let (lib, kept, other) = two_books(&env);

    let place = env.read_to(&lib, other, 1, 100);
    let stored = env.core.open_reader(&lib, other).unwrap().position;
    env.core.close_reader(&lib, other).unwrap();
    assert_eq!(
        stored,
        Some(place.clone()),
        "the place of the other copy is stored"
    );
    let percent = env.core.book(&lib, other).unwrap().row.percent_read;

    env.merge(&lib, kept, other, Some((Format::Epub, other)));

    let detail = env.core.book(&lib, kept).unwrap();
    assert_eq!(
        detail.row.percent_read, percent,
        "the progress of the other copy came over"
    );
    let opened = env.core.open_reader(&lib, kept).unwrap();
    env.core.close_reader(&lib, kept).unwrap();
    assert_eq!(
        opened.position,
        Some(place),
        "the merge copies the progress of the removed book but not its \
         `reading_position_set`, so the kept book opens at its start and compaction \
         deletes the place for good"
    );
}

#[test]
fn a_look_at_the_first_page_of_the_kept_book_is_no_reading_place() {
    let env = Env::new();
    let (lib, kept, other) = two_books(&env);
    let place = env.read_to(&lib, other, 3, 100);
    env.read_to(&lib, kept, 0, 0);

    env.merge(&lib, kept, other, Some((Format::Epub, other)));

    assert_eq!(opened(&env, &lib, kept).0, Some(place));
}

#[test]
fn a_look_at_the_first_page_does_not_hide_the_progress_of_the_other_copy() {
    let env = Env::new();
    let (lib, kept, other) = two_books(&env);
    env.read_to(&lib, other, 3, 100);
    env.read_to(&lib, kept, 0, 0);

    env.merge(&lib, kept, other, Some((Format::Epub, kept)));

    let shown = env.core.book(&lib, kept).unwrap().row.percent_read.unwrap();
    let (_, percent) = opened(&env, &lib, kept);
    assert!(
        (percent - shown).abs() <= 1.0,
        "the book shows {shown} % and opens at {percent} %"
    );
}

#[test]
fn the_place_of_a_replaced_file_is_not_used_in_the_new_file() {
    let env = Env::new();
    let (lib, kept, other) = two_cuts(&env);
    env.read_to(&lib, kept, 8, 550);

    env.merge(&lib, kept, other, Some((Format::Epub, other)));

    let shown = env.core.book(&lib, kept).unwrap().row.percent_read.unwrap();
    assert!(shown > 80.0, "setup: the kept book was read to {shown} %");
    let (_, percent) = opened(&env, &lib, kept);
    assert!(
        (percent - shown).abs() <= 1.0,
        "the book shows {shown} % and opens at {percent} %"
    );
}

#[test]
fn the_kept_book_stays_at_its_progress_in_the_file_of_a_copy_that_was_read_less() {
    let env = Env::new();
    let (lib, kept, other) = two_cuts(&env);
    env.read_to(&lib, kept, 8, 550);
    env.read_to(&lib, other, 4, 100);

    env.merge(&lib, kept, other, Some((Format::Epub, other)));

    let shown = env.core.book(&lib, kept).unwrap().row.percent_read.unwrap();
    assert!(shown > 80.0, "the kept book keeps its progress: {shown} %");
    let (_, percent) = opened(&env, &lib, kept);
    assert!(
        (percent - shown).abs() <= 1.0,
        "the book shows {shown} % and opens at {percent} %"
    );
}

#[test]
fn the_kept_book_takes_the_place_of_the_copy_whose_file_it_gets_at_the_same_progress() {
    let env = Env::new();
    let (lib, kept, other) = two_cuts(&env);
    let place = env.read_to(&lib, other, 32, 30);
    env.read_to(&lib, kept, 8, 30);
    let progress = |book| env.core.book(&lib, book).unwrap().row.percent_read;
    assert_eq!(progress(kept), progress(other), "setup: one progress");

    env.merge(&lib, kept, other, Some((Format::Epub, other)));

    assert_eq!(opened(&env, &lib, kept).0, Some(place));
}

#[test]
fn a_merge_keeps_the_picture_of_the_place_and_of_a_bookmark() {
    let env = Env::new();
    let (lib, kept, other) = two_books(&env);
    let at_a_picture = ReadingPosition {
        block: 3,
        ..env.read_to(&lib, other, 1, 100)
    };
    let core = &env.core;
    core.set_reading_position(&lib, other, &at_a_picture)
        .unwrap();
    let mark = core.add_bookmark(&lib, other, &at_a_picture).unwrap();

    env.merge(&lib, kept, other, Some((Format::Epub, other)));

    assert_eq!(opened(&env, &lib, kept).0, Some(at_a_picture));
    let bookmarks = env.core.book(&lib, kept).unwrap().bookmarks;
    assert_eq!(bookmarks, [mark]);
}
