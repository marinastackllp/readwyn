use std::path::Path;

use parking_lot::Mutex;
use ryn_api::{
    ApiError, BookId, DeviceOptions, ErrorKind, PartialBackend, SyncChoices, SyncDirection,
    SyncField, SyncItem, SyncPreview, SyncReport, SyncRow,
};

use super::*;

const CLARA_ID: &str = "1A2B3C4D-0000-4000-8000-000000000001";
const KINDLE_ID: &str = "9f8e7d6c-0000-4000-8000-000000000002";
const CLARA_MOUNT: &str = "/Volumes/KOBOeReader";
const KINDLE_MOUNT: &str = "/Volumes/Kindle";

/// 2026-12-08T15:00:00Z.
fn now() -> Timestamp {
    Timestamp::parse_rfc3339("2026-12-08T15:00:00Z").unwrap()
}

fn library() -> LibraryId {
    LibraryId("home".into())
}

fn known(key: &str, name: &str) -> KnownDevice {
    KnownDevice {
        key: key.into(),
        name: name.into(),
        custom_name: None,
        model: Some(name.into()),
        volume: "KOBOeReader".into(),
        art: None,
        first_synced: Timestamp(0),
        last_synced: None,
        books: 3,
        connected: None,
    }
}

/// "Your e-readers": the Kobo Clara 2E and the Kindle 4.
fn ereaders() -> Vec<KnownDevice> {
    vec![
        known(&format!("kobo:{CLARA_ID}"), "Kobo Clara 2E"),
        known(&format!("kindle:{KINDLE_ID}"), "Kindle 4"),
    ]
}

fn clara() -> DeviceInfo {
    DeviceInfo {
        name: "KOBOeReader".into(),
        mount_point: CLARA_MOUNT.into(),
        model: Some("Kobo Clara 2E".into()),
        id: Some(CLARA_ID.into()),
        key: Some(format!("kobo:{CLARA_ID}")),
        kind: DeviceKind::Kobo,
        ..Default::default()
    }
}

fn kindle() -> DeviceInfo {
    DeviceInfo {
        name: "Kindle".into(),
        mount_point: KINDLE_MOUNT.into(),
        model: Some("Kindle 4".into()),
        id: Some(KINDLE_ID.into()),
        key: Some(format!("kindle:{KINDLE_ID}")),
        kind: DeviceKind::Kindle,
        ..Default::default()
    }
}

fn backup(time: &str, kind: DeviceKind, device: Option<&str>, files: &[&str]) -> DeviceBackup {
    let suffix = match kind {
        DeviceKind::Kobo => "",
        DeviceKind::Kindle => "-kindle",
        DeviceKind::AndroidTolino => "-tolino",
    };
    let device_part = device.map(|d| format!(".{d}")).unwrap_or_default();
    DeviceBackup {
        name: format!("{time}{suffix}{device_part}"),
        kind,
        device: device.map(str::to_owned),
        time: time.into(),
        files: files.iter().map(|f| (*f).to_owned()).collect(),
    }
}

fn kobo_backup(time: &str, device: Option<&str>) -> DeviceBackup {
    backup(
        time,
        DeviceKind::Kobo,
        device,
        &["KoboReader.sqlite", "KoboReader.sqlite-wal"],
    )
}

/// Five backups of the Clara, one of the Kindle, one of a Kobo that Readwyn does not know,
/// and one of an e-reader without an ID, which names no device. The list of the backend is not in
/// time order.
fn backups() -> Vec<DeviceBackup> {
    vec![
        kobo_backup("2026-12-03T20-19-47Z", Some("1a2b3c4d")),
        kobo_backup("2026-12-08T14-02-00Z", Some("1a2b3c4d")),
        backup(
            "2026-12-02T09-12-00Z",
            DeviceKind::Kindle,
            Some("9f8e7d6c"),
            &[
                "documents/Emma - Jane Austen.sdr/Emma - Jane Austen.mbp",
                "system/collections.json",
            ],
        ),
        kobo_backup("2026-12-07T21-40-00Z", Some("1a2b3c4d")),
        kobo_backup("2025-11-30T08-05-00Z", Some("1a2b3c4d")),
        kobo_backup("2025-11-29T08-05-00Z", Some("1a2b3c4d")),
        kobo_backup("2026-11-01T10-00-00Z", Some("00000000")),
        kobo_backup("2026-10-01T10-00-00Z", None),
    ]
}

