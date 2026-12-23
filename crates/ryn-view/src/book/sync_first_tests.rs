use std::path::Path;

use parking_lot::Mutex;
use ryn_api::{
    ApiError, BookDetail, BookId, DeviceContents, DeviceFileFormat, DeviceInfo, DeviceOptions,
    ErrorKind, HighlightColor, HighlightVersion, LibraryId, PartialBackend, SyncChoices,
    SyncDirection, SyncField, SyncItem, SyncPreview, SyncRow,
};

use super::super::tests::middlemarch;
use super::*;
use crate::book::DetailLoaded;

const MOUNT: &str = "/Volumes/KOBOeReader";

fn library() -> LibraryId {
    LibraryId("a".into())
}

/// The Kobo Clara 2E at `MOUNT`, with Middlemarch (book 1) on it.
fn clara() -> DeviceInfo {
    DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: MOUNT.into(),
        model: Some("Kobo Clara 2E".into()),
        key: Some("kobo:1".into()),
        ..Default::default()
    }
}

/// The copy of Middlemarch on the Kobo Clara 2E.
fn kobo_copy() -> DeviceFile {
    DeviceFile {
        key: "kobo:1".into(),
        device_name: "Kobo Clara 2E".into(),
        mount: MOUNT.into(),
        path: "Readwyn/Middlemarch.kepub.epub".into(),
        format: DeviceFileFormat::Kepub,
        size: 1_900_000,
        sent: None,
    }
}

/// A state whose book screen shows Middlemarch (book 1) of library "a", with the Kobo
/// connected and its contents loaded.
fn shows_middlemarch() -> ViewState {
    let mut state = ViewState::default();
    state.library.current = Some(library());
    state.book.selected = Some(BookId(1));
    let asked = state.detail_request(BookId(1)).expect("a library is open");
    let detail: BookDetail = middlemarch();
    let loaded = state.apply_book_detail(&asked, Some(detail));
    assert!(matches!(loaded, DetailLoaded::Stored { .. }), "{loaded:?}");
    state.sync.devices = vec![clara()];
    state.sync.device_contents = Some(DeviceContents {
        in_library: vec![BookId(1)],
        ..Default::default()
    });
    state
}

fn copy() -> DeviceCopy {
    DeviceCopy {
        target: BookTarget {
            library: library(),
            book: BookId(1),
        },
        device_name: "Kobo Clara 2E".into(),
        mount: MOUNT.into(),
        key: Some("kobo:1".into()),
    }
}

#[test]
fn the_alert_of_send_to_device_again_tells_what_the_device_can_lose() {
    let mut state = shows_middlemarch();
    assert_eq!(state.book_send_again_alert(), None, "no alert shows");
    assert!(state.ask_send_again());
    assert!(state.shows_sheet_over_screen());
    let (title, text) = state.book_send_again_alert().expect("the alert");
    assert_eq!(title, "Send “Middlemarch” to Kobo Clara 2E again?");
    assert_eq!(
        text,
        "The new copy replaces the book on Kobo Clara 2E. The device can lose the highlights, \
         notes, and reading progress of this book that Readwyn does not have yet. To keep \
         them, sync Device → Readwyn first."
    );
}

#[test]
fn the_alert_of_remove_from_device_tells_what_the_device_loses() {
    let mut state = shows_middlemarch();
    state.book.ask_device_removal(kobo_copy());
    let (title, text) = state.book_remove_device_alert().expect("the alert");
    assert_eq!(title, "Remove “Middlemarch” from Kobo Clara 2E?");
    assert_eq!(
        text,
        "Kobo Clara 2E loses the highlights, notes, and reading progress of this book that \
         Readwyn does not have yet. To keep them, sync Device → Readwyn first. The book stays \
         in your library."
    );
}

/// The default button gives the send with the sync first, the other button without it.
/// The alert gives its send once, and Cancel gives none.
#[test]
fn the_alert_of_send_to_device_again_gives_its_send_once() {
    let mut state = shows_middlemarch();
    assert!(state.ask_send_again());
    assert_eq!(
        state.take_send_again(true),
        Some(DeviceCopyRequest {
            copy: copy(),
            sync_first: true
        })
    );
    assert_eq!(state.take_send_again(false), None);
    assert!(!state.shows_sheet_over_screen());

    assert!(state.ask_send_again());
    assert_eq!(
        state.take_send_again(false).map(|r| r.sync_first),
        Some(false)
    );

    assert!(state.ask_send_again());
    state.cancel_send_again();
    assert_eq!(state.take_send_again(true), None);
}

