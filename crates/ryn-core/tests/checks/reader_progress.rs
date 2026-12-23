//! The place where the reader opens an ebook after "Set" in the Details tab or a device
//! sync moved its progress, and the start of a book read to its end.

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{BookId, ReadOutcome, ReaderBook, ReadingPosition, ReadingStatus};
use support::Env;

const PIRANESI: BookId = BookId(7);

/// The whole percent of the book's text before `position`.
fn percent_of(book: &ReaderBook, position: &ReadingPosition) -> u64 {
    let index = book
        .chapters
        .iter()
        .position(|c| *c == position.chapter)
        .expect("the position names a chapter of the book");
    let total: u64 = book.chapter_lengths.iter().map(|l| u64::from(*l)).sum();
    let before: u64 = book.chapter_lengths[..index]
        .iter()
        .map(|l| u64::from(*l))
        .sum::<u64>()
        + u64::from(position.offset.min(book.chapter_lengths[index]));
    before * 100 / total
}

#[test]
fn set_progress_moves_the_place_where_the_reader_opens() {
    let env = Env::new();
    let lib = env.imported();

    // The user reads a little in the reader: the stored place is near the start.
    let book = env.core.open_reader(&lib, PIRANESI).unwrap();
    let early = ReadingPosition {
        chapter: book.chapters[0].clone(),
        offset: 100,
    };
    env.core
        .set_reading_position(&lib, PIRANESI, &early)
        .unwrap();
    env.core.close_reader(&lib, PIRANESI).unwrap();
    let early_percent = percent_of(&book, &early);
    assert!(early_percent < 20, "the test needs an early place");

    // "Set" in the Details tab: 80 %. A Kobo sync records progress the same way.
    env.core.record_progress(&lib, PIRANESI, 80.0).unwrap();
    assert_eq!(
        env.core.book(&lib, PIRANESI).unwrap().row.percent_read,
        Some(80.0)
    );

    // The reader opens the book. "Moves your place without opening the book. The reader
    // opens at the start of that page." (book-progress-note).
    let reopened = env.core.open_reader(&lib, PIRANESI).unwrap();
    let opened_at = reopened
        .position
        .clone()
        .expect("the book has a place to open at");
    let opened_percent = percent_of(&reopened, &opened_at);
    assert!(
        (75..=80).contains(&opened_percent),
        "the reader opens at {opened_percent} % (the old stored place), not at the 80 % \
         that Set in the Details tab gave"
    );

    // The user turns one page from where the reader opened.
    let next = ReadingPosition {
        chapter: opened_at.chapter.clone(),
        offset: opened_at.offset + 1,
    };
    env.core
        .set_reading_position(&lib, PIRANESI, &next)
        .unwrap();
    env.core.close_reader(&lib, PIRANESI).unwrap();
    let percent = env
        .core
        .book(&lib, PIRANESI)
        .unwrap()
        .row
        .percent_read
        .unwrap_or(0.0);
    assert!(
        percent >= 75.0,
        "one page turn after the open replaced the progress of 80 % with {percent} %"
    );
}

#[test]
fn a_book_closed_on_its_first_page_opens_on_its_first_page() {
    let env = Env::new();
    let lib = env.imported();

    // The user reads into the last chapter of the book.
    let book = env.core.open_reader(&lib, PIRANESI).unwrap();
    assert!(
        book.chapters.len() >= 2,
        "the test needs a book of chapters"
    );
    let later = ReadingPosition {
        chapter: book.chapters.last().unwrap().clone(),
        offset: 0,
    };
    env.core
        .set_reading_position(&lib, PIRANESI, &later)
        .unwrap();
    let progress = env.core.book(&lib, PIRANESI).unwrap().row.percent_read;
    assert!(
        progress.is_some_and(|p| p >= 20.0),
        "the test needs progress well into the book, got {progress:?}"
    );

    // The user goes back to the first page of the book and closes the book there.
    let start = ReadingPosition {
        chapter: book.chapters[0].clone(),
        offset: 0,
    };
    env.core
        .set_reading_position(&lib, PIRANESI, &start)
        .unwrap();
    env.core.close_reader(&lib, PIRANESI).unwrap();

    // No device sync and no "Set" came in between: the reader opens where the user
    // stopped.
    let reopened = env.core.open_reader(&lib, PIRANESI).unwrap();
    assert_eq!(
        reopened.position,
        Some(start),
        "the book was closed on its first page, but the reader opens it at the old \
         progress of {progress:?} %"
    );
}

