use std::path::PathBuf;

use ryn_api::{
    AudiobookState, BookId, DeviceOptions, LibraryId, LibraryInfo, SyncDirection, SyncPreview,
    VoiceOption, VoiceQuality,
};
use ryn_view::state::{SyncDialog, SyncPreviewReply, ViewState};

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
        min_words: 0,
    }
}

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
        placed_highlights: 0,
        notice: None,
    }
}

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
    state.covers_of(&novels()).reviewing = true;
    state.details_of(&novels()).reviewing = true;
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
        state.find_covers.values().all(|run| !run.reviewing),
        "the review of \"Find better covers\""
    );
    assert!(
        state.fetch_details.values().all(|run| !run.reviewing),
        "the review of \"Fetch missing details\""
    );
    assert!(!state.shows_library_sheet());
}

#[test]
fn a_switch_of_the_library_closes_each_sheet_and_alert_of_the_library_before() {
    let mut state = every_sheet_open();
    let _ = state.choose_library(work());
    assert_closed(&state);

    state.open_book(BookId(9));
    let own = state.book_target().expect("a book shows");
    let _ = state.apply_audiobook(&own, no_audiobook());
    assert_closed(&state);
}

#[test]
fn a_removal_of_the_current_library_closes_each_sheet_and_alert_of_it() {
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
    assert!(state.covers_of(&novels()).reviewing);
}

#[test]
fn a_late_preview_of_a_sync_of_the_library_before_a_switch_opens_no_review() {
    let mut state = ViewState::default();
    state.library.current = Some(novels());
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

    let asked = state
        .sync
        .preview_request(Some(work()), device, SyncDirection::ToDevice, None)
        .expect("a preview of \"work\"");
    state.apply_sync_preview(&asked, reply);
    assert!(state.sync.dialog.is_some());
}
