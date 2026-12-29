use super::*;

use std::sync::Arc;

use ryn_api::ReadingStatus;
use ryn_api::calls::*;
use ryn_fixtures::books::BookSpec;
use ryn_store::StepClock;

use crate::config::Paths;
use crate::test_support::{add_epub, add_file, core_at, core_with_a_book, time_read};

const START_WORDS_PER_MINUTE: f64 = 250.0;
const START_PAGES_PER_MINUTE: f64 = 2.0;

fn clock() -> Arc<StepClock> {
    StepClock::at(1_800_000_000_000, 1)
}

fn book_of_2000_words() -> BookSpec {
    let mut spec = BookSpec::new("Long", "Mira Okafor");
    spec.chapters = vec![ryn_fixtures::books::paragraphs(20, 100, "word")];
    spec
}

fn end_of(reader: &ReaderBook) -> ReadingPosition {
    let last = reader.chapters.len() - 1;
    ReadingPosition {
        chapter: reader.chapters[last].clone(),
        offset: reader.chapter_lengths[last],
    }
}

fn core_with_a_comic() -> (tempfile::TempDir, Arc<StepClock>, Core, LibraryId, BookId) {
    let dir = tempfile::tempdir().unwrap();
    let clock = clock();
    let core = core_at(Paths::for_home(&dir.path().join("home")), clock.clone());
    let library = core.create_library("Comics").unwrap().id;
    let comic = ryn_fixtures::books::cbz("Night Tram", "Ines Okafor", 10);
    let book = add_file(&core, dir.path(), &library, "Night Tram.cbz", &comic);
    (dir, clock, core, library, book)
}

#[test]
fn mut_a_skim_through_the_book_does_not_move_the_reading_speed() {
    let clock = clock();
    let (_dir, core, library, book) = core_with_a_book(clock.clone(), &book_of_2000_words());
    let reader = core.open_reader(&library, book).unwrap();
    let end = end_of(&reader);
    // 20,000 words a minute. The product with the minutes (about 200) is in the sample range, the
    // speed is not.
    clock.advance(6);
    core.set_reading_position(&library, book, &end).unwrap();
    assert_eq!(
        core.as_reading().reading_speed(&library).unwrap(),
        START_WORDS_PER_MINUTE
    );
    core.close_reader(&library, book).unwrap();
    assert_eq!(time_read(&core, &library, book), 6);
    assert_eq!(
        core.as_reading().reading_speed(&library).unwrap(),
        START_WORDS_PER_MINUTE
    );
}

#[test]
fn mut_reading_at_a_steady_pace_moves_the_reading_speed() {
    let clock = clock();
    let (_dir, core, library, book) = core_with_a_book(clock.clone(), &book_of_2000_words());
    let reader = core.open_reader(&library, book).unwrap();
    let end = end_of(&reader);
    // Under the idle limit, and not a whole number of minutes: the remainder is 30,000 ms.
    clock.advance(270);
    core.set_reading_position(&library, book, &end).unwrap();
    // 2,000 words in 4.5 min, and the start of 2,500 words in 10 min: 4,500 words in 14.5 min.
    let speed = core.as_reading().reading_speed(&library).unwrap();
    assert!((speed - 310.34).abs() < 0.5, "{speed}");
    core.close_reader(&library, book).unwrap();
}

#[test]
fn mut_a_jump_through_a_comic_does_not_move_the_comic_speed() {
    let (_dir, clock, core, library, book) = core_with_a_comic();
    let comic = core.open_comic(&library, book).unwrap();
    assert_eq!(comic.pages.len(), 10);
    clock.advance(1);
    core.set_reading_position(&library, book, &comic.position_of(9))
        .unwrap();
    assert_eq!(
        core.as_reading().comic_speed(&library).unwrap(),
        START_PAGES_PER_MINUTE
    );
    core.close_reader(&library, book).unwrap();
    assert_eq!(
        core.as_reading().comic_speed(&library).unwrap(),
        START_PAGES_PER_MINUTE
    );
}

#[test]
fn mut_the_comic_speed_counts_the_pages_of_the_open_session() {
    let (_dir, clock, core, library, book) = core_with_a_comic();
    let comic = core.open_comic(&library, book).unwrap();
    // 1 page in 20 s, and the start of 20 pages in 10 min: 21 pages in 10 min 20 s.
    let speed = || format!("{:.4}", core.as_reading().comic_speed(&library).unwrap());
    clock.advance(20);
    core.set_reading_position(&library, book, &comic.position_of(1))
        .unwrap();
    assert_eq!(time_read(&core, &library, book), 0);
    assert_eq!(speed(), "2.0323");
    core.close_reader(&library, book).unwrap();
    assert_eq!(speed(), "2.0323");
}

#[test]
fn mut_a_book_stays_open_while_another_reader_has_it() {
    let spec = BookSpec::new("Piranesi", "Susanna Clarke");
    let (_dir, core, library, book) = core_with_a_book(clock(), &spec);
    let mac = SessionOwner::Mac("mac-a".into());
    core.open_reader_for(&mac, &library, book, false).unwrap();
    core.open_reader(&library, book).unwrap();
    core.close_reader(&library, book).unwrap();
    assert!(ryn_reading::reader::doors::reader_has_open(
        core.as_reading(),
        &library,
        book
    ));
    core.close_reader_for(&mac, &library, book).unwrap();
    assert!(!ryn_reading::reader::doors::reader_has_open(
        core.as_reading(),
        &library,
        book
    ));
}

#[test]
fn mut_a_closed_book_is_released_while_another_book_of_the_library_is_open() {
    let first = BookSpec::new("Piranesi", "Susanna Clarke");
    let (dir, core, library, first) = core_with_a_book(clock(), &first);
    let second = BookSpec::new("The Ladies of Grace Adieu", "Susanna Clarke");
    let second = add_epub(&core, dir.path(), &library, &second);
    let mac = SessionOwner::Mac("mac-a".into());
    core.open_reader_for(&mac, &library, second, false).unwrap();
    core.open_reader(&library, first).unwrap();
    assert!(ryn_reading::reader::doors::reader_has_open(
        core.as_reading(),
        &library,
        first
    ));
    core.close_reader(&library, first).unwrap();
    assert!(!ryn_reading::reader::doors::reader_has_open(
        core.as_reading(),
        &library,
        first
    ));
    core.close_reader_for(&mac, &library, second).unwrap();
}

#[test]
fn mut_the_cover_of_a_comic_is_not_a_start_of_reading() {
    let (_dir, clock, core, library, book) = core_with_a_comic();
    let comic = core.open_comic(&library, book).unwrap();
    let before = core.book(&library, book).unwrap().row.status;
    assert!(
        matches!(
            before,
            None | Some(ReadingStatus::ToRead) | Some(ReadingStatus::NextUp)
        ),
        "{before:?}"
    );
    clock.advance(10);
    core.set_reading_position(&library, book, &comic.position_of(0))
        .unwrap();
    assert_eq!(core.book(&library, book).unwrap().row.status, before);
    clock.advance(10);
    core.set_reading_position(&library, book, &comic.position_of(3))
        .unwrap();
    assert_eq!(
        core.book(&library, book).unwrap().row.status,
        Some(ReadingStatus::CurrentlyReading)
    );
    core.close_reader(&library, book).unwrap();
}
