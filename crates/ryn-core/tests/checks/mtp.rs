use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{
    BookId, DeviceBlockReason, DeviceConnection, DeviceFeature, DeviceInfo, DeviceKind, ErrorKind,
    SyncChoices, SyncDirection,
};
use ryn_fixtures::mtp::{self as fixtures, Band};
use ryn_mtp::testing::{Rules, VirtualBus, VirtualDevice};
use ryn_view::book::state::BookTarget;
use ryn_view::book::sync_first::{DeviceCopy, DeviceCopyRequest, remove_copy, send_again};
use ryn_view::settings::backups::{RestoreRequest, RestoreTarget, restore};

const DUNE: BookId = BookId(1);
const EMMA: BookId = BookId(3);
const PIRANESI: BookId = BookId(7);
const EMMA_PATH: &str = "documents/Emma - Jane Austen.mobi";
const PLACE: u64 = 1;
const BUSY: &str = "The Kindle is busy and does not answer. Wait a moment, then try again.";

struct Plugged {
    bus: VirtualBus,
    device: PathBuf,
}

fn plug(env: &Env, band: Band) -> Plugged {
    plug_with(env, band, |_| {})
}

fn plug_with(env: &Env, band: Band, change: impl FnOnce(&mut VirtualDevice)) -> Plugged {
    let device = env.dir.path().join(format!("mtp-{}", band.name()));
    fixtures::write_device(band, &device).unwrap();
    let (usb, model) = if band.is_kindle() {
        (ryn_mtp::KINDLE, "Kindle")
    } else {
        (ryn_mtp::ANDROID_TOLINO, "tolino")
    };
    let mut virtual_device = VirtualDevice::new(usb, PLACE, model, device.clone());
    virtual_device.rules = Rules::new(band.hidden(), band.blocked_extensions());
    change(&mut virtual_device);
    let bus = VirtualBus::new();
    bus.plug(virtual_device);
    env.core.use_mtp_bus(Arc::new(bus.clone()));
    Plugged { bus, device }
}

fn found(env: &Env) -> DeviceInfo {
    let devices = env.core.detect_devices().unwrap();
    let mtp: Vec<DeviceInfo> = devices
        .into_iter()
        .filter(|d| d.connection == DeviceConnection::Mtp)
        .collect();
    assert_eq!(mtp.len(), 1, "{mtp:?}");
    mtp.into_iter().next().unwrap()
}

fn sync(env: &Env, lib: &ryn_api::LibraryId, mount: &Path, direction: SyncDirection) {
    env.sync_at(lib, mount, direction);
}

fn temporary_files(folder: &Path) -> Vec<String> {
    fs::read_dir(folder)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| ryn_api::fs_temp::temporary_process(n).is_some())
        .collect()
}

#[test]
fn an_mtp_kindle_of_each_band_is_found_with_what_it_lacks() {
    for band in Band::KINDLE {
        let env = Env::new();
        plug(&env, band);
        let device = found(&env);
        let name = band.name();
        assert_eq!(device.kind, DeviceKind::Kindle, "{name}");
        assert_eq!(device.name, "Kindle", "{name}");
        assert_eq!(device.model.as_deref(), Some("Kindle"), "{name}");
        assert_eq!(device.art.as_deref(), Some("kindle"), "{name}");
        assert_eq!(device.connection.label(), "USB (MTP)");
        assert!(device.blocked.is_none(), "{name}");
        assert!(!device.needs_access, "{name}");
        assert_eq!(device.id, None, "{name}: no ID before the first sync");
        assert_eq!(device.capacity_bytes, Some(8 << 30), "{name}");
        assert!(device.book_count.is_some_and(|n| n >= 2), "{name}");
        assert!(
            device
                .mount_point
                .starts_with(env.paths.app_support.join("MTP devices")),
            "{name}: {}",
            device.mount_point.display()
        );
        let lacks = |feature| device.unavailable.iter().find(|u| u.feature == feature);
        assert!(
            lacks(DeviceFeature::Model).is_none(),
            "{name}: the MTP name gives it"
        );
        assert!(lacks(DeviceFeature::ProgressToDevice).is_some(), "{name}");
        assert!(lacks(DeviceFeature::Collections).is_some(), "{name}");
        if band.shows_system() {
            assert_eq!(device.firmware.as_deref(), Some("5.16.6"), "{name}");
            assert!(lacks(DeviceFeature::Firmware).is_none(), "{name}");
            assert!(lacks(DeviceFeature::MyWords).is_none(), "{name}");
        } else {
            assert_eq!(device.firmware, None, "{name}");
            for feature in [DeviceFeature::Firmware, DeviceFeature::MyWords] {
                let reason = &lacks(feature).expect("listed").reason;
                assert!(
                    reason.contains("hides its system folder"),
                    "{name}: {reason}"
                );
            }
        }
    }
}

