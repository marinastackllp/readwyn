use std::path::PathBuf;
use std::slice::from_ref;
use std::sync::atomic::{AtomicUsize, Ordering};

use ryn_api::calls::*;
use ryn_api::{
    BookId, HighlightChange, LibraryId, NewHighlight, NoteEnd, ReviewAnswer, WaitingNote,
};
use ryn_client::Client;

use crate::other_computer::highlight_with;
use crate::two_computers::{Computer, small_book};

const TYPED: &str = "Read this again";

struct App {
    mac: Computer,
    library: LibraryId,
    book: BookId,
    highlight: String,
}

impl App {
    fn new() -> App {
        let mac = Computer::new();
        let (library, book) = mac.library_with(&small_book("The Long Road"));
        let mut app = App {
            mac,
            library,
            book,
            highlight: String::new(),
        };
        app.go_to_a_new_highlight(0);
        app
    }

    fn go_to_a_new_highlight(&mut self, start: u32) {
        let new = NewHighlight {
            start,
            ..highlight_with(None)
        };
        let made = self
            .mac
            .client
            .create_highlight(&self.library, self.book, &new);
        self.highlight = made.unwrap().id;
    }

    fn start_again(&mut self) {
        self.start_process();
        self.mac.client.store_notes_of_last_run().unwrap();
    }

    fn start_process(&mut self) {
        self.mac.start_again();
        self.mac.client.waiting_notes_come_first().unwrap();
    }

    fn typed(&self) -> WaitingNote {
        WaitingNote {
            computer: ryn_api::Computer::default(),
            library: self.library.clone(),
            book: self.book,
            highlight: Some(self.highlight.clone()),
            text: Some(TYPED.into()),
            replaces: vec![None],
            joined: Vec::new(),
        }
    }

    fn typed_note_over(&self, replaces: &[Option<&str>]) -> WaitingNote {
        let replaces = replaces.iter().map(|note| note.map(str::to_owned));
        WaitingNote {
            replaces: replaces.collect(),
            ..self.typed()
        }
    }

    fn typed_review(&self, text: Option<&str>, replaces: &[Option<&str>]) -> WaitingNote {
        let replaces = replaces.iter().map(|review| review.map(str::to_owned));
        WaitingNote {
            highlight: None,
            text: text.map(str::to_owned),
            replaces: replaces.collect(),
            ..self.typed()
        }
    }

    fn review(&self) -> Option<String> {
        let detail = self.mac.client.book(&self.library, self.book);
        detail.unwrap().review
    }

    fn undecided(&self) -> Vec<WaitingNote> {
        let review = self.review();
        let client = &self.mac.client;
        client.waiting_reviews(&self.library, self.book, review.as_deref())
    }

    fn set_review(&self, review: Option<&str>) {
        let review = review.map(str::to_owned);
        self.mac
            .client
            .set_review(&self.library, self.book, review)
            .unwrap();
    }

    /// The library refuses the store at the quit.
    fn quit_with(&self, note: &WaitingNote) {
        let waiting = [note.clone()];
        self.without_the_library(|client| {
            client.keep_waiting_notes(&waiting, &[]).unwrap();
            assert_eq!(client.store_waiting_notes(&waiting), []);
        });
    }

    fn note(&self) -> Option<String> {
        let detail = self.mac.client.book(&self.library, self.book).unwrap();
        let mut highlights = detail.annotations.into_iter();
        highlights.find(|a| a.id == self.highlight).unwrap().note
    }

    fn note_in_the_reader(&self) -> Option<String> {
        let client = &self.mac.client;
        let chapter = client.reader_chapter(&self.library, self.book, 0);
        let mut highlights = chapter.unwrap().highlights.into_iter();
        highlights.find(|h| h.id == self.highlight).unwrap().note
    }

    fn set_note(&self, over: Option<&str>, note: &str) {
        let change = HighlightChange::note(Some(note.into())).over(over);
        self.mac
            .client
            .update_highlight(&self.library, self.book, &self.highlight, &change)
            .unwrap();
    }

    fn set_note_on_another_computer(&self, over: &str, note: &str) {
        let change = HighlightChange::note(Some(note.into())).over(Some(over));
        let library = self.mac.server.core();
        library
            .update_highlight(&self.library, self.book, &self.highlight, &change)
            .unwrap();
    }

    fn file(&self) -> PathBuf {
        self.mac.paths().app_support.join("waiting-notes.json")
    }

    fn in_the_file(&self) -> Vec<WaitingNote> {
        match std::fs::read(self.file()) {
            Ok(bytes) => serde_json::from_slice(&bytes).unwrap(),
            Err(error) => {
                assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
                Vec::new()
            }
        }
    }

    fn library_folder(&self) -> PathBuf {
        let libraries = self.mac.client.libraries().unwrap();
        let folder = libraries.iter().find(|l| l.id == self.library);
        folder.unwrap().data_folder.clone()
    }

