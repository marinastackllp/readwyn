use std::path::Path;
use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{
    Annotation, AnnotationKind, BookId, ErrorKind, HighlightChange, HighlightColor, Level,
    LibraryId, PendingChanges, ReadingPosition, ReadingStatus, RefusedBook,
};
use ryn_client::offline::{Offline, Queued};
use ryn_core::Core;

use crate::other_computer::{Calls, Fault, OtherComputer, highlight_with};
use crate::two_computers::{Computer, is_connected, small_book};

const READ: Option<ReadingStatus> = Some(ReadingStatus::Read);

fn books_of(changes: &[Queued]) -> Vec<BookId> {
    let book = |change: &Queued| match change {
        Queued::Status { book, .. } => *book,
        other => panic!("{other:?}"),
    };
    changes.iter().map(book).collect()
}

#[test]
fn a_change_that_the_server_refused_comes_once_also_after_a_flush_that_stopped() {
    let (other, gone) = OtherComputer::with_a_book();
    let kept = other.add(&small_book("Another Road"));
    let offline = other.offline();
    for book in [gone, kept] {
        offline.queue_status(&other.library, book, READ).unwrap();
    }
    other.core.remove_book(&other.library, gone).unwrap();

    let first = Calls::with(&other.core, 1, Fault::AnswerLost);
    assert_eq!(offline.flush(&first).unwrap_err().kind, ErrorKind::Network);
    assert_eq!(books_of(&offline.queued()), [kept]);
    offline.flush(&Calls::to(&other.core)).unwrap();

    assert!(offline.queued().is_empty());
    let detail = other.core.book(&other.library, kept).unwrap();
    assert_eq!(detail.row.status, READ, "the change after the refused one");
    assert_eq!(books_of(&offline.take_refused().unwrap()), [gone]);
    offline.flush(&Calls::to(&other.core)).unwrap();
    assert_eq!(offline.take_refused().unwrap(), [], "a second time");
}

fn flush_around_a_damaged_file(
    other: &OtherComputer,
    offline: &Offline,
    file: &Path,
    damaged: &[u8],
) -> Arc<Core> {
    let whole = std::fs::read(file).ok();
    // The close of a reading that the server does not know can go before the fault.
    let waiting = || {
        let mut changes = offline.queued();
        changes.retain(|change| !matches!(change, Queued::Close { .. }));
        changes
    };
    let before = waiting();
    std::fs::write(file, damaged).unwrap();
    let stopped = offline.flush(&*other.started_again());
    assert!(stopped.is_err(), "the flush went on: {}", file.display());
    assert_eq!(waiting(), before, "{}", file.display());

    match whole {
        Some(whole) => std::fs::write(file, whole).unwrap(),
        None => std::fs::remove_file(file).unwrap(),
    }
    let server = other.started_again();
    offline.flush(&*server).unwrap();
    assert!(offline.queued().is_empty());
    assert_eq!(offline.take_refused().unwrap(), []);
    server
}

fn note_goes_around(damage: impl Fn(&OtherComputer) -> (std::path::PathBuf, Vec<u8>)) {
    const NOTE: &str = "Written on the train.";
    let (other, book) = OtherComputer::with_a_book();
    let offline = other.offline();
    other.keep(&offline, book);
    offline.open_reader(&other.library, book).unwrap();
    offline
        .queue_highlight(&other.library, book, &highlight_with(Some(NOTE)))
        .unwrap();
    offline.close_reader(&other.library, book);

    let (file, damaged) = damage(&other);
    let server = flush_around_a_damaged_file(&other, &offline, &file, &damaged);
    let notes = server.book(&other.library, book).unwrap().annotations;
    let notes: Vec<_> = notes.iter().map(|a| a.note.as_deref()).collect();
    assert_eq!(notes, [Some(NOTE)], "{}", file.display());
}

#[test]
fn a_change_waits_while_the_server_cannot_read_the_entry_of_its_library() {
    for lost_keys in [&["data_folder"][..], &["data_folder", "id"][..]] {
        note_goes_around(|other| {
            let file = other.paths.registry_file();
            let list = std::fs::read(&file).unwrap();
            let mut list: serde_json::Value = serde_json::from_slice(&list).unwrap();
            for entry in list["libraries"].as_array_mut().unwrap() {
                for key in lost_keys {
                    entry.as_object_mut().unwrap().remove(*key).unwrap();
                }
            }
            (file, serde_json::to_vec(&list).unwrap())
        });
    }
}

const COMMIT_FILE: &str = "log/compaction.commit";

#[test]
fn a_change_waits_while_the_library_on_the_server_does_not_open() {
    note_goes_around(|other| {
        let libraries = other.core.libraries().unwrap();
        (libraries[0].data_folder.join(COMMIT_FILE), b"{".to_vec())
    });
}

