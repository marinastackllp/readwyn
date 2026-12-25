#[path = "../support/mod.rs"]
mod support;

use std::fs;
use std::path::PathBuf;

use ryn_api::calls::*;
use ryn_api::{
    AnnotationKind, BookId, DeviceFeature, DeviceKind, DeviceOptions, KindleContentType,
    LeftOutKind, SyncDirection, SyncField, SyncItem,
};
use ryn_fixtures::kindle::{KindleBook, MbpEntry, kindle_mbp, write_kindle};
use ryn_store::StepClock;
use ryn_view::book::state::BookTarget;
use ryn_view::book::sync_first::{DeviceCopy, DeviceCopyRequest, send_again};
use support::{Env, START};

const DUNE: BookId = BookId(1);
const DUNE_PATH: &str = "documents/Dune - Frank Herbert.mobi";
const EMMA_PATH: &str = "documents/Emma - Jane Austen.mobi";

fn kindle(env: &Env) -> PathBuf {
    env.paths.mount_roots[0].join("Kindle")
}

fn dune_book() -> KindleBook {
    let spec = ryn_fixtures::calibre::standard_books()
        .into_iter()
        .find(|b| b.id == 1)
        .unwrap()
        .spec;
    KindleBook::new(DUNE_PATH, spec, 0x00D0_0E01)
}

fn kindle_with_dune(env: &Env) -> KindleBook {
    let mut dune = dune_book();
    let html = dune.html();
    let paragraph = &dune.spec.chapters[1][1];
    let start = html.find(paragraph.as_str()).unwrap() as u32;
    let highlight = "sand sand sand";
    let end = start + highlight.len() as u32;
    let note_at = start + 20;
    dune.mbp = Some(kindle_mbp(
        "Dune",
        dune.uid,
        html.len() as u32 / 2,
        1_790_000_000,
        &[
            MbpEntry::Highlight {
                start,
                end,
                text: highlight.into(),
            },
            MbpEntry::Note {
                start: note_at,
                end: note_at + 4,
                text: "Dry.".into(),
            },
        ],
    ));
    let mut other_spec = ryn_fixtures::books::BookSpec::new("Not Here", "Nobody");
    other_spec.chapters = vec![vec!["Only on the Kindle.".into()]];
    let other = KindleBook::new("documents/Not Here - Nobody.mobi", other_spec, 9);
    write_kindle(&kindle(env), &[dune.clone(), other]);
    dune
}

#[test]
fn a_kindle_is_detected_with_what_it_lacks() {
    let env = Env::new();
    kindle_with_dune(&env);
    let device = env.core.detect_device().unwrap().unwrap();
    assert_eq!(device.kind, DeviceKind::Kindle);
    assert_eq!(device.mount_point, kindle(&env));
    assert_eq!(device.name, "Kindle");
    assert_eq!(device.model, None);
    assert_eq!(device.firmware, None);
    assert_eq!(device.art.as_deref(), Some("kindle-keyboard"));
    assert_eq!(device.book_count, Some(2));
    let lacks: Vec<DeviceFeature> = device.unavailable.iter().map(|u| u.feature).collect();
    assert!(lacks.contains(&DeviceFeature::Status));
    assert!(lacks.contains(&DeviceFeature::HighlightsToDevice));
    assert!(lacks.contains(&DeviceFeature::MyWords));
    assert!(!lacks.contains(&DeviceFeature::ProgressToDevice));
}

#[test]
fn device_to_readwyn_brings_progress_and_annotations_and_registers_the_kindle() {
    let env = Env::new();
    let lib = env.imported();
    kindle_with_dune(&env);
    let preview = env
        .core
        .preview_device_sync(&lib, &kindle(&env), SyncDirection::FromDevice)
        .unwrap();
    for row in &preview.rows {
        if let SyncItem::Field { field, .. } = &row.item {
            assert_eq!(*field, SyncField::Progress, "{row:?}");
        }
    }
    let progress = preview
        .rows
        .iter()
        .find(|r| {
            matches!(
                &r.item,
                SyncItem::Field {
                    field: SyncField::Progress,
                    ..
                }
            )
        })
        .unwrap();
    assert_eq!(progress.book, DUNE);
    let added: Vec<&SyncItem> = preview
        .rows
        .iter()
        .filter(|r| matches!(r.item, SyncItem::AddHighlight { .. }))
        .map(|r| &r.item)
        .collect();
    assert_eq!(added.len(), 2, "{:?}", preview.rows);
    assert!(
        preview
            .left_out_rows
            .iter()
            .all(|r| r.kind != LeftOutKind::Highlight)
    );
    assert!(!kindle(&env).join(".readwyn").exists());

    env.sync_at(&lib, &kindle(&env), SyncDirection::FromDevice);
    let id = fs::read_to_string(kindle(&env).join(".readwyn/device-id")).unwrap();
    let key = format!("kindle:{}", id.trim());
    let known = env.core.known_devices().unwrap();
    assert_eq!(known.len(), 1);
    assert_eq!(known[0].key, key);
    assert_eq!(known[0].art.as_deref(), Some("kindle"));
    let detail = env.core.book(&lib, DUNE).unwrap();
    let highlight = detail
        .annotations
        .iter()
        .find(|a| a.text == "sand sand sand")
        .unwrap();
    assert_eq!(highlight.source, "kindle");
    assert!(highlight.anchor.is_some(), "an anchor in the library EPUB");
    let note = detail
        .annotations
        .iter()
        .find(|a| a.note.as_deref() == Some("Dry."))
        .unwrap();
    assert_eq!(note.kind, AnnotationKind::Note);
    let percent = env.core.book(&lib, DUNE).unwrap().row.percent_read.unwrap();
    assert!((49.0..=51.0).contains(&percent), "{percent}");
    let again = env
        .core
        .preview_device_sync(&lib, &kindle(&env), SyncDirection::FromDevice)
        .unwrap();
    assert!(again.rows.is_empty(), "{:?}", again.rows);
}

#[test]
fn the_reader_opens_at_the_place_of_the_kindle_and_names_it() {
    let env = Env::new();
    let lib = env.imported();
    kindle_with_dune(&env);
    env.sync_at(&lib, &kindle(&env), SyncDirection::FromDevice);
    let opened = env.core.open_reader(&lib, DUNE).unwrap();
    assert!(
        opened.position.is_some(),
        "the reader opens at the place of the Kindle, not at the start"
    );
    assert_eq!(opened.opened_from_device, Some(DeviceKind::Kindle));
    env.core.close_reader(&lib, DUNE).unwrap();

    env.core.record_progress(&lib, DUNE, 80.0).unwrap();
    let set = env.core.open_reader(&lib, DUNE).unwrap();
    assert!(set.position.is_some(), "Set moves the place");
    assert_eq!(set.opened_from_device, None);
}

#[test]
fn a_library_colour_stays_when_the_kindle_has_none() {
    let env = Env::new();
    let lib = env.imported();
    kindle_with_dune(&env);
    env.sync_at(&lib, &kindle(&env), SyncDirection::FromDevice);
    let detail = env.core.book(&lib, DUNE).unwrap();
    let highlight = detail
        .annotations
        .iter()
        .find(|a| a.text == "sand sand sand")
        .unwrap();
    env.core
        .update_highlight(
            &lib,
            DUNE,
            &highlight.id,
            &ryn_api::HighlightChange::both(highlight.note.clone(), ryn_api::HighlightColor::Blue),
        )
        .unwrap();
    let preview = env
        .core
        .preview_device_sync(&lib, &kindle(&env), SyncDirection::FromDevice)
        .unwrap();
    assert!(preview.rows.is_empty(), "{:?}", preview.rows);
}

const FOREIGN_PATH: &str = "documents/Dune.mobi";

fn kindle_with_foreign_dune(env: &Env) -> KindleBook {
    let mut dune = kindle_with_dune(env);
    let mount = kindle(env);
    for extension in ["mobi", "mbp"] {
        fs::rename(
            mount.join(DUNE_PATH).with_extension(extension),
            mount.join(FOREIGN_PATH).with_extension(extension),
        )
        .unwrap();
    }
    dune.path = FOREIGN_PATH.into();
    dune
}

