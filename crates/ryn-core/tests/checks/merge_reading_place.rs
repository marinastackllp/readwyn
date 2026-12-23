#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::health::{AddAction, AddChoice, BookMerge};
use ryn_api::reading_place::share_at;
use ryn_api::{BookId, Format, LibraryId, ReadingPosition};
use ryn_fixtures::books::{self, BookSpec};
use support::Env;

fn prose(seed: u64, count: usize) -> Vec<String> {
    const WORDS: [&str; 24] = [
        "river", "lamp", "stone", "quiet", "window", "harbour", "letter", "winter", "garden",
        "violin", "orchard", "silver", "candle", "meadow", "anchor", "thread", "mirror", "lantern",
        "valley", "feather", "copper", "willow", "ember", "compass",
    ];
    let mut state = seed;
    let words: Vec<&str> = (0..count)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            WORDS[(state >> 33) as usize % WORDS.len()]
        })
        .collect();
    words.chunks(100).map(|c| c.join(" ")).collect()
}

fn spec(title: &str, author: &str, seed: u64) -> BookSpec {
    let mut spec = BookSpec::new(title, author);
    spec.chapters = cut(&prose(seed, 6_000), 10);
    spec
}

fn cut(body: &[String], size: usize) -> Vec<Vec<String>> {
    body.chunks(size).map(<[String]>::to_vec).collect()
}

fn read_to(
    env: &Env,
    lib: &LibraryId,
    book: BookId,
    chapter: usize,
    offset: u32,
) -> ReadingPosition {
    let reader = env.core.open_reader(lib, book).unwrap();
    let place = ReadingPosition {
        chapter: reader.chapters[chapter].clone(),
        offset,
    };
    env.core.set_reading_position(lib, book, &place).unwrap();
    env.core.close_reader(lib, book).unwrap();
    place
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

fn opened(env: &Env, lib: &LibraryId, book: BookId) -> (Option<ReadingPosition>, f32) {
    let reader = env.core.open_reader(lib, book).unwrap();
    env.core.close_reader(lib, book).unwrap();
    let percent = reader.position.as_ref().map_or(0.0, |place| {
        let chapter = reader.chapter_index(&place.chapter).unwrap() as u32;
        share_at(&reader.chapter_lengths, chapter, place.offset) * 100.0
    });
    (reader.position, percent)
}

fn added(env: &Env, lib: &LibraryId, name: &str, spec: &BookSpec) -> BookId {
    let path = env.file(name, &books::epub(spec));
    let report = env
        .core
        .add_books(lib, std::slice::from_ref(&path))
        .unwrap();
    if report.review.is_empty() {
        return report.added[0];
    }
    let action = AddAction::NewBook;
    let choice = AddChoice { path, action };
    env.core.add_reviewed(lib, &[choice]).unwrap().added[0]
}

#[test]
fn a_merge_keeps_the_reading_place_of_the_removed_book() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    let kept = added(&env, &lib, "a.epub", &spec("Persuasion", "Jane Austen", 11));
    let other = added(
        &env,
        &lib,
        "b.epub",
        &spec("Persuasion (1818)", "Anne Elliot", 12),
    );

    let reader = env.core.open_reader(&lib, other).unwrap();
    assert!(reader.chapters.len() > 1, "the book has several chapters");
    let place = ReadingPosition {
        chapter: reader.chapters[1].clone(),
        offset: 500,
    };
    env.core.set_reading_position(&lib, other, &place).unwrap();
    env.core.close_reader(&lib, other).unwrap();
    let stored = env.core.open_reader(&lib, other).unwrap().position;
    env.core.close_reader(&lib, other).unwrap();
    assert_eq!(
        stored,
        Some(place.clone()),
        "the place of the other copy is stored"
    );
    let percent = env.core.book(&lib, other).unwrap().row.percent_read;

    env.core
        .merge_duplicates(
            &lib,
            &BookMerge {
                keep: kept,
                others: vec![other],
                files: vec![(Format::Epub, other)],
            },
        )
        .unwrap();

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
    let lib = env.core.create_library("Home").unwrap().id;
    let kept = added(&env, &lib, "a.epub", &spec("Persuasion", "Jane Austen", 11));
    let other = added(
        &env,
        &lib,
        "b.epub",
        &spec("Persuasion (1818)", "Anne Elliot", 12),
    );
    let place = read_to(&env, &lib, other, 3, 500);
    read_to(&env, &lib, kept, 0, 0);

    merge(&env, &lib, kept, other, other);

    assert_eq!(opened(&env, &lib, kept).0, Some(place));
}

#[test]
fn a_look_at_the_first_page_does_not_hide_the_progress_of_the_other_copy() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    let kept = added(&env, &lib, "a.epub", &spec("Persuasion", "Jane Austen", 11));
    let other = added(
        &env,
        &lib,
        "b.epub",
        &spec("Persuasion (1818)", "Anne Elliot", 12),
    );
    read_to(&env, &lib, other, 3, 500);
    read_to(&env, &lib, kept, 0, 0);

    merge(&env, &lib, kept, other, kept);

    let shown = env.core.book(&lib, kept).unwrap().row.percent_read.unwrap();
    let (_, percent) = opened(&env, &lib, kept);
    assert!(
        (percent - shown).abs() <= 1.0,
        "the book shows {shown} % and opens at {percent} %"
    );
}

fn two_cuts(env: &Env, lib: &LibraryId) -> (BookId, BookId) {
    let body = prose(11, 8_000);
    let mut long = BookSpec::new("Persuasion", "Jane Austen");
    long.chapters = cut(&body, 8);
    let mut short = BookSpec::new("Persuasion (1818)", "Anne Elliot");
    short.chapters = cut(&body, 2);
    let kept = added(env, lib, "a.epub", &long);
    let other = added(env, lib, "b.epub", &short);
    (kept, other)
}

#[test]
fn the_place_of_a_replaced_file_is_not_used_in_the_new_file() {
    let env = Env::new();
    let lib = env.core.create_library("Home").unwrap().id;
    let (kept, other) = two_cuts(&env, &lib);
    read_to(&env, &lib, kept, 8, 4_000);

    merge(&env, &lib, kept, other, other);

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
    let lib = env.core.create_library("Home").unwrap().id;
    let (kept, other) = two_cuts(&env, &lib);
    read_to(&env, &lib, kept, 8, 4_000);
    read_to(&env, &lib, other, 4, 100);

    merge(&env, &lib, kept, other, other);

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
    let lib = env.core.create_library("Home").unwrap().id;
    let (kept, other) = two_cuts(&env, &lib);
    let place = read_to(&env, &lib, other, 32, 200);
    read_to(&env, &lib, kept, 8, 200);
    let progress = |book| env.core.book(&lib, book).unwrap().row.percent_read;
    assert_eq!(progress(kept), progress(other), "setup: one progress");

    merge(&env, &lib, kept, other, other);

    assert_eq!(opened(&env, &lib, kept).0, Some(place));
}