#[test]
fn a_saved_word_waits_while_my_words_on_the_server_does_not_open() {
    let other = OtherComputer::new();
    let offline = other.offline();
    let words = ["umbral", "forlornness"].map(str::to_owned);
    let book = BookId(1);
    other
        .core
        .save_word(&words[0], &other.library, book)
        .unwrap();
    offline.queue_word(&words[1], &other.library, book).unwrap();

    let file = other.paths.words_folder().join(COMMIT_FILE);
    let server = flush_around_a_damaged_file(&other, &offline, &file, b"{");
    assert_eq!(server.words_saved(&words).unwrap(), [true, true]);
}

#[test]
fn a_page_turn_of_a_book_whose_file_does_not_open_holds_back_no_other_change() {
    type Damage = fn(&Path) -> std::io::Result<()>;
    let damages: [(&str, Damage); 2] = [
        ("damaged", |file| std::fs::write(file, b"no ZIP")),
        ("gone", |file| std::fs::remove_file(file)),
    ];
    for (name, damage) in damages {
        let (other, read) = OtherComputer::with_a_book();
        let library = &other.library;
        let finished = other.add(&small_book("Another Road"));
        let detail = other.core.book(library, read).unwrap();
        let file = &detail.reading_epub().unwrap().path;
        let reader = other.core.reader_book(library, read).unwrap();
        let place = ReadingPosition::new(reader.chapters[0].clone(), 7);
        let offline = other.offline();
        offline.queue_position(library, read, &place).unwrap();
        offline.queue_status(library, finished, READ).unwrap();
        let whole = std::fs::read(file).unwrap();
        damage(file).unwrap();

        let server = other.started_again();
        offline.flush(&*server).unwrap();
        let status = server.book(library, finished).unwrap().row.status;
        assert_eq!(status, READ, "{name}");
        assert_eq!(offline.take_refused().unwrap(), [], "{name}");
        assert!(offline.queued().is_empty(), "{name}: a change waits");
        std::fs::write(file, whole).unwrap();
        let reader = server.reader_book(library, read).unwrap();
        assert_eq!(reader.position, Some(place), "{name}: the place is lost");
    }
}

fn refused(library: &LibraryId, book: BookId, title: &str) -> RefusedBook {
    RefusedBook {
        library: library.clone(),
        book,
        title: Some(title.into()),
    }
}

#[test]
fn the_client_names_each_refused_book_once_with_its_title() {
    let (a, b) = (Computer::new(), Computer::new());
    let (library, book) = a.library_with(&small_book("The Long Road"));
    b.pair_with(&a, Level::Reading);
    b.client.book(&library, book).unwrap();
    let away = a.go_away();
    b.client.set_status(&library, book, READ).unwrap();
    b.client.record_progress(&library, book, 80.0).unwrap();
    let waiting = b.client.pending_changes().unwrap();
    assert_ne!(waiting, PendingChanges::default());

    let again = away.come_back();
    again.core().remove_book(&library, book).unwrap();
    assert!(is_connected(&b.client));
    let waiting = b.client.pending_changes().unwrap();
    assert_eq!(waiting, PendingChanges::default());
    assert_eq!(
        b.client.take_refused_books().unwrap(),
        [refused(&library, book, "The Long Road")]
    );
    assert_eq!(b.client.take_refused_books().unwrap(), [], "a second time");
}

#[test]
fn the_app_names_the_books_whose_changes_a_command_sent_and_the_other_mac_refused() {
    let (a, b) = (Computer::new(), Computer::new());
    let (library, gone) = a.library_with(&small_book("The Long Road"));
    let kept = a.add(&library, &small_book("Another Road"));
    b.pair_with(&a, Level::Reading);
    b.client.book(&library, gone).unwrap();
    let away = a.go_away();
    b.client.set_status(&library, gone, READ).unwrap();
    let again = away.come_back();
    again.core().remove_book(&library, gone).unwrap();

    let command = b.another_client();
    command.set_status(&library, kept, READ).unwrap();
    let waiting = command.pending_changes().unwrap();
    assert_eq!(waiting, PendingChanges::default());

    let app = b.another_client();
    assert!(is_connected(&app));
    assert_eq!(
        app.take_refused_books().unwrap(),
        [refused(&library, gone, "The Long Road")]
    );
    assert_eq!(b.another_client().take_refused_books().unwrap(), []);
}

const SEEN: &str = "Seen on both.";
const TYPED: &str = "Typed on the train.";

fn typed() -> HighlightChange {
    HighlightChange::note(Some(TYPED.into())).over(Some(SEEN))
}

