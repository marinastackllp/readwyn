use crate::support::copies::paragraphs;
use crate::support::{Env, START};
use ryn_api::calls::*;
use ryn_api::{BookId, LibraryId, ReadingPosition, SyncDirection};
use ryn_fixtures::kobo::{KoboBook, write_device};
use ryn_store::StepClock;

fn time_read(env: &Env, lib: &LibraryId, book: BookId) -> Option<u64> {
    env.core.book(lib, book).unwrap().time_spent_seconds
}

#[test]
fn a_merge_keeps_the_time_read_of_the_other_book_once() {
    let clock = StepClock::at(START, 1);
    let env = Env::with_clock(clock.clone());
    let lib = env.home_library();
    let kept = env.added_text(&lib, "Persuasion", &paragraphs("lighthouse", 1), 1);
    let other = env.added_text(&lib, "Emma", &paragraphs("mountain hut", 1), 1);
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
                offset: 40,
            },
        )
        .unwrap();
    clock.advance(60);
    env.core.close_reader(&lib, other).unwrap();
    assert_eq!(time_read(&env, &lib, other), Some(120));

    env.merge(&lib, kept, other, None);

    assert_eq!(
        time_read(&env, &lib, kept),
        Some(120),
        "the 120 s of the other book, once"
    );
}

const DUNE: BookId = BookId(1);
const EMMA: BookId = BookId(3);
const DUNE_KOBO_SECONDS: u64 = 36_000;

#[test]
fn a_merge_keeps_the_kobo_time_of_the_other_book_when_the_kept_book_was_read_here() {
    let clock = StepClock::at(START, 1);
    let env = Env::with_clock(clock.clone());
    let lib = env.imported_books(&[DUNE, EMMA]);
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

    env.merge(&lib, EMMA, DUNE, None);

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
    let lib = env.imported_books(&[DUNE, EMMA]);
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

    env.merge(&lib, EMMA, DUNE, None);
    assert_eq!(time_read(&env, &lib, EMMA), Some(40_300));
}