/// Without a device that the library can read, nothing asks: there is no send.
#[test]
fn send_to_device_again_without_a_readable_device_asks_nothing() {
    let mut state = shows_middlemarch();
    state.sync.devices = vec![DeviceInfo {
        needs_access: true,
        ..clara()
    }];
    assert!(!state.ask_send_again());
    state.sync.devices.clear();
    assert!(!state.ask_send_again());
    assert_eq!(state.book.confirm_send_again, None);
}

/// A switch of the library, or a move to another place, closes the alert: its copy belongs
/// to a book of the library before.
#[test]
fn a_switch_of_the_library_closes_the_alert_of_send_to_device_again() {
    let mut state = shows_middlemarch();
    assert!(state.ask_send_again());
    state.select_library(LibraryId("b".into()));
    assert_eq!(state.book.confirm_send_again, None);
    assert!(!state.shows_sheet_over_screen());

    let mut state = shows_middlemarch();
    assert!(state.ask_send_again());
    state.go(crate::state::Screen::Library);
    assert_eq!(state.book.confirm_send_again, None);
}

#[test]
fn the_removal_of_the_alert_names_the_copy_and_the_device() {
    let state = shows_middlemarch();
    assert_eq!(
        state.device_removal_request(&kobo_copy(), true),
        Some(DeviceCopyRequest {
            copy: copy(),
            sync_first: true
        })
    );
}

/// A backend with a Kobo whose preview of Device → Readwyn has rows of Middlemarch (book 1)
/// and of Persuasion (book 2). It records each call that changes something.
struct Kobo {
    calls: Mutex<Vec<String>>,
    options: DeviceOptions,
    preview: fn() -> ApiResult<SyncPreview>,
    applied: Mutex<Option<SyncChoices>>,
}

impl Kobo {
    fn new(preview: fn() -> ApiResult<SyncPreview>) -> Kobo {
        Kobo {
            calls: Mutex::new(Vec::new()),
            // The device replaces highlights: merge is off.
            options: DeviceOptions {
                merge: false,
                ..DeviceOptions::default()
            },
            preview,
            applied: Mutex::new(None),
        }
    }

    fn calls(&self) -> Vec<String> {
        self.calls.lock().clone()
    }
}

impl PartialBackend for Kobo {
    fn device_options_for(&self, key: &str) -> ApiResult<DeviceOptions> {
        assert_eq!(key, "kobo:1");
        Ok(self.options)
    }

    fn preview_device_sync_with(
        &self,
        library: &LibraryId,
        device: &Path,
        direction: SyncDirection,
        options: &DeviceOptions,
    ) -> ApiResult<SyncPreview> {
        assert_eq!(library, &self::library());
        assert_eq!(device, Path::new(MOUNT));
        self.calls
            .lock()
            .push(format!("preview {direction:?} merge={}", options.merge));
        (self.preview)()
    }

    fn apply_device_sync(
        &self,
        _: &LibraryId,
        preview: u64,
        choices: &SyncChoices,
    ) -> ApiResult<ryn_api::SyncReport> {
        self.calls.lock().push(format!("apply {preview}"));
        *self.applied.lock() = Some(choices.clone());
        Ok(ryn_api::SyncReport::default())
    }

    fn detect_devices(&self) -> ApiResult<Vec<DeviceInfo>> {
        Ok(vec![clara()])
    }

    fn send_to_mounted_device(
        &self,
        _: &LibraryId,
        books: &[BookId],
        device: &Path,
    ) -> ApiResult<SendReport> {
        assert_eq!(device, Path::new(MOUNT));
        self.calls.lock().push(format!("send {books:?}"));
        Ok(SendReport::default())
    }

    fn remove_from_device(&self, _: &LibraryId, book: BookId, device: &Path) -> ApiResult<()> {
        assert_eq!(device, Path::new(MOUNT));
        self.calls.lock().push(format!("remove {book:?}"));
        Ok(())
    }
}

fn row(id: u32, book: u64, item: SyncItem) -> SyncRow {
    SyncRow {
        id,
        book: BookId(book),
        book_title: format!("Book {book}"),
        item,
        target_newer: false,
        target_modified: None,
        moves_back: false,
        device_ahead: false,
    }
}