fn loaded() -> BackupsState {
    let mut state = BackupsState::default();
    assert_eq!(state.apply_list(Ok(backups())), None);
    state
}

fn times(group: &BackupGroup) -> Vec<&str> {
    group.rows.iter().map(|r| r.time.as_str()).collect()
}

/// The board `SettingsDevicesBackups.dc.html`: a list for each e-reader, the connected
/// e-reader first, the newest backup first, three backups before "Show all".
#[test]
fn each_e_reader_lists_its_backups_the_newest_first() {
    let state = loaded();
    let groups = state.groups(&ereaders(), &[clara()], now(), 0);
    let names: Vec<&str> = groups.iter().map(|g| g.name.as_str()).collect();
    assert_eq!(names, ["Kobo Clara 2E", "Kindle 4", "Other Kobo backups"]);

    let clara = &groups[0];
    assert!(clara.connected);
    assert_eq!(clara.line, None);
    assert_eq!(
        times(clara),
        ["Today, 14:02", "Yesterday, 21:40", "3\u{a0}Dec, 20:19"]
    );
    assert_eq!(clara.show_all.as_deref(), Some("Show all 5 backups"));
    let first = &clara.rows[0];
    assert_eq!(first.name, "2026-12-08T14-02-00Z.1a2b3c4d");
    assert_eq!(first.what, "The Kobo database");
    assert_eq!(
        first.spoken,
        "Restore the backup of today, 14:02 on Kobo Clara 2E…"
    );
    assert_eq!(first.blocked, None);
    assert!(!first.running);

    let kindle = &groups[1];
    assert!(!kindle.connected);
    assert_eq!(
        kindle.line.as_deref(),
        Some("Not connected. Connect it to restore a backup.")
    );
    assert_eq!(times(kindle), ["2\u{a0}Dec, 09:12"]);
    assert_eq!(
        kindle.rows[0].what,
        "2 files: Emma - Jane Austen.mbp, collections.json"
    );
    assert_eq!(
        kindle.rows[0].blocked.as_deref(),
        Some("Connect Kindle 4 to restore this backup.")
    );
    assert_eq!(kindle.show_all, None);

    // A backup of a Kobo that Readwyn does not know waits for that Kobo. A backup that
    // names no Kobo goes back to the one connected Kobo.
    let other = &groups[2];
    assert!(!other.connected);
    assert_eq!(other.line, None);
    assert_eq!(times(other), ["1\u{a0}Nov, 10:00", "1\u{a0}Oct, 10:00"]);
    assert_eq!(
        other.rows[0].blocked.as_deref(),
        Some("Connect the Kobo of this backup to restore it.")
    );
    assert_eq!(other.rows[1].blocked, None);
}

#[test]
fn show_all_shows_every_backup_of_the_list() {
    let mut state = loaded();
    state.show_all("Kobo.1a2b3c4d");
    let groups = state.groups(&ereaders(), &[clara()], now(), 0);
    assert_eq!(
        times(&groups[0]),
        [
            "Today, 14:02",
            "Yesterday, 21:40",
            "3\u{a0}Dec, 20:19",
            "30\u{a0}Nov\u{a0}2025, 08:05",
            "29\u{a0}Nov\u{a0}2025, 08:05"
        ]
    );
    assert_eq!(groups[0].show_all, None);
}

/// A backup of many files names three of them, and counts the others.
#[test]
fn a_backup_of_many_files_names_three() {
    let mut state = BackupsState::default();
    state.apply_list(Ok(vec![backup(
        "2026-12-02T09-12-00Z",
        DeviceKind::Kindle,
        Some("9f8e7d6c"),
        &[
            "a/One.mbp",
            "b/Two.mbp",
            "Three.mbp",
            "c/Four.mbp",
            "Five.mbp",
        ],
    )]));
    let groups = state.groups(&ereaders(), &[], now(), 0);
    assert_eq!(
        groups[0].rows[0].what,
        "5 files: One.mbp, Two.mbp, Three.mbp, and 2 more"
    );
}