    /// The disk of the library is gone while `run` runs.
    fn without_the_library<T>(&self, run: impl FnOnce(&Client) -> T) -> T {
        let folder = self.library_folder();
        let away = folder.with_extension("away");
        std::fs::rename(&folder, &away).unwrap();
        let result = run(&self.mac.client);
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::rename(&away, &folder).unwrap();
        result
    }

    fn quit_without_the_library(&self) {
        let typed = [self.typed()];
        self.without_the_library(|client| {
            client.keep_waiting_notes(&typed, &[]).unwrap();
            assert_eq!(client.store_waiting_notes(&typed), []);
        });
        assert_eq!(self.in_the_file(), typed);
    }
}

#[test]
fn a_note_that_the_quit_could_not_store_is_in_the_first_page_after_the_next_start() {
    let pages: [fn(&App) -> Option<String>; 2] = [App::note, App::note_in_the_reader];
    let mut app = App::new();
    for (n, page) in (0..).zip(pages) {
        for start_fails in [false, true] {
            app.go_to_a_new_highlight(1 + 2 * n + u32::from(start_fails));
            app.quit_without_the_library();
            if start_fails {
                app.start_process();
                app.without_the_library(|client| client.store_notes_of_last_run().unwrap());
                assert_eq!(app.in_the_file(), [app.typed()]);
            } else {
                app.start_again();
            }
            assert_eq!(page(&app).as_deref(), Some(TYPED));
            assert_eq!(app.in_the_file(), []);
            app.set_note(Some(TYPED), "Later");
            app.start_again();
            assert_eq!(page(&app).as_deref(), Some("Later"));
        }
    }
}

#[test]
fn a_note_of_the_quit_goes_into_the_library_and_not_into_the_file() {
    let mut app = App::new();
    app.set_note(None, "Newer");
    let typed = [app.typed()];
    app.mac.client.keep_waiting_notes(&typed, &[]).unwrap();
    assert_eq!(app.in_the_file(), typed);
    assert_eq!(app.mac.client.store_waiting_notes(&typed), []);
    assert_eq!(app.in_the_file(), []);
    let both = format!("Newer\n\n{TYPED}");
    assert_eq!(app.note(), Some(both.clone()));
    app.start_again();
    assert_eq!(app.note(), Some(both));
}

#[test]
fn a_store_that_the_end_of_the_process_cut_off_does_not_double_the_text() {
    let mut app = App::new();
    app.set_note(None, "Newer");
    let typed = [app.typed()];
    app.mac.client.keep_waiting_notes(&typed, &[]).unwrap();
    app.mac.client.store_waiting_notes(&typed);
    // The library has the note, but the process ended before the file lost it.
    app.mac.client.keep_waiting_notes(&typed, &[]).unwrap();
    app.start_again();
    assert_eq!(app.note(), Some(format!("Newer\n\n{TYPED}")));
    assert_eq!(app.in_the_file(), []);
}

#[test]
fn no_waiting_note_goes_into_a_library_below_a_page_that_is_open() {
    let mut app = App::new();
    assert_eq!(app.note(), None);
    app.mac
        .client
        .keep_waiting_notes(&[app.typed()], &[])
        .unwrap();
    app.mac.client.store_notes_of_last_run().unwrap();
    assert_eq!(app.note(), None);
    assert_eq!(app.note_in_the_reader(), None);
    app.start_again();
    app.mac.client.store_notes_of_last_run().unwrap();
    assert_eq!(app.in_the_file(), []);
    assert_eq!(app.note().as_deref(), Some(TYPED));
}

#[test]
fn an_older_waiting_note_does_not_undo_a_note_that_the_user_saved_after_it() {
    let both = format!("Old\n\n{TYPED}");
    let mut app = App::new();
    let mut start = 0;
    for (text, wanted) in [(None, "Old"), (Some(TYPED), both.as_str())] {
        for (new_between, at_the_quit) in [(false, false), (true, false), (false, true)] {
            start += 1;
            app.go_to_a_new_highlight(start);
            app.start_process();
            app.set_note(None, "Old");
            let older = WaitingNote {
                text: text.map(str::to_owned),
                replaces: vec![Some("Old".into())],
                ..app.typed()
            };
            let waiting = [older.clone()];
            // The library refuses the store at the quit and at the next start, but gives the page.
            app.without_the_library(|client| {
                client.keep_waiting_notes(&waiting, &[]).unwrap();
                assert_eq!(client.store_waiting_notes(&waiting), []);
                client.store_notes_of_last_run().unwrap();
                client.book(&app.library, app.book).unwrap();
            });
            assert_eq!(app.note().as_deref(), Some("Old"));
            assert_eq!(app.in_the_file(), waiting);
            if new_between {
                app.set_note(Some("Old"), "New");
            }
            if at_the_quit {
                let last = [WaitingNote {
                    text: Some("Old".into()),
                    ..older
                }];
                app.mac.client.keep_waiting_notes(&last, &[]).unwrap();
                assert_eq!(app.mac.client.store_waiting_notes(&last), []);
            } else {
                let over = if new_between { "New" } else { "Old" };
                app.set_note(Some(over), "Old");
            }
            app.start_again();
            let way = format!("{text:?}, new: {new_between}, quit: {at_the_quit}");
            assert_eq!(app.note().as_deref(), Some(wanted), "{way}");
            assert_eq!(app.in_the_file(), [], "{way}");
        }
    }
}

