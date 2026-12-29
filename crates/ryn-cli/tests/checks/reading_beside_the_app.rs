use std::sync::Arc;

use crate::common::{Home, moby, path};
use ryn_api::calls::*;
use ryn_api::{BookId, LibraryId, ReadingPosition};
use ryn_store::StepClock;

struct App {
    home: Home,
    clock: Arc<StepClock>,
    library: LibraryId,
    book: BookId,
    places: Vec<String>,
    comic: bool,
}

impl App {
    fn home() -> (Home, Arc<StepClock>, LibraryId) {
        let clock = StepClock::at(1_800_000_000_000, 0);
        let home = Home::with_clock(clock.clone());
        let library = home.core.libraries().unwrap()[0].id.clone();
        (home, clock, library)
    }

    fn with_a_book() -> App {
        let (home, clock, library) = App::home();
        let book = BookId(home.add(&moby()));
        let places = home.core.reader_book(&library, book).unwrap().chapters;
        App {
            home,
            clock,
            library,
            book,
            places,
            comic: false,
        }
    }

    fn with_a_comic() -> App {
        let (home, clock, library) = App::home();
        let file = home.dir.path().join("comic.cbz");
        std::fs::write(
            &file,
            ryn_fixtures::books::cbz_sized("Lantern", "A. Writer", 4, 40, 60),
        )
        .unwrap();
        let added = home.run(&["book", "add", path(&file)]).json();
        let book = BookId(added["added"][0].as_u64().unwrap());
        let comic = home.core.open_comic(&library, book).unwrap();
        App {
            home,
            clock,
            library,
            book,
            places: comic.pages.into_iter().map(|page| page.name).collect(),
            comic: true,
        }
    }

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

    fn open(&self) {
        let core = &self.home.core;
        if self.comic {
            core.open_comic(&self.library, self.book).unwrap();
        } else {
            core.open_reader(&self.library, self.book).unwrap();
        }
    }

    fn time_read(&self) -> u64 {
        let detail = self.home.core.book(&self.library, self.book).unwrap();
        detail.time_spent_seconds.unwrap_or(0)
    }

    fn close(&self) {
        self.clock.advance(60);
        self.home
            .core
            .close_reader(&self.library, self.book)
            .unwrap();
    }
}

fn time_read_around(app: &App, args: &[&str]) -> u64 {
    let id = app.book.0.to_string();
    let args: Vec<&str> = args
        .iter()
        .map(|a| if *a == "ID" { id.as_str() } else { a })
        .collect();
    let before = app.time_read();
    app.open();
    app.read_a_minute(1, 1);
    let run = app.home.run(&args);
    assert_eq!(run.code, 0, "{args:?}: {}", run.stderr);
    app.read_a_minute(1, 2);
    app.read_a_minute(1, 3);
    app.close();
    app.time_read() - before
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
    let app = App::with_a_book();
    let wrong: Vec<_> = commands
        .into_iter()
        .map(|args| (args, time_read_around(&app, args)))
        .filter(|(_, time)| *time != 4 * 60)
        .collect();
    assert!(wrong.is_empty(), "not the 240 s read: {wrong:?}");
}

#[test]
fn a_command_that_reads_the_open_comic_leaves_its_reading_time_going() {
    let commands: [&[&str]; 2] = [
        &["comic", "pages", "ID"],
        &["comic", "page", "ID", "3", "--out", "-"],
    ];
    let app = App::with_a_comic();
    let wrong: Vec<_> = commands
        .into_iter()
        .map(|args| (args, time_read_around(&app, args)))
        .filter(|(_, time)| *time != 4 * 60)
        .collect();
    assert!(wrong.is_empty(), "not the 240 s read: {wrong:?}");
}