/// An e-reader that Readwyn cannot read, and two Kobos for a backup that names no Kobo,
/// dim the button with the reason.
#[test]
fn the_button_says_why_it_is_dimmed() {
    let state = loaded();
    let locked = DeviceInfo {
        needs_access: true,
        ..clara()
    };
    let groups = state.groups(&ereaders(), &[locked], now(), 0);
    assert!(groups[0].connected);
    assert_eq!(
        groups[0].rows[0].blocked.as_deref(),
        Some("Kobo Clara 2E is connected, but Readwyn cannot read it now. Open Sync to see why.")
    );

    let libra = DeviceInfo {
        mount_point: "/Volumes/KOBOeReader 1".into(),
        id: Some("77777777-0000-4000-8000-000000000003".into()),
        key: Some("kobo:77777777-0000-4000-8000-000000000003".into()),
        model: Some("Kobo Libra 2".into()),
        ..clara()
    };
    let groups = state.groups(&ereaders(), &[clara(), libra], now(), 0);
    let other = groups.iter().find(|g| g.key == "other.Kobo").unwrap();
    assert_eq!(
        other.rows[1].blocked.as_deref(),
        Some("Connect only one Kobo to restore this backup.")
    );
}

/// A connected e-reader that "Your e-readers" does not list (it was forgotten) still
/// restores its backups, under the name of the device.
#[test]
fn a_connected_e_reader_that_readwyn_forgot_restores_its_backups() {
    let state = loaded();
    let groups = state.groups(&[], &[clara()], now(), 0);
    assert_eq!(groups[0].name, "Kobo Clara 2E");
    assert!(groups[0].connected);
    assert_eq!(groups[0].rows[0].blocked, None);
}

/// The board `SettingsDevicesRestore.dc.html`: the alert tells what the Kobo loses and
/// where the new backup is, and offers the sync first.
#[test]
fn the_alert_of_a_kobo_restore_tells_what_the_kobo_loses() {
    let mut state = loaded();
    assert_eq!(state.restore_alert(Some(&library()), now(), 0), None);
    assert!(state.ask_restore("2026-12-03T20-19-47Z.1a2b3c4d", &ereaders(), &[clara()]));
    let alert = state
        .restore_alert(Some(&library()), now(), 0)
        .expect("the alert");
    assert_eq!(
        alert.title,
        "Restore the backup of 3\u{a0}Dec, 20:19 on Kobo Clara 2E?"
    );
    assert_eq!(
        alert.text,
        "The database of the backup replaces the database on Kobo Clara 2E: the Kobo loses the \
         progress, highlights, and notes that it got after the backup. Readwyn first saves the \
         database of the Kobo in a new backup, at the top of this list. To undo the restore, \
         restore that backup. To keep the reading in Readwyn, sync Device → Readwyn first."
    );
    assert!(alert.sync_first);

    // `SettingsDevicesRestoreNoLibrary.dc.html`: without an open library, no sync runs first.
    let alert = state.restore_alert(None, now(), 0).expect("the alert");
    assert!(!alert.sync_first);
    assert!(
        alert
            .text
            .ends_with("To undo the restore, restore that backup."),
        "{}",
        alert.text
    );
}

#[test]
fn the_alert_of_a_kindle_restore_names_the_files() {
    let mut state = loaded();
    assert!(state.ask_restore(
        "2026-12-02T09-12-00Z-kindle.9f8e7d6c",
        &ereaders(),
        &[kindle()]
    ));
    let alert = state
        .restore_alert(Some(&library()), now(), 0)
        .expect("the alert");
    assert_eq!(
        alert.title,
        "Restore the backup of 2\u{a0}Dec, 09:12 on Kindle 4?"
    );
    assert_eq!(
        alert.text,
        "The backup puts back its files on Kindle 4: Emma - Jane Austen.mbp, collections.json. \
         The Kindle loses the progress, highlights, and notes in these files that it got after \
         the backup. Readwyn first saves the files that the restore replaces in a new backup, \
         at the top of this list. To undo the restore, restore that backup. To keep the reading \
         in Readwyn, sync Device → Readwyn first."
    );
}

/// A backup whose e-reader is not connected opens no alert.
#[test]
fn a_backup_of_an_e_reader_that_is_not_connected_does_not_restore() {
    let mut state = loaded();
    assert!(!state.ask_restore(
        "2026-12-02T09-12-00Z-kindle.9f8e7d6c",
        &ereaders(),
        &[clara()]
    ));
    assert!(!state.ask_restore("no such backup", &ereaders(), &[clara()]));
    assert_eq!(state.restore_alert(Some(&library()), now(), 0), None);
    assert_eq!(state.take_restore(Some(library()), true, now(), 0), None);
}