#[test]
fn a_stored_note_leaves_the_file_also_if_a_later_note_changed_it_there() {
    let mut app = App::new();
    app.start_process();
    app.set_note(None, "Old");
    let older = WaitingNote {
        replaces: vec![Some("Old".into())],
        ..app.typed()
    };
    let later = WaitingNote {
        text: Some("Old".into()),
        ..older.clone()
    };
    let waiting = [older, later];
    app.mac.client.keep_waiting_notes(&waiting, &[]).unwrap();
    app.mac.client.store_notes_of_last_run().unwrap();
    // Before the first page: that page would give the library the rest of the file.
    assert_eq!(app.in_the_file(), []);
    assert_eq!(app.note(), Some(format!("{TYPED}\n\nOld")));
}

#[test]
fn a_stored_note_that_stays_in_the_file_does_not_come_back_after_a_change() {
    let of_others = "Newer";
    let joined = format!("{of_others}\n\n{TYPED}");
    for (before, by_others, shown) in [
        (None, None, TYPED),
        (Some(of_others), None, joined.as_str()),
        (None, Some(of_others), of_others),
    ] {
        let more = Some(format!("{shown} and more"));
        for (later, page_ends_it) in [(more.clone(), false), (None, false), (more, true)] {
            let way = format!("{before:?}, {by_others:?}, {later:?}, {page_ends_it}");
            let mut app = App::new();
            app.quit_without_the_library();
            if let Some(before) = before {
                app.set_note(None, before);
            }
            let waiting = std::fs::read(app.file()).unwrap();
            app.start_again();
            std::fs::write(app.file(), &waiting).unwrap();
            if let Some(by_others) = by_others {
                app.set_note_on_another_computer(TYPED, by_others);
            }
            assert_eq!(app.note().as_deref(), Some(shown), "{way}");
            assert_eq!(app.in_the_file(), [], "{way}");
            if !page_ends_it {
                std::fs::write(app.file(), &waiting).unwrap();
            }
            let change = HighlightChange::note(later.clone()).over(Some(shown));
            let client = &app.mac.client;
            client
                .update_highlight(&app.library, app.book, &app.highlight, &change)
                .unwrap();
            assert_eq!(app.in_the_file(), [], "{way}");
            app.start_again();
            assert_eq!(app.note(), later, "{way}");
        }
    }
}

/// Linux starts a second process of the app at each start without a file.
#[test]
fn a_text_that_another_window_left_waits_also_if_this_window_stored_the_same_one() {
    let mut app = App::new();
    app.quit_without_the_library();
    app.start_again();
    app.set_note(Some(TYPED), "X");
    let second = app.mac.client_beside_the_server();
    let again = [app.typed_note_over(&[Some("X")])];
    app.without_the_library(|_| {
        second.keep_waiting_notes(&again, &[]).unwrap();
        assert_eq!(second.store_waiting_notes(&again), []);
    });
    drop(second);
    app.set_note(Some("X"), "X2");
    assert_eq!(app.in_the_file().len(), 1);
    app.start_again();
    assert_eq!(app.note(), Some(format!("X2\n\n{TYPED}")));
}

#[test]
fn a_start_that_loses_the_library_keeps_the_text_that_it_did_not_store() {
    let mut app = App::new();
    let note = |text: &str, over: Option<&str>| WaitingNote {
        text: Some(text.into()),
        ..app.typed_note_over(&[over])
    };
    let waiting = [note("A", None), note("B", Some("A")), note("A", Some("B"))];
    app.mac.client.keep_waiting_notes(&waiting, &[]).unwrap();
    let folder = app.library_folder();
    let away = folder.with_extension("away");
    let (from, to) = (folder.clone(), away.clone());
    let stores = AtomicUsize::new(0);
    app.mac.server.watch_calls(move |call| {
        let is_store = format!("{call:?}").contains("Update");
        if is_store && stores.fetch_add(1, Ordering::SeqCst) == 2 {
            std::fs::rename(&from, &to).unwrap();
        }
    });
    let client = app.mac.client_beside_the_server();
    client.store_notes_of_last_run().unwrap();
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::rename(&away, &folder).unwrap();
    let waits = app.in_the_file();
    let texts: Vec<_> = waits.iter().map(|note| note.text.as_deref()).collect();
    assert_eq!(texts, [Some("A")]);
    app.start_again();
    assert_eq!(app.note().as_deref(), Some("B\n\nA"));
}

