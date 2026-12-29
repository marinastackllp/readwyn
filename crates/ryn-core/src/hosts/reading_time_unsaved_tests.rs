use super::*;

use ryn_reading::reading_time::doors;
use ryn_store::StepClock;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::test_support::{core_with_a_book, time_read};

/// Windows does not move the folder of a library while its reader holds the file of a book open.
fn take_the_log_away(folder: &Path, away: &Path) {
    std::fs::rename(folder.join("log"), away).unwrap();
    std::fs::write(folder.join("log"), "").unwrap();
}

fn put_the_log_back(folder: &Path, away: &Path) {
    std::fs::remove_file(folder.join("log")).unwrap();
    std::fs::rename(away, folder.join("log")).unwrap();
}

struct Reading {
    dir: tempfile::TempDir,
    clock: Arc<StepClock>,
    core: Arc<Core>,
    library: LibraryId,
    book: BookId,
    position: ReadingPosition,
}

impl Reading {
    fn new() -> Reading {
        let clock = StepClock::at(1_800_000_000_000, 0);
        let spec = ryn_fixtures::books::BookSpec::new("Piranesi", "Susanna Clarke");
        let (dir, core, library, book) = core_with_a_book(clock.clone(), &spec);
        let reader = core
            .open_reader_for(&SessionOwner::ThisMac, &library, book, false)
            .unwrap();
        let position = ReadingPosition {
            chapter: reader.chapters[0].clone(),
            offset: 5,
        };
        Reading {
            dir,
            clock,
            core: Arc::new(core),
            library,
            book,
            position,
        }
    }

    fn turn_after(&self, seconds: i64) -> ApiResult<()> {
        self.clock.advance(seconds);
        self.core.set_reading_position_for(
            &SessionOwner::ThisMac,
            &self.library,
            self.book,
            &self.position,
        )
    }

    fn time_read(&self) -> u64 {
        time_read(&self.core, &self.library, self.book)
    }

    fn folders(&self) -> (PathBuf, PathBuf) {
        let folder = self.core.library(&self.library).unwrap().data_folder;
        (folder, self.dir.path().join("away"))
    }

    fn no_time_waits(&self) -> bool {
        doors::unsaved(doors::sessions(&self.core.reading_fields))
            .lock()
            .is_empty()
    }
}

fn a_close_whose_write_fails(first_turn: i64, then: i64) -> Reading {
    let reading = Reading::new();
    reading.turn_after(first_turn).unwrap();
    reading.clock.advance(then);
    let (folder, away) = reading.folders();
    reading.core.stores.lock().remove(&reading.library);
    take_the_log_away(&folder, &away);
    let closed =
        reading
            .core
            .close_reader_for(&SessionOwner::ThisMac, &reading.library, reading.book);
    assert!(closed.is_err(), "the write of the close fails");
    put_the_log_back(&folder, &away);
    assert_eq!(reading.time_read(), 0);
    open_the_reader(&reading.core, &reading.library, reading.book);
    reading
}

#[test]
fn a_failed_write_at_the_close_keeps_the_time_for_the_next_write_of_the_book() {
    let a_page_turn = a_close_whose_write_fails(60, 30);
    a_page_turn.turn_after(10).unwrap();
    assert_eq!(a_page_turn.time_read(), 90, "the next write is a page turn");
    a_page_turn.clock.advance(5);
    close_the_reader(&a_page_turn.core, &a_page_turn.library, a_page_turn.book);
    assert_eq!(a_page_turn.time_read(), 105, "the close after a page turn");
    assert!(a_page_turn.no_time_waits());

    let a_close = a_close_whose_write_fails(20, 20);
    close_the_reader(&a_close.core, &a_close.library, a_close.book);
    assert_eq!(a_close.time_read(), 40, "the next write is a close");
    assert!(a_close.no_time_waits());
}

fn a_close_overtakes_a_page_turn_whose_write_fails(
    then: fn(&Core, &LibraryId, BookId),
    at_the_end: fn(&Core, &LibraryId, BookId),
) {
    let reading = Reading::new();
    reading.turn_after(60).unwrap();
    reading.turn_after(240).unwrap();
    assert_eq!(reading.time_read(), 0, "the 300 s wait in the session");

    let (folder, away) = reading.folders();
    let pauses = &doors::sessions(&reading.core.reading_fields).pauses;
    *pauses.page_turn_writes.lock() = Some(Box::new({
        let (core, library, book) = (reading.core.clone(), reading.library.clone(), reading.book);
        let (folder, away) = (folder.clone(), away.clone());
        move || {
            close_the_reader(&core, &library, book);
            then(&core, &library, book);
            core.stores.lock().remove(&library);
            take_the_log_away(&folder, &away);
        }
    }));
    assert!(
        reading.turn_after(301).is_err(),
        "the write of the page turn fails"
    );
    *pauses.page_turn_writes.lock() = None;
    put_the_log_back(&folder, &away);
    assert_eq!(reading.time_read(), 0);

    at_the_end(&reading.core, &reading.library, reading.book);
    assert_eq!(reading.time_read(), 300);
    assert!(reading.no_time_waits());
}

fn open_the_reader(core: &Core, library: &LibraryId, book: BookId) {
    core.open_reader_for(&SessionOwner::ThisMac, library, book, false)
        .unwrap();
}

fn close_the_reader(core: &Core, library: &LibraryId, book: BookId) {
    core.close_reader_for(&SessionOwner::ThisMac, library, book)
        .unwrap();
}

#[test]
fn a_failed_write_of_a_page_turn_after_the_close_keeps_the_time_for_the_next_close() {
    a_close_overtakes_a_page_turn_whose_write_fails(
        |_, _, _| {},
        |core, library, book| {
            open_the_reader(core, library, book);
            close_the_reader(core, library, book);
        },
    );
}

#[test]
fn a_failed_write_of_a_page_turn_after_a_new_open_keeps_the_time_for_the_next_close() {
    a_close_overtakes_a_page_turn_whose_write_fails(open_the_reader, close_the_reader);
}
