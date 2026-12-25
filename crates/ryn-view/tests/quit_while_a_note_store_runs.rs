use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};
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
        _: &HighlightChange,
    ) -> ApiResult<()> {
        self.runs.send(()).unwrap();
        let go = self.go.lock().unwrap();
        go.recv_timeout(Duration::from_secs(30)).unwrap();
        Ok(())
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
    std::thread::scope(|scope| {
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