#[test]
fn a_save_ends_no_waiting_note_that_is_newer_or_that_the_library_did_not_have() {
    let mut app = App::new();
    let note = |text: &str, replaces: &[Option<&str>]| WaitingNote {
        text: Some(text.into()),
        ..app.typed_note_over(replaces)
    };
    let (first, last) = (note("B", &[None, Some("A")]), note("A", &[None]));
    let waiting = [first.clone(), last.clone()];
    app.mac.client.keep_waiting_notes(&waiting, &[]).unwrap();
    app.start_process();
    let change = first.change();
    let (library, id) = (&app.library, &app.highlight);
    let client = &app.mac.client;
    client
        .update_highlight(library, app.book, id, &change)
        .unwrap();
    assert!(app.in_the_file().iter().any(|kept| kept.has_text_of(&last)));
    app.start_again();
    assert_eq!(app.note().as_deref(), Some("B\n\nA"));

    let mut app = App::new();
    app.quit_without_the_library();
    app.start_process();
    app.without_the_library(|client| client.store_notes_of_last_run().unwrap());
    app.set_note(None, "Later");
    assert_eq!(app.in_the_file().len(), 1, "the library never had it");
    app.start_again();
    assert_eq!(app.note(), Some(format!("Later\n\n{TYPED}")));
}

#[test]
fn a_note_that_no_place_takes_comes_back() {
    let app = App::new();
    std::fs::create_dir(app.file()).unwrap();
    let typed = [app.typed()];
    app.without_the_library(|client| {
        assert!(client.keep_waiting_notes(&typed, &[]).is_err());
        assert_eq!(client.store_waiting_notes(&typed), typed);
    });
    assert_eq!(app.mac.client.store_waiting_notes(&typed), []);
    assert_eq!(app.note().as_deref(), Some(TYPED));
}

#[test]
fn a_check_of_a_quit_that_asks_the_library_writes_nothing_to_the_disk() {
    let app = App::new();
    let typed = [app.typed()];
    app.without_the_library(|client| {
        assert_eq!(client.store_notes_in_libraries(&typed), [NoteEnd::Left]);
    });
    assert!(!app.file().exists());
    let ends = app.mac.client.store_notes_in_libraries(&typed);
    assert_eq!(ends, [NoteEnd::InLibrary]);
    assert_eq!(app.note().as_deref(), Some(TYPED));
}

#[test]
fn a_removal_after_the_next_start_keeps_the_same_words_of_another_computer() {
    let left = format!("Newer\n\n{TYPED}");
    let later = format!("{left}\n\nLater");
    for (stored, wanted) in [(&left, "Newer"), (&later, &later)] {
        let mut app = App::new();
        let removal = WaitingNote {
            text: None,
            joined: vec![(left.clone(), Some("Newer".into()))],
            ..app.typed()
        };
        app.set_note(None, stored);
        app.quit_with(&removal);
        app.start_again();
        assert_eq!(app.note().as_deref(), Some(wanted), "{stored:?}");
        assert_eq!(app.in_the_file(), []);
    }
}

#[test]
fn a_note_of_a_highlight_that_is_gone_goes_on_waiting() {
    let mut app = App::new();
    let typed = [app.typed()];
    let (library, id) = (app.library.clone(), app.highlight.clone());
    app.mac
        .client
        .delete_highlight(&library, app.book, &id)
        .unwrap();
    assert_eq!(app.mac.client.store_waiting_notes(&typed), []);
    app.start_again();
    app.mac.client.book(&library, app.book).unwrap();
    assert_eq!(app.in_the_file(), typed);
}

#[test]
fn a_file_of_waiting_notes_that_does_not_parse_stays_beside_the_new_one() {
    let app = App::new();
    let damaged = br#"[{"text":"typed""#;
    std::fs::write(app.file(), damaged).unwrap();
    app.mac.client.store_notes_of_last_run().unwrap();
    assert_eq!(app.note(), None);
    assert_eq!(std::fs::read(app.file()).unwrap(), damaged);
    app.mac
        .client
        .keep_waiting_notes(&[app.typed()], &[])
        .unwrap();
    assert_eq!(app.in_the_file(), [app.typed()]);
    let aside = std::fs::read_dir(&app.mac.paths().app_support)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| {
            path.to_string_lossy()
                .contains("waiting-notes.json.damaged")
        });
    assert_eq!(std::fs::read(aside.unwrap()).unwrap(), damaged);
}

