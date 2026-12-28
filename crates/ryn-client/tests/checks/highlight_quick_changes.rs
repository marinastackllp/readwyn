use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use ryn_api::HighlightColor::{Blue, Pink, Yellow};
use ryn_api::calls::*;
use ryn_api::{
    Annotation, ApiResult, BookId, ChangedNote, HighlightChange, HighlightColor, LibraryId,
    NewHighlight,
};
use ryn_client::Client;
use ryn_view::book::actions::{begin_delete_shown, begin_highlight_edit, undo_delete};
use ryn_view::book::picked_colours::PickedColours;
use ryn_view::book::state::{BookTarget, NoteEdit, UndoDelete};
use ryn_view::open_stores::OpenStores;
use ryn_view::reader::unsaved::UnsavedNotes;

use crate::quit_with_an_open_book::{Kind, LibraryOf, Reading};

const WAIT: Duration = Duration::from_secs(30);

struct Slow<'a> {
    client: &'a Client,
    runs: Sender<()>,
    go: Mutex<Option<Receiver<()>>>,
}

impl ryn_api::PartialBackend for Slow<'_> {
    fn update_highlight(
        &self,
        library: &LibraryId,
        book: BookId,
        id: &str,
        change: &HighlightChange,
    ) -> ApiResult<ChangedNote> {
        let go = self.go.lock().unwrap().take();
        if let Some(go) = go {
            self.runs.send(()).unwrap();
            go.recv_timeout(WAIT).unwrap();
        }
        self.client.update_highlight(library, book, id, change)
    }

    fn highlight_to_delete(
        &self,
        library: &LibraryId,
        book: BookId,
        shown: &Annotation,
    ) -> ApiResult<Option<Annotation>> {
        self.client.highlight_to_delete(library, book, shown)
    }

    fn delete_highlight(&self, library: &LibraryId, book: BookId, id: &str) -> ApiResult<()> {
        self.client.delete_highlight(library, book, id)
    }
}

type Kept = (HighlightColor, Option<String>);

fn kept(reading: &Reading) -> Vec<Kept> {
    let core = reading.holder().server.core();
    let detail = core.book(&reading.library, reading.book).unwrap();
    let kept = detail.annotations.into_iter();
    kept.map(|a| (a.color, a.note)).collect()
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Change {
    Colour(HighlightColor),
    Note(&'static str),
    Delete,
}

use Change::*;

fn a_slow_change_and_then(of: LibraryOf, older: Change, newer: Change, last: &[Kept]) {
    let what = format!("{of:?}, {older:?}, {newer:?}");
    let mut reading = Reading::start(Kind::Book, of);
    let target = BookTarget {
        library: reading.library.clone(),
        book: reading.book,
    };
    let new = NewHighlight {
        chapter: 0,
        start: 0,
        end: 9,
        color: Yellow,
        note: None,
    };
    let client = &reading.here.client;
    let made = client.create_highlight(&target.library, target.book, &new);
    let made = made.unwrap();
    let port = reading.other_goes_away();

    let stores = OpenStores::default();
    let picked = PickedColours::default();
    let unsaved = UnsavedNotes::default();
    let (deleted, undo) = channel();
    let begin = |change| -> Box<dyn FnOnce(&Slow) + Send> {
        let (id, target) = (made.id.clone(), target.clone());
        match change {
            Colour(colour) => {
                let change = HighlightChange::color(colour);
                let edit = NoteEdit { id, change };
                let store = begin_highlight_edit(&stores, &picked, target, edit);
                Box::new(move |slow| drop(store.run(slow).unwrap().unwrap()))
            }
            Note(text) => {
                let edit = NoteEdit::note(id, text.into());
                let store = unsaved.book_page_note(target, edit, Some(None));
                let store = store.begin(&stores);
                Box::new(move |slow| drop(store.run(slow).unwrap().unwrap()))
            }
            Delete => {
                let annotation = made.clone();
                let store = begin_delete_shown(&stores, UndoDelete { target, annotation });
                let deleted = deleted.clone();
                Box::new(move |slow| deleted.send(store.run(slow).unwrap().unwrap()).unwrap())
            }
        }
    };
    let (first, second) = (begin(older), begin(newer));

    let ((runs, running), (go, wait), (over, is_over)) = (channel(), channel(), channel());
    let slow = Slow {
        client: &reading.here.client,
        runs,
        go: Mutex::new(Some(wait)),
    };
    std::thread::scope(|scope| {
        let slow = &slow;
        let first = scope.spawn(move || first(slow));
        running.recv_timeout(WAIT).unwrap();
        scope.spawn(move || {
            second(slow);
            over.send(()).unwrap();
        });
        let early = is_over.recv_timeout(Duration::from_millis(100));
        go.send(()).unwrap();
        first.join().unwrap();
        assert!(early.is_err(), "{what}: the newer change did not wait");
        is_over.recv_timeout(WAIT).unwrap();
    });

    reading.come_back(port);
    if newer == Delete {
        assert_eq!(kept(&reading), [], "{what}");
        let UndoDelete { target, annotation } = undo.try_recv().unwrap();
        undo_delete(&reading.here.client, &target, &annotation).unwrap();
    }
    assert_eq!(kept(&reading), last, "{what}");
}

#[test]
fn each_library_stores_a_change_of_a_highlight_after_the_slow_change_before_it() {
    for of in [LibraryOf::This, LibraryOf::Another, LibraryOf::AnotherAway] {
        a_slow_change_and_then(of, Colour(Pink), Colour(Blue), &[(Blue, None)]);
        a_slow_change_and_then(of, Colour(Pink), Delete, &[(Pink, None)]);
        a_slow_change_and_then(of, Note("tea"), Delete, &[(Yellow, Some("tea".into()))]);
    }
}