#[test]
fn device_to_readwyn_brings_the_progress_and_the_highlight_of_each_band_and_writes_the_id() {
    for band in Band::KINDLE {
        let env = Env::new();
        let lib = env.imported_books(&[DUNE]);
        let plugged = plug(&env, band);
        let mount = found(&env).mount_point;
        sync(&env, &lib, &mount, SyncDirection::FromDevice);
        let name = band.name();
        let detail = env.core.book(&lib, DUNE).unwrap();
        let highlight = detail
            .annotations
            .iter()
            .find(|a| a.text == fixtures::DUNE_HIGHLIGHT)
            .unwrap_or_else(|| panic!("{name}: no highlight in {:?}", detail.annotations));
        assert_eq!(highlight.source, "kindle", "{name}");
        let colour = if band == Band::Kindle5_20 {
            ryn_api::HighlightColor::Blue
        } else {
            ryn_api::HighlightColor::Yellow
        };
        assert_eq!(highlight.color, colour, "{name}");
        let percent = detail
            .row
            .percent_read
            .unwrap_or_else(|| panic!("{name}: no progress"));
        assert!((49.0..=51.0).contains(&percent), "{name}: {percent}");
        let id = fs::read_to_string(plugged.device.join(".readwyn/device-id")).unwrap();
        let device = found(&env);
        assert_eq!(device.id.as_deref(), Some(id.trim()), "{name}");
        let known = env.core.known_devices().unwrap();
        assert_eq!(known.len(), 1, "{name}");
        assert_eq!(known[0].key, format!("kindle:{}", id.trim()), "{name}");
        let again = env
            .core
            .preview_device_sync(&lib, &mount, SyncDirection::FromDevice)
            .unwrap();
        assert!(again.rows.is_empty(), "{name}: {:?}", again.rows);
    }
}

#[test]
fn a_book_goes_to_an_mtp_kindle_of_each_band_and_leaves_it_with_its_files() {
    for band in Band::KINDLE {
        let env = Env::new();
        let lib = env.imported_books(&[DUNE, EMMA]);
        let plugged = plug(&env, band);
        found(&env);
        let name = band.name();
        let report = env.core.send_to_device(&lib, &[EMMA]).unwrap();
        assert_eq!(report.copied, [EMMA], "{name}: {report:?}");
        let sent = fs::read(plugged.device.join(EMMA_PATH)).unwrap();
        let text = ryn_convert::mobi_text(&sent).unwrap();
        assert_eq!(text.title.as_deref(), Some("Emma"), "{name}");
        assert!(
            temporary_files(&plugged.device.join("documents")).is_empty(),
            "{name}"
        );
        assert!(
            plugged.device.join(".readwyn/device-id").is_file(),
            "{name}"
        );

        let mount = found(&env).mount_point;
        env.core.remove_from_device(&lib, EMMA, &mount).unwrap();
        assert!(!plugged.device.join(EMMA_PATH).exists(), "{name}");

        sync(&env, &lib, &mount, SyncDirection::FromDevice);
        env.core.remove_from_device(&lib, DUNE, &mount).unwrap();
        assert!(!plugged.device.join(fixtures::DUNE_PATH).exists(), "{name}");
        assert!(
            !plugged
                .device
                .join("documents/Dune - Frank Herbert.sdr")
                .exists(),
            "{name}"
        );
        let detail = env.core.book(&lib, DUNE).unwrap();
        assert!(!detail.annotations.is_empty(), "{name}");
    }
}

#[test]
fn a_file_that_another_program_wrote_after_the_preview_is_not_overwritten_and_the_reason_is_named()
{
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    let plugged = plug(&env, Band::Kindle5_17_1);
    let mount = found(&env).mount_point;
    let preview = env
        .core
        .preview_device_sync(&lib, &mount, SyncDirection::FromDevice)
        .unwrap();
    let id_file = plugged.device.join(".readwyn/device-id");
    fs::create_dir_all(id_file.parent().unwrap()).unwrap();
    fs::write(&id_file, "4f0c2d36-0000-4000-8000-000000000001\n").unwrap();
    assert!(plugged.bus.rescan(PLACE));
    let error = env
        .core
        .apply_device_sync(
            &lib,
            preview.id,
            &SyncChoices {
                merge: true,
                unchecked: Vec::new(),
            },
        )
        .unwrap_err();
    assert!(
        error.message.contains(".readwyn/device-id"),
        "{}",
        error.message
    );
    assert!(
        error.message.contains("changed on the Kindle"),
        "{}",
        error.message
    );
    assert_eq!(
        fs::read_to_string(&id_file).unwrap(),
        "4f0c2d36-0000-4000-8000-000000000001\n",
        "the file of the other program stays"
    );
}