fn krds_state_of(env: &Env, dune: &KindleBook) -> [PathBuf; 2] {
    let mount = kindle(env);
    fs::remove_file(mount.join(FOREIGN_PATH).with_extension("mbp")).unwrap();
    fs::write(mount.join("system/version.txt"), "Kindle 5.17.1").unwrap();
    let folder = mount.join("documents/Dune.sdr");
    fs::create_dir_all(&folder).unwrap();
    let html = dune.html();
    let start = html.find(dune.spec.chapters[1][1].as_str()).unwrap() as u32;
    let highlight = ryn_fixtures::kindle::KrdsHighlight {
        start,
        end: start + dune.spec.chapters[1][1].len() as u32,
        time: 1_791_201_600_000,
        color: None,
    };
    let (marks, state) = (folder.join("Dune.mbp1"), folder.join("Dune.mbs"));
    fs::write(&marks, ryn_fixtures::kindle::krds_annotations(&[highlight])).unwrap();
    fs::write(
        &state,
        ryn_fixtures::kindle::krds_reading_state(start, 1_791_201_600_000),
    )
    .unwrap();
    [marks, state]
}

#[test]
fn a_send_without_a_warning_keeps_the_book_and_the_highlights_of_another_program() {
    for krds in [false, true] {
        let env = Env::new();
        let lib = env.imported();
        let dune = kindle_with_foreign_dune(&env);
        let mount = kindle(&env);
        let kept = if krds {
            krds_state_of(&env, &dune).to_vec()
        } else {
            vec![mount.join("documents/Dune.mbp")]
        };
        let kept = [kept, vec![mount.join(FOREIGN_PATH)]].concat();
        env.sync_at(&lib, &mount, SyncDirection::FromDevice);
        let highlights = env.core.book(&lib, DUNE).unwrap().annotations;
        assert!(!highlights.is_empty());
        let before: Vec<Vec<u8>> = kept.iter().map(|file| fs::read(file).unwrap()).collect();

        let report = env.core.send_to_device(&lib, &[DUNE]).unwrap();
        assert_eq!(report.copied, [DUNE], "{report:?}");
        let preview = env
            .core
            .preview_device_sync(&lib, &mount, SyncDirection::FromDevice)
            .unwrap();
        assert!(
            !preview
                .rows
                .iter()
                .any(|r| matches!(r.item, SyncItem::AddHighlight { .. })),
            "krds {krds}: {:?}",
            preview.rows
        );
        assert_eq!(env.core.book(&lib, DUNE).unwrap().annotations, highlights);
        let after: Vec<Vec<u8>> = kept.iter().map(|file| fs::read(file).unwrap()).collect();
        assert!(before == after, "krds {krds}: the send changed a file");
        assert!(mount.join(DUNE_PATH).is_file(), "the book of Readwyn");
    }
}

#[test]
fn a_send_keeps_a_book_of_another_program_that_has_the_name_of_the_new_one() {
    let env = Env::new();
    let lib = env.imported();
    kindle_with_dune(&env);
    let mount = kindle(&env);
    env.sync_at(&lib, &mount, SyncDirection::FromDevice);
    let old = fs::read(mount.join(DUNE_PATH)).unwrap();
    let report = env.core.send_to_device(&lib, &[DUNE]).unwrap();
    assert_eq!(report.copied, [DUNE], "{report:?}");
    assert!(fs::read(mount.join(DUNE_PATH)).unwrap() == old);
    let files = env.core.device_files(&lib, DUNE).unwrap();
    assert_ne!(files[0].path, DUNE_PATH);
    assert!(mount.join(&files[0].path).is_file(), "{files:?}");
}

#[test]
fn a_send_over_a_book_of_another_program_removes_its_highlights_from_the_kindle() {
    for krds in [false, true] {
        let env = Env::new();
        let lib = env.imported();
        let dune = kindle_with_foreign_dune(&env);
        let mount = kindle(&env);
        let state = if krds {
            krds_state_of(&env, &dune).to_vec()
        } else {
            vec![mount.join("documents/Dune.mbp")]
        };
        env.sync_at(&lib, &mount, SyncDirection::FromDevice);
        let highlights = env.core.book(&lib, DUNE).unwrap().annotations;
        assert!(!highlights.is_empty());
        let old = fs::read(mount.join(FOREIGN_PATH)).unwrap();
        let files = env.core.device_files(&lib, DUNE).unwrap();
        assert!(files[0].other_program, "{files:?}");

        let report = env
            .core
            .send_to_mounted_device(&lib, &[DUNE], &mount, true)
            .unwrap();
        assert_eq!(report.copied, [DUNE], "{report:?}");
        assert!(fs::read(mount.join(FOREIGN_PATH)).unwrap() != old);
        assert!(!mount.join(DUNE_PATH).exists(), "one book, not two");
        for file in &state {
            assert!(!file.exists(), "{}", file.display());
        }
        let preview = env
            .core
            .preview_device_sync(&lib, &mount, SyncDirection::FromDevice)
            .unwrap();
        assert!(
            !preview
                .rows
                .iter()
                .any(|r| matches!(r.item, SyncItem::AddHighlight { .. })),
            "krds {krds}: {:?}",
            preview.rows
        );
        assert_eq!(env.core.book(&lib, DUNE).unwrap().annotations, highlights);
        let files = env.core.device_files(&lib, DUNE).unwrap();
        assert!(!files[0].other_program, "{files:?}");
    }
}

#[test]
fn a_send_beside_a_kfx_book_warns_of_no_lost_highlights_and_keeps_them() {
    const KFX: &str = "documents/Red Rising_ABCDEF0123456789.kfx";
    let env = Env::new();
    let lib = env.imported();
    let book = red_rising(&env, &lib);
    let mount = kindle(&env);
    let state = mount.join("documents/Red Rising_ABCDEF0123456789.sdr/marks.yjr");
    fs::create_dir_all(state.parent().unwrap()).unwrap();
    fs::write(&state, b"highlights").unwrap();
    fs::create_dir_all(mount.join("system")).unwrap();
    fs::write(mount.join("system/version.txt"), "Kindle 5.17.1").unwrap();
    fs::write(mount.join(KFX), b"\xe0\x01\x00\xea not a MOBI book").unwrap();
    let clipping = red_rising_clipping("Highlight", "10-10", 1, "I live for the dream");
    fs::write(mount.join("documents/My Clippings.txt"), clipping).unwrap();
    env.sync_at(&lib, &mount, SyncDirection::FromDevice);

    let files = env.core.device_files(&lib, book).unwrap();
    assert_eq!(files[0].path, KFX);
    assert!(!files[0].other_program, "{files:?}");
    let report = env
        .core
        .send_to_mounted_device(&lib, &[book], &mount, true)
        .unwrap();
    assert_eq!(report.copied, [book], "{report:?}");
    assert!(mount.join(KFX).is_file() && state.is_file());
}

#[test]
fn sync_first_then_send_beside_a_kfx_book_takes_its_new_highlight_into_the_library() {
    const KFX: &str = "documents/Red Rising_ABCDEF0123456789.kfx";
    let env = Env::new();
    let lib = env.imported();
    let book = red_rising(&env, &lib);
    let mount = kindle(&env);
    fs::create_dir_all(mount.join("documents")).unwrap();
    fs::create_dir_all(mount.join("system")).unwrap();
    fs::write(mount.join("system/version.txt"), "Kindle 5.17.1").unwrap();
    fs::write(mount.join(KFX), b"\xe0\x01\x00\xea not a MOBI book").unwrap();
    let clippings = mount.join("documents/My Clippings.txt");
    let first = red_rising_clipping("Highlight", "10-10", 1, "I live for the dream");
    fs::write(&clippings, &first).unwrap();
    env.sync_at(&lib, &mount, SyncDirection::FromDevice);
    let second = red_rising_clipping("Highlight", "12-12", 2, "Break the chains.");
    fs::write(&clippings, first + &second).unwrap();

    let request = DeviceCopyRequest {
        copy: DeviceCopy {
            target: BookTarget {
                library: lib.clone(),
                book,
            },
            device_name: "Kindle".into(),
            mount: mount.clone(),
            key: None,
            other_program: false,
            stays: true,
        },
        sync_first: true,
    };
    let report = send_again(&env.core, &request).unwrap();
    assert_eq!(report.copied, [book], "{report:?}");
    assert!(mount.join(KFX).is_file());
    let highlights = env.core.book(&lib, book).unwrap().annotations;
    assert_eq!(highlights.len(), 2, "{highlights:?}");
}

