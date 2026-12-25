use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use ryn_api::{ApiError, BookId, HighlightChange, LibraryId, PartialBackend};

use super::*;

const WAIT: Duration = Duration::from_secs(30);

fn target() -> BookTarget {
    BookTarget {
        library: LibraryId("lib".into()),
        book: BookId(7),
    }
}

fn begin(unsaved: &UnsavedNotes, id: &str, base: Option<&str>, text: &str) -> NoteStore {
    let edit = NoteEdit::note(id.into(), text.into());
    unsaved.begin(target(), edit, base.map(str::to_owned), false)
}

fn texts(notes: &[WaitingNote]) -> Vec<&str> {
    let texts = notes.iter().map(|note| note.text.as_deref());
    texts.map(Option::unwrap_or_default).collect()
}

/// Each store waits for the go.
struct SlowLibrary {
    runs: Sender<()>,
    go: Mutex<Receiver<()>>,
    fails: bool,
    stores: Mutex<Vec<String>>,
    disk: Mutex<Vec<WaitingNote>>,
}

impl PartialBackend for SlowLibrary {
    fn update_highlight(
        &self,
        _: &LibraryId,
        _: BookId,
        _: &str,
        change: &HighlightChange,
    ) -> ApiResult<()> {
        self.runs.send(()).unwrap();
        self.go.lock().recv_timeout(WAIT).unwrap();
        if self.fails {
            return Err(ApiError::other("The disk is full."));
        }
        let note = change.note.clone().flatten().unwrap_or_default();
        self.stores.lock().push(note);
        Ok(())
    }

    fn keep_waiting_notes(&self, notes: &[WaitingNote]) -> ApiResult<()> {
        self.disk.lock().extend_from_slice(notes);
        Ok(())
    }
}

#[test]
fn the_end_waits_for_the_store_that_runs_and_no_other_store_runs_after_it() {
    for fails in [false, true] {
        let (runs, running) = channel();
        let (go, wait) = channel();
        let library = SlowLibrary {
            runs,
            go: Mutex::new(wait),
            fails,
            stores: Mutex::default(),
            disk: Mutex::default(),
        };
        let unsaved = UnsavedNotes::default();
        let one = begin(&unsaved, "h", None, "one");
        let two = begin(&unsaved, "i", None, "two");
        let waiting = std::thread::scope(|scope| {
            scope.spawn(|| one.run(&library));
            running.recv_timeout(WAIT).unwrap();
            let end = scope.spawn(|| unsaved.stop_at_end(&library));
            while library.disk.lock().is_empty() {
                assert!(!end.is_finished(), "the end does not keep the texts first");
                std::thread::yield_now();
            }
            assert_eq!(texts(&library.disk.lock()), ["one", "two"]);
            assert!(!end.is_finished(), "the end does not wait for the store");
            go.send(()).unwrap();
            end.join().unwrap()
        });
        assert_eq!(texts(&waiting), ["one", "two"], "fails: {fails}");
        // The library would wait for a go that does not come.
        two.run(&library).unwrap();
        let stored: &[&str] = if fails { &[] } else { &["one"] };
        assert_eq!(*library.stores.lock(), stored);
    }
}

#[test]
fn a_newer_text_replaces_the_texts_before_it_and_their_notes() {
    let unsaved = UnsavedNotes::default();
    let first = begin(&unsaved, "h", Some("stored"), "first");
    let _ = begin(&unsaved, "h", Some("stored"), "second");
    let kept = unsaved.kept(&target(), "h").expect("the text").note;
    assert_eq!(kept.text.as_deref(), Some("second"));
    for stored in ["stored", "first"] {
        let change = kept.change_of(Some(stored));
        assert_eq!(change, Some(HighlightChange::note(Some("second".into()))));
    }
    struct NoStore;
    impl PartialBackend for NoStore {
        fn update_highlight(
            &self,
            _: &LibraryId,
            _: BookId,
            _: &str,
            _: &HighlightChange,
        ) -> ApiResult<()> {
            panic!("an old text goes over a newer one");
        }
    }
    first.run(&NoStore).unwrap();
}
