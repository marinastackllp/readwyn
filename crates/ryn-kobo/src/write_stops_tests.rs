//! A write to a Kobo that fails or stops at any step leaves the device files whole: the
//! database holds the state before the write or the state after it, and a send of a book
//! that the Kobo has added never makes the Kobo add the book again as a new book
//! (`docs/devices/kobo.md`, "A sync that stops").

use std::panic::{AssertUnwindSafe, catch_unwind};

use super::*;
use crate::send::SentFiles;
use crate::stops::{Fault, plan};
use crate::test_state::{change_in_wal, kobo_files, kobo_state};
use ryn_fixtures::books::{self, BookSpec};
use ryn_fixtures::kobo::{KoboBook, KoboHighlight, KoboLayout, write_device_at};
use ryn_formats::PackageDetails;

const BOOK: &str = "Books/A - B.kepub.epub";
const VOLUME: &str = "file:///mnt/onboard/Books/A - B.kepub.epub";

/// A Kobo with one book and a change of the Kobo in the `-wal` file of its database.
fn device() -> (tempfile::TempDir, KoboDevice) {
    let root = tempfile::tempdir().unwrap();
    let mut book = KoboBook::new(BOOK, "B", "A");
    book.chapters = vec![("OEBPS/ch1.xhtml".into(), Some("One".into()))];
    book.highlights = vec![KoboHighlight::new(
        "kobo-1",
        "OEBPS/ch1.xhtml",
        "Made on the Kobo.",
        None,
    )];
    write_device_at(
        &root.path().join("KOBOeReader"),
        &[book],
        &KoboLayout::owners_libra_colour(),
    );
    let device = crate::detect(root.path()).remove(0);
    change_in_wal(
        &device,
        "UPDATE content SET ___PercentRead = 42, ReadStatus = 1 WHERE ContentType = 6",
    );
    (root, device)
}

/// A copy of the files of `device` in a folder of its own.
fn twin(device: &KoboDevice) -> (tempfile::TempDir, KoboDevice) {
    fn copy(from: &Path, to: &Path) {
        fs::create_dir_all(to).unwrap();
        for entry in fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            if entry.file_type().unwrap().is_dir() {
                copy(&entry.path(), &to.join(entry.file_name()));
            } else {
                fs::copy(entry.path(), to.join(entry.file_name())).unwrap();
            }
        }
    }
    let root = tempfile::tempdir().unwrap();
    copy(&device.mount, &root.path().join("KOBOeReader"));
    let twin = crate::detect(root.path()).remove(0);
    (root, twin)
}

fn highlight(device: &KoboDevice) -> NewBookmark {
    NewBookmark {
        id: "mac-1".into(),
        content_id: device
            .chapter_content_id(VOLUME, "OEBPS/ch1.xhtml")
            .unwrap()
            .unwrap(),
        volume_id: VOLUME.into(),
        start: ("span#kobo\\.1\\.1".into(), 0),
        end: ("span#kobo\\.1\\.1".into(), 4),
        text: "Made".into(),
        note: None,
        chapter_progress: 0.1,
        created: Timestamp(1_790_000_000_000),
        modified: Timestamp(1_790_000_000_000),
        color: HighlightColor::Yellow,
    }
}

fn write_of(device: &KoboDevice) -> DeviceWrite {
    DeviceWrite {
        inserts: vec![highlight(device)],
        books: vec![BookChange {
            content_id: VOLUME.into(),
            rating: Some(4),
            ..BookChange::default()
        }],
        ..DeviceWrite::default()
    }
}

const NOW: Timestamp = Timestamp(1_790_000_100_000);

/// The names in `.kobo` that a write that ended leaves: no `-wal`, `-shm`, or `-journal`
/// file, and no temporary file.
fn clean_names(device: &KoboDevice) -> Vec<String> {
    kobo_files(device).into_keys().collect()
}

/// Runs `step` with the faults `faults`. A planned stop ends the run like a power loss.
fn run<T>(faults: &[(Step, Fault)], step: impl FnOnce() -> T) -> Option<T> {
    plan(faults);
    let result = catch_unwind(AssertUnwindSafe(step));
    plan(&[]);
    result.ok()
}

#[test]
fn a_failed_check_after_the_commit_puts_back_the_state_before_the_write() {
    let (root, device) = device();
    let before = kobo_state(&device);
    let write = write_of(&device);
    let result = run(&[(Step::CheckAfterCommit, Fault::Fail)], || {
        device.write_annotations(&write, &root.path().join("backups"), NOW)
    })
    .unwrap();
    assert!(
        matches!(result, Err(KoboError::AfterCommit(_))),
        "{result:?}"
    );
    // The state comes back with the change of the Kobo that its `-wal` file held.
    assert_eq!(kobo_state(&device), before);
    assert_eq!(clean_names(&device), ["KoboReader.sqlite", "version"]);
}