/// Middlemarch: a highlight of the Kobo (row 1), progress (row 2), a highlight that only
/// the library has (row 3), and a rating that changed later in the library (row 4).
/// Persuasion: a highlight (row 5).
fn preview() -> ApiResult<SyncPreview> {
    let version = HighlightVersion {
        note: None,
        color: HighlightColor::Yellow,
    };
    Ok(SyncPreview {
        id: 7,
        direction: SyncDirection::FromDevice,
        device_name: "Kobo Clara 2E".into(),
        rows: vec![
            row(
                1,
                1,
                SyncItem::AddHighlight {
                    text: "a keen vision".into(),
                    version: version.clone(),
                },
            ),
            row(
                2,
                1,
                SyncItem::Field {
                    field: SyncField::Progress,
                    from: Some("18%".into()),
                    to: "22%".into(),
                },
            ),
            row(
                3,
                1,
                SyncItem::TargetOnlyHighlight {
                    text: "only in the library".into(),
                    version: version.clone(),
                },
            ),
            SyncRow {
                target_newer: true,
                ..row(
                    4,
                    1,
                    SyncItem::Field {
                        field: SyncField::Rating,
                        from: Some("4".into()),
                        to: "3".into(),
                    },
                )
            },
            row(
                5,
                2,
                SyncItem::AddHighlight {
                    text: "persuaded".into(),
                    version,
                },
            ),
        ],
        notes: Vec::new(),
        left_out: Vec::new(),
        left_out_rows: Vec::new(),
        unread_highlights: Vec::new(),
        notice: None,
    })
}

/// "Sync first, then send": the sync Device → Readwyn of Middlemarch applies first, then
/// the send runs. The sync merges although the device replaces, so the highlight that only
/// the library has stays. It takes only the rows of Middlemarch that the review ticks.
#[test]
fn sync_first_then_send_syncs_the_book_from_the_device_and_then_sends_it() {
    let kobo = Kobo::new(preview);
    let request = DeviceCopyRequest {
        copy: copy(),
        sync_first: true,
    };
    assert_eq!(send_again(&kobo, &request), Ok(SendReport::default()));
    assert_eq!(
        kobo.calls(),
        [
            "preview FromDevice merge=true",
            "apply 7",
            "send [BookId(1)]"
        ]
    );
    let choices = kobo.applied.lock().clone().expect("the sync applied");
    assert!(choices.merge, "the sync first never deletes in the library");
    assert_eq!(choices.unchecked, [4, 5]);
}

#[test]
fn sync_first_then_remove_syncs_the_book_from_the_device_and_then_removes_it() {
    let kobo = Kobo::new(preview);
    let request = DeviceCopyRequest {
        copy: copy(),
        sync_first: true,
    };
    assert_eq!(remove_copy(&kobo, &request), Ok(()));
    assert_eq!(
        kobo.calls(),
        [
            "preview FromDevice merge=true",
            "apply 7",
            "remove BookId(1)"
        ]
    );
}

/// "Send without syncing" and "Remove without syncing" read nothing from the device.
#[test]
fn the_action_without_the_sync_reads_nothing_from_the_device() {
    let kobo = Kobo::new(preview);
    let request = DeviceCopyRequest {
        copy: copy(),
        sync_first: false,
    };
    assert_eq!(send_again(&kobo, &request), Ok(SendReport::default()));
    assert_eq!(remove_copy(&kobo, &request), Ok(()));
    assert_eq!(kobo.calls(), ["send [BookId(1)]", "remove BookId(1)"]);
}

/// A book without a change on the device applies no sync: the action runs at once.
#[test]
fn a_book_without_a_change_on_the_device_applies_no_sync() {
    let kobo = Kobo::new(|| {
        let mut preview = preview()?;
        preview.rows.retain(|r| r.book != BookId(1));
        Ok(preview)
    });
    let request = DeviceCopyRequest {
        copy: copy(),
        sync_first: true,
    };
    assert_eq!(remove_copy(&kobo, &request), Ok(()));
    assert_eq!(
        kobo.calls(),
        ["preview FromDevice merge=true", "remove BookId(1)"]
    );
}

/// A sync that fails stops the action: the copy on the device stays as it was, and the
/// error says so.
#[test]
fn a_failed_sync_first_sends_nothing_and_removes_nothing() {
    let kobo = Kobo::new(|| {
        Err(ApiError::new(
            ErrorKind::Io,
            "The Kobo database cannot be read.",
        ))
    });
    let request = DeviceCopyRequest {
        copy: copy(),
        sync_first: true,
    };
    let sent = send_again(&kobo, &request).expect_err("the send stops");
    assert_eq!(sent.kind, ErrorKind::Io);
    assert_eq!(
        sent.message,
        "The sync Device → Readwyn did not complete, so Kobo Clara 2E did not change. The Kobo \
         database cannot be read."
    );
    let removed = remove_copy(&kobo, &request).expect_err("the removal stops");
    assert_eq!(removed, sent);
    assert_eq!(
        kobo.calls(),
        [
            "preview FromDevice merge=true",
            "preview FromDevice merge=true"
        ]
    );
}