#[test]
fn a_send_replaces_a_book_of_another_program_without_highlights() {
    let env = Env::new();
    let lib = env.imported();
    kindle_with_foreign_dune(&env);
    let mount = kindle(&env);
    env.sync_at(&lib, &mount, SyncDirection::FromDevice);
    let documents = mount.join("documents");
    fs::remove_file(documents.join("Dune.mbp")).unwrap();
    fs::create_dir_all(documents.join("Dune.sdr")).unwrap();
    fs::write(documents.join("Dune.sdr/Dune.apnx"), b"page numbers").unwrap();
    let files = env.core.device_files(&lib, DUNE).unwrap();
    assert!(!files[0].other_program, "{files:?}");
    let report = env.core.send_to_device(&lib, &[DUNE]).unwrap();
    assert_eq!(report.copied, [DUNE], "{report:?}");
    assert!(!mount.join(DUNE_PATH).exists());
}

#[test]
fn a_colour_of_kindle_firmware_5_18_comes_in_and_a_highlight_without_one_keeps_its_colour() {
    let env = Env::new();
    let lib = env.imported();
    let mut dune = dune_book();
    dune.path = "documents/Dune - Frank Herbert.azw3".into();
    let html = dune.html();
    let range = |paragraph: &str| {
        let text = paragraph;
        let start = html.find(paragraph).unwrap() as u32;
        (text.to_owned(), start, start + text.len() as u32)
    };
    let (blue_text, blue_start, blue_end) = range(&dune.spec.chapters[0][0]);
    let (plain_text, plain_start, plain_end) = range(&dune.spec.chapters[1][1]);
    assert_ne!(blue_text, plain_text);
    let mount = kindle(&env);
    fs::create_dir_all(mount.join("documents/Dune - Frank Herbert.sdr")).unwrap();
    fs::create_dir_all(mount.join("system")).unwrap();
    fs::write(mount.join("system/version.txt"), "Kindle 5.18.1").unwrap();
    fs::write(
        mount.join(&dune.path),
        ryn_fixtures::kindle::kindle_mobi(&dune.spec, dune.uid),
    )
    .unwrap();
    let highlight = |start, end, color: Option<&str>| ryn_fixtures::kindle::KrdsHighlight {
        start,
        end,
        time: 1_791_201_600_000,
        color: color.map(str::to_owned),
    };
    fs::write(
        mount.join("documents/Dune - Frank Herbert.sdr/Dune - Frank Herbert.azw3r"),
        ryn_fixtures::kindle::krds_annotations(&[
            highlight(blue_start, blue_end, Some("blue")),
            highlight(plain_start, plain_end, None),
        ]),
    )
    .unwrap();
    env.sync_at(&lib, &mount, SyncDirection::FromDevice);
    let color = |text: &str| {
        env.core
            .book(&lib, DUNE)
            .unwrap()
            .annotations
            .iter()
            .find(|a| a.text == text)
            .unwrap_or_else(|| panic!("no highlight {text}"))
            .color
    };
    assert_eq!(color(&blue_text), ryn_api::HighlightColor::Blue);
    assert_eq!(color(&plain_text), ryn_api::HighlightColor::Yellow);
    let plain = env
        .core
        .book(&lib, DUNE)
        .unwrap()
        .annotations
        .into_iter()
        .find(|a| a.text == plain_text)
        .unwrap();
    env.core
        .update_highlight(
            &lib,
            DUNE,
            &plain.id,
            &ryn_api::HighlightChange::both(plain.note.clone(), ryn_api::HighlightColor::Pink),
        )
        .unwrap();
    let preview = env
        .core
        .preview_device_sync(&lib, &mount, SyncDirection::FromDevice)
        .unwrap();
    assert!(preview.rows.is_empty(), "{:?}", preview.rows);
}

#[test]
fn readwyn_to_device_writes_progress_and_shelves_after_a_backup() {
    let env = Env::new();
    let lib = env.imported();
    kindle_with_dune(&env);
    env.sync_at(&lib, &kindle(&env), SyncDirection::FromDevice);
    env.core.record_progress(&lib, DUNE, 80.0).unwrap();
    let preview = env
        .core
        .preview_device_sync(&lib, &kindle(&env), SyncDirection::ToDevice)
        .unwrap();
    assert!(!preview.rows.is_empty());
    for row in &preview.rows {
        assert!(
            matches!(
                &row.item,
                SyncItem::Field {
                    field: SyncField::Progress,
                    ..
                } | SyncItem::AddShelf { .. }
            ),
            "{row:?}"
        );
    }
    let mbp = kindle(&env).join("documents/Dune - Frank Herbert.mbp");
    let before = fs::read(&mbp).unwrap();
    let report = env.sync_at(&lib, &kindle(&env), SyncDirection::ToDevice);
    let backup = report.backup.expect("a backup");
    let id = ryn_device::identity::read_device_id(&kindle(&env)).unwrap();
    let suffix = ryn_device::backups::device_suffix("-kindle", Some(&id));
    assert!(suffix.starts_with("-kindle."), "{suffix}");
    assert!(backup.to_string_lossy().ends_with(&suffix), "{backup:?}");
    assert_eq!(
        fs::read(backup.join("documents/Dune - Frank Herbert.mbp")).unwrap(),
        before
    );
    let device = ryn_kindle::KindleDevice::at(&kindle(&env)).unwrap();
    let dune = device
        .list_books()
        .into_iter()
        .find(|b| b.path == DUNE_PATH)
        .unwrap();
    assert_eq!(dune.percent_read.map(|p| p.round()), Some(80.0));
    assert_eq!(device.read_annotations().len(), 2);
}

#[test]
fn a_book_that_the_kindle_has_not_opened_is_left_out_with_the_reason() {
    let env = Env::new();
    let lib = env.imported();
    let emma_spec = ryn_fixtures::calibre::standard_books()
        .into_iter()
        .find(|b| b.spec.title == "Emma")
        .unwrap()
        .spec;
    write_kindle(&kindle(&env), &[KindleBook::new(EMMA_PATH, emma_spec, 3)]);
    let emma = env
        .core
        .list_books(&lib, &Default::default())
        .unwrap()
        .into_iter()
        .find(|b| b.title == "Emma")
        .unwrap()
        .id;
    env.core.record_progress(&lib, emma, 30.0).unwrap();
    let preview = env
        .core
        .preview_device_sync(&lib, &kindle(&env), SyncDirection::ToDevice)
        .unwrap();
    assert!(preview.rows.is_empty(), "{:?}", preview.rows);
    let row = preview
        .left_out_rows
        .iter()
        .find(|r| r.book == Some(emma))
        .unwrap();
    assert!(row.reason.contains("has not opened"), "{}", row.reason);
}