#[test]
fn a_review_that_the_quit_could_not_store_is_in_the_first_page_after_the_next_start() {
    let mut app = App::new();
    for (before, typed) in [
        (None, Some(TYPED)),
        (Some("Old"), Some(TYPED)),
        (Some("Old"), None),
    ] {
        for start_fails in [false, true] {
            app.set_review(before);
            app.quit_with(&app.typed_review(typed, &[before]));
            assert_eq!(app.in_the_file().len(), 1);
            if start_fails {
                app.start_process();
                app.without_the_library(|client| client.store_notes_of_last_run().unwrap());
                assert_eq!(app.in_the_file().len(), 1);
            } else {
                app.start_again();
            }
            assert_eq!(app.review().as_deref(), typed, "{before:?}");
            assert_eq!(app.in_the_file(), []);
            app.set_review(before);
            app.start_again();
            assert_eq!(app.review().as_deref(), before);
        }
    }
}

#[test]
fn a_waiting_review_and_a_waiting_note_of_one_book_are_both_stored() {
    let mut app = App::new();
    app.set_review(None);
    app.quit_with(&app.typed());
    app.quit_with(&app.typed_review(Some("A calm book."), &[None]));
    assert_eq!(app.in_the_file().len(), 2);
    app.start_again();
    assert_eq!(app.note().as_deref(), Some(TYPED));
    assert_eq!(app.review().as_deref(), Some("A calm book."));
    assert_eq!(app.in_the_file(), []);
}

#[test]
fn a_waiting_review_replaces_no_review_that_the_user_did_not_replace_and_stays_in_the_file() {
    let mut app = App::new();
    let typed = [app.typed_review(Some(TYPED), &[None])];
    app.set_review(Some("From another computer"));
    app.mac.client.keep_waiting_notes(&typed, &[]).unwrap();
    for _ in 0..2 {
        app.start_again();
        assert_eq!(app.review().as_deref(), Some("From another computer"));
        assert_eq!(app.in_the_file(), typed);
    }
}

#[test]
fn a_stored_review_that_stays_in_the_file_does_not_come_back_after_a_change() {
    let more = Some("Read this again and more");
    let saves: [fn(&App, Option<&str>); 2] = [App::set_review, |app, later| {
        let change = app.typed_review(later, &[Some(TYPED)]).review_change();
        let answer = (app.mac.client).change_review(&app.library, app.book, &change);
        assert_eq!(answer, Ok(ReviewAnswer::Stored));
    }];
    for (n, save) in saves.into_iter().enumerate() {
        for (later, page_ends_it) in [(more, false), (None, false), (more, true)] {
            let way = format!("{n}, {later:?}, {page_ends_it}");
            let mut app = App::new();
            app.set_review(Some("Old"));
            app.quit_with(&app.typed_review(Some(TYPED), &[Some("Old")]));
            let waiting = std::fs::read(app.file()).unwrap();
            app.start_again();
            std::fs::write(app.file(), &waiting).unwrap();
            assert_eq!(app.undecided(), [], "{way}");
            assert_eq!(app.in_the_file(), [], "{way}");
            if !page_ends_it {
                std::fs::write(app.file(), &waiting).unwrap();
            }
            save(&app, later);
            assert_eq!(app.in_the_file(), [], "{way}");
            app.start_again();
            assert_eq!(app.review().as_deref(), later, "{way}");
            assert_eq!(app.undecided(), [], "{way}");
        }
    }
}

#[test]
fn a_stored_review_that_stays_in_the_file_does_not_wait_if_another_computer_changes_the_review() {
    let mut app = App::new();
    app.set_review(Some("Old"));
    app.quit_with(&app.typed_review(Some(TYPED), &[Some("Old")]));
    let waiting = std::fs::read(app.file()).unwrap();
    app.start_again();
    assert_eq!(app.review().as_deref(), Some(TYPED));
    std::fs::write(app.file(), &waiting).unwrap();
    for by_others in ["Old", "New"] {
        let library = app.mac.server.core();
        let review = Some(by_others.to_owned());
        library.set_review(&app.library, app.book, review).unwrap();
        assert_eq!(app.undecided(), [], "{by_others}");
    }
}

#[test]
fn a_quit_puts_no_typed_review_over_another_one_and_each_page_gives_it() {
    let mut app = App::new();
    app.set_review(Some("New"));
    let typed = [app.typed_review(Some(TYPED), &[None])];
    let client = &app.mac.client;
    client.keep_waiting_notes(&typed, &[]).unwrap();
    assert_eq!(app.undecided(), [], "the field of the text is open");
    assert_eq!(client.store_waiting_notes(&typed), []);
    assert_eq!(app.undecided(), typed, "the window is closed");
    let other = client.create_library("Other").unwrap().id;
    assert_eq!(client.waiting_reviews(&other, app.book, Some("New")), []);
    for _ in 0..2 {
        app.start_again();
        assert_eq!(app.review().as_deref(), Some("New"));
        assert_eq!(app.undecided(), typed);
    }
    app.set_review(Some(TYPED));
    assert_eq!(app.undecided(), []);
    app.mac.client.keep_waiting_notes(&[], &typed).unwrap();
    assert_eq!(app.in_the_file(), []);
}

