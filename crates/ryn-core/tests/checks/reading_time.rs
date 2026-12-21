//! Reading time through the Backend API: the time read in the reader, the idle limit,
//! private reading, the reading speed, and the time left (`docs/reading/time.md`).

#[path = "../support/mod.rs"]
mod support;

use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{BookId, LibraryId, ReadingPosition, ReadingStatus};
use ryn_store::StepClock;
use support::{Env, START};

const PIRANESI: BookId = BookId(7);

fn env() -> (Env, Arc<StepClock>, LibraryId) {
    let clock = StepClock::at(START, 1);
    let env = Env::with_clock(clock.clone());
    let lib = env.imported();
    (env, clock, lib)
}

fn chapters(env: &Env, lib: &LibraryId) -> (Vec<String>, Vec<String>) {
    let path = env.core.book_file(lib, PIRANESI).unwrap();
    let book = ryn_formats::BookText::open(&path).unwrap();
    let reader = env.core.open_reader(lib, PIRANESI).unwrap();
    env.core.close_reader(lib, PIRANESI).unwrap();
    let texts = reader
        .chapters
        .iter()
        .map(|c| book.chapter(c).map(|t| t.text()).unwrap_or_default())
        .collect();
    (reader.chapters, texts)
}

fn at(chapters: &[String], index: usize, offset: u32) -> ReadingPosition {
    ReadingPosition {
        chapter: chapters[index].clone(),
        offset,
    }
}

fn words(text: &str, from: usize, to: usize) -> u64 {
    let part: String = text.chars().skip(from).take(to - from).collect();
    ryn_formats::count_words(&part)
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
    let (paths, _) = chapters(&env, &lib);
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
fn a_pause_longer_than_the_idle_limit_counts_nothing() {
    let (env, clock, lib) = env();
    let (paths, _) = chapters(&env, &lib);
    let before = time_read(&env, &lib);
    env.core.open_reader(&lib, PIRANESI).unwrap();
    clock.advance(20 * 60);
    env.core
        .set_reading_position(&lib, PIRANESI, &at(&paths, 0, 400))
        .unwrap();
    clock.advance(45);
    env.core.close_reader(&lib, PIRANESI).unwrap();
    assert_eq!(time_read(&env, &lib), before + 45);
}

#[test]
fn private_reading_records_no_time() {
    let (env, clock, lib) = env();
    let before = time_read(&env, &lib);
    env.core.open_reader(&lib, PIRANESI).unwrap();
    clock.advance(120);
    env.core.close_reader(&lib, PIRANESI).unwrap();
    assert_eq!(time_read(&env, &lib), before);
}

#[test]
fn a_long_session_is_recorded_while_it_goes_on() {
    let (env, clock, lib) = env();
    let (paths, _) = chapters(&env, &lib);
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

#[test]
fn the_time_left_follows_the_reading_speed() {
    let (env, clock, lib) = env();
    let (paths, texts) = chapters(&env, &lib);
    let toc = env.core.open_reader(&lib, PIRANESI).unwrap().toc;
    assert!(
        toc.iter().all(|e| e.offset == 0),
        "each entry starts a chapter"
    );
    let left = env
        .core
        .reading_time_left(&lib, PIRANESI, &at(&paths, 0, 0))
        .unwrap();
    // Without a history, the speed is 250 words a minute.
    assert_eq!(left.words_per_minute, 250);
    let chapter = words(&texts[0], 0, texts[0].chars().count());
    assert_eq!(left.chapter_seconds, Some((chapter * 60).div_ceil(250)));
    let book: u64 = texts.iter().map(|t| ryn_formats::count_words(t)).sum();
    assert_eq!(left.book_seconds, Some((book * 60).div_ceil(250)));

    let read = words(&texts[0], 0, 1200);
    clock.advance(120);
    env.core
        .set_reading_position(&lib, PIRANESI, &at(&paths, 0, 1200))
        .unwrap();
    let left = env
        .core
        .reading_time_left(&lib, PIRANESI, &at(&paths, 0, 1200))
        .unwrap();
    let expected = (read as f64 + 250.0 * 10.0) / (2.0 + 10.0);
    assert_eq!(left.words_per_minute, expected.round() as u32);
    env.core.close_reader(&lib, PIRANESI).unwrap();
}

#[test]
fn the_book_screen_gives_the_time_left_from_the_word_count() {
    let (env, _, lib) = env();
    let words = env.core.count_words(&lib, PIRANESI).unwrap().words;
    env.core.record_progress(&lib, PIRANESI, 25.0).unwrap();
    let detail = env.core.book(&lib, PIRANESI).unwrap();
    let rest = words * 75 / 100;
    assert_eq!(detail.time_left_seconds, Some((rest * 60).div_ceil(250)));
    env.core
        .set_status(&lib, PIRANESI, Some(ReadingStatus::Read))
        .unwrap();
    assert_eq!(
        env.core.book(&lib, PIRANESI).unwrap().time_left_seconds,
        None
    );
}
