use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use ryn_api::{
    ApiError, ApiResult, BookId, HighlightChange, LibraryId, PartialBackend, WaitingNote,
};
use ryn_view::book::{BookTarget, NoteEdit};
use ryn_view::reader::unsaved::{NoteStore, UnsavedNotes};

struct SlowLibrary {
    runs: Sender<()>,
    refuses: Sender<()>,
    go: Mutex<Receiver<()>>,
}

impl PartialBackend for SlowLibrary {
    fn update_highlight(
        &self,
        _: &LibraryId,
        _: BookId,
        _: &str,
        change: &HighlightChange,
    ) -> ApiResult<ryn_api::ChangedNote> {
        self.runs.send(()).unwrap();
        let go = self.go.lock().unwrap();
        go.recv_timeout(Duration::from_secs(30)).unwrap();
        Ok(change.changed(None))
    }

    fn keep_waiting_notes(&self, _: &[WaitingNote], _: &[WaitingNote]) -> ApiResult<()> {
        self.refuses.send(()).unwrap();
        Err(ApiError::other("The disk is full."))
    }

    fn store_waiting_notes(&self, notes: &[WaitingNote]) -> Vec<WaitingNote> {
        notes.to_vec()
    }
}

#[test]
fn a_quit_does_not_ask_about_a_text_whose_store_ends_well_meanwhile() {
    let ((runs, running), (refuses, refused)) = (channel(), channel());
    let (go, wait) = channel();
    let library = SlowLibrary {
        runs,
        refuses,
        go: Mutex::new(wait),
    };
    let unsaved = UnsavedNotes::default();
    let target = BookTarget {
        library: LibraryId("lib".into()),
        book: BookId(7),
    };
    let store = unsaved.book_page_note(
        target,
        NoteEdit::note("h".into(), "typed".into()),
        Some(None),
    );
    thread::scope(|scope| {
        scope.spawn(|| store.run(&library).unwrap());
        running.recv().unwrap();
        let texts = unsaved.typed_texts(|_| Vec::new());
        let asks = scope.spawn(|| unsaved.check_at_end(&library, texts));
        refused.recv().unwrap();
        go.send(()).unwrap();
        let checked = asks.join().unwrap();
        assert_eq!(checked.lost(&checked.asked), Some(Vec::new()));
    });
}

/// Each write runs until `ends` gives a signal.
struct SlowDisk {
    library: SlowLibrary,
    notes: Mutex<Vec<WaitingNote>>,
    writes: Sender<()>,
    ends: Mutex<Receiver<()>>,
}

impl PartialBackend for SlowDisk {
    fn update_highlight(
        &self,
        library: &LibraryId,
        book: BookId,
        id: &str,
        change: &HighlightChange,
    ) -> ApiResult<ryn_api::ChangedNote> {
        self.library.update_highlight(library, book, id, change)
    }

    fn keep_waiting_notes(&self, notes: &[WaitingNote], old: &[WaitingNote]) -> ApiResult<()> {
        let mut disk = self.notes.lock().unwrap();
        disk.retain(|note| !old.contains(note));
        disk.extend_from_slice(notes);
        drop(disk);
        self.writes.send(()).unwrap();
        signal(&self.ends.lock().unwrap());
        Ok(())
    }
}

/// The time is only for a fault: without the signal the test fails and does not hang.
fn signal(from: &Receiver<()>) {
    from.recv_timeout(Duration::from_secs(30)).unwrap();
}

/// Gives a signal at the end of `work`. No test waits for the thread, which a fault can block.
fn start(work: impl FnOnce() + Send + 'static) -> Receiver<()> {
    let (ends, end) = channel();
    thread::spawn(move || {
        work();
        let _ = ends.send(());
    });
    end
}

/// Work that does not wait is over before many later threads are.
fn is_over_soon(end: &Receiver<()>) -> bool {
    (0..1_000).any(|_| {
        thread::spawn(|| {}).join().unwrap();
        end.try_recv().is_ok()
    })
}

type Signals = (Sender<()>, Receiver<()>);

fn slow_disk((runs, go): Signals, (writes, ends): Signals) -> Arc<SlowDisk> {
    Arc::new(SlowDisk {
        library: SlowLibrary {
            runs,
            refuses: channel().0,
            go: Mutex::new(go),
        },
        notes: Mutex::default(),
        writes,
        ends: Mutex::new(ends),
    })
}

fn begin_note(unsaved: &UnsavedNotes, id: &str, text: &str) -> NoteStore {
    let target = BookTarget {
        library: LibraryId("lib".into()),
        book: BookId(7),
    };
    let edit = NoteEdit::note(id.into(), text.into());
    unsaved.book_page_note(target, edit, Some(None))
}

#[test]
fn the_second_end_of_a_quit_keeps_a_text_on_the_disk_whose_write_was_slow() {
    let ((runs, running), (go, wait)) = (channel(), channel());
    let ((writes, writing), (end_write, ends)) = (channel(), channel());
    let disk = slow_disk((runs, wait), (writes, ends));
    let unsaved = UnsavedNotes::default();
    let (store, _) = (
        begin_note(&unsaved, "a", "one"),
        begin_note(&unsaved, "b", "two"),
    );
    let shared = || (unsaved.clone(), disk.clone());

    let (_, backend) = shared();
    let stored = start(move || store.run(&*backend).map(drop).unwrap());
    signal(&running);
    let (notes, backend) = shared();
    let ended = start(move || drop(notes.stop_at_end(&*backend)));
    signal(&writing);
    // This write begins after the one of the end, and before the store lets the end go on.
    let (notes, backend) = shared();
    let written = start(move || drop(notes.keep_typed_on_disk(&*backend)));
    end_write.send(()).unwrap();
    signal(&writing);
    go.send(()).unwrap();
    signal(&stored);
    let is_over = is_over_soon(&ended);
    end_write.send(()).unwrap();
    signal(&written);
    if !is_over {
        signal(&ended);
    }

    // For the write of an end that still knows a text on the disk.
    end_write.send(()).unwrap();
    assert_eq!(unsaved.stop_at_end(&*disk), []);
    if unsaved.disk_can_have_old_texts() {
        unsaved.keep_typed_on_disk(&*disk);
    }
    let on_disk = disk.notes.lock().unwrap();
    assert!((on_disk.iter()).any(|note| note.text.as_deref() == Some("two")));
}

#[test]
fn a_text_that_the_user_cancels_during_its_write_leaves_the_disk() {
    let ((writes, writing), (end_write, ends)) = (channel(), channel());
    let disk = slow_disk(channel(), (writes, ends));
    let unsaved = UnsavedNotes::default();
    // Only an open field has the text: the list of the app does not know it after the cancel.
    unsaved.typed_texts(|texts| {
        begin_note(texts, "a", "one");
        Vec::new()
    });
    let (notes, backend) = (unsaved.clone(), disk.clone());
    let written = start(move || drop(notes.keep_typed_on_disk(&*backend)));
    signal(&writing);

    // The write does not end before these calls.
    let (notes, backend) = (unsaved.clone(), disk.clone());
    let ended = start(move || {
        assert_eq!(notes.stop_at_end(&*backend), []);
        assert!(notes.disk_can_have_old_texts());
    });
    signal(&ended);
    let backend = disk.clone();
    let cleared = start(move || drop(unsaved.keep_typed_on_disk(&*backend)));
    // For the write of the text, and for the write that removes it.
    end_write.send(()).unwrap();
    end_write.send(()).unwrap();
    signal(&written);
    signal(&cleared);
    assert_eq!(*disk.notes.lock().unwrap(), []);
}