/// The default button gives the restore with the sync first, once. While it runs, its row
/// says "Restoring…", and no other restore starts. Cancel gives none.
#[test]
fn the_alert_gives_its_restore_once() {
    let mut state = loaded();
    let name = "2026-12-08T14-02-00Z.1a2b3c4d";
    assert!(state.ask_restore(name, &ereaders(), &[clara()]));
    state.cancel_restore();
    assert_eq!(state.restore_alert(Some(&library()), now(), 0), None);
    assert_eq!(state.take_restore(Some(library()), true, now(), 0), None);

    assert!(state.ask_restore(name, &ereaders(), &[clara()]));
    let request = state
        .take_restore(Some(library()), true, now(), 0)
        .expect("the restore");
    assert_eq!(
        request,
        RestoreRequest {
            backup: name.into(),
            time: "today, 14:02".into(),
            target: RestoreTarget {
                name: "Kobo Clara 2E".into(),
                mount: CLARA_MOUNT.into(),
                key: Some(format!("kobo:{CLARA_ID}")),
            },
            sync_first: Some(library()),
        }
    );
    assert_eq!(state.take_restore(Some(library()), true, now(), 0), None);
    let groups = state.groups(&ereaders(), &[clara()], now(), 0);
    assert!(groups[0].rows[0].running);
    assert!(!groups[0].rows[1].running);
    assert!(
        groups[0].rows[1].blocked.is_some(),
        "no restore starts while one runs"
    );
    assert!(!state.ask_restore("2026-12-07T21-40-00Z.1a2b3c4d", &ereaders(), &[clara()]));

    // "Restore without syncing", and the alert without a library.
    let mut state = loaded();
    assert!(state.ask_restore(name, &ereaders(), &[clara()]));
    let request = state
        .take_restore(Some(library()), false, now(), 0)
        .unwrap();
    assert_eq!(request.sync_first, None);
    let mut state = loaded();
    assert!(state.ask_restore(name, &ereaders(), &[clara()]));
    let request = state.take_restore(None, true, now(), 0).unwrap();
    assert_eq!(request.sync_first, None);
}

/// The board `SettingsDevicesRestored.dc.html`: the note names the new backup, which
/// undoes the restore.
#[test]
fn the_note_after_a_restore_names_the_backup_that_undoes_it() {
    let mut state = loaded();
    assert!(state.ask_restore("2026-12-03T20-19-47Z.1a2b3c4d", &ereaders(), &[clara()]));
    let request = state.take_restore(Some(library()), true, now(), 0).unwrap();
    let report = RestoreReport {
        files: vec![".kobo/KoboReader.sqlite".into()],
        backup: Some("2026-12-08T15-00-05Z.1a2b3c4d".into()),
        left_out: Vec::new(),
    };
    assert_eq!(state.apply_restore(&request, Ok(report), now(), 0), None);
    assert_eq!(
        state.note(),
        Some(
            "Restored the backup of 3\u{a0}Dec, 20:19 on Kobo Clara 2E. The backup of today, 15:00 \
             holds what the restore replaced: restore it to undo the restore."
        )
    );
    let groups = state.groups(&ereaders(), &[clara()], now(), 0);
    assert!(
        groups[0]
            .rows
            .iter()
            .all(|r| !r.running && r.blocked.is_none())
    );

    // A restore that replaced no file.
    assert!(state.ask_restore("2026-12-03T20-19-47Z.1a2b3c4d", &ereaders(), &[clara()]));
    assert_eq!(state.note(), None, "a new restore clears the note");
    let request = state.take_restore(None, false, now(), 0).unwrap();
    let report = RestoreReport::default();
    assert_eq!(state.apply_restore(&request, Ok(report), now(), 0), None);
    assert_eq!(
        state.note(),
        Some(
            "Kobo Clara 2E already had the files of the backup of 3\u{a0}Dec, 20:19. Nothing changed."
        )
    );

    // An error goes to the message line, and the row restores again.
    assert!(state.ask_restore("2026-12-03T20-19-47Z.1a2b3c4d", &ereaders(), &[clara()]));
    let request = state.take_restore(None, false, now(), 0).unwrap();
    let error = ApiError::new(ErrorKind::Io, "the Kobo is read-only");
    assert_eq!(
        state
            .apply_restore(&request, Err(error), now(), 0)
            .as_deref(),
        Some("the Kobo is read-only")
    );
    assert_eq!(state.note(), None);
    assert!(state.ask_restore("2026-12-03T20-19-47Z.1a2b3c4d", &ereaders(), &[clara()]));
}