#[test]
fn each_fault_of_a_guarded_write_leaves_the_old_or_the_new_state() {
    let (_root, model) = device();
    let old = kobo_state(&model);
    let (new_root, new_device) = twin(&model);
    new_device
        .write_annotations(
            &write_of(&new_device),
            &new_root.path().join("backups"),
            NOW,
        )
        .unwrap();
    let new = kobo_state(&new_device);
    assert_ne!(old, new);
    let steps = [
        Step::BackedUp,
        Step::Written,
        Step::Committed,
        Step::CheckedOut,
        Step::CheckAfterCommit,
    ];
    let mut cases: Vec<Vec<(Step, Fault)>> = Vec::new();
    for step in steps {
        for fault in [Fault::Fail, Fault::Stop] {
            cases.push(vec![(step, fault)]);
        }
    }
    // The restore after a failed check after the commit.
    for step in [
        Step::RestoreCopied,
        Step::RestoreFolded,
        Step::RestoreRenamed,
    ] {
        for fault in [Fault::Fail, Fault::Stop] {
            cases.push(vec![(Step::CheckAfterCommit, Fault::Fail), (step, fault)]);
        }
    }
    for faults in cases {
        let (root, device) = twin(&model);
        let write = write_of(&device);
        let ended = run(&faults, || {
            device.write_annotations(&write, &root.path().join("backups"), NOW)
        });
        let state = kobo_state(&device);
        assert!(state == old || state == new, "{faults:?}: {state:#?}");
        if faults.iter().all(|(_, fault)| *fault == Fault::Fail) {
            // A write that ends with an error cleans up after itself.
            assert!(matches!(ended, Some(Err(_))), "{faults:?}: {ended:?}");
            let names = clean_names(&device);
            assert!(
                names.iter().all(|n| !n.ends_with(".tmp")),
                "{faults:?}: {names:?}"
            );
        }
    }
}

/// A Kobo that has added the KEPUB of a book, and a new KEPUB of the book that differs
/// from it only in its package document.
fn device_with_book_file() -> (tempfile::TempDir, KoboDevice, Vec<u8>, Vec<u8>) {
    let (root, device) = device();
    let details = |title: &str| PackageDetails {
        title: title.into(),
        authors: vec!["A".into()],
        ..PackageDetails::default()
    };
    let spec = BookSpec::new("B", "A");
    let epub = root.path().join("B.epub");
    fs::write(&epub, books::epub(&spec)).unwrap();
    let old = crate::kepubify::device_book(&epub, true, &details("B")).unwrap();
    let new = crate::kepubify::device_book(&epub, true, &details("B: A Novel")).unwrap();
    let file = device.mount.join(BOOK);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, &old).unwrap();
    Connection::open(device.database())
        .unwrap()
        .execute(
            "UPDATE content SET ___FileSize = ?1 WHERE ContentID = ?2",
            params![old.len() as i64, VOLUME],
        )
        .unwrap();
    (root, device, old, new)
}

/// The title and the size of the row of the book, and the bytes of its file.
fn book_state(device: &KoboDevice) -> (String, i64, Vec<u8>) {
    let copy = tempfile::tempdir().unwrap();
    for suffix in ["", "-wal", "-journal"] {
        let mut from = device.database().into_os_string();
        from.push(suffix);
        if Path::new(&from).exists() {
            fs::copy(
                &from,
                copy.path().join(format!("KoboReader.sqlite{suffix}")),
            )
            .unwrap();
        }
    }
    let conn = Connection::open(copy.path().join("KoboReader.sqlite")).unwrap();
    let (title, size) = conn
        .query_row(
            "SELECT Title, ___FileSize FROM content WHERE ContentID = ?1",
            [VOLUME],
            |r| Ok((r.get(0)?, r.get::<_, Option<i64>>(1)?.unwrap_or(0))),
        )
        .unwrap();
    (title, size, fs::read(device.mount.join(BOOK)).unwrap())
}

#[test]
fn each_fault_of_a_send_keeps_the_book_whole_and_its_row() {
    let (_root, model, old, new) = device_with_book_file();
    let details = PackageDetails {
        title: "B: A Novel".into(),
        authors: vec!["A".into()],
        ..PackageDetails::default()
    };
    let mut cases: Vec<Vec<(Step, Fault)>> = Vec::new();
    for step in [
        Step::SendFileWritten,
        Step::BackedUp,
        Step::Committed,
        Step::CheckAfterCommit,
        Step::SendRowWritten,
        Step::SendRenamed,
    ] {
        for fault in [Fault::Fail, Fault::Stop] {
            cases.push(vec![(step, fault)]);
        }
    }
    for step in [
        Step::RestoreCopied,
        Step::RestoreFolded,
        Step::RestoreRenamed,
    ] {
        for fault in [Fault::Fail, Fault::Stop] {
            cases.push(vec![(Step::SendRowWritten, Fault::Fail), (step, fault)]);
        }
    }
    for faults in cases {
        let (root, device) = twin(&model);
        run(&faults, || {
            device.send_book(
                &new,
                BOOK,
                &details,
                &root.path().join("backups"),
                NOW,
                &mut SentFiles::default(),
            )
        });
        let (title, size, file) = book_state(&device);
        // The file is the old file or the new file, whole.
        assert!(file == old || file == new, "{faults:?}");
        // The Kobo keeps the row of the book: the size of the row is the size of the file,
        // or no size, which the Kobo does not compare.
        assert!(
            size == 0 || size == file.len() as i64,
            "{faults:?}: the row has the size {size}, the file {}",
            file.len()
        );
        assert!(title == "B" || title == "B: A Novel", "{faults:?}: {title}");
    }
    // Without a fault, the send gives the file, the details, and the size.
    let (root, device) = twin(&model);
    assert!(
        device
            .send_book(
                &new,
                BOOK,
                &details,
                &root.path().join("backups"),
                NOW,
                &mut SentFiles::default(),
            )
            .unwrap()
    );
    assert_eq!(
        book_state(&device),
        ("B: A Novel".to_owned(), new.len() as i64, new.clone())
    );
}