#[test]
fn a_review_that_the_library_did_not_take_yet_is_the_last_one_of_the_page() {
    let mut app = App::new();
    app.start_process();
    app.set_review(Some("Old"));
    assert_eq!(app.undecided(), []);
    let older = app.typed_review(Some("one"), &[Some("Old")]);
    let replaced = app.typed_review(Some("two"), &[Some("Old")]);
    let newest = app.typed_review(Some(TYPED), &[Some("Old"), Some("two")]);
    let waiting = [older, replaced, newest];
    app.without_the_library(|client| {
        client.keep_waiting_notes(&waiting, &[]).unwrap();
        client.store_notes_of_last_run().unwrap();
        client.book(&app.library, app.book).unwrap();
    });
    let client = &app.mac.client;
    // A window closed: no field shows the texts now.
    assert_eq!(client.store_waiting_notes(&[]), []);
    assert_eq!(app.undecided(), waiting);
    app.set_review(Some(TYPED));
    let is_newest = |note: &WaitingNote| note.text.as_deref() == Some(TYPED);
    assert!(!app.undecided().iter().any(is_newest), "the library has it");
}

#[test]
fn a_typed_review_shows_also_if_the_library_was_away_at_the_quit_and_at_the_start() {
    let mut app = App::new();
    app.set_review(None);
    let typed = app.typed_review(Some(TYPED), &[None, Some(TYPED)]);
    app.quit_with(&typed);
    app.start_process();
    app.without_the_library(|client| {
        client.store_notes_of_last_run().unwrap();
    });
    app.set_review(Some("New"));
    assert_eq!(app.undecided().len(), 1);
    assert_eq!(app.undecided()[0].text, typed.text);
    app.start_again();
    assert_eq!(app.undecided().len(), 1);
}

#[test]
fn a_decision_at_the_quit_takes_the_reviews_that_the_user_saw_out_of_the_file() {
    for choice in [Some("Mine"), Some("New"), None] {
        for library_is_away in [false, true] {
            for is_killed in [false, true] {
                let way = format!("{choice:?}, away: {library_is_away}, killed: {is_killed}");
                let mut app = App::new();
                app.set_review(Some("New"));
                let seen = ["one", "two"].map(|text| app.typed_review(Some(text), &[None]));
                app.mac.client.keep_waiting_notes(&seen, &[]).unwrap();
                app.start_again();
                assert_eq!(app.undecided(), seen, "{way}");
                let over = [Some("New"), Some("one"), Some("two")];
                let decision = app.typed_review(choice, &over);
                if is_killed {
                    let client = &app.mac.client;
                    client.keep_waiting_notes(&[decision], &[]).unwrap();
                } else if library_is_away {
                    app.quit_with(&decision);
                } else {
                    let client = &app.mac.client;
                    assert_eq!(client.store_waiting_notes(&[decision]), []);
                }
                app.start_again();
                assert_eq!(app.review().as_deref(), choice, "{way}");
                assert_eq!(app.in_the_file(), [], "{way}");
            }
        }
    }
}

#[test]
fn a_decision_that_meets_a_third_review_waits_alone() {
    let mut app = App::new();
    app.set_review(Some("New"));
    app.quit_with(&app.typed_review(Some("one"), &[None]));
    app.quit_with(&app.typed_review(Some("Mine"), &[Some("New"), Some("one")]));
    app.set_review(Some("Newest"));
    app.start_again();
    assert_eq!(app.review().as_deref(), Some("Newest"));
    let texts: Vec<_> = app.undecided().into_iter().map(|note| note.text).collect();
    assert_eq!(texts, [Some("Mine".to_owned())]);
}

#[test]
fn an_older_waiting_review_does_not_undo_a_review_that_the_user_saved_after_it() {
    for new_between in [false, true] {
        let mut app = App::new();
        app.start_process();
        app.set_review(Some("Old"));
        let typed = [app.typed_review(Some(TYPED), &[Some("Old")])];
        // The next start gives the page, but the library takes nothing.
        app.without_the_library(|client| {
            client.keep_waiting_notes(&typed, &[]).unwrap();
            client.store_notes_of_last_run().unwrap();
            client.book(&app.library, app.book).unwrap();
        });
        if new_between {
            app.set_review(Some("New"));
        }
        app.set_review(Some("Old\n"));
        app.start_again();
        assert_eq!(app.review().as_deref(), Some("Old"), "{new_between}");
        let texts: Vec<_> = app.in_the_file().into_iter().map(|n| n.text).collect();
        assert_eq!(texts, [Some(TYPED.to_owned())], "the text stays");
    }
}