#[test]
fn a_busy_kindle_says_so_and_a_new_try_works() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    let plugged = plug(&env, Band::Kindle5_17_1);
    found(&env);
    assert!(plugged.bus.wedge(PLACE));
    let error = env.core.device_books(&lib).unwrap_err();
    assert_eq!(error.kind, ErrorKind::NotConnected, "{error:?}");
    assert!(error.message.contains("busy"), "{}", error.message);
    let device = found(&env);
    assert!(device.blocked.is_none(), "{:?}", device.blocked);
    let contents = env.core.device_books(&lib).unwrap();
    assert_eq!(contents.in_library, [DUNE]);
}

#[test]
fn a_kindle_whose_open_fails_as_busy_works_after_try_again() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    let plugged = plug_with(&env, Band::Kindle5_17_1, |_| {});
    plugged.bus.busy_at_open(PLACE, 1);
    let device = found(&env);
    assert_eq!(
        device.blocked.as_ref().map(|b| b.reason),
        Some(DeviceBlockReason::Busy),
        "{device:?}"
    );
    let device = found(&env);
    assert!(device.blocked.is_none(), "{:?}", device.blocked);
    let contents = env.core.device_books(&lib).unwrap();
    assert_eq!(contents.in_library, [DUNE]);
}

#[test]
fn an_e_reader_that_shows_no_storage_asks_for_the_unlock_and_works_after_it() {
    use ryn_mtp::MtpError;
    const UNLOCK: &str = "Unlock the e-reader and allow file transfer on its screen.";
    let message = |env: &Env| found(env).blocked.map(|b| b.message);
    for band in [Band::TolinoA4, Band::Kindle5_17_1] {
        let name = band.name();
        let env = Env::new();
        let lib = env.core.create_library("Library").unwrap().id;
        let plugged = plug(&env, band);
        plugged.bus.hide_storage(PLACE, true);
        for check in 1..=2 {
            assert_eq!(message(&env).as_deref(), Some(UNLOCK), "{name}: {check}");
        }
        plugged.bus.hide_storage(PLACE, false);
        assert_eq!(message(&env), None, "{name}");
        env.core.device_books(&lib).unwrap();

        plugged.bus.fail_lists(PLACE, 1, MtpError::Gone);
        env.core.device_books(&lib).unwrap_err();
        plugged.bus.hide_storage(PLACE, true);
        let error = env.core.device_books(&lib).unwrap_err();
        assert_eq!(error.kind, ErrorKind::NotConnected, "{name}: {error:?}");
        assert_eq!(error.message, UNLOCK, "{name}");
        assert_eq!(message(&env).as_deref(), Some(UNLOCK), "{name}");
        plugged.bus.hide_storage(PLACE, false);
        assert_eq!(message(&env), None, "{name}");
        env.core.device_books(&lib).unwrap();
    }
}

#[test]
fn a_kindle_whose_first_refreshes_fail_stays_blocked_with_the_reason_until_one_works() {
    use ryn_mtp::MtpError;
    for (fault, message) in [
        (MtpError::Busy, BUSY),
        (
            MtpError::Other("a general error".into()),
            "The Kindle did not answer as expected. Unplug the Kindle, plug it in again, then try again.",
        ),
    ] {
        let env = Env::new();
        let lib = env.imported_books(&[DUNE]);
        let plugged = plug(&env, Band::Kindle5_17_1);
        plugged.bus.fail_lists(PLACE, 3, fault.clone());
        let checks = [(); 3].map(|()| env.core.detect_devices().unwrap());
        let shown = checks.map(|devices| {
            let blocked = devices.into_iter().filter_map(|d| d.blocked);
            blocked.map(|b| b.message).collect::<Vec<_>>()
        });
        assert_eq!(shown, [(); 3].map(|()| [message]));
        let device = found(&env);
        assert!(device.blocked.is_none(), "{fault:?}: {:?}", device.blocked);
        let contents = env.core.device_books(&lib).unwrap();
        assert_eq!(contents.in_library, [DUNE], "{fault:?}");
    }
}

