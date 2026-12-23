//! A switch of the library closes each sheet and alert that belongs to a book or to the
//! library before: the sheet "Create audiobook", the alerts of "Remove…" of the book and
//! of its audiobook, the review of a device sync, and the reviews of "Find better covers"
//! and "Fetch missing details". Else the sheet or the alert shows over the library after
//! the switch, and its button acts there: for example "Create audiobook" writes the voice
//! that the user picked for one book as the voice of a book of the other library.

use std::path::PathBuf;

use ryn_api::{
    AudiobookState, BookId, DeviceOptions, LibraryId, LibraryInfo, SyncDirection, SyncPreview,
    VoiceOption, VoiceQuality,
};
use ryn_view::state::{Screen, SyncDialog, SyncPreviewReply, ViewState};

fn voice(id: &str, name: &str) -> VoiceOption {
    VoiceOption {
        id: id.to_owned(),
        name: name.to_owned(),
        tag: "en-US".to_owned(),
        accent: "American".to_owned(),
        quality: VoiceQuality::Natural,
        pack: "natural".to_owned(),
        ready: true,
        prepares_ahead: false,
    }
}

/// No audiobook yet; the book reads with Heart, and Heart and Michael are ready.
fn no_audiobook() -> AudiobookState {
    let voices = vec![
        voice("natural-heart", "Heart"),
        voice("natural-michael", "Michael"),
    ];
    AudiobookState::None {
        voice: voices.first().cloned(),
        voices,
        automatic: false,
        kept: None,
    }
}

fn novels() -> LibraryId {
    LibraryId("novels".into())
}

fn work() -> LibraryId {
    LibraryId("work".into())
}

fn info(id: LibraryId, name: &str) -> LibraryInfo {
    LibraryInfo {
        id,
        name: name.into(),
        data_folder: PathBuf::from(format!("/libraries/{name}")),
    }
}

fn preview() -> SyncPreview {
    SyncPreview {
        id: 7,
        direction: SyncDirection::ToDevice,
        device_name: "Kobo Libra 2".into(),
        rows: Vec::new(),
        notes: Vec::new(),
        left_out: Vec::new(),
        left_out_rows: Vec::new(),
        unread_highlights: Vec::new(),
        notice: None,
    }
}

/// The state of "novels" with each sheet and alert of a book or of the library open.
fn every_sheet_open() -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(novels());
    state.open_book(BookId(5));
    let asked = state.book_target().expect("a book shows");
    let _ = state.apply_audiobook(&asked, no_audiobook());
    assert!(state.book.ask_audiobook_voice(BookId(5)), "precondition");
    state.book.confirm_audiobook_removal = true;
    state.book.ask_removal();
    state.sync.dialog = Some(SyncDialog::new(preview()));
    state.find_covers.reviewing = true;
    state.fetch_details.reviewing = true;
    assert!(state.shows_library_sheet(), "precondition");
    state
}

fn assert_closed(state: &ViewState) {
    assert_eq!(
        state.book.audiobook_voice, None,
        "the sheet \"Create audiobook\""
    );
    assert!(
        !state.book.confirm_audiobook_removal,
        "the alert of \"Remove…\" of the audiobook"
    );
    assert!(
        !state.book.confirm_remove,
        "the alert of \"Remove from library…\""
    );
    assert!(state.sync.dialog.is_none(), "the review of a device sync");
    assert!(
        !state.find_covers.reviewing,
        "the review of \"Find better covers\""
    );
    assert!(
        !state.fetch_details.reviewing,
        "the review of \"Fetch missing details\""
    );
    assert!(!state.shows_library_sheet());
}