/// A list that does not load shows no backups: its error goes to the message line, and the
/// rest of the tab shows. A backend that cannot list the backups, for example a server of
/// another Mac without the client (`Wired`), gives this.
#[test]
fn a_list_that_does_not_load_shows_no_backups() {
    let mut state = loaded();
    let error = ApiError::other("device backups are not supported");
    assert_eq!(
        state.apply_list(Err(error)).as_deref(),
        Some("device backups are not supported")
    );
    assert_eq!(state.groups(&ereaders(), &[clara()], now(), 0), []);
    assert!(!state.ask_restore("2026-12-08T14-02-00Z.1a2b3c4d", &ereaders(), &[clara()]));
}

/// A backend with a connected Clara and the open library "home".
struct Clara {
    calls: Mutex<Vec<String>>,
    applied: Mutex<Option<SyncChoices>>,
    preview: fn() -> ApiResult<SyncPreview>,
}

impl Clara {
    fn new(preview: fn() -> ApiResult<SyncPreview>) -> Clara {
        Clara {
            calls: Mutex::new(Vec::new()),
            applied: Mutex::new(None),
            preview,
        }
    }

    fn calls(&self) -> Vec<String> {
        self.calls.lock().clone()
    }
}

impl PartialBackend for Clara {
    fn detect_devices(&self) -> ApiResult<Vec<DeviceInfo>> {
        Ok(vec![clara()])
    }

    fn device_options_for(&self, key: &str) -> ApiResult<DeviceOptions> {
        assert_eq!(key, format!("kobo:{CLARA_ID}"));
        // The Clara replaces highlights: merge is off.
        Ok(DeviceOptions {
            merge: false,
            ..DeviceOptions::default()
        })
    }

    fn preview_device_sync_with(
        &self,
        library: &LibraryId,
        device: &Path,
        direction: SyncDirection,
        options: &DeviceOptions,
    ) -> ApiResult<SyncPreview> {
        assert_eq!(library, &self::library());
        assert_eq!(device, Path::new(CLARA_MOUNT));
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
    ) -> ApiResult<SyncReport> {
        self.calls.lock().push(format!("apply {preview}"));
        *self.applied.lock() = Some(choices.clone());
        Ok(SyncReport::default())
    }