#[test]
fn a_kindle_that_fails_after_another_program_lets_go_does_not_name_that_program() {
    let env = Env::new();
    let plugged = plug(&env, Band::Kindle5_17_1);
    plugged.bus.hold(PLACE, true);
    let mount = found(&env).mount_point;
    fs::create_dir_all(mount.parent().unwrap()).unwrap();
    fs::write(&mount, b"x").unwrap();
    plugged.bus.hold(PLACE, false);
    for check in 1..=2 {
        let blocked = found(&env).blocked.expect("blocked");
        assert_eq!(blocked.reason, DeviceBlockReason::Failed, "check {check}");
        let message = ryn_api::fault::Fault::DiskError.message();
        assert_eq!(blocked.message, message, "check {check}");
    }
    fs::remove_file(&mount).unwrap();
    let device = found(&env);
    assert!(device.blocked.is_none(), "{:?}", device.blocked);
}

#[test]
fn a_kindle_that_another_program_holds_names_it_and_works_after_it_lets_go() {
    let env = Env::new();
    let plugged = plug(&env, Band::Kindle5_17_1);
    plugged.bus.hold(PLACE, true);
    let device = found(&env);
    let blocked = device.blocked.expect("blocked");
    assert_eq!(blocked.reason, DeviceBlockReason::HeldByAnotherProgram);
    assert!(
        blocked.message.contains("Another program"),
        "{}",
        blocked.message
    );
    #[cfg(target_os = "linux")]
    assert!(
        blocked.message.contains("file manager"),
        "{}",
        blocked.message
    );
    #[cfg(target_os = "macos")]
    assert!(
        blocked.message.contains("Image Capture"),
        "{}",
        blocked.message
    );
    plugged.bus.hold(PLACE, false);
    let device = found(&env);
    assert!(device.blocked.is_none(), "{:?}", device.blocked);
    assert_eq!(device.kind, DeviceKind::Kindle);
}

#[test]
fn an_alert_action_on_a_blocked_kindle_gives_the_reason_of_the_block() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    let plugged = plug(&env, Band::Kindle5_17_1);
    let mount = found(&env).mount_point;
    sync(&env, &lib, &mount, SyncDirection::FromDevice);
    let key = found(&env).key;
    assert!(key.is_some(), "the Kindle synced");
    let books = || {
        fs::read_dir(plugged.device.join("documents"))
            .unwrap()
            .count()
    };
    let before = books();
    let request = |sync_first| DeviceCopyRequest {
        copy: DeviceCopy {
            target: BookTarget {
                library: lib.clone(),
                book: DUNE,
            },
            device_name: "Kindle".into(),
            mount: mount.clone(),
            key: key.clone(),
            other_program: false,
            stays: false,
        },
        sync_first,
    };
    let connect_again = |block: &dyn Fn()| {
        plugged.bus.unplug(PLACE);
        assert!(env.core.detect_devices().unwrap().is_empty());
        block();
        let device = VirtualDevice::new(ryn_mtp::KINDLE, PLACE, "Kindle", plugged.device.clone());
        plugged.bus.plug(device);
    };
    let blocks: [(&dyn Fn(), &str); 2] = [
        (&|| plugged.bus.busy_at_open(PLACE, 100), "is busy"),
        (&|| plugged.bus.hold(PLACE, true), "Another program"),
    ];
    for (block, reason) in blocks {
        connect_again(block);
        for sync_first in [true, false] {
            let request = request(sync_first);
            let restore_request = RestoreRequest {
                backup: "2026-09-02T10-00-00Z".into(),
                time: "2 Sep, 10:00".into(),
                target: RestoreTarget {
                    name: "Kindle".into(),
                    mount: mount.clone(),
                    key: key.clone(),
                },
                sync_first: sync_first.then(|| lib.clone()),
            };
            for (action, error) in [
                ("send", send_again(&env.core, &request).unwrap_err()),
                ("removal", remove_copy(&env.core, &request).unwrap_err()),
                ("restore", restore(&env.core, &restore_request).unwrap_err()),
            ] {
                assert_eq!(error.kind, ErrorKind::NotConnected, "{action}: {error:?}");
                assert!(
                    error.message.contains(reason),
                    "{action}, sync_first {sync_first}: {}",
                    error.message
                );
            }
        }
        assert_eq!(books(), before, "{reason}");
    }
    plugged.bus.hold(PLACE, false);
    plugged.bus.busy_at_open(PLACE, 0);
    remove_copy(&env.core, &request(false)).unwrap();
    assert!(books() < before);
}

