//! The messages that name a direction of a sync ("Device → Readwyn") in a sentence, as the
//! app makes them, for the tests of the fault W15 in each language (`docs/ui/text.md`, "The
//! check of the screens in each language"): a line never breaks inside the name of a
//! direction. Each test binary of a language sets its language first, then reads [`texts`].

use std::collections::BTreeMap;
use std::path::PathBuf;

use ryn_api::devices::KnownDevice;
use ryn_api::{
    BookDetail, BookId, BookRow, BookVoice, DeviceBackup, DeviceContents, DeviceFile,
    DeviceFileFormat, DeviceInfo, DeviceKind, LibraryId, PartialBackend, SyncDirection, Timestamp,
    VoiceSource,
};
use ryn_view::book::state::BookTarget;
use ryn_view::book::sync_first::{DeviceCopy, DeviceCopyRequest, send_again};
use ryn_view::settings::backups::BackupsState;
use ryn_view::state::ViewState;
use ryn_view::sync::state::DeviceOption;
use ryn_view::sync::{device_option_rows, directions_whole_message};

const MOUNT: &str = "/Volumes/KOBOeReader";
const CLARA_ID: &str = "1A2B3C4D-0000-4000-8000-000000000001";

/// True if a line of GPUI never breaks inside `text`: no space where a line breaks, and a
/// word joiner beside each place of a break between two characters.
pub fn stays_whole(text: &str) -> bool {
    const JOINER: char = '\u{2060}';
    !text.chars().any(ryn_text::line_break::breaks_at_space)
        && ryn_text::line_break::break_points(text)
            .into_iter()
            .all(|at| text[..at].ends_with(JOINER) || text[at..].starts_with(JOINER))
}

/// Each message of the app that names a direction in a sentence: its key, the direction
/// that it names, and its text as the app shows it.
pub fn texts() -> Vec<(&'static str, SyncDirection, String)> {
    let (send_again_text, remove_text) = book_alerts();
    vec![
        (
            "book-send-again-text",
            SyncDirection::FromDevice,
            send_again_text,
        ),
        (
            "book-remove-device-text",
            SyncDirection::FromDevice,
            remove_text,
        ),
        (
            "book-sync-first-failed",
            SyncDirection::FromDevice,
            sync_first_failed(),
        ),
        (
            "book-progress-note-device",
            SyncDirection::ToDevice,
            ryn_view::book::progress_note(false, Some("Kobo")),
        ),
        (
            "sync-rules-device-app-leaves-out-status",
            SyncDirection::FromDevice,
            keep_finished_hint(),
        ),
        (
            "settings-ereaders-restore-sync-text",
            SyncDirection::FromDevice,
            restore_text(),
        ),
        // The words of `ryn-ui`: the empty My Words and the note of "Keep finished books" of
        // Settings › E-readers.
        (
            "notebook-no-words-help-sync",
            SyncDirection::FromDevice,
            directions_whole_message(ryn_text::text!("notebook-no-words-help-sync")).to_owned(),
        ),
        (
            "settings-ereaders-device-app-leaves-books-that",
            SyncDirection::FromDevice,
            directions_whole_message(ryn_text::text!(
                "settings-ereaders-device-app-leaves-books-that"
            ))
            .to_owned(),
        ),
    ]
}

fn middlemarch() -> BookDetail {
    BookDetail {
        spine: None,
        file_spine: false,
        narrated: false,
        row: BookRow {
            id: BookId(1),
            title: "Middlemarch".into(),
            authors: vec!["George Eliot".into()],
            series: None,
            status: None,
            shelves: vec![],
            rating: None,
            percent_read: None,
            last_read: None,
            date_added: Timestamp(0),
            languages: vec!["eng".into()],
            formats: vec![],
            readable: true,
            cover_path: None,
            thumb_path: None,
            highlights: 0,
            notes: 0,
            series_group: None,
        },
        description: None,
        publisher: None,
        pubdate: None,
        identifiers: BTreeMap::new(),
        genres: vec![],
        tags: vec![],
        page_count: None,
        page_count_estimated: false,
        word_count: None,
        time_spent_seconds: None,
        rest_of_book_estimate_seconds: None,
        review: None,
        reads: vec![],
        annotations: vec![],
        bookmarks: vec![],
        files: vec![],
        extra: BTreeMap::new(),
        voice: BookVoice {
            automatic: Some("en-GB".into()),
            source: Some(VoiceSource::Spelling),
            chosen: None,
        },
        review_spoilers: false,
        service_reviews: Vec::new(),
        service_progress: Vec::new(),
        word_count_at: None,
        metadata_fetched: None,
        origin: Default::default(),
        time_left_seconds: None,
        comic: None,
        section: Default::default(),
    }
}

