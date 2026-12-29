use std::sync::Arc;

use crate::support::{Env, START};
use ryn_api::calls::*;
use ryn_api::{BookId, LibraryId, ReadingPosition, ReadingStatus};
use ryn_fixtures::books::BookSpec;
use ryn_store::StepClock;

const PIRANESI: BookId = BookId(7);

fn env() -> (Env, Arc<StepClock>, LibraryId) {
    let clock = StepClock::at(START, 1);
    let env = Env::with_clock(clock.clone());
    let lib = env.imported_books(&[PIRANESI]);
    (env, clock, lib)
}

fn chapters(env: &Env, lib: &LibraryId) -> Vec<String> {
    let reader = env.core.open_reader(lib, PIRANESI).unwrap();
    env.core.close_reader(lib, PIRANESI).unwrap();
    reader.chapters
}

fn at(chapters: &[String], index: usize, offset: u32) -> ReadingPosition {
    ReadingPosition {
        chapter: chapters[index].clone(),
        offset,
    }
}

fn time_read(env: &Env, lib: &LibraryId) -> u64 {
    env.core
        .book(lib, PIRANESI)
        .unwrap()
        .time_spent_seconds
        .unwrap_or(0)
}

#[test]
fn time_in_the_reader_adds_to_the_time_read() {
    let (env, clock, lib) = env();
    let paths = chapters(&env, &lib);
    let before = time_read(&env, &lib);
    env.core.open_reader(&lib, PIRANESI).unwrap();
    clock.advance(60);
    env.core
        .set_reading_position(&lib, PIRANESI, &at(&paths, 0, 400))
        .unwrap();
    clock.advance(90);
    env.core
        .set_reading_position(&lib, PIRANESI, &at(&paths, 0, 800))
        .unwrap();
    clock.advance(30);
    env.core.close_reader(&lib, PIRANESI).unwrap();
    assert_eq!(time_read(&env, &lib), before + 180);
}

#[test]
fn private_reading_records_no_time() {
    let (env, clock, lib) = env();
    let before = time_read(&env, &lib);
    env.core.open_reader_privately(&lib, PIRANESI).unwrap();
    clock.advance(120);
    env.core.close_reader(&lib, PIRANESI).unwrap();
    assert_eq!(time_read(&env, &lib), before);
}

#[test]
fn a_long_session_is_recorded_while_it_goes_on() {
    let (env, clock, lib) = env();
    let paths = chapters(&env, &lib);
    let before = time_read(&env, &lib);
    env.core.open_reader(&lib, PIRANESI).unwrap();
    for turn in 1..=11 {
        clock.advance(60);
        env.core
            .set_reading_position(&lib, PIRANESI, &at(&paths, 0, turn * 50))
            .unwrap();
    }
    assert!(time_read(&env, &lib) >= before + 600);
    env.core.close_reader(&lib, PIRANESI).unwrap();
    assert_eq!(time_read(&env, &lib), before + 660);
}

/// Chapters of 500, 100, and 900 words of 5 letters.
fn novel(env: &Env, lib: &LibraryId) -> BookId {
    let mut spec = BookSpec::with_chapter_words("A Long Novel", &[500, 100, 900]);
    spec.toc = vec![
        (0, "One".to_owned()),
        (1, "Two".to_owned()),
        (2, "Three".to_owned()),
    ];
    env.add_new_book(lib, "novel.epub", &spec)
}

#[test]
fn the_time_left_follows_the_reading_speed() {
    let clock = StepClock::at(START, 1);
    let env = Env::with_clock(clock.clone());
    let lib = env.core.create_library("Books").unwrap().id;
    let novel = novel(&env, &lib);
    let chapters = env.core.open_reader(&lib, novel).unwrap().chapters;
    let left = |offset| {
        let place = at(&chapters, 0, offset);
        env.core.reading_time_left(&lib, novel, &place).unwrap()
    };
    let start = left(0);
    assert_eq!(start.words_per_minute, 250);
    assert_eq!(
        (start.chapter_seconds, start.book_seconds),
        (Some(120), Some(360))
    );

    clock.advance(120);
    let after_260_words = 260 * 6;
    env.core
        .set_reading_position(&lib, novel, &at(&chapters, 0, after_260_words))
        .unwrap();
    // 10 minutes of the default speed count with the 2 minutes: (2,500 + 260) / 12.
    let now = left(after_260_words);
    assert_eq!(now.words_per_minute, 230);
    assert_eq!(
        now.chapter_seconds,
        Some(63),
        "240 words at 230 words a minute"
    );

    clock.advance(180);
    let after_200_words = at(&chapters, 2, 200 * 6);
    env.core
        .set_reading_position(&lib, novel, &after_200_words)
        .unwrap();
    // The jump reads 240 + 100 + 200 words: (2,500 + 260 + 540) / 15.
    assert_eq!(left(after_260_words).words_per_minute, 220);
    env.core.close_reader(&lib, novel).unwrap();
}

#[test]
fn the_book_screen_gives_the_time_left_from_the_word_count() {
    let env = Env::new();
    let lib = env.core.create_library("Books").unwrap().id;
    let novel = novel(&env, &lib);
    assert_eq!(env.core.count_words(&lib, novel).unwrap().words, 1_500);
    env.core.record_progress(&lib, novel, 25.0).unwrap();
    let time_left = || env.core.book(&lib, novel).unwrap().time_left_seconds;
    assert_eq!(time_left(), Some(270), "1,125 words at 250 words a minute");
    env.core
        .set_status(&lib, novel, Some(ReadingStatus::Read))
        .unwrap();
    assert_eq!(time_left(), None);
}
