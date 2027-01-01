use std::collections::HashSet;
use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{
    Annotation, ApiError, BookEdit, BookId, ErrorKind, HighlightChange, HighlightColor, Level,
    LibraryId, ReadingStatus, RefusedNote,
};
use ryn_client::offline::{Marked, Offline, Queued};
use ryn_fixtures::BookSpec;
use ryn_protocol::wire::Call;
use ryn_server::Server;

use crate::other_computer::{Calls, Fault, OtherComputer, highlight_with};
use crate::two_computers::{Computer, is_connected, small_book};

const SEEN: &str = "Seen on both.";
const TYPED: &str = "Typed on the train.";
const LONGER: &str = "Typed on the train.\n\nAnd in the hotel.";

fn typed(text: &str, over: Option<&str>) -> HighlightChange {
    HighlightChange::note(Some(text.into())).over(over)
}

struct Pair {
    a: Computer,
    b: Computer,
    library: LibraryId,
    book: BookId,
    highlight: String,
}

impl Pair {
    fn new() -> Pair {
        let (a, b) = (Computer::new(), Computer::new());
        let (library, book) = a.library_with(&small_book("The Long Road"));
        b.pair_with(&a, Level::Reading);
        let new = highlight_with(Some(SEEN));
        let highlight = a.client.create_highlight(&library, book, &new).unwrap().id;
        b.client.book(&library, book).unwrap();
        Pair {
            a,
            b,
            library,
            book,
            highlight,
        }
    }

    /// `b` types while `a` is away. `meanwhile` runs on `a` before the two meet again.
    fn type_offline(
        &self,
        type_on_b: impl FnOnce(),
        meanwhile: impl FnOnce(&Arc<Server>),
    ) -> Arc<Server> {
        let away = self.a.go_away();
        type_on_b();
        let again = away.come_back();
        meanwhile(&again);
        assert!(is_connected(&self.b.client));
        again
    }

    fn update(&self, change: &HighlightChange) {
        self.b
            .client
            .update_highlight(&self.library, self.book, &self.highlight, change)
            .unwrap();
    }

    fn remove_the_book(&self, server: &Arc<Server>) {
        server.core().remove_book(&self.library, self.book).unwrap();
    }

    fn set_level(&self, server: &Arc<Server>, level: Level) {
        let macs = server.connected_macs().macs;
        server.set_mac_level(&macs[0].id, level).unwrap();
    }

    fn refused(&self) -> Vec<RefusedNote> {
        self.b.client.take_refused_books().unwrap();
        self.b.client.refused_notes().unwrap()
    }

    fn texts(&self) -> Vec<String> {
        self.refused().into_iter().map(|note| note.text).collect()
    }

    fn highlights(&self, server: &Arc<Server>, book: BookId) -> Vec<Annotation> {
        server.core().book(&self.library, book).unwrap().annotations
    }

    fn notes(&self, server: &Arc<Server>, book: BookId) -> Vec<Option<String>> {
        let highlights = self.highlights(server, book).into_iter();
        highlights.map(|highlight| highlight.note).collect()
    }
}

#[test]
fn a_note_of_a_book_that_the_other_mac_removed_stays_until_the_user_ends_it() {
    let pair = Pair::new();
    pair.type_offline(
        || {
            pair.update(&typed(TYPED, Some(SEEN)));
            pair.update(&HighlightChange::color(HighlightColor::Pink));
            pair.update(&typed(LONGER, Some(TYPED)));
        },
        |again| pair.remove_the_book(again),
    );
    let books = pair.b.client.take_refused_books().unwrap();
    assert!(books.iter().all(|book| book.only_notes), "{books:?}");

    // The app ends and starts again while the message shows.
    let next_start = pair.b.another_client();
    let notes = next_start.refused_notes().unwrap();
    let [note] = notes.as_slice() else {
        panic!("one note: {notes:?}");
    };
    assert_eq!(note.text, LONGER);
    assert_eq!(note.title.as_deref(), Some("The Long Road"));
    let highlight = note.highlight.as_ref().expect("the highlight of the note");
    assert!(!highlight.text.is_empty());
    assert_eq!(highlight.note.as_deref(), Some(LONGER));
    assert_eq!(highlight.color, HighlightColor::Pink);

    let file = pair.b.paths().app_support.join("refused-notes.json");
    assert!(file.exists());
    next_start
        .end_refused_notes(std::slice::from_ref(&note.id))
        .unwrap();
    assert!(is_connected(&pair.b.client));
    assert_eq!(pair.refused(), []);
    assert!(!file.exists(), "the text goes from the disk too");
}