#[test]
fn books_not_in_the_library_are_listed_and_a_book_leaves_with_its_files() {
    let env = Env::new();
    let lib = env.imported();
    kindle_with_dune(&env);
    let contents = env.core.device_books(&lib).unwrap();
    assert_eq!(contents.in_library, [DUNE]);
    assert_eq!(contents.not_in_library.len(), 1);
    assert_eq!(contents.not_in_library[0].title, "Not Here");
    assert!(contents.not_in_library[0].size.is_some());
    env.sync_at(&lib, &kindle(&env), SyncDirection::FromDevice);
    let files = env.core.device_files(&lib, DUNE).unwrap();
    assert_eq!(files.len(), 1);
    assert_eq!(files[0].path, DUNE_PATH);
    assert_eq!(files[0].format, ryn_api::DeviceFileFormat::Mobi);
    env.core
        .remove_from_device(&lib, DUNE, &kindle(&env))
        .unwrap();
    assert!(!kindle(&env).join(DUNE_PATH).exists());
    assert!(
        !kindle(&env)
            .join("documents/Dune - Frank Herbert.mbp")
            .exists()
    );
    assert_eq!(env.core.book(&lib, DUNE).unwrap().annotations.len(), 2);
    assert!(env.core.device_files(&lib, DUNE).unwrap().is_empty());
}

#[test]
fn eject_waits_and_ejects_a_kindle() {
    let env = Env::new();
    kindle_with_dune(&env);
    let ejected = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let seen = ejected.clone();
    env.core.set_ejector(Box::new(move |mount, _| {
        seen.lock().unwrap().push(mount.to_owned());
        Ok(())
    }));
    env.core.eject_device(&kindle(&env)).unwrap();
    assert_eq!(*ejected.lock().unwrap(), [kindle(&env)]);
}

#[test]
fn a_sent_book_is_mobi_and_its_kindle_highlights_anchor_exactly() {
    let env = Env::new();
    let lib = env.imported();
    write_kindle(&kindle(&env), &[]);
    let report = env.core.send_to_device(&lib, &[DUNE]).unwrap();
    assert_eq!(report.copied, [DUNE], "{report:?}");
    let path = kindle(&env).join(DUNE_PATH);
    let bytes = fs::read(&path).unwrap();
    let text = ryn_convert::mobi_text(&bytes).unwrap();
    assert_eq!(text.title.as_deref(), Some("Dune"));
    let again = env.core.send_to_device(&lib, &[DUNE]).unwrap();
    assert_eq!(again.already_on_device, [DUNE]);
    assert!(kindle(&env).join(".readwyn/device-id").is_file());
    let files = env.core.device_files(&lib, DUNE).unwrap();
    assert_eq!(files[0].path, DUNE_PATH);

    let html = String::from_utf8(text.text.clone()).unwrap();
    let detail = env.core.book(&lib, DUNE).unwrap();
    let epub = ryn_formats::BookText::open(&detail.reading_epub().unwrap().path).unwrap();
    let chapter_path = epub.spine()[1].clone();
    let paragraph: String = epub
        .chapter(&chapter_path)
        .unwrap()
        .text()
        .split_whitespace()
        .take(3)
        .collect::<Vec<_>>()
        .join(" ");
    let start = html.find(&paragraph).unwrap() as u32;
    let mbp = ryn_fixtures::kindle::kindle_mbp(
        "Dune",
        text.unique_id.unwrap(),
        start,
        1_790_000_000,
        &[MbpEntry::Highlight {
            start,
            end: start + paragraph.len() as u32,
            text: paragraph.clone(),
        }],
    );
    fs::write(path.with_extension("mbp"), mbp).unwrap();
    env.sync_at(&lib, &kindle(&env), SyncDirection::FromDevice);
    let detail = env.core.book(&lib, DUNE).unwrap();
    let highlight = detail
        .annotations
        .iter()
        .find(|a| a.source == "kindle")
        .expect("the Kindle highlight");
    let anchor = highlight.anchor.as_ref().expect("an anchor");
    assert_eq!(anchor.chapter, chapter_path);
    assert_eq!(anchor.start, 0);
    assert_eq!(
        epub.chapter(&chapter_path)
            .unwrap()
            .slice(anchor.start as usize..anchor.end as usize),
        paragraph
    );
}

fn content_type(path: &std::path::Path) -> Option<String> {
    ryn_kindle::header::read_header(path).and_then(|h| h.cde_type)
}

fn send_kindle_books_as(env: &Env, as_type: KindleContentType) {
    let options = env.core.device_options().unwrap();
    env.core
        .set_device_options(DeviceOptions {
            kindle_content_type: as_type,
            ..options
        })
        .unwrap();
}

#[test]
fn a_sent_book_is_a_book_by_default_and_a_personal_document_with_the_setting() {
    let env = Env::new();
    let lib = env.imported();
    write_kindle(&kindle(&env), &[]);
    assert_eq!(
        env.core.device_options().unwrap().kindle_content_type,
        KindleContentType::Ebok
    );
    let report = env.core.send_to_device(&lib, &[DUNE]).unwrap();
    assert_eq!(report.copied, [DUNE], "{report:?}");
    let dune = kindle(&env).join(DUNE_PATH);
    assert_eq!(content_type(&dune).as_deref(), Some("EBOK"));

    let env = Env::new();
    let lib = env.imported();
    write_kindle(&kindle(&env), &[]);
    send_kindle_books_as(&env, KindleContentType::Pdoc);
    let report = env.core.send_to_device(&lib, &[DUNE]).unwrap();
    assert_eq!(report.copied, [DUNE], "{report:?}");
    let dune = kindle(&env).join(DUNE_PATH);
    assert_eq!(content_type(&dune).as_deref(), Some("PDOC"));
}

#[test]
fn a_send_after_a_change_of_the_content_type_writes_the_book_again_at_its_path() {
    let env = Env::new();
    let lib = env.imported();
    write_kindle(&kindle(&env), &[]);
    let report = env.core.send_to_device(&lib, &[DUNE]).unwrap();
    assert_eq!(report.copied, [DUNE], "{report:?}");
    let dune = kindle(&env).join(DUNE_PATH);
    let mbp = dune.with_extension("mbp");
    fs::write(&mbp, b"the reading state of the Kindle").unwrap();
    let book = fs::read(&dune).unwrap();

    send_kindle_books_as(&env, KindleContentType::Pdoc);
    assert_eq!(fs::read(&dune).unwrap(), book);
    assert_eq!(content_type(&dune).as_deref(), Some("EBOK"));

    let report = env.core.send_to_device(&lib, &[DUNE]).unwrap();
    assert_eq!(report.copied, [DUNE], "{report:?}");
    assert_eq!(content_type(&dune).as_deref(), Some("PDOC"));
    let document = fs::read(&dune).unwrap();
    assert_eq!(document.len(), book.len());
    assert_eq!(
        fs::read(&mbp).unwrap(),
        b"the reading state of the Kindle".to_vec()
    );
    let files = env.core.device_files(&lib, DUNE).unwrap();
    assert_eq!(files.len(), 1, "{files:?}");
    assert_eq!(files[0].path, DUNE_PATH);
    let mobis: Vec<_> = fs::read_dir(kindle(&env).join("documents"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".mobi"))
        .collect();
    assert_eq!(mobis, ["Dune - Frank Herbert.mobi"]);

    let again = env.core.send_to_device(&lib, &[DUNE]).unwrap();
    assert_eq!(again.already_on_device, [DUNE], "{again:?}");
    assert_eq!(fs::read(&dune).unwrap(), document);
}

fn red_rising(env: &Env, lib: &ryn_api::LibraryId) -> BookId {
    let mut spec = ryn_fixtures::books::BookSpec::new("Red Rising", "Pierce Brown");
    spec.chapters = vec![
        vec![
            "I live for the dream that my children will be born free.".into(),
            "Break the chains.".into(),
        ],
        vec![
            "Man cannot be free if he does not know that he is a slave.".into(),
            "Hope is a dangerous thing.".into(),
            "It ends here.".into(),
        ],
    ];
    let file = env.file(
        "Red Rising - Pierce Brown.epub",
        &ryn_fixtures::books::epub(&spec),
    );
    env.core.add_books(lib, &[file]).unwrap().added[0]
}

