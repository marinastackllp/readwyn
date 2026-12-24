#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::health::BookMerge;
use ryn_api::{BookId, LibraryId, ReadingPosition, SyncDirection};
use ryn_fixtures::books::{self, BookSpec};
use ryn_fixtures::kobo::{KoboBook, write_device};
use ryn_store::StepClock;
use support::{Env, START};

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

const DUNE: BookId = BookId(1);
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

    assert_eq!(
        time_read(&env, &lib, EMMA),
        Some(reader_seconds + DUNE_KOBO_SECONDS),
        "the merge drops the Kobo time read of the removed book, because the kept book has \
         a time read of the reader only"
    );
}

#[test]
fn a_merge_adds_the_times_of_two_kobos_and_counts_one_kobo_once() {
    let env = Env::new();
    let lib = env.imported();
    let on_kobo = |path: &str, title: &str, author: &str, seconds: i64| {
        let mut book = KoboBook::new(path, title, author);
        book.read_status = 1;
        book.percent_read = 40;
        book.date_last_read = Some("2026-01-01T10:00:00Z".into());
        book.time_spent_reading = seconds;
        book
    };
    let emma = |seconds| on_kobo("Books/Emma.epub", "Emma", "Jane Austen", seconds);
    let dune = on_kobo("Books/Dune.epub", "Dune", "Frank Herbert", 40_000);
    write_device(&env.kobo(), &[emma(600), dune]);
    env.sync(&lib, SyncDirection::FromDevice);
    std::fs::remove_dir_all(env.kobo()).unwrap();
    write_device(&env.kobo(), &[emma(300)]);
    env.sync(&lib, SyncDirection::FromDevice);
    assert_eq!(time_read(&env, &lib, EMMA), Some(900));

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
    assert_eq!(time_read(&env, &lib, EMMA), Some(40_300));
}
