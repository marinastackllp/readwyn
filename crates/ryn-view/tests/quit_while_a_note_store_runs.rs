use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use ryn_api::{
    ApiError, ApiResult, BookId, HighlightChange, LibraryId, PartialBackend, WaitingNote,
};
use ryn_view::book::{BookTarget, NoteEdit};
use ryn_view::reader::unsaved::UnsavedNotes;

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

#[test]
fn the_second_end_of_a_quit_keeps_a_text_on_the_disk_whose_write_was_slow() {
    let ((runs, running), (go, wait)) = (channel(), channel());
    let ((writes, writing), (end_write, ends)) = (channel(), channel());
    let disk = Arc::new(SlowDisk {
        library: SlowLibrary {
            runs,
            refuses: channel().0,
            go: Mutex::new(wait),
        },
        notes: Mutex::default(),
        writes,
        ends: Mutex::new(ends),
    });
    let unsaved = UnsavedNotes::default();
    let begin = |id: &str, text: &str| {
        let target = BookTarget {
            library: LibraryId("lib".into()),
            book: BookId(7),
        };
        let edit = NoteEdit::note(id.into(), text.into());
        unsaved.book_page_note(target, edit, Some(None))
    };
    let (store, _) = (begin("a", "one"), begin("b", "two"));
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
    // An end that does not wait for the write is over before many later threads are.
    let is_over = (0..1_000).any(|_| {
        thread::spawn(|| {}).join().unwrap();
        ended.try_recv().is_ok()
    });
    end_write.send(()).unwrap();
    signal(&written);
    if !is_over {
        signal(&ended);
    }

    // For the write of an end that still knows a text on the disk.
    end_write.send(()).unwrap();
    assert_eq!(unsaved.stop_at_end(&*disk), []);
    let on_disk = disk.notes.lock().unwrap();
    assert!((on_disk.iter()).any(|note| note.text.as_deref() == Some("two")));
}