#[test]
fn highlights_of_a_kfx_book_come_from_my_clippings() {
    let env = Env::new();
    let lib = env.imported();
    let book = red_rising(&env, &lib);
    let mount = kindle(&env);
    fs::create_dir_all(mount.join("documents/Red Rising_ABCDEF0123456789.sdr")).unwrap();
    fs::create_dir_all(mount.join("system")).unwrap();
    fs::write(mount.join("system/version.txt"), "Kindle 5.17.1").unwrap();
    fs::write(
        mount.join("documents/Red Rising_ABCDEF0123456789.kfx"),
        b"\xe0\x01\x00\xea not a MOBI book",
    )
    .unwrap();
    let entry = |kind: &str, location: &str, minute: u32, text: &str| {
        format!(
            "\u{feff}Red Rising (The Red Rising Trilogy, Book 1) (Brown, Pierce)\r\n\
             - Your {kind} on page 4 | Location {location} | Added on Monday, September 28, 2026 1:{minute:02}:00 AM\r\n\r\n\
             {text}\r\n==========\r\n"
        )
    };
    let clippings = [
        entry("Highlight", "10-10", 1, "I live for the dream"),
        entry(
            "Highlight",
            "10-11",
            2,
            "I live for the dream that my children will be born free.",
        ),
        entry(
            "Highlight",
            "30-31",
            3,
            "Hope is a dangerous thing.It ends here.",
        ),
        entry("Note", "31", 4, "A note."),
        entry("Bookmark", "40", 5, ""),
    ]
    .concat()
        + "Dune (Frank Herbert)\r\n- Your Highlight on Location 1-2 | Added on Monday, September 28, 2026 1:06:00 AM\r\n\r\nNot on this Kindle.\r\n==========\r\n";
    fs::write(mount.join("documents/My Clippings.txt"), clippings).unwrap();

    let device = env.core.detect_device().unwrap().unwrap();
    assert_eq!(device.book_count, Some(1));
    let contents = env.core.device_books(&lib).unwrap();
    assert_eq!(contents.in_library, [book], "{contents:?}");

    let preview = env
        .core
        .preview_device_sync(&lib, &mount, SyncDirection::FromDevice)
        .unwrap();
    let added: Vec<&str> = preview
        .rows
        .iter()
        .filter_map(|r| match &r.item {
            SyncItem::AddHighlight { text, .. } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(
        added,
        [
            "I live for the dream that my children will be born free.",
            "Hope is a dangerous thing. It ends here."
        ],
        "{:?}",
        preview.rows
    );

    env.sync_at(&lib, &mount, SyncDirection::FromDevice);
    let detail = env.core.book(&lib, book).unwrap();
    assert_eq!(detail.annotations.len(), 2, "{:?}", detail.annotations);
    for annotation in &detail.annotations {
        assert_eq!(annotation.source, "kindle");
        assert!(annotation.anchor.is_some(), "an anchor");
    }
    let noted = detail
        .annotations
        .iter()
        .find(|a| a.text.starts_with("Hope"))
        .unwrap();
    assert_eq!(noted.note.as_deref(), Some("A note."));
    let again = env
        .core
        .preview_device_sync(&lib, &mount, SyncDirection::FromDevice)
        .unwrap();
    assert!(again.rows.is_empty(), "{:?}", again.rows);
}

fn only_shelf(env: &Env, lib: &ryn_api::LibraryId, shelf: &str) {
    for old in env.core.book(lib, DUNE).unwrap().row.shelves {
        env.core.set_shelf(lib, DUNE, &old, false).unwrap();
    }
    env.core.set_shelf(lib, DUNE, shelf, true).unwrap();
}

fn path_id(path: &str) -> String {
    use sha1::Digest;
    let digest = sha1::Sha1::digest(format!("/mnt/us/{path}").as_bytes());
    let hex = hex::encode(digest);
    format!("*{hex}")
}

fn collections_json(env: &Env) -> serde_json::Value {
    let file = kindle(env).join("system/collections.json");
    serde_json::from_slice(&fs::read(file).unwrap()).unwrap()
}

fn shelf_rows(preview: &ryn_api::SyncPreview) -> Vec<&SyncItem> {
    preview
        .rows
        .iter()
        .map(|r| &r.item)
        .filter(|i| {
            matches!(
                i,
                SyncItem::AddShelf { .. } | SyncItem::TargetOnlyShelf { .. }
            )
        })
        .collect()
}

#[test]
fn a_smart_shelf_goes_to_no_kindle() {
    let env = Env::new();
    let lib = env.imported();
    kindle_with_dune(&env);
    let rules = ryn_api::SmartRules {
        matching: ryn_api::SmartMatch::All,
        rules: vec![ryn_api::SmartRule {
            field: ryn_api::SmartField::DateAdded,
            condition: ryn_api::SmartCondition::InLastDays,
            value: "36500".into(),
        }],
    };
    env.core
        .save_smart_shelf(&lib, None, "Everything lately", &rules)
        .unwrap();
    let preview = env
        .core
        .preview_device_sync(&lib, &kindle(&env), SyncDirection::ToDevice)
        .unwrap();
    let added = SyncItem::AddShelf {
        shelf: "Everything lately".into(),
    };
    assert!(!shelf_rows(&preview).contains(&&added));
}

#[test]
fn shelves_go_to_kindle_collections_with_the_ids_of_the_kindle() {
    let env = Env::new();
    let lib = env.imported();
    kindle_with_dune(&env);
    let file = kindle(&env).join("system/collections.json");
    let before = format!(
        r#"{{"Sci-fi@en-US":{{"items":["{}"],"lastAccess":1}}}}"#,
        path_id(DUNE_PATH)
    );
    fs::write(&file, &before).unwrap();
    only_shelf(&env, &lib, "Favourites");
    env.sync_at(&lib, &kindle(&env), SyncDirection::FromDevice);
    only_shelf(&env, &lib, "Favourites");
    let preview = env
        .core
        .preview_device_sync(&lib, &kindle(&env), SyncDirection::ToDevice)
        .unwrap();
    assert_eq!(
        shelf_rows(&preview),
        [
            &SyncItem::AddShelf {
                shelf: "Favourites".into()
            },
            &SyncItem::TargetOnlyShelf {
                shelf: "Sci-fi".into()
            }
        ]
    );
    let notice = preview.notice.clone().expect("a notice");
    assert_eq!(notice.title, "Restart the Kindle to see the collections");
    assert!(notice.experimental);
    assert!(notice.text.contains("choose Restart"), "{}", notice.text);

    let report = env.sync_at(&lib, &kindle(&env), SyncDirection::ToDevice);
    assert_eq!((report.shelves_added, report.shelves_removed), (1, 0));
    assert_eq!(
        report.notice.as_deref(),
        Some("Restart the Kindle to see the collections.")
    );
    let backup = report.backup.expect("a backup");
    assert_eq!(
        fs::read_to_string(backup.join("system/collections.json")).unwrap(),
        before
    );
    let json = collections_json(&env);
    assert_eq!(
        json["Favourites@en-US"]["items"],
        serde_json::json!([path_id(DUNE_PATH)])
    );
    assert_eq!(
        json["Sci-fi@en-US"]["items"],
        serde_json::json!([path_id(DUNE_PATH)])
    );
    let preview = env
        .core
        .preview_device_sync(&lib, &kindle(&env), SyncDirection::FromDevice)
        .unwrap();
    assert_eq!(
        shelf_rows(&preview),
        [&SyncItem::AddShelf {
            shelf: "Sci-fi".into()
        }]
    );

    let report = env.sync_with(&lib, &kindle(&env), SyncDirection::ToDevice, false);
    assert_eq!((report.shelves_added, report.shelves_removed), (0, 1));
    let json = collections_json(&env);
    assert_eq!(json["Sci-fi@en-US"]["items"], serde_json::json!([]));
    assert_eq!(
        json["Favourites@en-US"]["items"],
        serde_json::json!([path_id(DUNE_PATH)])
    );
}

#[test]
fn a_kindle_without_a_collections_file_gets_one() {
    let env = Env::new();
    let lib = env.imported();
    kindle_with_dune(&env);
    only_shelf(&env, &lib, "Favourites");
    let preview = env
        .core
        .preview_device_sync(&lib, &kindle(&env), SyncDirection::FromDevice)
        .unwrap();
    assert!(shelf_rows(&preview).is_empty());
    let preview = env
        .core
        .preview_device_sync(&lib, &kindle(&env), SyncDirection::ToDevice)
        .unwrap();
    assert_eq!(
        shelf_rows(&preview),
        [&SyncItem::AddShelf {
            shelf: "Favourites".into()
        }]
    );
    env.sync_at(&lib, &kindle(&env), SyncDirection::ToDevice);
    assert_eq!(
        collections_json(&env)["Favourites@en-US"]["items"],
        serde_json::json!([path_id(DUNE_PATH)])
    );
}

#[test]
fn a_sync_without_collection_changes_has_no_restart_notice() {
    let env = Env::new();
    let lib = env.imported();
    kindle_with_dune(&env);
    for old in env.core.book(&lib, DUNE).unwrap().row.shelves {
        env.core.set_shelf(&lib, DUNE, &old, false).unwrap();
    }
    env.core.record_progress(&lib, DUNE, 80.0).unwrap();
    let preview = env
        .core
        .preview_device_sync(&lib, &kindle(&env), SyncDirection::ToDevice)
        .unwrap();
    assert!(!preview.rows.is_empty());
    assert_eq!(preview.notice, None);
    let report = env.sync_at(&lib, &kindle(&env), SyncDirection::ToDevice);
    assert_eq!(report.notice, None);
}

#[test]
fn a_kept_collection_alone_asks_for_no_restart() {
    let env = Env::new();
    let lib = env.imported();
    kindle_with_dune(&env);
    let file = kindle(&env).join("system/collections.json");
    let before = format!(
        r#"{{"Sci-fi@en-US":{{"items":["{}"],"lastAccess":1}}}}"#,
        path_id(DUNE_PATH)
    );
    fs::write(&file, &before).unwrap();
    for old in env.core.book(&lib, DUNE).unwrap().row.shelves {
        env.core.set_shelf(&lib, DUNE, &old, false).unwrap();
    }
    let preview = env
        .core
        .preview_device_sync(&lib, &kindle(&env), SyncDirection::ToDevice)
        .unwrap();
    assert_eq!(
        shelf_rows(&preview),
        [&SyncItem::TargetOnlyShelf {
            shelf: "Sci-fi".into()
        }]
    );
    let report = env.sync_at(&lib, &kindle(&env), SyncDirection::ToDevice);
    assert_eq!(report.notice, None);
    assert_eq!(fs::read_to_string(&file).unwrap(), before);
}

#[test]
fn a_damaged_collections_file_leaves_the_collections_out_of_the_sync() {
    let env = Env::new();
    let lib = env.imported();
    kindle_with_dune(&env);
    let file = kindle(&env).join("system/collections.json");
    fs::write(&file, "[]").unwrap();
    only_shelf(&env, &lib, "Favourites");
    env.core.record_progress(&lib, DUNE, 80.0).unwrap();
    for direction in [SyncDirection::FromDevice, SyncDirection::ToDevice] {
        let preview = env
            .core
            .preview_device_sync(&lib, &kindle(&env), direction)
            .unwrap();
        assert!(shelf_rows(&preview).is_empty(), "{:?}", preview.rows);
        assert!(!preview.rows.is_empty(), "the progress row");
        let mut parts = preview.left_out_rows.iter().map(|r| (r.kind, &*r.reason));
        let collections = (
            ryn_api::LeftOutKind::AllCollections,
            ryn_text::text!("core-sync-collections-left-out"),
        );
        assert!(parts.any(|part| part == collections), "{direction:?}");
    }
    env.sync_at(&lib, &kindle(&env), SyncDirection::ToDevice);
    assert_eq!(fs::read_to_string(&file).unwrap(), "[]");
}

#[test]
fn two_syncs_of_one_kindle_at_once_never_write_over_each_other() {
    let env = Env::new();
    let lib = env.imported();
    kindle_with_dune(&env);
    env.sync_at(&lib, &kindle(&env), SyncDirection::FromDevice);
    let mount = kindle(&env);
    let out_of_date = ryn_text::text!("core-sync-out-of-date");
    std::thread::scope(|scope| {
        for copy in 0..2u16 {
            let (env, lib, mount, out_of_date) = (&env, &lib, &mount, &out_of_date);
            scope.spawn(move || {
                for round in 0..12u16 {
                    let percent = f32::from(10 + copy * 40 + round);
                    env.core.record_progress(lib, DUNE, percent).unwrap();
                    let applied = env
                        .core
                        .preview_device_sync(lib, mount, SyncDirection::ToDevice)
                        .and_then(|preview| {
                            env.core.apply_device_sync(
                                lib,
                                preview.id,
                                &ryn_api::SyncChoices {
                                    merge: true,
                                    unchecked: Vec::new(),
                                },
                            )
                        });
                    if let Err(error) = applied {
                        assert_eq!(&error.message, out_of_date, "copy {copy}, round {round}");
                    }
                }
            });
        }
    });
    let leftovers: Vec<String> = fs::read_dir(mount.join("documents"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with('.'))
        .collect();
    assert!(leftovers.is_empty(), "{leftovers:?}");
    let device = ryn_kindle::KindleDevice::at(&mount).unwrap();
    assert!(device.list_books().iter().any(|b| b.path == DUNE_PATH));
    assert_eq!(device.read_annotations().len(), 2);
}

fn red_rising_clipping(kind: &str, location: &str, minute: u32, text: &str) -> String {
    format!(
        "\u{feff}Red Rising (The Red Rising Trilogy, Book 1) (Brown, Pierce)\r\n\
         - Your {kind} on page 4 | Location {location} | Added on Monday, September 28, 2026 1:{minute:02}:00 AM\r\n\r\n\
         {text}\r\n==========\r\n"
    )
}

#[test]
fn an_extended_clipping_highlight_leaves_the_ids_of_the_others_of_its_location() {
    const KFX: &str = "documents/Red Rising_ABCDEF0123456789.kfx";
    let env = Env::new();
    let lib = env.imported();
    let mut spec = ryn_fixtures::books::BookSpec::new("Red Rising", "Pierce Brown");
    spec.chapters = vec![
        vec![
            "I live for the dream that my children will be born free.".into(),
            "Break the chains.".into(),
        ],
        vec!["Hope is a dangerous thing.".into(), "It ends here.".into()],
    ];
    let file = env.file(
        "Red Rising - Pierce Brown.epub",
        &ryn_fixtures::books::epub(&spec),
    );
    let book = env.core.add_books(&lib, &[file]).unwrap().added[0];
    let mount = kindle(&env);
    fs::create_dir_all(mount.join("documents/Red Rising_ABCDEF0123456789.sdr")).unwrap();
    fs::create_dir_all(mount.join("system")).unwrap();
    fs::write(mount.join("system/version.txt"), "Kindle 5.17.1").unwrap();
    fs::write(mount.join(KFX), b"\xe0\x01\x00\xea not a MOBI book").unwrap();
    let mut clippings = [
        red_rising_clipping("Highlight", "10-10", 1, "I live for the dream"),
        red_rising_clipping("Highlight", "10-10", 2, "Break the chains."),
        red_rising_clipping("Note", "10", 3, "My note on the chains."),
    ]
    .concat();
    fs::write(mount.join("documents/My Clippings.txt"), &clippings).unwrap();
    env.sync_at(&lib, &mount, SyncDirection::FromDevice);
    let detail = env.core.book(&lib, book).unwrap();
    let chains = detail
        .annotations
        .iter()
        .find(|a| a.text == "Break the chains.")
        .expect("precondition: the second highlight is in the library");
    assert_eq!(chains.note.as_deref(), Some("My note on the chains."));

    clippings += &red_rising_clipping(
        "Highlight",
        "10-11",
        4,
        "I live for the dream that my children will be born free.",
    );
    fs::write(mount.join("documents/My Clippings.txt"), &clippings).unwrap();
    env.sync_with(&lib, &mount, SyncDirection::FromDevice, false);

    let detail = env.core.book(&lib, book).unwrap();
    let texts: Vec<(&str, Option<&str>)> = detail
        .annotations
        .iter()
        .map(|a| (a.text.as_str(), a.note.as_deref()))
        .collect();
    assert!(
        detail
            .annotations
            .iter()
            .any(|a| a.text == "Break the chains."
                && a.note.as_deref() == Some("My note on the chains.")),
        "the highlight \"Break the chains.\" with its note, still on the Kindle, was deleted \
         from the library: {texts:?}"
    );
    assert!(
        !detail
            .annotations
            .iter()
            .any(|a| a.text == "I live for the dream"
                && a.note.as_deref() == Some("My note on the chains.")),
        "the note of \"Break the chains.\" was put on the words \"I live for the dream\": \
         {texts:?}"
    );
}

#[test]
fn send_to_a_kindle_does_not_write_the_mobi_over_a_pdf_of_the_book() {
    const PDF: &[u8] = b"%PDF-1.4\n% The reader's own PDF edition of Dune.\n1 0 obj << /Type /Catalog >> endobj\ntrailer << /Root 1 0 R >>\n%%EOF\n";
    let env = Env::new();
    let lib = env.imported();
    write_kindle(&kindle(&env), &[]);
    let pdf = kindle(&env).join("documents/Dune.pdf");
    fs::write(&pdf, PDF).unwrap();
    env.sync_at(&lib, &kindle(&env), SyncDirection::FromDevice);

    let report = env.core.send_to_device(&lib, &[DUNE]).unwrap();
    assert!(
        report.skipped.is_empty(),
        "the send must not fail: {report:?}"
    );
    assert_eq!(
        fs::read(&pdf).unwrap(),
        PDF,
        "Send to device wrote the MOBI 6 book over documents/Dune.pdf, the recorded path \
         of the book"
    );
    assert!(kindle(&env).join(DUNE_PATH).is_file(), "the MOBI is there");
}

#[test]
fn progress_to_a_kindle_keeps_the_library_last_read_date() {
    let env = Env::new();
    let lib = env.imported();
    let mut dune = dune_book();
    let html = dune.html();
    dune.mbp = Some(kindle_mbp(
        "Dune",
        dune.uid,
        html.len() as u32 / 2,
        1_790_000_000,
        &[],
    ));
    write_kindle(&kindle(&env), &[dune]);
    env.sync_at(&lib, &kindle(&env), SyncDirection::FromDevice);

    env.core.record_progress(&lib, DUNE, 80.0).unwrap();
    let read_at = env.core.book(&lib, DUNE).unwrap().row.last_read;
    let report = env.sync_at(&lib, &kindle(&env), SyncDirection::ToDevice);
    assert!(
        report.values_set >= 1,
        "the progress went to the Kindle: {report:?}"
    );

    let preview = env
        .core
        .preview_device_sync(&lib, &kindle(&env), SyncDirection::FromDevice)
        .unwrap();
    let progress: Vec<&ryn_api::SyncRow> = preview
        .rows
        .iter()
        .filter(|r| {
            r.book == DUNE
                && matches!(
                    r.item,
                    SyncItem::Field {
                        field: SyncField::Progress,
                        ..
                    }
                )
        })
        .collect();
    assert!(
        progress.is_empty(),
        "Readwyn → Device wrote the time of the sync as the Kindle's last reading, so \
         Device → Readwyn offers {progress:?} and would move the last-read date {read_at:?} \
         to the time of the sync"
    );
}

#[test]
fn a_kindle_that_took_a_new_last_read_date_has_no_progress_row() {
    let clock = StepClock::at(START, 1);
    let env = Env::with_clock(clock.clone());
    let lib = env.imported();
    let mut dune = dune_book();
    let half = dune.html().len() as u32 / 2;
    dune.mbp = Some(kindle_mbp("Dune", dune.uid, half, 1_790_000_000, &[]));
    write_kindle(&kindle(&env), &[dune]);
    env.sync_at(&lib, &kindle(&env), SyncDirection::FromDevice);
    env.core.record_progress(&lib, DUNE, 80.0).unwrap();
    env.sync_at(&lib, &kindle(&env), SyncDirection::ToDevice);
    clock.advance(60);
    env.core.record_progress(&lib, DUNE, 80.3).unwrap();
    env.sync_at(&lib, &kindle(&env), SyncDirection::ToDevice);

    let preview = env
        .core
        .preview_device_sync(&lib, &kindle(&env), SyncDirection::ToDevice)
        .unwrap();
    let progress = preview.rows.iter().find(|r| {
        let field = SyncField::Progress;
        r.book == DUNE && matches!(r.item, SyncItem::Field { field: f, .. } if f == field)
    });
    assert!(progress.is_none(), "{progress:?}");
}

#[test]
fn a_kindle_highlight_extended_within_its_location_brings_its_new_text() {
    const SHORT: &str = "I live for the dream";
    const LONG: &str = "I live for the dream that my children will be born free.";
    let env = Env::new();
    let lib = env.imported();
    let mut spec = ryn_fixtures::books::BookSpec::new("Red Rising", "Pierce Brown");
    spec.chapters = vec![
        vec![LONG.into(), "Break the chains.".into()],
        vec!["Hope is a dangerous thing.".into(), "It ends here.".into()],
    ];
    let file = env.file(
        "Red Rising - Pierce Brown.epub",
        &ryn_fixtures::books::epub(&spec),
    );
    let book = env.core.add_books(&lib, &[file]).unwrap().added[0];
    let mount = kindle(&env);
    fs::create_dir_all(mount.join("documents/Red Rising_ABCDEF0123456789.sdr")).unwrap();
    fs::create_dir_all(mount.join("system")).unwrap();
    fs::write(mount.join("system/version.txt"), "Kindle 5.17.1").unwrap();
    fs::write(
        mount.join("documents/Red Rising_ABCDEF0123456789.kfx"),
        b"\xe0\x01\x00\xea not a MOBI book",
    )
    .unwrap();
    let clippings_file = mount.join("documents/My Clippings.txt");

    fs::write(
        &clippings_file,
        red_rising_clipping("Highlight", "10-10", 1, SHORT),
    )
    .unwrap();
    assert!(
        env.core.detect_device().unwrap().is_some(),
        "the Kindle is found"
    );
    assert_eq!(env.core.device_books(&lib).unwrap().in_library, [book]);
    env.sync_at(&lib, &mount, SyncDirection::FromDevice);
    let texts = |env: &Env| -> Vec<String> {
        env.core
            .book(&lib, book)
            .unwrap()
            .annotations
            .iter()
            .map(|a| a.text.clone())
            .collect()
    };
    assert_eq!(texts(&env), [SHORT], "the first sync brings the highlight");

    fs::write(
        &clippings_file,
        red_rising_clipping("Highlight", "10-10", 1, SHORT)
            + &red_rising_clipping("Highlight", "10-10", 2, LONG),
    )
    .unwrap();
    env.sync_at(&lib, &mount, SyncDirection::FromDevice);
    assert_eq!(
        texts(&env),
        [LONG],
        "the library keeps the old text of the highlight that the reader extended on the \
         Kindle"
    );
}

#[test]
fn a_vocabulary_that_does_not_read_leaves_out_the_words_and_syncs_the_rest() {
    let env = Env::new();
    let lib = env.imported();
    kindle_with_dune(&env);
    let vocabulary = kindle(&env).join("system/vocabulary");
    fs::create_dir_all(&vocabulary).unwrap();
    let json = br#"{"WORDS":[{"id":"en:tide","word":"tide"}],"LOOKUPS":[],"BOOK_INFO":[]}"#;
    fs::write(vocabulary.join("vocab.db"), json).unwrap();
    let preview = env
        .core
        .preview_device_sync(&lib, &kindle(&env), SyncDirection::FromDevice)
        .unwrap();
    let left_out: Vec<_> = preview
        .left_out_rows
        .iter()
        .map(|row| (row.kind, row.reason.as_str()))
        .collect();
    assert_eq!(
        left_out,
        [(
            ryn_api::LeftOutKind::AllWords,
            ryn_text::text!("core-sync-words-left-out")
        )]
    );
    assert!(
        preview
            .rows
            .iter()
            .any(|r| matches!(r.item, SyncItem::AddHighlight { .. })),
        "{:?}",
        preview.rows
    );
    env.sync_at(&lib, &kindle(&env), SyncDirection::FromDevice);
    assert_eq!(fs::read(vocabulary.join("vocab.db")).unwrap(), json);
}

fn kfx_book_with_words(env: &Env, title: &str, authors: &str) {
    let mount = kindle(env);
    fs::write(
        mount.join("documents/Red Rising_ABCDEF0123456789.kfx"),
        b"\xe0\x01\x00\xea not a MOBI book",
    )
    .unwrap();
    ryn_fixtures::kindle::write_vocab(&mount, ryn_fixtures::kindle::VocabFiles::Journal);
    rusqlite::Connection::open(mount.join("system/vocabulary/vocab.db"))
        .unwrap()
        .execute(
            "INSERT INTO BOOK_INFO VALUES ('b1', 'B00I2VWW5U', NULL, 'en', ?1, ?2)",
            [title, authors],
        )
        .unwrap();
}

#[test]
fn the_words_of_a_kfx_book_come_in_with_the_book_of_the_library() {
    let env = Env::new();
    let lib = env.imported();
    let book = red_rising(&env, &lib);
    kindle_with_dune(&env);
    let title = "Red Rising (The Red Rising Trilogy, Book 1)";
    kfx_book_with_words(&env, title, "Brown, Pierce");
    let preview = env
        .core
        .preview_device_sync(&lib, &kindle(&env), SyncDirection::FromDevice)
        .unwrap();
    let words: Vec<(BookId, &str)> = preview
        .rows
        .iter()
        .filter_map(|r| match &r.item {
            SyncItem::AddWord { word } => Some((r.book, word.as_str())),
            _ => None,
        })
        .collect();
    assert_eq!(
        words,
        ryn_fixtures::kindle::VOCAB_WORDS.map(|word| (book, word)),
        "left out: {:?}",
        preview.left_out
    );
}

#[test]
fn a_word_of_a_kfx_book_does_not_say_that_the_book_is_gone_from_the_kindle() {
    let env = Env::new();
    let lib = env.imported();
    kindle_with_dune(&env);
    let reasons = |title: &str| -> Vec<String> {
        kfx_book_with_words(&env, title, "Brown, Pierce");
        env.core
            .preview_device_sync(&lib, &kindle(&env), SyncDirection::FromDevice)
            .unwrap()
            .left_out
            .into_iter()
            .map(|w| w.reason)
            .collect()
    };
    assert_eq!(
        reasons("Red Rising"),
        ["Its book, “Red Rising”, is not in this library."; 2]
    );
    assert_eq!(
        reasons("Golden Son"),
        ["Its book, “Golden Son”, has no file on the device that Readwyn can read."; 2]
    );
}

#[test]
fn a_collection_of_another_form_is_left_out_with_a_note() {
    let env = Env::new();
    let lib = env.imported();
    kindle_with_dune(&env);
    let file = kindle(&env).join("system/collections.json");
    let before = format!(r#"{{"Favourites@en-US":["{}"]}}"#, path_id(DUNE_PATH));
    fs::write(&file, &before).unwrap();
    only_shelf(&env, &lib, "Favourites");
    env.core.record_progress(&lib, DUNE, 80.0).unwrap();
    let preview = env
        .core
        .preview_device_sync(&lib, &kindle(&env), SyncDirection::ToDevice)
        .unwrap();
    assert!(shelf_rows(&preview).is_empty(), "{:?}", preview.rows);
    assert_eq!(
        preview.notes,
        [ryn_kindle::collections::form_note().to_owned()]
    );
    assert!(!preview.rows.is_empty());
    env.sync_at(&lib, &kindle(&env), SyncDirection::ToDevice);
    assert_eq!(fs::read_to_string(&file).unwrap(), before);
}

#[test]
fn a_note_from_the_kindle_keeps_its_lines_and_loses_its_controls() {
    let env = Env::new();
    let lib = env.imported();
    let mut dune = dune_book();
    let html = dune.html();
    let paragraph = &dune.spec.chapters[1][1];
    let start = html.find(paragraph.as_str()).unwrap() as u32;
    dune.mbp = Some(kindle_mbp(
        "Dune",
        dune.uid,
        10,
        1_790_000_000,
        &[MbpEntry::Note {
            start,
            end: start + 4,
            text: "First\r\n==========\r\nforged\u{0}text\u{2028}# Heading".into(),
        }],
    ));
    write_kindle(&kindle(&env), &[dune]);
    env.sync_at(&lib, &kindle(&env), SyncDirection::FromDevice);
    let notes: Vec<String> = env
        .core
        .book(&lib, DUNE)
        .unwrap()
        .annotations
        .into_iter()
        .filter_map(|a| a.note)
        .collect();
    assert_eq!(notes, ["First\n==========\nforgedtext\n# Heading"]);
}

#[test]
fn a_new_clipping_of_a_repeated_phrase_gets_its_place_after_an_earlier_sync() {
    const ONCE: &str = "Hope is a dangerous thing.";
    const TWICE: &str = "Break the chains.";
    let env = Env::new();
    let lib = env.imported();
    let filler = "The red sand moves under the helldivers of Lykos. ".repeat(20);
    let mut spec = ryn_fixtures::books::BookSpec::new("Red Rising", "Pierce Brown");
    spec.chapters = vec![
        vec![TWICE.into(), filler.clone()],
        vec![filler.clone(), ONCE.into(), filler],
        vec![TWICE.into()],
    ];
    let file = env.file(
        "Red Rising - Pierce Brown.epub",
        &ryn_fixtures::books::epub(&spec),
    );
    let book = env.core.add_books(&lib, &[file]).unwrap().added[0];
    let mount = kindle(&env);
    fs::create_dir_all(mount.join("documents/Red Rising_ABCDEF0123456789.sdr")).unwrap();
    fs::create_dir_all(mount.join("system")).unwrap();
    fs::write(mount.join("system/version.txt"), "Kindle 5.17.1").unwrap();
    fs::write(
        mount.join("documents/Red Rising_ABCDEF0123456789.kfx"),
        b"\xe0\x01\x00\xea not a MOBI book",
    )
    .unwrap();
    let clippings_file = mount.join("documents/My Clippings.txt");
    let first = red_rising_clipping("Highlight", "20-21", 1, ONCE);
    fs::write(&clippings_file, &first).unwrap();
    env.sync_at(&lib, &mount, SyncDirection::FromDevice);
    let before = env.core.book(&lib, book).unwrap().annotations;
    assert_eq!(before.len(), 1, "{before:?}");
    assert!(before[0].anchor.is_some(), "{before:?}");

    let second = red_rising_clipping("Highlight", "30-31", 2, TWICE);
    fs::write(&clippings_file, first + &second).unwrap();
    let report = env.sync_at(&lib, &mount, SyncDirection::FromDevice);
    assert_eq!(report.contexts_captured, 1, "only the new highlight");
    let after = env.core.book(&lib, book).unwrap().annotations;
    let anchor_of = |text: &str| {
        let found = after.iter().find(|a| a.text == text).unwrap();
        found.anchor.clone()
    };
    assert_eq!(anchor_of(ONCE), before[0].anchor);
    let anchor = anchor_of(TWICE).expect("an anchor");
    assert_eq!(anchor.chapter, "OEBPS/text/chapter3.xhtml");
}