#[test]
fn after_set_a_return_to_the_stored_place_sticks() {
    let env = Env::new();
    let lib = env.imported();

    // The stored place is on the first page; "Set" then gives 80 %.
    let book = env.core.open_reader(&lib, PIRANESI).unwrap();
    let start = ReadingPosition {
        chapter: book.chapters[0].clone(),
        offset: 0,
    };
    env.core
        .set_reading_position(&lib, PIRANESI, &start)
        .unwrap();
    env.core.close_reader(&lib, PIRANESI).unwrap();
    env.core.record_progress(&lib, PIRANESI, 80.0).unwrap();

    // The reader opens at 80 %; the user goes back to the first page and closes the book.
    let reopened = env.core.open_reader(&lib, PIRANESI).unwrap();
    assert_ne!(
        reopened.position,
        Some(start.clone()),
        "Set moves the place"
    );
    env.core
        .set_reading_position(&lib, PIRANESI, &start)
        .unwrap();
    env.core.close_reader(&lib, PIRANESI).unwrap();

    let again = env.core.open_reader(&lib, PIRANESI).unwrap();
    assert_eq!(
        again.position,
        Some(start),
        "the user went back to the first page after Set, but the reader opens at the \
         progress of Set again"
    );
}

#[test]
fn set_of_the_shown_percent_moves_the_place_from_the_start_of_the_book() {
    let env = Env::new();
    let lib = env.imported();
    let book = env.core.open_reader(&lib, PIRANESI).unwrap();
    let turn = |chapter: &String| {
        let position = ReadingPosition {
            chapter: chapter.clone(),
            offset: 0,
        };
        env.core
            .set_reading_position(&lib, PIRANESI, &position)
            .unwrap();
    };
    // The user reads into the last chapter, goes back to the first page, and closes the
    // book there: the page of the book still shows the progress.
    turn(book.chapters.last().unwrap());
    turn(&book.chapters[0]);
    env.core.close_reader(&lib, PIRANESI).unwrap();
    let shown = env.core.book(&lib, PIRANESI).unwrap().row.percent_read;
    let shown = shown.expect("the book has a progress");
    assert!((20.0..100.0).contains(&shown), "{shown}");

    env.core.record_progress(&lib, PIRANESI, shown).unwrap();

    let reopened = env.core.open_reader(&lib, PIRANESI).unwrap();
    let opened_at = reopened.position.clone().expect("a place to open at");
    let opened = percent_of(&reopened, &opened_at);
    assert!(
        opened.abs_diff(shown as u64) <= 1,
        "the reader opens at {opened} %, not at the {shown} % of Set"
    );
}

/// "Read again": a book read to its end opens at its start, also with a stored place near
/// its end.
#[test]
fn a_book_read_to_its_end_opens_at_its_start() {
    let env = Env::new();
    let lib = env.imported();

    // The user reads into the last chapter, then marks the book Read: 100 %.
    let book = env.core.open_reader(&lib, PIRANESI).unwrap();
    let late = ReadingPosition {
        chapter: book.chapters.last().unwrap().clone(),
        offset: 0,
    };
    env.core
        .set_reading_position(&lib, PIRANESI, &late)
        .unwrap();
    env.core.close_reader(&lib, PIRANESI).unwrap();
    env.core
        .set_status(&lib, PIRANESI, Some(ReadingStatus::Read))
        .unwrap();
    assert_eq!(
        env.core.book(&lib, PIRANESI).unwrap().row.percent_read,
        Some(100.0)
    );

    let reopened = env.core.open_reader(&lib, PIRANESI).unwrap();
    assert_eq!(
        reopened.position, None,
        "a book read to its end opens at its start, not at the stored place"
    );
}

/// "Reading" in the status menu of a book read to its end starts the new read at 0 %:
/// the progress goes to 0 %, and the reader opens at the start of the book.
#[test]
fn reading_again_from_the_status_menu_starts_at_zero() {
    let env = Env::new();
    let lib = env.imported();

    let book = env.core.open_reader(&lib, PIRANESI).unwrap();
    let late = ReadingPosition {
        chapter: book.chapters.last().unwrap().clone(),
        offset: 0,
    };
    env.core
        .set_reading_position(&lib, PIRANESI, &late)
        .unwrap();
    env.core.close_reader(&lib, PIRANESI).unwrap();
    env.core
        .set_status(&lib, PIRANESI, Some(ReadingStatus::Read))
        .unwrap();

    env.core
        .set_status(&lib, PIRANESI, Some(ReadingStatus::CurrentlyReading))
        .unwrap();
    let detail = env.core.book(&lib, PIRANESI).unwrap();
    assert_eq!(detail.row.status, Some(ReadingStatus::CurrentlyReading));
    assert_eq!(detail.row.percent_read, Some(0.0));
    assert!(
        detail
            .reads
            .iter()
            .any(|r| r.outcome == ReadOutcome::Finished),
        "the earlier read stays: {:?}",
        detail.reads
    );
    assert!(
        detail
            .reads
            .iter()
            .any(|r| r.outcome == ReadOutcome::InProgress),
        "a new read starts: {:?}",
        detail.reads
    );

    let reopened = env.core.open_reader(&lib, PIRANESI).unwrap();
    if let Some(position) = &reopened.position {
        assert_eq!(
            percent_of(&reopened, position),
            0,
            "the new read starts at the start of the book, not at {position:?}"
        );
    }
}