#[test]
fn a_kindle_that_leaves_during_a_write_gives_the_fault_of_a_device_that_left() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    let plugged = plug(&env, Band::Kindle5_17_1);
    let mount = found(&env).mount_point;
    let preview = env
        .core
        .preview_device_sync(&lib, &mount, SyncDirection::FromDevice)
        .unwrap();
    plugged.bus.unplug_at_next_write(PLACE);
    let error = env
        .core
        .apply_device_sync(
            &lib,
            preview.id,
            &SyncChoices {
                merge: true,
                unchecked: Vec::new(),
            },
        )
        .unwrap_err();
    assert_eq!(error.message, ryn_api::fault::Fault::DeviceGone.message());
    assert!(!plugged.device.join(".readwyn/device-id").exists());
    let devices = env.core.detect_devices().unwrap();
    assert!(devices.is_empty(), "{devices:?}");
}

#[test]
fn eject_ends_the_session_and_the_kindle_comes_back_when_it_connects_again() {
    let env = Env::new();
    let plugged = plug(&env, Band::Kindle5_20);
    let mount = found(&env).mount_point;
    env.core.eject_device(&mount).unwrap();
    assert!(env.core.detect_devices().unwrap().is_empty());
    let device = VirtualDevice::new(ryn_mtp::KINDLE, PLACE, "Kindle", plugged.device.clone());
    plugged.bus.unplug(PLACE);
    assert!(env.core.detect_devices().unwrap().is_empty());
    plugged.bus.plug(device);
    assert_eq!(found(&env).mount_point, mount);
}

#[test]
fn a_kindle_that_another_program_holds_ejects() {
    let env = Env::new();
    let plugged = plug(&env, Band::Kindle5_17_1);
    plugged.bus.hold(PLACE, true);
    let device = found(&env);
    assert!(device.blocked.is_some());
    env.core.eject_device(&device.mount_point).unwrap();
    assert!(env.core.detect_devices().unwrap().is_empty());
}

