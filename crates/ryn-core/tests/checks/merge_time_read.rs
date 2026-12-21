//! A merge of duplicates gives the kept book the time read of the other book once
//! (`docs/library/health.md`, "Merge", "Time read").

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::health::BookMerge;
use ryn_api::{BookId, LibraryId, ReadingPosition};
use ryn_fixtures::books::{self, BookSpec};
use ryn_store::StepClock;
use support::{Env, START};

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

fn time_read(env: &Env, lib: &LibraryId, book: BookId) -> Option<u64> {
    env.core.book(lib, book).unwrap().time_spent_seconds
}

#[test]
fn a_merge_keeps_the_time_read_of_the_other_book_once() {
    let clock = StepClock::at(START, 1);
    let env = Env::with_clock(clock.clone());
    let lib = env.core.create_library("Home").unwrap().id;
    let kept = added(
        &env,
        &lib,
        "kept.epub",
        &spec("Persuasion", "Jane Austen", 11),
    );
    let other = added(
        &env,
        &lib,
        "other.epub",
        &spec("Northanger Abbey", "Catherine Morland", 12),
    );
    assert_eq!(
        time_read(&env, &lib, kept),
        None,
        "the kept book was never read"
    );

    // The reader reads the other book for 120 seconds in the reader.
    let reader = env.core.open_reader(&lib, other).unwrap();
    clock.advance(60);
    env.core
        .set_reading_position(
            &lib,
            other,
            &ReadingPosition {
                chapter: reader.chapters[0].clone(),
                offset: 400,
            },
        )
        .unwrap();
    clock.advance(60);
    env.core.close_reader(&lib, other).unwrap();
    assert_eq!(time_read(&env, &lib, other), Some(120));

    env.core
        .merge_duplicates(
            &lib,
            &BookMerge {
                keep: kept,
                others: vec![other],
                files: Vec::new(),
            },
        )
        .unwrap();

    assert_eq!(
        time_read(&env, &lib, kept),
        Some(120),
        "bug: the merge copies the total time read of the other book as a \
         `time_spent_recorded` record and then adds each of its `reading_time_recorded` \
         records again, so the kept book shows the time read twice"
    );
}

/// "Dune" of the standard calibre library: 36,000 s of Kobo time read
/// (`kobo_time_spent_reading`), never opened in the Readwyn reader.
const DUNE: BookId = BookId(1);
/// "Emma" of the standard calibre library: no time read.
const EMMA: BookId = BookId(3);
const DUNE_KOBO_SECONDS: u64 = 36_000;

#[test]
fn a_merge_keeps_the_kobo_time_of_the_other_book_when_the_kept_book_was_read_here() {
    let clock = StepClock::at(START, 1);
    let env = Env::with_clock(clock.clone());
    let lib = env.imported();
    assert_eq!(
        time_read(&env, &lib, DUNE),
        Some(DUNE_KOBO_SECONDS),
        "the test needs the Kobo time read of Dune from the import"
    );
    assert_eq!(time_read(&env, &lib, EMMA), None, "Emma was never read");

    // The user reads Emma for two minutes in the Readwyn reader.
    let reader = env.core.open_reader(&lib, EMMA).unwrap();
    clock.advance(60);
    env.core
        .set_reading_position(
            &lib,
            EMMA,
            &ReadingPosition {
                chapter: reader.chapters[0].clone(),
                offset: 40,
            },
        )
        .unwrap();
    clock.advance(60);
    env.core.close_reader(&lib, EMMA).unwrap();
    let reader_seconds = time_read(&env, &lib, EMMA).expect("the reader recorded time read");
    assert!(reader_seconds > 0);

    // Library health: "Merge" keeps Emma and removes Dune.
    env.core
        .merge_duplicates(
            &lib,
            &BookMerge {
                keep: EMMA,
                others: vec![DUNE],
                files: Vec::new(),
            },
        )
        .unwrap();

    // The time read of the device comes over only if the kept book has none. The time
    // read of the device of a book is its time read less its records of time in the
    // reader: Emma has 0 s of device time.
    assert_eq!(
        time_read(&env, &lib, EMMA),
        Some(reader_seconds + DUNE_KOBO_SECONDS),
        "the merge drops the Kobo time read of the removed book, because the kept book has \
         a time read of the reader only"
    );
}
