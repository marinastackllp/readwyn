//! Linux only: `ryn-check` reads the secrets of the system, and on macOS that is the Keychain of
//! the user, not of the home.

#![cfg(target_os = "linux")]

use std::process::Command;
use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{BookId, LibraryId, ReaderBook, ReadingPosition};
use ryn_fixtures::BookSpec;
use ryn_store::StepClock;
use serde_json::Value;

use crate::two_computers::{Computer, NOW};

struct App {
    mac: Computer,
    clock: Arc<StepClock>,
    library: LibraryId,
    book: BookId,
    reader: ReaderBook,
}

impl App {
    fn with_an_open_book() -> App {
        let clock = StepClock::at(NOW, 1);
        let mac = Computer::with_clock(&clock);
        let mut spec = BookSpec::new("Moby-Dick", "Herman Melville");
        spec.chapters = vec![
            vec!["Call me Ishmael. Some years ago I went to sea.".to_owned()],
            vec!["The Carpet-Bag rested on the floor of the inn.".to_owned()],
        ];
        let (library, book) = mac.library_with(&spec);
        let reader = mac.client.open_reader(&library, book).unwrap();
        App {
            mac,
            clock,
            library,
            book,
            reader,
        }
    }

    fn read_a_minute(&self, offset: u32) {
        self.clock.advance(60);
        let position = ReadingPosition {
            chapter: self.reader.chapters[1].clone(),
            offset,
        };
        self.mac
            .client
            .set_reading_position(&self.library, self.book, &position)
            .unwrap();
    }

    fn close(&self) -> Option<u64> {
        self.clock.advance(60);
        self.mac
            .client
            .close_reader(&self.library, self.book)
            .unwrap();
        let detail = self.mac.client.book(&self.library, self.book).unwrap();
        detail.time_spent_seconds
    }

    fn check(&self, args: &[&str]) -> Value {
        let output = Command::new(env!("CARGO_BIN_EXE_ryn-check"))
            .args(args)
            .env("HOME", &self.mac.paths().home)
            .env_remove("XDG_DATA_HOME")
            .env_remove("XDG_CACHE_HOME")
            .env_remove("XDG_CONFIG_HOME")
            .env(
                "DBUS_SESSION_BUS_ADDRESS",
                "unix:path=/nonexistent/readwyn-test-bus",
            )
            .output()
            .unwrap();
        assert!(output.status.success(), "{args:?}: {output:?}");
        let answer: Value = serde_json::from_slice(&output.stdout).unwrap();
        answer["ok"].clone()
    }
}

#[test]
fn the_state_gives_the_place_of_the_open_book_and_its_reading_time_goes_on() {
    let app = App::with_an_open_book();
    app.read_a_minute(4);
    let state = app.check(&["state"]);
    let libraries = state["libraries"].as_array().unwrap();
    let mut books = libraries
        .iter()
        .flat_map(|library| library["books"].as_array().unwrap());
    let position = &books.next().expect("the open book")["position"];
    assert_eq!(position["chapter"], app.reader.chapters[1].as_str());
    assert_eq!(position["offset"], 4);
    assert_eq!(position["chapter_index"], 1);
    app.read_a_minute(8);
    app.read_a_minute(12);
    assert_eq!(app.close(), Some(4 * 60));
}

#[test]
fn a_command_that_marks_a_text_of_the_open_book_ends_no_reading() {
    let id = |app: &App| app.book.0.to_string();
    let app = App::with_an_open_book();
    app.read_a_minute(4);
    let made = app.check(&["highlight", &id(&app)]);
    assert_eq!(made["text"], "Call me Ishmael. Som");
    app.read_a_minute(5);
    let made = app.check(&["highlight-text", &id(&app), "carpet-bag", "blue", "-"]);
    assert_eq!(made["text"], "Carpet-Bag");
    app.read_a_minute(6);
    let made = app.check(&["bookmark", &id(&app), "rested"]);
    assert_eq!(made["position"]["chapter"], app.reader.chapters[1].as_str());
    app.read_a_minute(7);
    let place = app.check(&["position", &id(&app), "floor"]);
    assert_eq!(place["chapter"], app.reader.chapters[1].as_str());
    app.read_a_minute(8);
    assert_eq!(app.close(), Some(6 * 60));
}

#[test]
fn the_command_open_ends_no_reading() {
    let app = App::with_an_open_book();
    app.read_a_minute(4);
    let opened = app.check(&["open", &app.book.0.to_string()]);
    assert_eq!(opened["position"]["offset"], 4);
    app.read_a_minute(8);
    app.read_a_minute(12);
    assert_eq!(app.close(), Some(4 * 60));
}
