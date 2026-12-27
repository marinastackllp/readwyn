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

pub fn stays_whole(text: &str) -> bool {
    const JOINER: char = '\u{2060}';
    !text.chars().any(ryn_text::line_break::breaks_at_space)
        && ryn_text::line_break::break_points(text)
            .into_iter()
            .all(|at| text[..at].ends_with(JOINER) || text[at..].starts_with(JOINER))
}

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
        guest_sees: None,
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
            reviewed: false,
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
        other_program: false,
    });
    let (_, remove_text) = state.book_remove_device_alert().expect("the alert");
    (send_again_text, remove_text)
}

struct NoAnswer;

impl PartialBackend for NoAnswer {}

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
            other_program: false,
            stays: false,
        },
        sync_first: true,
    };
    send_again(&NoAnswer, &request)
        .expect_err("the sync first fails")
        .message
}

fn keep_finished_hint() -> String {
    device_option_rows(&clara(), None)
        .into_iter()
        .find(|row| row.option == DeviceOption::KeepFinished)
        .expect("a Kobo has the option")
        .hint
        .to_owned()
}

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
        .restore_alert(Some(&LibraryId("home".into())), now, |_| 0)
        .expect("the alert");
    assert!(alert.sync_first);
    alert.text
}