#[test]
fn an_android_tolino_over_mtp_takes_books_and_gives_the_highlights_of_notes_txt() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE, EMMA]);
    for old in env.core.book(&lib, DUNE).unwrap().row.shelves {
        env.core.set_shelf(&lib, DUNE, &old, false).unwrap();
    }
    env.core.set_shelf(&lib, DUNE, "Sci-Fi", true).unwrap();
    let plugged = plug(&env, Band::TolinoA4);
    let device = found(&env);
    assert_eq!(device.kind, DeviceKind::AndroidTolino);
    assert_eq!(device.firmware.as_deref(), Some("16.2.2"));
    assert_eq!(device.model.as_deref(), Some("tolino"));
    assert!(
        device
            .unavailable
            .iter()
            .all(|u| u.feature != DeviceFeature::Model),
        "{:?}",
        device.unavailable
    );
    assert!(device.blocked.is_none());
    assert!(!device.needs_access);
    let mount = device.mount_point;

    let contents = env.core.device_books(&lib).unwrap();
    assert!(contents.in_library.contains(&EMMA), "{contents:?}");
    let notes = fs::read(plugged.device.join("notes.txt")).unwrap();
    let preview = env
        .core
        .preview_device_sync(&lib, &mount, SyncDirection::FromDevice)
        .unwrap();
    let added: Vec<&str> = preview
        .rows
        .iter()
        .filter_map(|r| match &r.item {
            ryn_api::SyncItem::AddHighlight { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(added, [fixtures::TOLINO_HIGHLIGHT], "{:?}", preview.rows);
    sync(&env, &lib, &mount, SyncDirection::FromDevice);
    let detail = env.core.book(&lib, EMMA).unwrap();
    assert!(
        detail
            .annotations
            .iter()
            .any(|a| a.source == "tolino" && a.text == fixtures::TOLINO_HIGHLIGHT),
        "{:?}",
        detail.annotations
    );
    let again = env
        .core
        .preview_device_sync(&lib, &mount, SyncDirection::FromDevice)
        .unwrap();
    assert!(
        !again
            .rows
            .iter()
            .any(|r| matches!(r.item, ryn_api::SyncItem::AddHighlight { .. })),
        "{:?}",
        again.rows
    );
    assert_eq!(fs::read(plugged.device.join("notes.txt")).unwrap(), notes);
    let book = ryn_formats::read_metadata(
        &plugged.device.join(fixtures::TOLINO_BOOK),
        ryn_api::Format::Epub,
    )
    .unwrap();
    assert_eq!(book.title.as_deref(), Some("Emma"));
    assert!(
        fs::metadata(plugged.device.join(fixtures::TOLINO_BOOK))
            .unwrap()
            .len()
            > fs::metadata(mount.join(fixtures::TOLINO_BOOK))
                .unwrap()
                .len()
    );

    let report = env.core.send_to_device(&lib, &[DUNE]).unwrap();
    assert_eq!(report.copied, [DUNE], "{report:?}");
    let sent = plugged
        .device
        .join("Books/Sci-Fi/Frank Herbert - Dune.epub");
    let meta = ryn_formats::read_metadata(&sent, ryn_api::Format::Epub).unwrap();
    assert_eq!(meta.title.as_deref(), Some("Dune"));
    assert!(plugged.device.join(".readwyn/device-id").is_file());
    assert!(temporary_files(&plugged.device.join("Books/Sci-Fi")).is_empty());

    env.core.remove_from_device(&lib, DUNE, &mount).unwrap();
    assert!(!sent.exists());
    assert_eq!(env.core.device_files(&lib, DUNE).unwrap(), []);
    assert!(plugged.device.join(fixtures::TOLINO_BOOK).is_file());

    env.core.eject_device(&mount).unwrap();
    assert!(env.core.detect_devices().unwrap().is_empty());
}

#[test]
fn the_books_of_an_mtp_device_come_in_whole() {
    for band in Band::KINDLE.into_iter().chain([Band::TolinoA4]) {
        let env = Env::new();
        let plugged = plug(&env, band);
        let name = band.name();
        let lib = env.core.create_library("Home library").unwrap().id;
        let mount = found(&env).mount_point;
        let before = files_of(&plugged.device);
        let books = env.core.device_import_books(&lib, &mount).unwrap().books;
        let keys: Vec<String> = books.iter().map(|b| b.key.clone()).collect();
        assert!(!keys.is_empty(), "{name}");
        for book in &books {
            let size = fs::metadata(plugged.device.join(&book.key)).unwrap().len();
            assert_eq!(book.size, Some(size), "{name}: {}", book.key);
        }
        let looks = env.core.device_import_looks(&mount, &keys).unwrap();
        assert!(
            looks.iter().all(|look| look.cannot.is_none()),
            "{name}: {looks:?}"
        );
        let done = env.core.import_device_books(&lib, &mount, &keys).unwrap();
        assert_eq!(done.not_imported, [], "{name}");
        assert_eq!(done.report.added.len(), keys.len(), "{name}");
        for book in done.report.added {
            env.core.open_reader(&lib, book).unwrap();
        }
        assert_eq!(
            files_of(&plugged.device),
            before,
            "{name}: the device changed"
        );
    }
}

#[test]
fn a_refresh_that_stops_on_this_computer_changes_nothing_on_the_kindle() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE, EMMA]);
    let plugged = plug(&env, Band::Kindle5_17_1);
    let mount = found(&env).mount_point;
    let preview = env
        .core
        .preview_device_sync(&lib, &mount, SyncDirection::FromDevice)
        .unwrap();
    let apply = || {
        let choices = SyncChoices {
            merge: true,
            unchecked: Vec::new(),
        };
        env.core.apply_device_sync(&lib, preview.id, &choices)
    };
    let highlights = || env.core.book(&lib, DUNE).unwrap().annotations;
    let (device, library) = (files_of(&plugged.device), highlights());
    let sdr = mount.join("documents/Dune - Frank Herbert.sdr");
    fs::remove_dir_all(&sdr).unwrap();
    fs::write(&sdr, b"x").unwrap();

    let sent = env.core.send_to_device(&lib, &[EMMA]);
    assert!(sent.is_err(), "{sent:?}");
    assert!(files_of(&plugged.device) == device, "the send: {sent:?}");
    let applied = apply();
    assert!(
        files_of(&plugged.device) == device,
        "the apply: {applied:?}"
    );
    assert!(applied.is_err(), "{applied:?}");
    assert_eq!(highlights(), library);

    fs::remove_file(&sdr).unwrap();
    apply().unwrap();
    assert!(
        highlights()
            .iter()
            .any(|a| a.text == fixtures::DUNE_HIGHLIGHT)
    );
    assert!(plugged.device.join(".readwyn/device-id").is_file());
}

