use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use ryn_api::HighlightColor::{Blue, Pink, Yellow};
use ryn_api::calls::*;
use ryn_api::{
    Annotation, ApiResult, BookId, BookQuery, ChangedNote, HighlightChange, HighlightColor, Level,
    LibraryId, NewHighlight,
};
use ryn_client::Client;
use ryn_view::book::actions::{begin_delete_shown, begin_highlight_edit, undo_delete};
use ryn_view::book::picked_colours::PickedColours;
use ryn_view::book::state::{BookTarget, NoteEdit, UndoDelete};
use ryn_view::open_stores::OpenStores;
use ryn_view::reader::unsaved::UnsavedNotes;

use crate::one_computer::WAIT;
use crate::two_computers::{Computer, is_connected, small_book};

const NOT_YET: Duration = Duration::from_millis(100);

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

#[derive(Debug, Clone, Copy)]
enum Change {
    Colour(HighlightColor),
    Note(&'static str),
    Delete,
}

use Change::*;

#[derive(Debug, Clone, Copy, PartialEq)]
enum LibraryOf {
    This,
    Another,
    AnotherAway,
}

fn a_slow_change_and_then(
    client: &Client,
    target: &BookTarget,
    made: &Annotation,
    (older, newer): (Change, Change),
) -> Option<UndoDelete> {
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
    let go_on = Mutex::new(Some(wait));
    let slow = Slow {
        client,
        runs,
        go: go_on,
    };
    std::thread::scope(|scope| {
        let slow = &slow;
        let first = scope.spawn(move || first(slow));
        running.recv_timeout(WAIT).unwrap();
        scope.spawn(move || {
            second(slow);
            over.send(()).unwrap();
        });
        let early = is_over.recv_timeout(NOT_YET);
        go.send(()).unwrap();
        first.join().unwrap();
        assert!(early.is_err(), "{older:?}, {newer:?}: did not wait");
        is_over.recv_timeout(WAIT).unwrap();
    });
    undo.try_recv().ok()
}

fn each_change_waits_for_the_change_before_it(of: LibraryOf) {
    let here = Computer::new();
    let other = (of != LibraryOf::This).then(Computer::new);
    let holder = other.as_ref().unwrap_or(&here);
    let (library, book) = holder.library_with(&small_book("Harbour"));
    if let Some(other) = &other {
        here.pair_with(other, Level::Reading);
    }
    let client: &Client = &here.client;
    client.list_books(&library, &BookQuery::default()).unwrap();
    client.open_reader(&library, book).unwrap();
    let target = BookTarget {
        library: library.clone(),
        book,
    };
    let kept = || -> Vec<(HighlightColor, Option<String>)> {
        let detail = holder.server.core().book(&library, book).unwrap();
        let mut kept = detail.annotations;
        kept.sort_by_key(|annotation| annotation.text.clone());
        kept.into_iter().map(|a| (a.color, a.note)).collect()
    };

    let cases = [
        ((Colour(Pink), Colour(Blue)), 10),
        ((Colour(Pink), Delete), 12),
        ((Note("tea"), Delete), 15),
    ];
    let made = cases.map(|(_, start)| {
        let new = NewHighlight {
            chapter: 0,
            start,
            end: start + 8,
            color: Yellow,
            note: None,
        };
        client.create_highlight(&library, book, &new).unwrap()
    });
    let away = (of == LibraryOf::AnotherAway).then(|| holder.go_away());
    let undo: Vec<UndoDelete> = cases
        .iter()
        .zip(&made)
        .filter_map(|((changes, _), made)| a_slow_change_and_then(client, &target, made, *changes))
        .collect();
    let _back = away.map(|away| {
        let back = away.come_back();
        assert!(is_connected(client));
        back
    });

    assert_eq!(kept(), [(Blue, None)], "{of:?}: two are deleted");
    for UndoDelete { target, annotation } in undo {
        undo_delete(client, &target, &annotation).unwrap();
    }
    let tea = Some("tea".to_owned());
    let last = [(Blue, None), (Pink, None), (Yellow, tea)];
    assert_eq!(kept(), last, "{of:?}");
}

#[test]
fn a_library_here_stores_a_change_of_a_highlight_after_the_slow_change_before_it() {
    each_change_waits_for_the_change_before_it(LibraryOf::This);
}

#[test]
fn another_library_stores_a_change_of_a_highlight_after_the_slow_change_before_it() {
    each_change_waits_for_the_change_before_it(LibraryOf::Another);
}

#[test]
fn a_library_that_is_away_stores_a_change_of_a_highlight_after_the_slow_change_before_it() {
    each_change_waits_for_the_change_before_it(LibraryOf::AnotherAway);
}