#[test]
fn a_note_typed_offline_brings_back_the_highlight_that_the_other_mac_deleted() {
    let (a, b) = (Computer::new(), Computer::new());
    let (library, book) = a.library_with(&small_book("The Long Road"));
    b.pair_with(&a, Level::Reading);
    let new = highlight_with(Some(SEEN));
    let id = a.client.create_highlight(&library, book, &new).unwrap().id;
    let seen = b.client.book(&library, book).unwrap();
    let seen = seen.into_highlight(&id).unwrap();
    let away = a.go_away();
    b.client
        .update_highlight(&library, book, &id, &typed())
        .unwrap();

    let again = away.come_back();
    let core = again.core();
    core.delete_highlight(&library, book, &id).unwrap();
    assert!(is_connected(&b.client));
    let waiting = b.client.pending_changes().unwrap();
    assert_eq!(waiting, PendingChanges::default());
    let stored = core.book(&library, book).unwrap().into_highlight(&id);
    let stored = stored.expect("the highlight is back with the note");
    let with_the_note = [Annotation {
        kind: AnnotationKind::Note,
        note: Some(TYPED.into()),
        modified: stored.modified,
        ..seen
    }];
    assert_eq!([stored], with_the_note);
    assert_eq!(b.client.take_refused_books().unwrap(), []);
    let shown = |computer: &Computer| computer.client.book(&library, book).unwrap().annotations;
    assert_eq!(shown(&b), with_the_note);
    again.release();
    assert_eq!(shown(&b), with_the_note, "in the copy");
}

/// The other computer changes the note to `last` and deletes the highlight. Gives the highlight
/// after the flush, and the number of the refused changes.
fn after_a_delete(last: &str, changes: &[HighlightChange]) -> (Option<Annotation>, usize) {
    let (other, book) = OtherComputer::with_a_book();
    let (library, core) = (&other.library, &other.core);
    let new = highlight_with(Some(SEEN));
    let id = core.create_highlight(library, book, &new).unwrap().id;
    let offline = other.offline();
    other.keep(&offline, book);
    for change in changes {
        offline.queue_update(library, book, &id, change).unwrap();
    }
    let last = HighlightChange::note(Some(last.into())).over(Some(SEEN));
    core.update_highlight(library, book, &id, &last).unwrap();
    core.delete_highlight(library, book, &id).unwrap();
    offline.flush(&Calls::to(core)).unwrap();
    assert!(offline.queued().is_empty());
    let stored = core.book(library, book).unwrap().into_highlight(&id);
    (stored, offline.take_refused().unwrap().len())
}

#[test]
fn a_highlight_that_comes_back_keeps_the_last_note_of_the_other_mac_above_the_typed_one() {
    let pink = HighlightChange {
        color: Some(HighlightColor::Pink),
        ..typed()
    };
    let longer = HighlightChange::note(Some(format!("{TYPED} Longer."))).over(Some(TYPED));
    let (stored, refused) = after_a_delete("Written at home.", &[pink, longer]);
    let stored = stored.expect("the highlight is back");
    let both = format!("Written at home.\n\n{TYPED} Longer.");
    assert_eq!(stored.note, Some(both));
    assert_eq!(stored.color, HighlightColor::Pink);
    assert_eq!(refused, 0);
}

#[test]
fn a_change_without_a_typed_text_does_not_bring_back_a_deleted_highlight() {
    for change in [
        HighlightChange::color(HighlightColor::Pink),
        HighlightChange::note(None).over(Some(SEEN)),
        HighlightChange::note(Some(" \n".into())).over(Some(SEEN)),
    ] {
        let after = after_a_delete(SEEN, std::slice::from_ref(&change));
        assert_eq!(after, (None, 1), "{change:?}");
    }
}

#[test]
fn a_typed_note_that_goes_again_does_not_undo_a_later_delete() {
    let (other, book) = OtherComputer::with_a_book();
    let (library, core) = (&other.library, &other.core);
    let new = highlight_with(Some(SEEN));
    let id = core.create_highlight(library, book, &new).unwrap().id;
    let offline = other.offline();
    offline.queue_update(library, book, &id, &typed()).unwrap();
    core.delete_highlight(library, book, &id).unwrap();
    let highlight = || core.book(library, book).unwrap().into_highlight(&id);

    let first = Calls::with(core, 0, Fault::AnswerLost);
    assert_eq!(offline.flush(&first).unwrap_err().kind, ErrorKind::Network);
    let note = highlight().expect("the highlight is back").note;
    assert_eq!(note.as_deref(), Some(TYPED));
    core.delete_highlight(library, book, &id).unwrap();
    offline.flush(&Calls::to(core)).unwrap();
    assert!(offline.queued().is_empty());
    assert_eq!(highlight(), None);
}

#[test]
fn a_note_saved_while_the_other_mac_is_there_does_not_bring_back_a_deleted_highlight() {
    let (a, b) = (Computer::new(), Computer::new());
    let (library, book) = a.library_with(&small_book("The Long Road"));
    b.pair_with(&a, Level::Reading);
    let new = highlight_with(Some(SEEN));
    let id = a.client.create_highlight(&library, book, &new).unwrap().id;
    a.client.delete_highlight(&library, book, &id).unwrap();
    let saved = b.client.update_highlight(&library, book, &id, &typed());
    assert_eq!(saved.unwrap_err().kind, ErrorKind::NotFound);
    let highlights = a.client.book(&library, book).unwrap().annotations;
    assert_eq!(highlights, []);
}
