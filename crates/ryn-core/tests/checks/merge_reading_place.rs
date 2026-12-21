//! A merge of duplicates keeps the reading place of a removed book, so the kept book
//! opens where the user stopped.

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::health::BookMerge;
use ryn_api::{BookId, Format, LibraryId, ReadingPosition};
use ryn_fixtures::books::{self, BookSpec};
use support::Env;

/// A text of `count` words that does not repeat in runs.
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
    let body = prose(seed, 6_000);
    spec.chapters = body.chunks(10).map(<[String]>::to_vec).collect();
    spec
}

fn added(env: &Env, lib: &LibraryId, name: &str, spec: &BookSpec) -> BookId {
    let path = env.file(name, &books::epub(spec));
    let report = env.core.add_books(lib, &[path]).unwrap();
    assert!(report.review.is_empty(), "{report:?}");
    report.added[0]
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

    // The user reads the other copy up to a place in its second chapter.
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

    // "Merge": keep the copy that was never opened, with the file that the user read.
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