#[test]
fn a_note_of_a_guest_goes_to_the_library_when_the_access_comes_back() {
    let pair = Pair::new();
    let keeps = pair.b.client.as_ref();
    keeps
        .set_available_offline(&pair.library, pair.book, true)
        .unwrap();
    let again = pair.type_offline(
        || {
            pair.update(&typed(TYPED, Some(SEEN)));
            let new = highlight_with(None);
            let client = &pair.b.client;
            client.open_reader(&pair.library, pair.book).unwrap();
            let made = client.create_highlight(&pair.library, pair.book, &new);
            let made = made.unwrap().id;
            client
                .update_highlight(&pair.library, pair.book, &made, &typed(LONGER, None))
                .unwrap();
        },
        |again| pair.set_level(again, Level::Guest),
    );
    assert_eq!(pair.texts(), [TYPED, LONGER]);
    assert_eq!(pair.notes(&again, pair.book), [Some(SEEN.to_owned())]);
    assert!(is_connected(&pair.b.client));
    assert_eq!(pair.texts(), [TYPED, LONGER], "a guest still");

    pair.set_level(&again, Level::Reading);
    assert!(is_connected(&pair.b.client));
    assert_eq!(pair.refused(), []);
    let mut notes = pair.notes(&again, pair.book);
    notes.sort();
    assert_eq!(notes, [Some(TYPED.to_owned()), Some(LONGER.to_owned())]);
}

#[test]
fn a_note_that_the_user_typed_over_goes_when_the_library_takes_the_later_text() {
    let pair = Pair::new();
    let again = pair.type_offline(
        || pair.update(&typed(TYPED, Some(SEEN))),
        |again| pair.set_level(again, Level::Guest),
    );
    assert_eq!(pair.texts(), [TYPED]);
    pair.set_level(&again, Level::Reading);
    pair.update(&typed(LONGER, Some(TYPED)));
    assert_eq!(pair.b.client.refused_notes().unwrap(), []);
    assert!(is_connected(&pair.b.client));
    let notes = pair.notes(&again, pair.book);
    assert_eq!(notes, [Some(LONGER.to_owned())]);
}

#[test]
fn a_refused_note_goes_below_a_note_that_the_other_mac_wrote_meanwhile() {
    let pair = Pair::new();
    let again = pair.type_offline(
        || pair.update(&typed(TYPED, Some(SEEN))),
        |again| pair.set_level(again, Level::Guest),
    );
    assert_eq!(pair.texts(), [TYPED]);
    let other = typed("Written at home.", Some(SEEN));
    again
        .core()
        .update_highlight(&pair.library, pair.book, &pair.highlight, &other)
        .unwrap();
    pair.set_level(&again, Level::Reading);
    assert!(is_connected(&pair.b.client));
    assert_eq!(pair.refused(), []);
    let both = format!("Written at home.\n\n{TYPED}");
    assert_eq!(pair.notes(&again, pair.book), [Some(both)]);
}

fn add_to_a(pair: &Pair, again: &Arc<Server>, spec: &BookSpec) -> BookId {
    let file = pair.a.paths().home.join("again.epub");
    std::fs::write(&file, ryn_fixtures::books::epub(spec)).unwrap();
    let report = again.core().add_books(&pair.library, &[file]).unwrap();
    assert_eq!(report.added.len(), 1, "{report:?}");
    report.added[0]
}

#[test]
fn a_refused_note_goes_to_the_book_that_somebody_adds_again() {
    let pair = Pair::new();
    let again = pair.type_offline(
        || pair.update(&typed(TYPED, Some(SEEN))),
        |again| pair.remove_the_book(again),
    );
    assert_eq!(pair.texts(), [TYPED]);
    let book = add_to_a(&pair, &again, &small_book("The Long Road"));
    assert_ne!(book, pair.book);
    assert!(is_connected(&pair.b.client));
    assert_eq!(pair.refused(), []);
    assert_eq!(pair.notes(&again, book), [Some(TYPED.to_owned())]);
}