    fn restore_device_backup(&self, device: &Path, backup: &str) -> ApiResult<RestoreReport> {
        assert_eq!(device, Path::new(CLARA_MOUNT));
        self.calls.lock().push(format!("restore {backup}"));
        Ok(RestoreReport::default())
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

/// The progress of two books on the Clara.
fn two_books() -> ApiResult<SyncPreview> {
    let progress = |to: &str| SyncItem::Field {
        field: SyncField::Progress,
        from: Some("10%".into()),
        to: to.into(),
    };
    Ok(SyncPreview {
        id: 7,
        direction: SyncDirection::FromDevice,
        device_name: "Kobo Clara 2E".into(),
        rows: vec![row(1, 1, progress("20%")), row(2, 2, progress("30%"))],
        notes: Vec::new(),
        left_out: Vec::new(),
        left_out_rows: Vec::new(),
        unread_highlights: Vec::new(),
        notice: None,
    })
}

fn request(sync_first: bool) -> RestoreRequest {
    RestoreRequest {
        backup: "2026-12-03T20-19-47Z.1a2b3c4d".into(),
        time: "3\u{a0}Dec, 20:19".into(),
        target: RestoreTarget {
            name: "Kobo Clara 2E".into(),
            mount: CLARA_MOUNT.into(),
            key: Some(format!("kobo:{CLARA_ID}")),
        },
        sync_first: sync_first.then(library),
    }
}

/// "Sync first, then restore": the sync Device → Readwyn of every book of the Clara applies
/// first, and merges although the Clara replaces. Then the backup goes back.
#[test]
fn sync_first_then_restore_syncs_every_book_from_the_e_reader_first() {
    let backend = Clara::new(two_books);
    assert_eq!(
        restore(&backend, &request(true)),
        Ok(RestoreReport::default())
    );
    assert_eq!(
        backend.calls(),
        [
            "preview FromDevice merge=true",
            "apply 7",
            "restore 2026-12-03T20-19-47Z.1a2b3c4d"
        ]
    );
    let choices = backend.applied.lock().clone().expect("the sync applied");
    assert!(choices.merge, "the sync first never deletes in the library");
    assert_eq!(choices.unchecked, Vec::<u32>::new(), "every book syncs");
}

/// "Restore without syncing" reads nothing from the e-reader.
#[test]
fn restore_without_syncing_reads_nothing_from_the_e_reader() {
    let backend = Clara::new(two_books);
    assert_eq!(
        restore(&backend, &request(false)),
        Ok(RestoreReport::default())
    );
    assert_eq!(backend.calls(), ["restore 2026-12-03T20-19-47Z.1a2b3c4d"]);
}

/// A sync that fails stops the restore: the e-reader stays as it was, and the error says so.
#[test]
fn a_failed_sync_first_restores_nothing() {
    let backend = Clara::new(|| {
        Err(ApiError::new(
            ErrorKind::Io,
            "The Kobo database cannot be read.",
        ))
    });
    let error = restore(&backend, &request(true)).expect_err("the restore stops");
    assert_eq!(error.kind, ErrorKind::Io);
    assert_eq!(
        error.message,
        "The sync Device → Readwyn did not complete, so Kobo Clara 2E did not change. The Kobo \
         database cannot be read."
    );
    assert_eq!(backend.calls(), ["preview FromDevice merge=true"]);
}

/// A backend that knows the e-readers but cannot list their backups, as a server of another
/// Mac answers without the client (`Wired`: "device backups are not supported").
struct NoBackups;

impl PartialBackend for NoBackups {
    fn known_devices(&self) -> ApiResult<Vec<KnownDevice>> {
        Ok(ereaders())
    }

    fn device_options(&self) -> ApiResult<DeviceOptions> {
        Ok(DeviceOptions::default())
    }

    fn on_device_connect(&self) -> ApiResult<ryn_api::OnDeviceConnect> {
        Ok(ryn_api::OnDeviceConnect::default())
    }

    fn detect_devices(&self) -> ApiResult<Vec<DeviceInfo>> {
        Ok(vec![clara()])
    }

    fn device_backups(&self) -> ApiResult<Vec<DeviceBackup>> {
        Err(ApiError::other("device backups are not supported"))
    }
}

/// The tab of a backend without the backups shows its e-readers and its settings: only the
/// list of the backups is missing, and the message line says why.
#[test]
fn the_tab_loads_without_the_backups() {
    let reply = crate::settings::actions::load_ereaders(&NoBackups).expect("the tab loads");
    let mut state = crate::settings::state::SettingsState::default();
    let asked = state.ereaders_request();
    state.apply_ereaders(&asked, reply);
    assert_eq!(state.ereaders.len(), 2);
    assert_eq!(
        state.message.as_deref(),
        Some("device backups are not supported")
    );
    let groups = state
        .backups
        .groups(&state.ereaders, &state.connected_ereaders, now(), 0);
    assert_eq!(groups, []);
}

/// Escape closes the alert of a restore, and then the window.
#[test]
fn escape_closes_the_alert_of_a_restore() {
    use crate::settings::state::{SettingsEscape, SettingsState};
    let mut state = SettingsState {
        ereaders: ereaders(),
        connected_ereaders: vec![clara()],
        ..SettingsState::default()
    };
    state.backups = loaded();
    let apps = Default::default();
    assert_eq!(state.escape_target(false, &apps), SettingsEscape::Nothing);
    assert!(state.backups.ask_restore(
        "2026-12-08T14-02-00Z.1a2b3c4d",
        &state.ereaders.clone(),
        &state.connected_ereaders.clone()
    ));
    assert!(state.backups.asking());
    assert_eq!(state.escape_target(false, &apps), SettingsEscape::Restore);
    state.backups.cancel_restore();
    assert_eq!(state.escape_target(false, &apps), SettingsEscape::Nothing);
}
