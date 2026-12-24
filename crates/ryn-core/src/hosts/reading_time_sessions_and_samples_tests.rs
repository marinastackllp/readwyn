use super::*;

use std::sync::Arc;

use ryn_api::ReadingStatus;
use ryn_api::calls::*;
use ryn_api::reading_time::{
    DEFAULT_WORDS_PER_MINUTE, book_time_left, comic_time_left, words_per_minute,
};
use ryn_fixtures::books::BookSpec;
use ryn_store::StepClock;

use crate::store_error;

const START: i64 = 1_800_000_000_000;

fn core_with(spec: &BookSpec) -> (tempfile::TempDir, Arc<StepClock>, Core, LibraryId, BookId) {
    let dir = tempfile::tempdir().unwrap();
    let paths = crate::config::Paths::for_home(&dir.path().join("home"));
    let clock = StepClock::at(START, 1);
    let core = Core::new(
        paths,
        crate::Services {
            clock: clock.clone(),
            secrets: Arc::new(crate::MemorySecrets::default()),
            http: Arc::new(ryn_http::FakeHttp::new()),
            metadata_sources: Vec::new(),
            sync_services: Vec::new(),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: Arc::new(ryn_speech::Silent),
        },
    )
    .unwrap();
    core.ensure_a_library().unwrap();
    let library = core.libraries().unwrap()[0].id.clone();
    let file = dir.path().join(format!("{}.epub", spec.title));
    std::fs::write(&file, ryn_fixtures::books::epub(spec)).unwrap();
    let book = core.add_books(&library, &[file]).unwrap().added[0];
    (dir, clock, core, library, book)
}

fn time_read(core: &Core, library: &LibraryId, book: BookId) -> u64 {
    core.book(library, book)
        .unwrap()
        .time_spent_seconds
        .unwrap_or(0)
}

#[test]
fn mut_a_short_session_writes_its_time_only_at_the_close() {
    let (_dir, clock, core, library, book) =
        core_with(&BookSpec::with_chapter_words("Short", &[400]));
    let before = time_read(&core, &library, book);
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
    assert_eq!(time_read(&core, &library, book), before);
    clock.advance(30);
    core.close_reader(&library, book).unwrap();
    assert_eq!(time_read(&core, &library, book), before + 210);
}

#[test]
fn mut_the_reading_speed_counts_the_seconds_of_the_written_sessions() {
    let (_dir, clock, core, library, book) =
        core_with(&BookSpec::with_chapter_words("Speed", &[200, 50]));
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
    let (words, seconds) = core
        .with_store(&library, |store| {
            store.cache().reading_speed().map_err(store_error)
        })
        .unwrap();
    assert!(words > 0, "the session has a sample");
    assert_eq!(seconds, 60);
    let speed = core.as_reading().reading_speed(&library).unwrap();
    assert_eq!(speed, words_per_minute(words, 60));
    assert_ne!(speed, DEFAULT_WORDS_PER_MINUTE);
}

#[test]
fn mut_a_book_marked_read_or_at_its_end_has_no_time_left() {
    let (_dir, _clock, core, library, book) =
        core_with(&BookSpec::with_chapter_words("Left", &[100]));
    let mut detail = core.book(&library, book).unwrap();
    detail.word_count = Some(1000);
    detail.rest_of_book_estimate_seconds = None;
    detail.page_count = Some(10);

    detail.row.status = Some(ReadingStatus::Read);
    detail.row.percent_read = Some(50.0);
    assert_eq!(book_time_left(&detail, 250.0), None);
    assert_eq!(comic_time_left(&detail, 2.0), None);

    detail.row.status = Some(ReadingStatus::CurrentlyReading);
    detail.row.percent_read = Some(100.0);
    assert_eq!(book_time_left(&detail, 250.0), None);
    assert_eq!(comic_time_left(&detail, 2.0), None);

    detail.row.percent_read = Some(50.0);
    assert_eq!(book_time_left(&detail, 250.0), Some(120));
    assert_eq!(comic_time_left(&detail, 2.0), Some(150));
}

#[test]
fn a_book_with_a_count_of_0_words_has_the_time_left_of_the_device_or_none() {
    let (_dir, _clock, core, library, book) =
        core_with(&BookSpec::with_chapter_words("Pictures", &[100]));
    let mut detail = core.book(&library, book).unwrap();
    detail.word_count = Some(0);
    detail.row.percent_read = Some(10.0);
    detail.rest_of_book_estimate_seconds = Some(3600);
    assert_eq!(book_time_left(&detail, 250.0), Some(3600));

    detail.rest_of_book_estimate_seconds = None;
    assert_eq!(book_time_left(&detail, 250.0), None);
}