/// The Kobo Clara 2E at `MOUNT`.
fn clara() -> DeviceInfo {
    DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: MOUNT.into(),
        model: Some("Kobo Clara 2E".into()),
        id: Some(CLARA_ID.into()),
        key: Some(format!("kobo:{CLARA_ID}")),
        kind: DeviceKind::Kobo,
        ..Default::default()
    }
}

/// The texts of the alerts "Send to device again" and "Remove from device" of Middlemarch
/// on the Kobo Clara 2E.
fn book_alerts() -> (String, String) {
    let mut state = ViewState::default();
    state.library.current = Some(LibraryId("a".into()));
    state.book.selected = Some(BookId(1));
    let asked = state.detail_request(BookId(1)).expect("a library is open");
    state.apply_book_detail(&asked, Some(middlemarch()));
    state.sync.devices = vec![clara()];
    state.sync.device_contents = Some(DeviceContents {
        in_library: vec![BookId(1)],
        ..Default::default()
    });
    assert!(state.ask_send_again(), "the alert of Send to device again");
    let (_, send_again_text) = state.book_send_again_alert().expect("the alert");
    state.cancel_send_again();
    state.book.ask_device_removal(DeviceFile {
        key: format!("kobo:{CLARA_ID}"),
        device_name: "Kobo Clara 2E".into(),
        mount: MOUNT.into(),
        path: "Readwyn/Middlemarch.kepub.epub".into(),
        format: DeviceFileFormat::Kepub,
        size: 1_900_000,
        sent: None,
    });
    let (_, remove_text) = state.book_remove_device_alert().expect("the alert");
    (send_again_text, remove_text)
}

/// A backend that answers no call: the sync before a send fails.
struct NoAnswer;

impl PartialBackend for NoAnswer {}

/// The error of a send whose sync Device → Readwyn first fails.
fn sync_first_failed() -> String {
    let request = DeviceCopyRequest {
        copy: DeviceCopy {
            target: BookTarget {
                library: LibraryId("a".into()),
                book: BookId(1),
            },
            device_name: "Kobo Clara 2E".into(),
            mount: PathBuf::from(MOUNT),
            key: Some(format!("kobo:{CLARA_ID}")),
        },
        sync_first: true,
    };
    send_again(&NoAnswer, &request)
        .expect_err("the sync first fails")
        .message
}

/// The hint of "Keep finished books" of the options of a Kobo on the Sync page.
fn keep_finished_hint() -> String {
    device_option_rows(&clara(), None)
        .into_iter()
        .find(|row| row.option == DeviceOption::KeepFinished)
        .expect("a Kobo has the option")
        .hint
        .to_owned()
}

/// The text of the alert that restores a backup of the Kobo Clara 2E, with the sync first.
fn restore_text() -> String {
    let mut backups = BackupsState::default();
    let name = "2026-12-03T20-19-47Z.1a2b3c4d";
    backups.apply_list(Ok(vec![DeviceBackup {
        name: name.into(),
        kind: DeviceKind::Kobo,
        device: Some("1a2b3c4d".into()),
        time: "2026-12-03T20-19-47Z".into(),
        files: vec!["KoboReader.sqlite".into()],
    }]));
    let ereaders = [KnownDevice {
        key: format!("kobo:{CLARA_ID}"),
        name: "Kobo Clara 2E".into(),
        custom_name: None,
        model: Some("Kobo Clara 2E".into()),
        volume: "KOBOeReader".into(),
        art: None,
        first_synced: Timestamp(0),
        last_synced: None,
        books: 3,
        connected: None,
    }];
    assert!(
        backups.ask_restore(name, &ereaders, &[clara()]),
        "the alert"
    );
    let now = Timestamp::parse_rfc3339("2026-12-08T15:00:00Z").unwrap();
    let alert = backups
        .restore_alert(Some(&LibraryId("home".into())), now, 0)
        .expect("the alert");
    assert!(alert.sync_first);
    alert.text
}