#[test]
fn a_refused_note_finds_the_same_file_after_an_edit_of_the_title() {
    let pair = Pair::new();
    let edit = BookEdit {
        title: Some("The Long Road (my copy)".into()),
        ..BookEdit::default()
    };
    let core = pair.a.server.core();
    core.edit_details(&pair.library, pair.book, &edit).unwrap();
    pair.b.client.book(&pair.library, pair.book).unwrap();
    let again = pair.type_offline(
        || pair.update(&typed(TYPED, Some(SEEN))),
        |again| pair.remove_the_book(again),
    );
    let title = pair.refused()[0].title.clone();
    assert_eq!(title.as_deref(), Some("The Long Road (my copy)"));
    let book = add_to_a(&pair, &again, &small_book("The Long Road"));
    assert!(is_connected(&pair.b.client));
    assert_eq!(pair.refused(), []);
    assert_eq!(pair.notes(&again, book), [Some(TYPED.to_owned())]);
}

#[test]
fn a_library_that_did_not_change_gets_the_refused_notes_one_time() {
    let pair = Pair::new();
    let again = pair.type_offline(
        || {
            pair.update(&typed(TYPED, Some(SEEN)));
            pair.update(&typed(LONGER, Some("Read on another page.")));
        },
        |again| pair.remove_the_book(again),
    );
    assert_eq!(pair.texts(), [TYPED, LONGER]);
    let (called, calls) = std::sync::mpsc::channel();
    again.watch_calls(move |call| {
        let _ = called.send(match call {
            Call::SendQueued { .. } => "send",
            Call::BookWithFile { .. } => "file",
            Call::Version { library: Some(_) } => "version",
            _ => return,
        });
    });
    let of_a_check = || {
        assert!(is_connected(&pair.b.client));
        calls.try_iter().collect::<Vec<_>>()
    };
    of_a_check();
    assert_eq!(of_a_check(), ["version"], "one for the two notes");
    add_to_a(&pair, &again, &small_book("Another Road"));
    assert!(of_a_check().contains(&"send"), "after a change");
}

#[test]
fn a_refused_note_does_not_go_to_another_edition_with_the_same_title() {
    let pair = Pair::new();
    let again = pair.type_offline(
        || pair.update(&typed(TYPED, Some(SEEN))),
        |again| pair.remove_the_book(again),
    );
    let mut edition = small_book("The Long Road");
    edition.chapters.pop();
    let book = add_to_a(&pair, &again, &edition);
    assert!(is_connected(&pair.b.client));
    assert_eq!(pair.texts(), [TYPED]);
    assert_eq!(pair.notes(&again, book), []);
}

#[test]
fn two_texts_that_do_not_replace_each_other_both_stay_and_both_go_back() {
    let pair = Pair::new();
    let again = pair.type_offline(
        || {
            pair.update(&typed(TYPED, Some(SEEN)));
            // Typed in another window, which shows the note of before.
            pair.update(&typed("From the other window.", Some(SEEN)));
        },
        |again| pair.remove_the_book(again),
    );
    assert_eq!(pair.texts(), [TYPED, "From the other window."]);
    let book = add_to_a(&pair, &again, &small_book("The Long Road"));
    assert!(is_connected(&pair.b.client));
    assert_eq!(pair.refused(), []);
    let both = format!("{TYPED}\n\nFrom the other window.");
    assert_eq!(pair.notes(&again, book), [Some(both)]);
}

#[test]
fn a_note_that_the_user_took_back_offline_gives_no_message() {
    let pair = Pair::new();
    pair.type_offline(
        || {
            pair.update(&typed(TYPED, Some(SEEN)));
            pair.update(&HighlightChange::note(None).over(Some(TYPED)));
        },
        |again| pair.remove_the_book(again),
    );
    assert_eq!(pair.refused(), []);

    let pair = Pair::new();
    pair.type_offline(
        || {
            pair.update(&typed(TYPED, Some(SEEN)));
            let client = &pair.b.client;
            client
                .delete_highlight(&pair.library, pair.book, &pair.highlight)
                .unwrap();
        },
        |again| pair.remove_the_book(again),
    );
    let books = pair.b.client.take_refused_books().unwrap();
    assert!(books.iter().all(|book| !book.only_notes), "{books:?}");
    assert_eq!(pair.refused(), []);
}

