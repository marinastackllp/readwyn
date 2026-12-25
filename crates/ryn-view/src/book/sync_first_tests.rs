use std::path::Path;

use parking_lot::Mutex;
use ryn_api::{
    ApiError, BookDetail, BookId, DeviceContents, DeviceFileFormat, DeviceInfo, DeviceKind,
    DeviceOptions, ErrorKind, HighlightColor, HighlightVersion, LibraryId, PartialBackend,
    SyncChoices, SyncDirection, SyncField, SyncItem, SyncPreview, SyncRow,
};

use super::super::tests::middlemarch;
use super::*;
use crate::book::DetailLoaded;

const MOUNT: &str = "/Volumes/KOBOeReader";

fn library() -> LibraryId {
    LibraryId("a".into())
}

fn clara() -> DeviceInfo {
    DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: MOUNT.into(),
        model: Some("Kobo Clara 2E".into()),
        key: Some("kobo:1".into()),
        ..Default::default()
    }
}

fn kobo_copy() -> DeviceFile {
    DeviceFile {
        key: "kobo:1".into(),
        device_name: "Kobo Clara 2E".into(),
        mount: MOUNT.into(),
        path: "Readwyn/Middlemarch.kepub.epub".into(),
        format: DeviceFileFormat::Kepub,
        size: 1_900_000,
        sent: None,
        other_program: false,
    }
}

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
        other_program: false,
        stays: false,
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
fn the_alert_of_a_send_over_a_book_of_another_program_says_that_its_highlights_go() {
    let mut state = shows_middlemarch();
    let foreign = DeviceFile {
        other_program: true,
        ..kobo_copy()
    };
    state.book.device_files = (Some(BookId(1)), vec![foreign]);
    assert!(state.ask_send_again());
    let (_, text) = state.book_send_again_alert().expect("the alert");
    assert_eq!(
        text,
        "This book on Kobo Clara 2E came from another program. The new copy replaces it, and \
         the old highlights, notes, and reading progress of this book on the device are \
         deleted. What Readwyn already has stays in your library. To keep the rest, sync \
         Device → Readwyn first."
    );
    let request = state.take_send_again(false).expect("a send");
    let kobo = Kobo::new(preview);
    assert_eq!(send_again(&kobo, &request), Ok(SendReport::default()));
    assert_eq!(kobo.calls(), ["send [BookId(1)] over another"]);
}

fn text_of_send_over(device: DeviceInfo, path: &str, options: Option<DeviceOptions>) -> String {
    let mut state = shows_middlemarch();
    state.sync.devices = vec![device];
    if let Some(options) = options {
        assert!(state.sync.apply_options_of(Some("kobo:1"), options));
    }
    let file = DeviceFile {
        path: path.into(),
        ..kobo_copy()
    };
    state.book.device_files = (Some(BookId(1)), vec![file]);
    assert!(state.ask_send_again());
    state.book_send_again_alert().expect("the alert").1
}

#[test]
fn the_alert_of_a_send_beside_a_kindle_book_says_that_the_book_stays() {
    let kindle = DeviceInfo {
        name: "Kindle".into(),
        model: Some("Kindle Paperwhite".into()),
        kind: DeviceKind::Kindle,
        ..clara()
    };
    for path in ["Dune.kfx", "Dune.azw3", "Dune.pdf"] {
        assert_eq!(
            text_of_send_over(kindle.clone(), &format!("documents/{path}"), None),
            "The book on Kindle Paperwhite stays there with its highlights, notes, and reading \
             progress. The send puts a second copy beside it, and later syncs read only that \
             copy. To bring what Readwyn does not have yet into your library, sync Device → \
             Readwyn first.",
            "{path}"
        );
    }
    let replaced = text_of_send_over(kindle, "documents/Dune.mobi", None);
    assert!(replaced.starts_with("The new copy replaces"), "{replaced}");
}

#[test]
fn the_alert_of_a_send_to_a_kobo_follows_the_kepub_option() {
    let text = |path: &str, convert_to_kepub: Option<bool>| {
        let options = convert_to_kepub.map(|convert_to_kepub| DeviceOptions {
            convert_to_kepub,
            ..DeviceOptions::default()
        });
        text_of_send_over(clara(), path, options)
    };
    for (path, convert) in [
        ("Books/Dune.epub", true),
        ("Books/Dune.kepub.epub", false),
        ("Books/Dune.pdf", true),
    ] {
        let stays = text(path, Some(convert));
        assert!(
            stays.starts_with("The book on Kobo Clara 2E stays there"),
            "{path}: {stays}"
        );
    }
    for (path, convert) in [
        ("Books/Dune.epub", Some(false)),
        ("Books/Dune.kepub.epub", Some(true)),
        ("Books/Dune.epub", None),
    ] {
        let replaced = text(path, convert);
        assert!(
            replaced.starts_with("The new copy replaces"),
            "{path}: {replaced}"
        );
    }
}

#[test]
fn facts_that_come_after_the_question_do_not_let_the_send_delete_highlights() {
    let mut state = shows_middlemarch();
    assert!(state.ask_send_again());
    let (_, before) = state.book_send_again_alert().expect("the alert");
    let foreign = DeviceFile {
        other_program: true,
        ..kobo_copy()
    };
    state.book.device_files = (Some(BookId(1)), vec![foreign]);
    let (_, after) = state.book_send_again_alert().expect("the alert");
    assert_eq!(after, before);
    let request = state.take_send_again(false).expect("a send");
    assert!(!request.copy.other_program);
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
        replace_other: bool,
    ) -> ApiResult<SendReport> {
        assert_eq!(device, Path::new(MOUNT));
        let over = if replace_other { " over another" } else { "" };
        self.calls.lock().push(format!("send {books:?}{over}"));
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
        placed_highlights: 0,
        notice: None,
    })
}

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
fn sync_first_then_send_applies_a_sync_that_only_finds_places() {
    let kobo = Kobo::new(|| {
        preview().map(|p| SyncPreview {
            rows: Vec::new(),
            placed_highlights: 1,
            ..p
        })
    });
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