#[test]
fn the_newest_of_two_waiting_reviews_goes_into_the_library_and_the_older_one_stays() {
    for order in [["one", "two"], ["two", "one"]] {
        let mut app = App::new();
        app.set_review(None);
        let reviews = order.map(|text| app.typed_review(Some(text), &[None]));
        for review in &reviews {
            app.quit_with(review);
        }
        app.start_again();
        assert_eq!(app.review().as_deref(), Some(order[1]));
        assert_eq!(app.in_the_file().len(), 1);
        assert_eq!(app.in_the_file()[0].text.as_deref(), Some(order[0]));
    }
    // The user typed the first text again.
    let mut app = App::new();
    app.set_review(None);
    for text in ["one", "two", "one"] {
        app.quit_with(&app.typed_review(Some(text), &[None]));
    }
    app.start_again();
    assert_eq!(app.review().as_deref(), Some("one"));
}

#[test]
fn a_review_that_the_library_got_at_the_quit_leaves_the_file() {
    let app = App::new();
    let typed = [app.typed_review(Some("A calm book.\n"), &[None])];
    app.mac.client.keep_waiting_notes(&typed, &[]).unwrap();
    app.set_review(Some("A calm book.\n"));
    assert_eq!(app.mac.client.store_waiting_notes(&typed), []);
    assert_eq!(app.in_the_file(), []);
    assert_eq!(app.review().as_deref(), Some("A calm book."));
}

#[test]
fn a_kill_in_the_quit_loses_no_newest_review_beside_an_older_one() {
    for library_has in ["Old", "New"] {
        let mut app = App::new();
        app.start_process();
        app.set_review(Some("Old"));
        app.quit_with(&app.typed_review(Some(TYPED), &[Some("Old")]));
        // The library is still away at the next start, and comes back.
        app.start_process();
        app.without_the_library(|client| {
            client.store_notes_of_last_run().unwrap();
        });
        assert_eq!(app.in_the_file().len(), 1);
        app.set_review(Some("New"));
        // The process ends between the write of the file and the store, or after the store.
        let last = app.typed_review(Some("Old"), &[Some("New")]);
        app.mac.client.keep_waiting_notes(&[last], &[]).unwrap();
        if library_has == "Old" {
            app.set_review(Some("Old"));
        }
        for _ in 0..2 {
            app.start_again();
            assert_eq!(app.review().as_deref(), Some("Old"), "{library_has}");
            let texts: Vec<_> = app.in_the_file().into_iter().map(|n| n.text).collect();
            assert_eq!(texts, [Some(TYPED.to_owned())], "{library_has}");
        }
    }
}

#[test]
fn an_older_waiting_review_does_not_go_before_a_newer_one_that_stays() {
    let mut app = App::new();
    app.set_review(Some("Old"));
    let older = app.typed_review(Some("one"), &[Some("Old")]);
    let newest = app.typed_review(Some("two"), &[Some("New")]);
    let waiting = [older, newest];
    app.mac.client.keep_waiting_notes(&waiting, &[]).unwrap();
    app.start_again();
    assert_eq!(app.review().as_deref(), Some("Old"));
    assert_eq!(app.in_the_file(), waiting);
}

#[test]
fn a_discarded_text_takes_no_equal_text_of_an_earlier_session_with_it() {
    let app = App::new();
    let earlier = [app.typed()];
    for replaces in [vec![None], vec![Some("Newer".into())]] {
        let typed = [WaitingNote {
            replaces,
            ..app.typed()
        }];
        let client = &app.mac.client;
        client.keep_waiting_notes(&earlier, &[]).unwrap();
        client.keep_waiting_notes(&typed, &[]).unwrap();
        // The next check writes the same text again.
        client.keep_waiting_notes(&typed, &typed).unwrap();
        assert_eq!(app.in_the_file(), [&earlier[..], &typed].concat());
        client.keep_waiting_notes(&[], &typed).unwrap();
        assert_eq!(app.in_the_file(), earlier);
        client.keep_waiting_notes(&[], &earlier).unwrap();
        assert!(!app.file().exists(), "a full disk allows only a removal");
    }
}

#[test]
fn a_review_that_the_user_emptied_removes_no_other_one_and_the_older_text_waits_on() {
    for (review, left) in [("New", 0), ("Newest", 1)] {
        for library_is_away in [false, true] {
            let way = format!("{review}, away: {library_is_away}");
            let mut app = App::new();
            app.set_review(Some("New"));
            app.quit_with(&app.typed_review(Some(TYPED), &[None]));
            app.start_again();
            app.set_review(Some(review));
            let emptied = app.typed_review(None, &[Some("New"), Some(TYPED)]);
            if library_is_away {
                app.quit_with(&emptied);
            } else {
                let client = &app.mac.client;
                assert_eq!(client.store_waiting_notes(&[emptied]), []);
            }
            app.start_again();
            let kept = (left > 0).then_some(review);
            assert_eq!(app.review().as_deref(), kept, "{way}");
            assert_eq!(app.undecided().len(), left, "{way}");
            assert_eq!(app.in_the_file().len(), left, "{way}");
        }
    }
}

