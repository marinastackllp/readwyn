//! A command of `readwyn-cli` that reads a book which the user has open in the app: the
//! reading session of the app goes on, and each minute before and after the command counts
//! (`docs/reading/time.md`, "Where the time comes from").
//!
//! The core of the home is the core of the app. The server runs each call of a command, which
//! comes through the socket of this computer, on that core as here.

mod common;

use std::sync::Arc;

use common::{Home, moby, path};
use ryn_api::calls::*;
use ryn_api::{BookId, LibraryId, ReadingPosition};
use ryn_store::StepClock;

/// The app, with one book open in its reader. The clock moves only when the test moves it.
struct App {
    home: Home,
    clock: Arc<StepClock>,
    library: LibraryId,
    book: BookId,
    /// The chapters of the book, or the pages of the comic.
    places: Vec<String>,
}

impl App {
    fn home() -> (Home, Arc<StepClock>, LibraryId) {
        let clock = StepClock::at(1_800_000_000_000, 0);
        let home = Home::with_clock(clock.clone());
        let library = home.core.libraries().unwrap()[0].id.clone();
        (home, clock, library)
    }

    fn with_an_open_book() -> App {
        let (home, clock, library) = App::home();
        let book = BookId(home.add(&moby()));
        let places = home.core.open_reader(&library, book).unwrap().chapters;
        App {
            home,
            clock,
            library,
            book,
            places,
        }
    }

    fn with_an_open_comic() -> App {
        let (home, clock, library) = App::home();
        let file = home.dir.path().join("comic.cbz");
        std::fs::write(&file, ryn_fixtures::books::cbz("Lantern", "A. Writer", 12)).unwrap();
        let added = home.run(&["book", "add", path(&file)]).json();
        let book = BookId(added["added"][0].as_u64().unwrap());
        let comic = home.core.open_comic(&library, book).unwrap();
        App {
            home,
            clock,
            library,
            book,
            places: comic.pages.into_iter().map(|page| page.name).collect(),
        }
    }

    /// The user reads a minute, then turns the page to `offset` of the place `index`.
    fn read_a_minute(&self, index: usize, offset: u32) {
        self.clock.advance(60);
        let position = ReadingPosition {
            chapter: self.places[index].clone(),
            offset,
        };
        self.home
            .core
            .set_reading_position(&self.library, self.book, &position)
            .unwrap();
    }

    /// The user reads a minute, and closes the book: the time read of the book.
    fn close(&self) -> Option<u64> {
        self.clock.advance(60);
        self.home
            .core
            .close_reader(&self.library, self.book)
            .unwrap();
        let detail = self.home.core.book(&self.library, self.book).unwrap();
        detail.time_spent_seconds
    }
}

/// The time read of the open book, with the command `args` between two minutes of the
/// reading. "ID" in `args` is the book.
fn time_read_around(app: &App, args: &[&str]) -> Option<u64> {
    let id = app.book.0.to_string();
    let args: Vec<&str> = args
        .iter()
        .map(|a| if *a == "ID" { id.as_str() } else { a })
        .collect();
    app.read_a_minute(1, 1);
    let run = app.home.run(&args);
    assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
    app.read_a_minute(1, 2);
    app.read_a_minute(1, 3);
    app.close()
}

#[test]
fn a_command_that_reads_the_open_book_leaves_its_reading_time_going() {
    let commands: [&[&str]; 7] = [
        &["book", "toc", "ID"],
        &["book", "text", "ID", "--all"],
        &["book", "text", "ID", "--chapter", "1"],
        &["book", "search", "ID", "whale"],
        &["highlight", "add", "ID", "--text", "Ishmael"],
        &["bookmark", "add", "ID", "--text", "Carpet-Bag"],
        &["book", "progress", "ID", "--chapter", "1"],
    ];
    let wrong: Vec<_> = commands
        .into_iter()
        .map(|args| (args, time_read_around(&App::with_an_open_book(), args)))
        .filter(|(_, time)| *time != Some(4 * 60))
        .collect();
    assert!(wrong.is_empty(), "not the 240 s read: {wrong:?}");
}

#[test]
fn a_command_that_reads_the_open_comic_leaves_its_reading_time_going() {
    let commands: [&[&str]; 2] = [
        &["comic", "pages", "ID"],
        &["comic", "page", "ID", "3", "--out", "-"],
    ];
    let wrong: Vec<_> = commands
        .into_iter()
        .map(|args| (args, time_read_around(&App::with_an_open_comic(), args)))
        .filter(|(_, time)| *time != Some(4 * 60))
        .collect();
    assert!(wrong.is_empty(), "not the 240 s read: {wrong:?}");
}
