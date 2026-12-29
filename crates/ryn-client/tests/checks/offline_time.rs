use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{BookId, Level, LibraryId, ReaderBook, ReadingPosition};
use ryn_client::offline::Queued;
use ryn_core::Core;
use ryn_store::StepClock;

use crate::two_computers::{Computer, NOW, is_connected, small_book};

struct Reading {
    a: Computer,
    b: Computer,
    clock: Arc<StepClock>,
    library: LibraryId,
    book: BookId,
}

impl Reading {
    fn new() -> Reading {
        let clock = StepClock::at(NOW, 1);
        let (a, b) = (Computer::with_clock(&clock), Computer::new());
        let (library, book) = a.library_with(&small_book("The Long Road"));
        b.pair_with(&a, Level::Reading);
        Reading {
            a,
            b,
            clock,
            library,
            book,
        }
    }

    fn keep(&self) {
        self.b
            .client
            .set_available_offline(&self.library, self.book, true)
            .unwrap();
    }

    fn open(&self) -> ReaderBook {
        let opened = self.b.client.open_reader(&self.library, self.book);
        opened.unwrap()
    }

    fn turn(&self, seconds: i64, reader: &ReaderBook, chapter: usize, offset: u32) {
        self.clock.advance(seconds);
        let position = ReadingPosition {
            chapter: reader.chapters[chapter].clone(),
            offset,
        };
        self.b
            .client
            .set_reading_position(&self.library, self.book, &position)
            .unwrap();
    }

    fn close(&self) {
        let closed = self.b.client.close_reader(&self.library, self.book);
        closed.unwrap();
    }

    fn time_read(&self, core: &Core) -> Option<u64> {
        let detail = core.book(&self.library, self.book).unwrap();
        detail.time_spent_seconds
    }

    /// The core of A opens no library after it went away: a new core reads its files.
    fn time_read_on_disk(&self) -> Option<u64> {
        self.time_read(&self.a.another_core())
    }

    fn waiting(&self) -> Vec<Queued> {
        self.b.queue_for(&self.a)
    }
}

#[test]
fn reading_on_in_the_same_reader_after_a_blip_counts() {
    let r = Reading::new();
    let reader = r.open();
    r.turn(0, &reader, 0, 1);
    r.turn(60, &reader, 0, 5);
    let away = r.a.go_away();
    r.turn(0, &reader, 0, 7);
    assert_eq!(r.time_read_on_disk(), Some(60));

    r.clock.advance(30);
    let again = away.come_back();
    assert!(is_connected(&r.b.client));
    for offset in 8..14 {
        r.turn(30, &reader, 0, offset);
    }
    r.clock.advance(10);
    r.close();
    assert_eq!(r.time_read(again.core()), Some(60 + 190));
}

#[test]
fn closing_a_book_read_from_its_copy_sends_the_queue() {
    let r = Reading::new();
    r.keep();
    let away = r.a.go_away();
    let reader = r.open();
    r.turn(0, &reader, 0, 3);
    assert!(!r.waiting().is_empty());
    let _again = away.come_back();
    r.close();
    assert_eq!(r.waiting(), []);
}

#[test]
fn a_reader_that_read_from_its_copy_in_a_blip_goes_back_to_the_server() {
    let r = Reading::new();
    r.keep();
    let reader = r.open();
    let read_chapter = |index| {
        let chapter = r.b.client.reader_chapter(&r.library, r.book, index);
        assert_eq!(chapter.unwrap().path, reader.chapters[index as usize]);
    };
    read_chapter(0);
    r.turn(0, &reader, 0, 1);
    r.turn(60, &reader, 0, 5);
    let away = r.a.go_away();
    read_chapter(1);
    r.turn(0, &reader, 1, 0);
    assert_eq!(r.time_read_on_disk(), Some(60));

    r.clock.advance(30);
    let again = away.come_back();
    assert!(is_connected(&r.b.client));
    read_chapter(1);
    for offset in 1..7 {
        r.turn(30, &reader, 1, offset);
    }
    assert_eq!(r.waiting(), []);
    r.clock.advance(10);
    r.close();
    assert_eq!(r.time_read(again.core()), Some(60 + 190));
}

#[test]
fn a_program_that_reads_the_text_beside_the_reader_ends_no_reading() {
    let r = Reading::new();
    r.keep();
    let reader = r.open();
    let beside = || r.b.client.reader_book(&r.library, r.book).unwrap().chapters;
    r.turn(60, &reader, 0, 1);
    assert_eq!(beside(), reader.chapters);
    r.turn(60, &reader, 0, 5);
    r.turn(60, &reader, 0, 7);
    r.clock.advance(60);
    r.close();
    assert_eq!(r.time_read(r.a.server.core()), Some(4 * 60));

    r.a.server.release();
    assert_eq!(beside(), reader.chapters, "the copy");
    let text = r.b.client.reader_chapter(&r.library, r.book, 0).unwrap();
    assert_eq!(text.path, reader.chapters[0]);
    assert_eq!(r.waiting(), []);
}