#[test]
fn a_removal_that_the_kindle_does_not_take_keeps_the_record_of_the_book() {
    let env = Env::new();
    let lib = env.imported_books(&[EMMA]);
    let plugged = plug(&env, Band::Kindle5_17_1);
    let mount = found(&env).mount_point;
    env.core.send_to_device(&lib, &[EMMA]).unwrap();
    let paths = || -> Vec<String> {
        let paths = env.core.book_device_paths(&lib, EMMA).unwrap();
        paths.into_iter().map(|(_, path, _)| path).collect()
    };
    assert_eq!(paths(), [EMMA_PATH]);

    plugged.bus.unplug_at_next_write(PLACE);
    let error = env.core.remove_from_device(&lib, EMMA, &mount).unwrap_err();
    assert_eq!(error.message, ryn_api::fault::Fault::DeviceGone.message());
    assert!(plugged.device.join(EMMA_PATH).is_file());
    assert_eq!(paths(), [EMMA_PATH]);

    let device = VirtualDevice::new(ryn_mtp::KINDLE, PLACE, "Kindle", plugged.device.clone());
    assert!(env.core.detect_devices().unwrap().is_empty());
    plugged.bus.plug(device);
    assert_eq!(found(&env).mount_point, mount);
    assert_eq!(env.core.device_files(&lib, EMMA).unwrap().len(), 1);
    env.core.remove_from_device(&lib, EMMA, &mount).unwrap();
    assert!(!plugged.device.join(EMMA_PATH).exists());
    assert_eq!(paths(), [""; 0]);
}

#[test]
fn a_removal_that_a_connected_kindle_does_not_take_can_run_again() {
    use ryn_mtp::MtpError;
    for (fault, message) in [
        (MtpError::Busy, BUSY),
        (
            MtpError::Refused(EMMA_PATH.to_owned()),
            "The Kindle refused the change of documents/Emma - Jane Austen.mobi. Unplug the Kindle, plug it in again, then try again.",
        ),
    ] {
        let env = Env::new();
        let lib = env.imported_books(&[EMMA]);
        let plugged = plug(&env, Band::Kindle5_17_1);
        let mount = found(&env).mount_point;
        env.core.send_to_device(&lib, &[EMMA]).unwrap();

        plugged.bus.fail_next_delete(PLACE, fault.clone());
        let error = env.core.remove_from_device(&lib, EMMA, &mount).unwrap_err();
        assert_eq!(error.message, message);
        assert!(plugged.device.join(EMMA_PATH).is_file(), "{fault:?}");

        let device = found(&env);
        assert!(device.blocked.is_none(), "{fault:?}: {:?}", device.blocked);
        let files = env.core.device_files(&lib, EMMA).unwrap();
        assert_eq!(files.len(), 1, "{fault:?}: the page shows no copy");
        env.core.remove_from_device(&lib, EMMA, &mount).unwrap();
        assert!(!plugged.device.join(EMMA_PATH).exists(), "{fault:?}");
        assert!(env.core.device_files(&lib, EMMA).unwrap().is_empty());
    }
}

fn files_of(folder: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    let mut out = std::collections::BTreeMap::new();
    let mut folders = vec![folder.to_owned()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                out.insert(path.clone(), fs::read(&path).unwrap());
            }
        }
    }
    out
}

/// The file system of the device allows 255 bytes for a name.
#[test]
fn a_book_with_a_long_title_goes_to_an_mtp_device_and_again_after_a_change() {
    for (band, renames) in [
        (Band::Kindle5_17_1, true),
        (Band::Kindle5_17_1, false),
        (Band::TolinoA4, true),
    ] {
        let env = Env::new();
        let lib = env.imported_books(&[PIRANESI]);
        let plugged = plug_with(&env, band, |device| device.supports_rename = renames);
        let name = format!("{}, rename {renames}", band.name());
        found(&env);
        let send = |title: String| {
            let edit = ryn_api::BookEdit {
                title: Some(title),
                authors: Some(vec!["漢".into()]),
                ..Default::default()
            };
            env.core.edit_details(&lib, PIRANESI, &edit).unwrap();
            let report = env.core.send_to_device(&lib, &[PIRANESI]).unwrap();
            assert_eq!(report.copied, [PIRANESI], "{name}: {report:?}");
            let files = env.core.device_files(&lib, PIRANESI).unwrap();
            let path = plugged.device.join(&files[0].path);
            assert!(path.file_name().unwrap().len() >= 230, "{name}: {path:?}");
            (path.clone(), fs::read(&path).unwrap())
        };
        let (path, first) = send("漢".repeat(100));
        let before = files_of(&plugged.device);
        let (again, second) = send("字".repeat(100));
        assert_eq!(again, path, "{name}: the path of the first send");
        assert!(first != second, "{name}: the changed book");
        assert!(
            files_of(&plugged.device).keys().eq(before.keys()),
            "{name}: a file of a write stayed"
        );
    }
}

