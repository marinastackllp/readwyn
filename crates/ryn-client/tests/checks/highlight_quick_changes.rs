//! The user changes one highlight again while the library still stores the change before.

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
use ryn_view::book::state::{BookTarget, NoteEdit, UndoDelete};
use ryn_view::open_stores::OpenStores;

use crate::quit_with_an_open_book::{Kind, LibraryOf, Reading};

const WAIT: Duration = Duration::from_secs(30);

/// The first colour waits for the go.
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

fn colours(reading: &Reading) -> Vec<HighlightColor> {
    let core = reading.holder().server.core();
    let detail = core.book(&reading.library, reading.book).unwrap();
    detail.annotations.iter().map(|a| a.color).collect()
}

fn a_slow_colour_and_then(of: LibraryOf, deletes: bool) {
    let what = format!("{of:?}, deletes: {deletes}");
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
    let colour = |colour| {
        let edit = NoteEdit {
            id: made.id.clone(),
            change: HighlightChange::color(colour),
        };
        begin_highlight_edit(&stores, target.clone(), edit)
    };
    let older = colour(Pink);
    let newer: Box<dyn FnOnce(&Slow) + Send> = if deletes {
        let shown = UndoDelete {
            target: target.clone(),
            annotation: made.clone(),
        };
        let delete = begin_delete_shown(&stores, shown);
        Box::new(move |slow| drop(delete.run(slow).unwrap().unwrap()))
    } else {
        let blue = colour(Blue);
        Box::new(move |slow| drop(blue.run(slow).unwrap().unwrap()))
    };

    let ((runs, running), (go, wait), (over, is_over)) = (channel(), channel(), channel());
    let slow = Slow {
        client: &reading.here.client,
        runs,
        go: Mutex::new(Some(wait)),
    };
    std::thread::scope(|scope| {
        let slow = &slow;
        let first = scope.spawn(move || older.run(slow).unwrap());
        running.recv_timeout(WAIT).unwrap();
        scope.spawn(move || {
            newer(slow);
            over.send(()).unwrap();
        });
        let early = is_over.recv_timeout(Duration::from_millis(100));
        go.send(()).unwrap();
        first.join().unwrap().unwrap();
        assert!(early.is_err(), "{what}: the newer change did not wait");
        is_over.recv_timeout(WAIT).unwrap();
    });

    reading.come_back(port);
    if !deletes {
        assert_eq!(colours(&reading), [Blue], "{what}");
        return;
    }
    assert_eq!(colours(&reading), [], "{what}");
    undo_delete(&reading.here.client, &target, &made).unwrap();
    assert_eq!(colours(&reading), [Pink], "{what}: after Undo");
}

#[test]
fn each_library_stores_a_change_of_a_highlight_after_the_slow_change_before_it() {
    for of in [LibraryOf::This, LibraryOf::Another, LibraryOf::AnotherAway] {
        for deletes in [false, true] {
            a_slow_colour_and_then(of, deletes);
        }
    }
}
