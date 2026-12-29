use super::*;

use ryn_api::calls::*;
use ryn_fixtures::books::BookSpec;
use ryn_store::StepClock;

use crate::store_error;
use crate::test_support::{core_with_a_book, time_read};

const START: i64 = 1_800_000_000_000;

#[test]
fn mut_a_short_session_writes_its_time_only_at_the_close() {
    let clock = StepClock::at(START, 1);
    let spec = BookSpec::with_chapter_words("Short", &[400]);
    let (_dir, core, library, book) = core_with_a_book(clock.clone(), &spec);
    let reader = core.open_reader(&library, book).unwrap();
    for turn in 1..=3u32 {
        clock.advance(60);
        core.set_reading_position(
            &library,
            book,
            &ReadingPosition {
                chapter: reader.chapters[0].clone(),
                offset: turn * 100,
            },
        )
        .unwrap();
    }
    assert_eq!(time_read(&core, &library, book), 0);
    clock.advance(30);
    core.close_reader(&library, book).unwrap();
    assert_eq!(time_read(&core, &library, book), 210);
}

#[test]
fn mut_the_reading_speed_counts_the_seconds_of_the_written_sessions() {
    let clock = StepClock::at(START, 1);
    let spec = BookSpec::with_chapter_words("Speed", &[200, 50]);
    let (_dir, core, library, book) = core_with_a_book(clock.clone(), &spec);
    let reader = core.open_reader(&library, book).unwrap();
    clock.advance(60);
    core.set_reading_position(
        &library,
        book,
        &ReadingPosition {
            chapter: reader.chapters[1].clone(),
            offset: 0,
        },
    )
    .unwrap();
    core.close_reader(&library, book).unwrap();
    let sample = core
        .with_store(&library, |store| {
            store.cache().reading_speed().map_err(store_error)
        })
        .unwrap();
    assert_eq!(sample, (200, 60), "the words and the seconds of chapter 1");
    // 200 words in 1 min, and the start of 2,500 words in 10 min: 2,700 words in 11 min.
    let speed = core.as_reading().reading_speed(&library).unwrap();
    assert!((speed - 245.4545).abs() < 0.001, "{speed}");
}