#[test]
fn two_books_with_the_same_long_title_go_to_an_mtp_device_and_again() {
    const BOOKS: [BookId; 2] = [EMMA, PIRANESI];
    for (band, renames) in [
        (Band::Kindle5_17_1, true),
        (Band::Kindle5_17_1, false),
        (Band::TolinoA4, false),
    ] {
        let env = Env::new();
        let lib = env.imported_books(&[EMMA, PIRANESI]);
        let plugged = plug_with(&env, band, |device| device.supports_rename = renames);
        let name = format!("{}, rename {renames}", band.name());
        found(&env);
        for title in ["漢", "字"] {
            let edit = ryn_api::BookEdit {
                title: Some(title.repeat(100)),
                authors: Some(vec!["漢".into()]),
                ..Default::default()
            };
            for book in BOOKS {
                env.core.edit_details(&lib, book, &edit).unwrap();
            }
            let report = env.core.send_to_device(&lib, &BOOKS).unwrap();
            assert_eq!(report.copied, BOOKS, "{name}: {report:?}");
        }
        let paths = BOOKS.map(|book| env.core.device_files(&lib, book).unwrap()[0].path.clone());
        assert_ne!(paths[0], paths[1], "{name}");
        for path in paths {
            assert!(plugged.device.join(&path).is_file(), "{name}: {path}");
        }
    }
}

#[test]
fn a_read_of_the_kindle_during_a_send_loses_no_sent_book() {
    use ryn_device_sync::send_to_device::WRITE_PAUSE;
    let env = Env::new();
    let lib = env.imported_books(&[EMMA, PIRANESI]);
    let plugged = plug(&env, Band::Kindle5_17_1);
    let mount = found(&env).mount_point;
    let (at_second, second) = std::sync::mpsc::channel();
    let (go, gate) = std::sync::mpsc::channel::<()>();
    let paused = std::sync::Mutex::new((0, gate));
    let kindle = mount.clone();
    *WRITE_PAUSE.lock() = Some(Arc::new(move |at: &Path| {
        let mut paused = paused.lock().unwrap();
        paused.0 += usize::from(at == kindle);
        if at == kindle && paused.0 == 2 {
            at_second.send(()).unwrap();
            let _ = paused.1.recv();
        }
    }));
    let report = std::thread::scope(|scope| {
        let go = go;
        let send = scope.spawn(|| env.core.send_to_device(&lib, &[EMMA, PIRANESI]));
        let wait = std::time::Duration::from_secs(60);
        second.recv_timeout(wait).expect("the second book");
        env.core.sync_counts(&lib, &mount).unwrap();
        env.core.mounted_device_books(&lib, &mount).unwrap();
        env.core.detect_devices().unwrap();
        drop(go);
        send.join().unwrap().unwrap()
    });
    *WRITE_PAUSE.lock() = None;
    assert_eq!(report.copied, [EMMA, PIRANESI], "{report:?}");
    for book in report.copied {
        let recorded = env.core.book_device_paths(&lib, book).unwrap();
        let file = plugged.device.join(&recorded[0].1);
        assert!(file.is_file(), "{} is not on the Kindle", file.display());
    }
    assert!(plugged.device.join(".readwyn/device-id").is_file());
}

#[test]
fn a_read_of_the_kindle_during_a_removal_does_not_bring_the_book_back() {
    let env = Env::new();
    let lib = env.imported_books(&[DUNE]);
    let plugged = plug(&env, Band::Kindle5_17_1);
    let mount = found(&env).mount_point;
    let turn = env.core.device_sync().mtp_write_turn(&mount);
    env.core.mtp_refresh(&mount).unwrap();
    fs::remove_file(mount.join(fixtures::DUNE_PATH)).unwrap();
    std::thread::scope(|scope| {
        let read = scope.spawn(|| env.core.mounted_device_books(&lib, &mount));
        read.join().unwrap().unwrap();
    });
    env.core.mtp_write_back(&mount).unwrap();
    drop(turn);
    assert!(!plugged.device.join(fixtures::DUNE_PATH).exists());
    fs::write(plugged.device.join("documents/new.txt"), b"x").unwrap();
    assert!(plugged.bus.rescan(PLACE));
    env.core.mounted_device_books(&lib, &mount).unwrap();
    assert!(mount.join("documents/new.txt").exists());
}