#[test]
fn the_voice_sheet_of_a_book_of_the_library_before_a_switch_does_not_open_over_the_other_library() {
    let mut state = ViewState::default();
    state.library.current = Some(novels());

    // The book screen of book 5 of "novels". Its audiobook state loads: none, read by Heart.
    state.open_book(BookId(5));
    let asked = state.book_target().expect("a book shows");
    let _ = state.apply_audiobook(&asked, no_audiobook());

    // "Create audiobook…" of the "…" menu: the sheet asks which voice reads
    // (`LibraryWindow::create_audiobook_item`). The user picks Michael for book 5.
    assert!(state.book.ask_audiobook_voice(BookId(5)), "precondition");
    state.book.pick_audiobook_voice("natural-michael");

    // The user presses ⌘2 with the sheet open (`LibraryWindow::library_at` →
    // `ViewState::choose_library`), and opens book 9 of "work". Its audiobook state loads:
    // none, read by Heart.
    let _ = state.choose_library(work());
    state.open_book(BookId(9));
    assert_eq!(state.screen, Screen::Book, "precondition");
    let own = state.book_target().expect("a book shows");
    assert_eq!(own.library, work(), "precondition");
    let _ = state.apply_audiobook(&own, no_audiobook());

    // `LibraryWindow::render_audiobook_voice` draws the sheet while `audiobook_voice` is
    // set, the book screen shows, and the shown book has no audiobook.
    assert_eq!(
        state.book.audiobook_voice, None,
        "the sheet \"Create audiobook\" opens by itself over book 9 of \"work\", with Michael \
         (the voice picked for book 5 of \"novels\") checked"
    );
    // "Create audiobook" of that sheet (`LibraryWindow::create_audiobook_in_picked`).
    assert_eq!(
        state.book.take_audiobook_voice(BookId(9)),
        None,
        "\"Create audiobook\" of the sheet writes Michael, the voice picked for book 5 of \
         \"novels\", as the voice of book 9 of \"work\""
    );
}

#[test]
fn the_remove_alert_of_an_audiobook_of_the_library_before_a_switch_does_not_open_over_the_other_library()
 {
    let mut state = ViewState::default();
    state.library.current = Some(novels());

    // Book 5 of "novels" has an audiobook. The user presses its "Remove…": the alert asks
    // (`LibraryWindow::render_audiobook`).
    state.open_book(BookId(5));
    let asked = state.book_target().expect("a book shows");
    let ready = AudiobookState::Ready {
        bytes: 290_000_000,
        voice: "natural-heart".into(),
    };
    let _ = state.apply_audiobook(&asked, ready.clone());
    state.book.confirm_audiobook_removal = true;

    // ⌘2 with the alert open, and book 9 of "work", which has its own audiobook, opens.
    let _ = state.choose_library(work());
    state.open_book(BookId(9));
    let own = state.book_target().expect("a book shows");
    let _ = state.apply_audiobook(&own, ready);

    // `LibraryWindow::render_audiobook_alert` draws the alert while the flag is set, the
    // book screen shows, and the shown book has a ready audiobook.
    assert!(
        !state.book.confirm_audiobook_removal,
        "the alert \"Remove the audiobook of ...?\" opens by itself over book 9 of \"work\", \
         and its Remove deletes the audiobook of book 9"
    );
}

#[test]
fn a_switch_of_the_library_closes_each_sheet_and_alert_of_the_library_before() {
    let mut state = every_sheet_open();
    let _ = state.choose_library(work());
    assert_closed(&state);
}

#[test]
fn a_removal_of_the_current_library_closes_each_sheet_and_alert_of_it() {
    // Another window removed "novels": the libraries load again without it, and "work"
    // shows (`ViewState::set_libraries`).
    let mut state = every_sheet_open();
    state.set_libraries(vec![info(work(), "Work")]);
    assert_eq!(state.library.current, Some(work()), "precondition");
    assert_closed(&state);
}

#[test]
fn a_choice_of_the_library_that_shows_keeps_its_sheets() {
    let mut state = every_sheet_open();
    let _ = state.choose_library(novels());
    assert!(state.book.audiobook_voice.is_some());
    assert!(state.sync.dialog.is_some());
    assert!(state.find_covers.reviewing);
}

#[test]
fn a_late_preview_of_a_sync_of_the_library_before_a_switch_opens_no_review() {
    let mut state = ViewState::default();
    state.library.current = Some(novels());
    // The user asks for the review of a sync of "novels", then presses ⌘2 before the
    // preview comes.
    let device = PathBuf::from("/Volumes/KOBOeReader");
    let asked = state
        .sync
        .preview_request(
            Some(novels()),
            device.clone(),
            SyncDirection::ToDevice,
            None,
        )
        .expect("a preview of \"novels\"");
    let _ = state.choose_library(work());
    let reply = SyncPreviewReply {
        preview: preview(),
        rows: Vec::new(),
        options: DeviceOptions::default(),
    };
    state.apply_sync_preview(&asked, reply.clone());
    assert!(
        state.sync.dialog.is_none(),
        "the review of a sync of \"novels\" opens over \"work\", and its Apply syncs \"work\""
    );

    // The preview of the library that shows opens the review.
    let asked = state
        .sync
        .preview_request(Some(work()), device, SyncDirection::ToDevice, None)
        .expect("a preview of \"work\"");
    state.apply_sync_preview(&asked, reply);
    assert!(state.sync.dialog.is_some());
}