#[test]
fn an_undecided_review_goes_to_the_disk_in_place_of_the_ones_that_it_is_over() {
    let app = App::new();
    app.set_review(Some("New"));
    let older = app.typed_review(Some("one"), &[None]);
    let client = &app.mac.client;
    client.keep_waiting_notes(from_ref(&older), &[]).unwrap();
    assert_eq!(client.store_waiting_notes(from_ref(&older)), []);
    let typed = app.typed_review(Some(TYPED), &[Some("Old"), Some("one")]);
    client.keep_undecided_review(&typed, &[older]).unwrap();
    assert_eq!(app.in_the_file(), from_ref(&typed));
    assert_eq!(app.undecided(), [typed], "the page shows it at once");
}

#[test]
fn an_older_review_shows_beside_a_newer_one_that_waits() {
    for is_over in [false, true] {
        let mut app = App::new();
        app.set_review(Some("New"));
        app.quit_with(&app.typed_review(Some("one"), &[Some("New")]));
        let seen = [Some("Old"), Some("one")];
        let seen = if is_over { &seen[..] } else { &seen[..1] };
        app.quit_with(&app.typed_review(Some("two"), seen));
        let texts = |app: &App| {
            let notes = app.undecided().into_iter();
            notes.map(|note| note.text.unwrap()).collect::<Vec<_>>()
        };
        let wanted = if is_over {
            &["two"][..]
        } else {
            &["one", "two"]
        };
        assert_eq!(texts(&app), wanted, "before the store, is_over: {is_over}");
        app.start_again();
        assert_eq!(app.review().as_deref(), Some("New"));
        assert_eq!(texts(&app), wanted, "is_over: {is_over}");
    }
}

#[test]
fn of_two_waiting_reviews_with_one_text_the_newer_one_stays() {
    let mut app = App::new();
    app.set_review(Some("New"));
    app.quit_with(&app.typed_review(Some("one"), &[Some("New")]));
    let newer = app.typed_review(Some("one"), &[Some("Old"), Some("one")]);
    app.mac.client.keep_undecided_review(&newer, &[]).unwrap();
    app.start_again();
    assert_eq!(app.review().as_deref(), Some("New"));
    assert_eq!(app.in_the_file(), from_ref(&newer));
    assert_eq!(app.undecided(), [newer], "the page shows it");
}

#[test]
fn a_store_in_the_library_gives_the_end_of_each_review() {
    use NoteEnd::{BehindNewer, InLibrary, Left};
    let app = App::new();
    let one = app.typed_review(Some("one"), &[Some("Old")]);
    let two = app.typed_review(Some("two"), &[Some("Old"), Some("one")]);
    let three = app.typed_review(Some("three"), &[Some("New"), Some("one")]);
    let typed = [one, two, three];
    for (review, wanted, stored) in [
        ("Another", [BehindNewer, Left, Left], "Another"),
        ("New", [InLibrary, Left, InLibrary], "three"),
        ("one", [InLibrary, Left, InLibrary], "three"),
    ] {
        app.set_review(Some(review));
        let ends = app.mac.client.store_notes_in_libraries(&typed);
        assert_eq!(ends, wanted, "{review}");
        assert_eq!(app.review().as_deref(), Some(stored), "{review}");
    }
}

#[test]
fn a_removal_takes_no_newer_review_with_the_same_text() {
    let app = App::new();
    let older = app.typed_review(Some(TYPED), &[Some("Old"), Some("New")]);
    let newer = app.typed_review(Some(TYPED), &[Some("Newest"), Some(TYPED)]);
    let client = &app.mac.client;
    client.keep_waiting_notes(from_ref(&newer), &[]).unwrap();
    client.keep_waiting_notes(&[], from_ref(&older)).unwrap();
    assert_eq!(app.in_the_file(), from_ref(&newer));
    client.keep_waiting_notes(&[], &[newer]).unwrap();
    assert_eq!(app.in_the_file(), []);
}

#[test]
fn a_removal_takes_a_review_that_a_later_save_changed() {
    let app = App::new();
    let typed = app.typed_review(Some(TYPED), &[Some("Old"), Some("New")]);
    let client = &app.mac.client;
    client.keep_waiting_notes(from_ref(&typed), &[]).unwrap();
    app.set_review(Some("New"));
    let changed = app.typed_review(Some(TYPED), &[Some("Old")]);
    assert_eq!(app.in_the_file(), [changed]);
    client.keep_waiting_notes(&[], &[typed]).unwrap();
    assert_eq!(app.in_the_file(), []);
}
