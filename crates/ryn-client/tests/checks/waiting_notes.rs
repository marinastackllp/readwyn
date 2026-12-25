use std::path::PathBuf;
use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{
    BookId, BookQuery, HighlightChange, HighlightColor, LibraryId, NewHighlight, WaitingNote,
};
use ryn_client::{Client, Host, Identity, NoAgent};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_server::{LibraryLock, Server};
use ryn_store::StepClock;

const TYPED: &str = "Read this again";

fn clock() -> Arc<StepClock> {
    StepClock::at(1_800_000_000_000, 1000)
}

struct App {
    server: Arc<Server>,
    client: Client,
}

impl App {
    fn start(paths: &Paths) -> App {
        let http = Arc::new(ryn_http::FakeHttp::new());
        let services = Services {
            clock: clock(),
            secrets: Arc::new(MemorySecrets::default()),
            http,
            metadata_sources: Vec::new(),
            sync_services: Vec::new(),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: Arc::new(ryn_speech::Silent),
        };
        let core = Arc::new(Core::new(paths.clone(), services).unwrap());
        let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
        let server = Server::with_lock(core.clone(), clock(), lock, "A Mac".into()).unwrap();
        let identity = Identity {
            mac_id: core.device_id().to_owned(),
            mac_name: "A Mac".into(),
        };
        let client = Client::new(
            core,
            Host::InProcess(server.clone()),
            identity,
            Arc::new(MemorySecrets::default()),
            Arc::new(NoAgent),
        );
        App { server, client }
    }
}

struct Home {
    _dir: tempfile::TempDir,
    paths: Paths,
    app: Option<App>,
    library: LibraryId,
    book: BookId,
    highlight: String,
    chapter: u32,
}

impl Home {
    fn new() -> Home {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::for_home(&dir.path().join("home"));
        std::fs::create_dir_all(&paths.app_support).unwrap();
        ryn_fixtures::calibre::write_standard_library(&paths.home.join("Calibre Library"));
        let app = App::start(&paths);
        let client = &app.client;
        let library = client.import_calibre(None).unwrap().library.id;
        let rows = client.list_books(&library, &BookQuery::default()).unwrap();
        let book = rows.into_iter().find(|row| row.readable).unwrap().id;
        let (chapter, made) = (0..64)
            .find_map(|chapter| {
                let new = NewHighlight {
                    chapter,
                    start: 0,
                    end: 20,
                    color: HighlightColor::Yellow,
                    note: None,
                };
                let made = client.create_highlight(&library, book, &new).ok()?;
                Some((chapter, made))
            })
            .expect("a chapter with text");
        Home {
            _dir: dir,
            paths,
            app: Some(app),
            library,
            book,
            highlight: made.id,
            chapter,
        }
    }

    fn client(&self) -> &Client {
        &self.app.as_ref().unwrap().client
    }

    fn start_again(&mut self) {
        self.start_process();
        self.client().store_notes_of_last_run().unwrap();
    }

    fn start_process(&mut self) {
        let app = self.app.take().unwrap();
        app.server.release();
        drop(app);
        self.app = Some(App::start(&self.paths));
        self.client().waiting_notes_come_first().unwrap();
    }

