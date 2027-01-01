use ryn_api::{BookId, LibraryId};

use super::*;

fn note(id: &str, server: &str, title: Option<&str>) -> RefusedNote {
    RefusedNote {
        id: id.to_owned(),
        server_id: server.to_owned(),
        server_name: format!("The {server}"),
        library: LibraryId("main".to_owned()),
        book: BookId(1),
        title: title.map(str::to_owned),
        text: format!("Text\n{id}."),
        highlight: None,
    }
}

fn shown(notes: &RefusedNotes) -> (String, Vec<String>, Vec<String>) {
    let shown = notes.shown().expect("a message");
    (shown.message, shown.texts, shown.ids)
}

#[test]
fn the_message_of_one_note_names_its_book() {
    let mut notes = RefusedNotes::default();
    assert!(notes.apply_polled(vec![note("a", "iMac", Some("Walden"))]));
    let (message, texts, ids) = shown(&notes);
    assert_eq!(
        message,
        "The iMac did not take the note that you wrote offline in Walden. It stays here until you \
         copy or dismiss it."
    );
    assert_eq!(texts, ["Text a."]);
    assert_eq!(ids, ["a"]);
    assert!(!notes.apply_polled(vec![note("a", "iMac", Some("Walden"))]));
}

#[test]
fn the_notes_of_one_computer_show_at_a_time() {
    let mut notes = RefusedNotes::default();
    notes.apply_polled(vec![
        note("a", "iMac", None),
        note("b", "Mini", None),
        note("c", "iMac", None),
    ]);
    let (message, texts, ids) = shown(&notes);
    assert!(
        message.starts_with("The iMac did not take 2 notes"),
        "{message}"
    );
    assert_eq!(texts, ["Text a.", "Text c."]);
    assert_eq!(ids, ["a", "c"]);
    notes.begin_end(&ids);
    assert_eq!(shown(&notes).2, ["b"]);
}

#[test]
fn a_poll_that_began_before_the_end_does_not_show_the_note_again() {
    let mut notes = RefusedNotes::default();
    let polled = vec![note("a", "iMac", None)];
    notes.apply_polled(polled.clone());
    notes.begin_end(&["a".to_owned()]);
    assert_eq!(notes.shown(), None);
    notes.apply_polled(polled);
    assert_eq!(notes.shown(), None);
}

#[test]
fn a_note_that_the_disk_keeps_after_a_failed_end_shows_again() {
    let mut notes = RefusedNotes::default();
    let polled = vec![note("a", "iMac", None)];
    notes.apply_polled(polled.clone());
    notes.begin_end(&["a".to_owned()]);
    notes.end_failed(&["a".to_owned()]);
    assert!(notes.apply_polled(polled));
    assert_eq!(shown(&notes).2, ["a"]);
}
