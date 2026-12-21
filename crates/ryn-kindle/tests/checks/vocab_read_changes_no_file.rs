//! A read of `vocab.db` changes no file of the Kindle (`docs/devices/kindle.md`, "My
//! Words"; `docs/devices/kobo.md`, "Reading the database"): no rollback of a journal, no
//! checkpoint of a WAL, no new file, and no removal of a file. Each check reads the words
//! through the path of the sync (`KindleDevice::read_words`) and compares each file of the
//! folder of the database, the list of the files, and the time of the folder with their
//! state before the read.

use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration, SystemTime};

use ryn_fixtures::kindle::{VOCAB_WORDS, VocabFiles, write_vocab};
use ryn_fixtures::sqlite::name_super_journal;
use ryn_kindle::KindleDevice;

/// Each file of `folder` with its bytes and its modification time, and the modification
/// time of the folder: a new or a removed file changes the time of the folder.
#[derive(Debug, PartialEq, Eq)]
struct Files {
    files: BTreeMap<String, (Vec<u8>, SystemTime)>,
    folder: SystemTime,
}

fn files_of(folder: &Path) -> Files {
    let mut files = BTreeMap::new();
    for entry in std::fs::read_dir(folder).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
        files.insert(
            entry.file_name().to_string_lossy().into_owned(),
            (std::fs::read(&path).unwrap(), modified),
        );
    }
    let folder = std::fs::metadata(folder).unwrap().modified().unwrap();
    Files { files, folder }
}

/// Reads the words of a Kindle whose `vocab.db` is in the state `state`, and gives the
/// files before and after the read, with the words.
fn read_in(state: VocabFiles) -> (Files, Files, Vec<String>) {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    std::fs::create_dir_all(mount.join("documents")).unwrap();
    write_vocab(&mount, state);
    let folder = mount.join("system/vocabulary");
    // A later change of a file or of the folder gets a later time.
    std::thread::sleep(Duration::from_millis(50));
    let before = files_of(&folder);
    let device = KindleDevice::at(&mount).unwrap();
    let words = device.read_words().unwrap().unwrap();
    let after = files_of(&folder);
    let words = words.into_iter().map(|w| w.text).collect();
    (before, after, words)
}

fn names(files: &Files) -> Vec<&str> {
    files.files.keys().map(String::as_str).collect()
}

fn check(state: VocabFiles) {
    let (before, after, words) = read_in(state);
    assert_eq!(words, VOCAB_WORDS, "the words of {state:?}");
    assert_eq!(
        names(&after),
        names(&before),
        "the read of {state:?} made or removed a file"
    );
    for (name, (bytes, modified)) in &before.files {
        let (now, now_modified) = &after.files[name];
        assert!(
            now == bytes,
            "the read of {state:?} changed the bytes of {name}"
        );
        assert_eq!(now_modified, modified, "the read of {state:?} wrote {name}");
    }
    assert_eq!(
        after.folder, before.folder,
        "the read of {state:?} made or removed a file of the folder"
    );
}

#[test]
fn a_read_of_a_database_in_journal_mode_changes_no_file() {
    check(VocabFiles::Journal);
}

#[test]
fn a_read_of_a_database_with_a_hot_journal_changes_no_file_and_sees_the_committed_words() {
    check(VocabFiles::HotJournal);
}

#[test]
fn a_read_of_a_database_with_wal_frames_changes_no_file_and_sees_the_words_of_the_frames() {
    check(VocabFiles::WalWithFrames);
}

#[test]
fn a_read_of_a_database_in_wal_mode_without_its_files_makes_no_file() {
    check(VocabFiles::Wal);
}

/// A `-journal` file whose end names a super-journal: after a rollback, SQLite deletes the
/// file of that name, also a file outside the device. The read refuses the database, and
/// the file stays. The error is no fault of the computer, so the sync leaves out My Words
/// with a note (`ryn_device_sync::device_sync`).
#[test]
fn a_journal_that_names_a_super_journal_is_refused_and_the_named_file_stays() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    std::fs::create_dir_all(mount.join("documents")).unwrap();
    write_vocab(&mount, VocabFiles::HotJournal);
    let victim = root.path().join("a file of the computer");
    std::fs::write(&victim, "kept").unwrap();
    let folder = mount.join("system/vocabulary");
    name_super_journal(&folder.join("vocab.db-journal"), &victim);
    std::thread::sleep(Duration::from_millis(50));
    let before = files_of(&folder);
    let error = KindleDevice::at(&mount).unwrap().read_words().unwrap_err();
    assert!(
        victim.exists(),
        "the read deleted the file that the journal names"
    );
    assert_eq!(error.fault(), None, "{error}");
    assert_eq!(files_of(&folder), before);
}