    fn typed(&self) -> WaitingNote {
        WaitingNote {
            library: self.library.clone(),
            book: self.book,
            highlight: Some(self.highlight.clone()),
            text: Some(TYPED.into()),
            replaces: vec![None],
            joined: Vec::new(),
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
        let detail = self.client().book(&self.library, self.book);
        detail.unwrap().review
    }

    fn set_review(&self, review: Option<&str>) {
        let review = review.map(str::to_owned);
        self.client()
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
        let detail = self.client().book(&self.library, self.book).unwrap();
        let mut highlights = detail.annotations.into_iter();
        highlights.find(|a| a.id == self.highlight).unwrap().note
    }

    fn note_in_the_reader(&self) -> Option<String> {
        let client = self.client();
        let chapter = client.reader_chapter(&self.library, self.book, self.chapter);
        let mut highlights = chapter.unwrap().highlights.into_iter();
        highlights.find(|h| h.id == self.highlight).unwrap().note
    }

    fn set_note(&self, note: &str) {
        let change = HighlightChange::note(Some(note.into()));
        self.client()
            .update_highlight(&self.library, self.book, &self.highlight, &change)
            .unwrap();
    }

    fn file(&self) -> PathBuf {
        self.paths.app_support.join("waiting-notes.json")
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

    /// The disk of the library is gone while `run` runs.
    fn without_the_library<T>(&self, run: impl FnOnce(&Client) -> T) -> T {
        let libraries = self.client().libraries().unwrap();
        let folder = libraries
            .iter()
            .find(|l| l.id == self.library)
            .unwrap()
            .data_folder
            .clone();
        let away = folder.with_extension("away");
        std::fs::rename(&folder, &away).unwrap();
        let result = run(self.client());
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
    let pages: [fn(&Home) -> Option<String>; 2] = [Home::note, Home::note_in_the_reader];
    for page in pages {
        for start_fails in [false, true] {
            let mut home = Home::new();
            home.quit_without_the_library();
            if start_fails {
                home.start_process();
                home.without_the_library(|client| client.store_notes_of_last_run().unwrap());
                assert_eq!(home.in_the_file(), [home.typed()]);
            } else {
                home.start_again();
            }
            assert_eq!(page(&home).as_deref(), Some(TYPED));
            assert_eq!(home.in_the_file(), []);
            home.set_note("Later");
            home.start_again();
            assert_eq!(page(&home).as_deref(), Some("Later"));
        }
    }
}

#[test]
fn a_note_of_the_quit_goes_into_the_library_and_not_into_the_file() {
    let mut home = Home::new();
    home.set_note("Newer");
    let typed = [home.typed()];
    home.client().keep_waiting_notes(&typed, &[]).unwrap();
    assert_eq!(home.in_the_file(), typed);
    assert_eq!(home.client().store_waiting_notes(&typed), []);
    assert_eq!(home.in_the_file(), []);
    let both = format!("Newer\n\n{TYPED}");
    assert_eq!(home.note(), Some(both.clone()));
    home.start_again();
    assert_eq!(home.note(), Some(both));
}

#[test]
fn a_store_that_the_end_of_the_process_cut_off_does_not_double_the_text() {
    let mut home = Home::new();
    home.set_note("Newer");
    let typed = [home.typed()];
    home.client().keep_waiting_notes(&typed, &[]).unwrap();
    home.client().store_waiting_notes(&typed);
    // The library has the note, but the process ended before the file lost it.
    home.client().keep_waiting_notes(&typed, &[]).unwrap();
    home.start_again();
    assert_eq!(home.note(), Some(format!("Newer\n\n{TYPED}")));
    assert_eq!(home.in_the_file(), []);
}

#[test]
fn no_waiting_note_goes_into_a_library_below_a_page_that_is_open() {
    let mut home = Home::new();
    assert_eq!(home.note(), None);
    home.client()
        .keep_waiting_notes(&[home.typed()], &[])
        .unwrap();
    home.client().store_notes_of_last_run().unwrap();
    assert_eq!(home.note(), None);
    assert_eq!(home.note_in_the_reader(), None);
    home.start_again();
    home.client().store_notes_of_last_run().unwrap();
    assert_eq!(home.in_the_file(), []);
    assert_eq!(home.note().as_deref(), Some(TYPED));
}

#[test]
fn an_older_waiting_note_does_not_undo_a_note_that_the_user_saved_after_it() {
    let both = format!("Old\n\n{TYPED}");
    for (text, wanted) in [(None, "Old"), (Some(TYPED), both.as_str())] {
        for (new_between, at_the_quit) in [(false, false), (true, false), (false, true)] {
            let mut home = Home::new();
            home.start_process();
            home.set_note("Old");
            let older = WaitingNote {
                text: text.map(str::to_owned),
                replaces: vec![Some("Old".into())],
                ..home.typed()
            };
            let waiting = [older.clone()];
            // The library refuses the store at the quit and at the next start, but gives the page.
            home.without_the_library(|client| {
                client.keep_waiting_notes(&waiting, &[]).unwrap();
                assert_eq!(client.store_waiting_notes(&waiting), []);
                client.store_notes_of_last_run().unwrap();
                client.book(&home.library, home.book).unwrap();
            });
            assert_eq!(home.note().as_deref(), Some("Old"));
            assert_eq!(home.in_the_file(), waiting);
            if new_between {
                home.set_note("New");
            }
            if at_the_quit {
                let last = [WaitingNote {
                    text: Some("Old".into()),
                    ..older
                }];
                home.client().keep_waiting_notes(&last, &[]).unwrap();
                assert_eq!(home.client().store_waiting_notes(&last), []);
            } else {
                home.set_note("Old");
            }
            home.start_again();
            let way = format!("{text:?}, new: {new_between}, quit: {at_the_quit}");
            assert_eq!(home.note().as_deref(), Some(wanted), "{way}");
            assert_eq!(home.in_the_file(), [], "{way}");
        }
    }
}

#[test]
fn a_stored_note_leaves_the_file_also_if_a_later_note_changed_it_there() {
    let mut home = Home::new();
    home.start_process();
    home.set_note("Old");
    let older = WaitingNote {
        replaces: vec![Some("Old".into())],
        ..home.typed()
    };
    let later = WaitingNote {
        text: Some("Old".into()),
        ..older.clone()
    };
    let waiting = [older, later];
    home.client().keep_waiting_notes(&waiting, &[]).unwrap();
    home.client().store_notes_of_last_run().unwrap();
    // Before the first page: that page would give the library the rest of the file.
    assert_eq!(home.in_the_file(), []);
    assert_eq!(home.note(), Some(format!("{TYPED}\n\nOld")));
}

#[test]
fn a_note_that_no_place_takes_comes_back() {
    let home = Home::new();
    std::fs::create_dir(home.file()).unwrap();
    let typed = [home.typed()];
    home.without_the_library(|client| {
        assert!(client.keep_waiting_notes(&typed, &[]).is_err());
        assert_eq!(client.store_waiting_notes(&typed), typed);
    });
    assert_eq!(home.client().store_waiting_notes(&typed), []);
    assert_eq!(home.note().as_deref(), Some(TYPED));
}

#[test]
fn a_check_of_a_quit_that_asks_the_library_writes_nothing_to_the_disk() {
    let home = Home::new();
    let typed = [home.typed()];
    home.without_the_library(|client| {
        assert_eq!(client.store_notes_in_libraries(&typed), typed);
    });
    assert!(!home.file().exists());
    assert_eq!(home.client().store_notes_in_libraries(&typed), []);
    assert_eq!(home.note().as_deref(), Some(TYPED));
}

#[test]
fn a_removal_after_the_next_start_keeps_the_same_words_of_another_computer() {
    let left = format!("Newer\n\n{TYPED}");
    let later = format!("{left}\n\nLater");
    for (stored, wanted) in [(&left, "Newer"), (&later, &later)] {
        let mut home = Home::new();
        let removal = WaitingNote {
            text: None,
            joined: vec![(left.clone(), Some("Newer".into()))],
            ..home.typed()
        };
        home.set_note(stored);
        home.quit_with(&removal);
        home.start_again();
        assert_eq!(home.note().as_deref(), Some(wanted), "{stored:?}");
        assert_eq!(home.in_the_file(), []);
    }
}

#[test]
fn a_shortened_text_that_waits_takes_nothing_out_of_a_later_save() {
    for text in [Some("typed"), Some("more"), Some("other words"), None] {
        for later in ["typed\n\nmore\n\nlater", "later\n\ntyped\n\nmore"] {
            let mut home = Home::new();
            home.set_note(later);
            home.quit_with(&WaitingNote {
                text: text.map(str::to_owned),
                replaces: vec![None, Some("typed\n\nmore".into())],
                ..home.typed()
            });
            home.start_again();
            let note = home.note().unwrap();
            assert!(note.contains(later), "{text:?}: {note:?}");
        }
    }
}

#[test]
fn a_note_of_a_highlight_that_is_gone_goes_on_waiting() {
    let mut home = Home::new();
    let typed = [home.typed()];
    let (library, id) = (home.library.clone(), home.highlight.clone());
    home.client()
        .delete_highlight(&library, home.book, &id)
        .unwrap();
    assert_eq!(home.client().store_waiting_notes(&typed), []);
    home.start_again();
    home.client().book(&library, home.book).unwrap();
    assert_eq!(home.in_the_file(), typed);
}

#[test]
fn a_file_of_waiting_notes_that_does_not_parse_stays_beside_the_new_one() {
    let home = Home::new();
    let damaged = br#"[{"text":"typed""#;
    std::fs::write(home.file(), damaged).unwrap();
    home.client().store_notes_of_last_run().unwrap();
    assert_eq!(home.note(), None);
    assert_eq!(std::fs::read(home.file()).unwrap(), damaged);
    home.client()
        .keep_waiting_notes(&[home.typed()], &[])
        .unwrap();
    assert_eq!(home.in_the_file(), [home.typed()]);
    let aside = std::fs::read_dir(&home.paths.app_support)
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
    for (before, typed) in [
        (None, Some(TYPED)),
        (Some("Old"), Some(TYPED)),
        (Some("Old"), None),
    ] {
        for start_fails in [false, true] {
            let mut home = Home::new();
            home.set_review(before);
            home.quit_with(&home.typed_review(typed, &[before]));
            assert_eq!(home.in_the_file().len(), 1);
            if start_fails {
                home.start_process();
                home.without_the_library(|client| client.store_notes_of_last_run().unwrap());
                assert_eq!(home.in_the_file().len(), 1);
            } else {
                home.start_again();
            }
            assert_eq!(home.review().as_deref(), typed, "{before:?}");
            assert_eq!(home.in_the_file(), []);
            home.set_review(before);
            home.start_again();
            assert_eq!(home.review().as_deref(), before);
        }
    }
}

#[test]
fn a_waiting_review_and_a_waiting_note_of_one_book_are_both_stored() {
    let mut home = Home::new();
    home.set_review(None);
    home.quit_with(&home.typed());
    home.quit_with(&home.typed_review(Some("A calm book."), &[None]));
    assert_eq!(home.in_the_file().len(), 2);
    home.start_again();
    assert_eq!(home.note().as_deref(), Some(TYPED));
    assert_eq!(home.review().as_deref(), Some("A calm book."));
    assert_eq!(home.in_the_file(), []);
}

#[test]
fn a_waiting_review_replaces_no_review_that_the_user_did_not_replace_and_stays_in_the_file() {
    let mut home = Home::new();
    let typed = [home.typed_review(Some(TYPED), &[None])];
    home.set_review(Some("From another computer"));
    home.client().keep_waiting_notes(&typed, &[]).unwrap();
    for _ in 0..2 {
        home.start_again();
        assert_eq!(home.review().as_deref(), Some("From another computer"));
        assert_eq!(home.in_the_file(), typed);
    }
}

#[test]
fn an_older_waiting_review_does_not_undo_a_review_that_the_user_saved_after_it() {
    for new_between in [false, true] {
        let mut home = Home::new();
        home.start_process();
        home.set_review(Some("Old"));
        let typed = [home.typed_review(Some(TYPED), &[Some("Old")])];
        // The next start gives the page, but the library takes nothing.
        home.without_the_library(|client| {
            client.keep_waiting_notes(&typed, &[]).unwrap();
            client.store_notes_of_last_run().unwrap();
            client.book(&home.library, home.book).unwrap();
        });
        if new_between {
            home.set_review(Some("New"));
        }
        home.set_review(Some("Old\n"));
        home.start_again();
        assert_eq!(home.review().as_deref(), Some("Old"), "{new_between}");
        let texts: Vec<_> = home.in_the_file().into_iter().map(|n| n.text).collect();
        assert_eq!(texts, [Some(TYPED.to_owned())], "the text stays");
    }
}

#[test]
fn the_newest_of_two_waiting_reviews_goes_into_the_library_and_the_older_one_stays() {
    for order in [["one", "two"], ["two", "one"]] {
        let mut home = Home::new();
        home.set_review(None);
        let reviews = order.map(|text| home.typed_review(Some(text), &[None]));
        for review in &reviews {
            home.quit_with(review);
        }
        home.start_again();
        assert_eq!(home.review().as_deref(), Some(order[1]));
        assert_eq!(home.in_the_file().len(), 1);
        assert_eq!(home.in_the_file()[0].text.as_deref(), Some(order[0]));
    }
    // The user typed the first text again.
    let mut home = Home::new();
    home.set_review(None);
    for text in ["one", "two", "one"] {
        home.quit_with(&home.typed_review(Some(text), &[None]));
    }
    home.start_again();
    assert_eq!(home.review().as_deref(), Some("one"));
}

#[test]
fn a_review_that_the_library_got_at_the_quit_leaves_the_file() {
    let home = Home::new();
    let typed = [home.typed_review(Some("A calm book.\n"), &[None])];
    home.client().keep_waiting_notes(&typed, &[]).unwrap();
    home.set_review(Some("A calm book.\n"));
    assert_eq!(home.client().store_waiting_notes(&typed), []);
    assert_eq!(home.in_the_file(), []);
    assert_eq!(home.review().as_deref(), Some("A calm book."));
}

#[test]
fn a_kill_in_the_quit_loses_no_newest_review_beside_an_older_one() {
    for library_has in ["Old", "New"] {
        let mut home = Home::new();
        home.start_process();
        home.set_review(Some("Old"));
        home.quit_with(&home.typed_review(Some(TYPED), &[Some("Old")]));
        // The library is still away at the next start, and comes back.
        home.start_process();
        home.without_the_library(|client| {
            client.store_notes_of_last_run().unwrap();
        });
        assert_eq!(home.in_the_file().len(), 1);
        home.set_review(Some("New"));
        // The process ends between the write of the file and the store, or after the store.
        let last = home.typed_review(Some("Old"), &[Some("New")]);
        home.client().keep_waiting_notes(&[last], &[]).unwrap();
        if library_has == "Old" {
            home.set_review(Some("Old"));
        }
        for _ in 0..2 {
            home.start_again();
            assert_eq!(home.review().as_deref(), Some("Old"), "{library_has}");
            let texts: Vec<_> = home.in_the_file().into_iter().map(|n| n.text).collect();
            assert_eq!(texts, [Some(TYPED.to_owned())], "{library_has}");
        }
    }
}

#[test]
fn an_older_waiting_review_does_not_go_before_a_newer_one_that_stays() {
    let mut home = Home::new();
    home.set_review(Some("Old"));
    let older = home.typed_review(Some("one"), &[Some("Old")]);
    let newest = home.typed_review(Some("two"), &[Some("New")]);
    let waiting = [older, newest];
    home.client().keep_waiting_notes(&waiting, &[]).unwrap();
    home.start_again();
    assert_eq!(home.review().as_deref(), Some("Old"));
    assert_eq!(home.in_the_file(), waiting);
}

#[test]
fn a_discarded_text_takes_no_equal_text_of_an_earlier_session_with_it() {
    let home = Home::new();
    let earlier = [home.typed()];
    for replaces in [vec![None], vec![Some("Newer".into())]] {
        let typed = [WaitingNote {
            replaces,
            ..home.typed()
        }];
        let client = home.client();
        client.keep_waiting_notes(&earlier, &[]).unwrap();
        client.keep_waiting_notes(&typed, &[]).unwrap();
        // The next check writes the same text again.
        client.keep_waiting_notes(&typed, &typed).unwrap();
        assert_eq!(home.in_the_file(), [&earlier[..], &typed].concat());
        client.keep_waiting_notes(&[], &typed).unwrap();
        assert_eq!(home.in_the_file(), earlier);
        client.keep_waiting_notes(&[], &earlier).unwrap();
        assert!(!home.file().exists(), "a full disk allows only a removal");
    }
}