#[test]
fn a_refused_note_stays_when_the_user_leaves_the_other_mac() {
    let pair = Pair::new();
    pair.type_offline(
        || {
            let status = Some(ReadingStatus::Read);
            let client = &pair.b.client;
            client.set_status(&pair.library, pair.book, status).unwrap();
            pair.update(&typed(TYPED, Some(SEEN)));
        },
        |again| pair.remove_the_book(again),
    );
    pair.b.client.use_this_mac().unwrap();
    let notes = pair.b.client.refused_notes().unwrap();
    assert_eq!(notes.len(), 1);
    pair.b
        .client
        .end_refused_notes(std::slice::from_ref(&notes[0].id))
        .unwrap();
    assert_eq!(pair.b.client.refused_notes().unwrap(), []);
}

#[test]
fn an_end_of_the_app_between_the_two_files_gives_the_note_one_time() {
    let pair = Pair::new();
    pair.type_offline(
        || pair.update(&typed(TYPED, Some(SEEN))),
        |again| pair.remove_the_book(again),
    );
    let server = pair.a.server.core().device_id().to_owned();
    let offline = pair.b.paths().app_support.join("Offline");
    let file = offline
        .join(ryn_api::id_folder_name(&server))
        .join("refused.jsonl");
    let settled = std::fs::read_to_string(&file).unwrap();
    let before = settled.replace(",\"in_note\":true", "");
    assert_ne!(before, settled, "{settled}");
    std::fs::write(&file, before).unwrap();
    assert_eq!(pair.texts(), [TYPED]);
    assert!(!file.exists());
}

#[test]
fn a_flush_that_stops_between_two_changes_of_a_highlight_holds_the_first_one_back() {
    let (other, book) = OtherComputer::with_a_book();
    let (library, core) = (&other.library, &other.core);
    let offline = other.offline();
    other.keep(&offline, book);
    offline.open_reader(library, book).unwrap();
    let made = offline.queue_highlight(library, book, &highlight_with(None));
    let made = made.unwrap().id;
    offline
        .queue_update(library, book, &made, &typed(TYPED, None))
        .unwrap();
    core.remove_book(library, book).unwrap();

    let stopped = offline.flush(&Calls::with(core, 2, Fault::AnswerLost));
    assert_eq!(stopped.unwrap_err().kind, ErrorKind::Network);
    assert!(matches!(
        offline.queued().as_slice(),
        [Queued::Update { .. }]
    ));
    let of_highlights = |offline: &Offline| {
        let mut given = Vec::new();
        offline
            .settle_refused(|changes| {
                given = changes;
                Ok(HashSet::new())
            })
            .unwrap();
        given.retain(|new| new.change.changes_highlights_or_bookmarks());
        given.len()
    };
    assert_eq!(of_highlights(&offline), 0);
    offline.flush(&Calls::to(core)).unwrap();
    assert_eq!(of_highlights(&offline), 2);
}

#[test]
fn a_take_leaves_a_refused_text_that_is_in_no_note_yet() {
    let (other, book) = OtherComputer::with_a_book();
    let (library, core) = (&other.library, &other.core);
    let new = highlight_with(Some(SEEN));
    let id = core.create_highlight(library, book, &new).unwrap().id;
    let offline = other.offline();
    other.keep(&offline, book);
    let change = typed(TYPED, Some(SEEN));
    offline.queue_update(library, book, &id, &change).unwrap();
    core.remove_book(library, book).unwrap();

    // A poll looks for new refused changes, then the flush refuses this one and empties the queue,
    // then the poll takes.
    let none = |new: Vec<Marked>| panic!("nothing is refused yet: {new:?}");
    offline.settle_refused(none).unwrap();
    offline.flush(&Calls::to(core)).unwrap();
    assert!(offline.queued().is_empty());
    assert_eq!(offline.take_refused().unwrap(), []);

    let full = offline.settle_refused(|_| Err(ApiError::other("the disk is full")));
    assert!(full.is_err());
    assert_eq!(offline.take_refused().unwrap(), []);

    let mut texts = Vec::new();
    offline
        .settle_refused(|new| {
            for Marked { change, .. } in &new {
                if let Queued::Update { change, .. } = change {
                    texts.push(change.note.clone().flatten());
                }
            }
            Ok(new.into_iter().map(|new| new.mark).collect())
        })
        .unwrap();
    assert_eq!(texts, [Some(TYPED.to_owned())]);
    let taken = offline.take_refused().unwrap();
    assert!(taken.iter().all(|taken| taken.in_note == Some(true)));
    assert_eq!(taken.len(), 1);
}
