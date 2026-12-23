#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{BookId, ReadOutcome, ReadingPosition, ReadingStatus};
use support::Env;

const PIRANESI: BookId = BookId(7);

#[test]
fn the_first_pages_of_a_book_start_a_read() {
    let env = Env::new();
    let lib = env.imported();
    let book = env.core.open_reader(&lib, PIRANESI).unwrap();
    let total: u32 = book.chapter_lengths.iter().sum();
    let before = env.core.book(&lib, PIRANESI).unwrap();
    assert_eq!(before.row.status, Some(ReadingStatus::NextUp));
    assert_eq!(before.row.percent_read, None);

    let offset = (total / 200).clamp(1, book.chapter_lengths[0]);
    assert!(u64::from(offset) * 100 < u64::from(total));
    let position = ReadingPosition {
        chapter: book.chapters[0].clone(),
        offset,
    };
    env.core
        .set_reading_position(&lib, PIRANESI, &position)
        .unwrap();
    env.core.close_reader(&lib, PIRANESI).unwrap();

    let after = env.core.book(&lib, PIRANESI).unwrap();
    assert_eq!(after.row.percent_read, Some(0.0));
    assert!(after.row.last_read.is_some());
    assert_eq!(
        after.row.status,
        Some(ReadingStatus::CurrentlyReading),
        "the reader recorded progress (0 %, a position after the start of the book), so a \
         book that was \"Next up\" must become \"Currently reading\"; it stays {:?}",
        after.row.status
    );
    assert!(
        after
            .reads
            .iter()
            .any(|r| r.outcome == ReadOutcome::InProgress && r.started.is_some()),
        "the read that the reader started must be in the history, with its start date"
    );
}
