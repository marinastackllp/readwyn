use std::fs;
use std::path::Path;

use crate::libraries::snapshot;
use crate::support::{Env, copy_folder, write_records};
use ryn_api::calls::*;
use ryn_api::fault::Fault;
use ryn_api::{ApiError, BookId, BookQuery, LibraryId, LibraryInfo, Timestamp};
use ryn_store::Event;

/// No process has this ID, so a sweep takes the file for one of a process that stopped.
#[cfg(unix)]
const STOPPED: &str = ".tmp-99999999-0";

fn added(book: u64, title: &str) -> Event {
    Event::BookAdded {
        book: BookId(book),
        title: title.into(),
        authors: vec!["Ada Brook".into()],
        added_at: Timestamp(crate::support::START),
    }
}

fn library_with_three_books(env: &mut Env) -> LibraryInfo {
    let library = env.core.create_library("Novels").unwrap();
    env.core.create_library("Essays").unwrap();
    write_records(
        &library.data_folder,
        Timestamp(crate::support::START),
        &[added(1, "Dune"), added(2, "Emma"), added(3, "Ulysses")],
    );
    env.restart();
    library
}

fn only_segment(data: &Path) -> std::path::PathBuf {
    let log = data.join("log");
    let mut segments = fs::read_dir(log).unwrap().map(|e| e.unwrap().path());
    let segment = segments.next().unwrap();
    assert_eq!(segments.next(), None);
    segment
}

fn damage_a_record(data: &Path, index: usize) {
    let segment = only_segment(data);
    let text = fs::read_to_string(&segment).unwrap();
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    lines[index] = lines[index].replace("book", "b\0\0k");
    fs::write(&segment, lines.join("\n") + "\n").unwrap();
}

fn books(env: &Env, library: &LibraryId) -> Result<usize, ApiError> {
    let list = env.core.list_books(library, &BookQuery::default())?;
    Ok(list.len())
}

type Damage = (&'static str, fn(&Path));

const DAMAGES: [Damage; 5] = [
    ("a record in the middle", |data| damage_a_record(data, 1)),
    ("the first record", |data| damage_a_record(data, 0)),
    ("the commit file of a compaction", |data| {
        fs::write(data.join("log").join("compaction.commit"), "\0\0\0").unwrap();
    }),
    ("a folder in the place of the commit file", |data| {
        fs::create_dir(data.join("log").join("compaction.commit")).unwrap();
    }),
    ("a file in the place of the log", |data| {
        fs::remove_dir_all(data.join("log")).unwrap();
        fs::write(data.join("log"), "\0\0\0").unwrap();
    }),
];

#[test]
fn a_damaged_library_says_so_and_stays_as_it_is() {
    for (what, damage) in DAMAGES {
        let mut env = Env::new();
        let library = library_with_three_books(&mut env);
        let essays = env.core.libraries().unwrap()[1].id.clone();
        let backup = env.dir.path().join("backup");
        copy_folder(&library.data_folder, &backup);
        damage(&library.data_folder);
        #[cfg(unix)]
        fs::write(library.data_folder.join(STOPPED), "part").unwrap();
        #[cfg(unix)]
        if library.data_folder.join("log").is_dir() {
            fs::write(library.data_folder.join("log").join(STOPPED), "part").unwrap();
        }
        let before = snapshot(&library.data_folder);

        let damaged = ryn_text::text!("core-library-damaged");
        for error in [
            books(&env, &library.id).unwrap_err(),
            env.core.library_stats(&library.id).unwrap_err(),
            env.core.book(&library.id, BookId(1)).unwrap_err(),
            env.core
                .set_rating(&library.id, BookId(1), Some(8))
                .unwrap_err(),
            env.core.compact(&library.id).unwrap_err(),
        ] {
            assert_eq!(error.message, damaged, "{what}");
            assert_ne!(
                error.kind,
                ryn_api::ErrorKind::Invalid,
                "{what}: another computer would drop its queued change"
            );
        }
        assert_eq!(books(&env, &essays), Ok(0), "{what}: another library opens");
        env.restart();
        assert_eq!(
            books(&env, &library.id).unwrap_err().message,
            damaged,
            "{what}"
        );
        env.core.close_all();
        assert_eq!(snapshot(&library.data_folder), before, "{what}");

        fs::remove_dir_all(&library.data_folder).unwrap();
        copy_folder(&backup, &library.data_folder);
        assert_eq!(books(&env, &library.id), Ok(3), "{what}: the backup opens");
    }
}

#[test]
fn what_the_app_mends_or_another_fault_is_no_damaged_library() {
    let mut env = Env::new();
    let library = library_with_three_books(&mut env);
    damage_a_record(&library.data_folder, 2);
    assert_eq!(books(&env, &library.id), Ok(2), "a broken last record");

    env.core.close_all();
    fs::write(env.paths.cache_file(&library.id), "no database").unwrap();
    assert_eq!(books(&env, &library.id), Ok(2), "a damaged cache");

    env.core.close_all();
    let away = env.dir.path().join("away");
    fs::rename(&library.data_folder, &away).unwrap();
    let error = books(&env, &library.id).unwrap_err();
    assert_eq!(error.message, Fault::FolderGone.message());
    fs::rename(&away, &library.data_folder).unwrap();

    #[cfg(unix)]
    {
        let log = library.data_folder.join("log");
        fs::rename(&log, &away).unwrap();
        std::os::unix::fs::symlink(&away, &log).unwrap();
        let error = books(&env, &library.id).unwrap_err();
        assert_eq!(error.message, Fault::FileFailed.message(), "a linked log");
    }
}

#[test]
fn a_damaged_list_of_my_words_is_no_damaged_library() {
    let env = Env::new();
    let log = env.paths.words_folder().join("log");
    fs::create_dir_all(&log).unwrap();
    fs::write(log.join("000001.jsonl"), "damaged\ndamaged\n").unwrap();
    let error = env.core.my_words(None).unwrap_err();
    assert_eq!(error.message, Fault::FileFailed.message());
}

#[cfg(unix)]
fn stop_a_compaction(data: &Path, renames: &[(&str, &str)], blobs: &[ryn_store::BlobRef]) {
    let commit = serde_json::json!({ "at": 42_000, "renames": renames, "blobs": blobs });
    fs::write(
        data.join("log").join("compaction.commit"),
        commit.to_string(),
    )
    .unwrap();
}

#[cfg(unix)]
#[test]
fn a_whole_library_with_a_linked_blob_folder_is_no_damaged_library() {
    let mut env = Env::new();
    let library = library_with_three_books(&mut env);
    let data = &library.data_folder;
    let blobs = data.join("blobs");
    let away = env.dir.path().join("blobs-away");
    fs::create_dir_all(&blobs).unwrap();
    let blob = ryn_store::BlobRef {
        hash: "a".repeat(64),
        extension: "epub".into(),
    };
    fs::write(blobs.join(blob.file_name()), "a removed book").unwrap();
    fs::rename(&blobs, &away).unwrap();
    std::os::unix::fs::symlink(&away, &blobs).unwrap();
    stop_a_compaction(data, &[], std::slice::from_ref(&blob));

    let error = books(&env, &library.id).unwrap_err();
    assert_eq!(error.message, Fault::FileFailed.message());
    assert_ne!(error.kind, ryn_api::ErrorKind::Invalid);
    assert!(away.join(blob.file_name()).exists());

    fs::remove_file(&blobs).unwrap();
    fs::rename(&away, &blobs).unwrap();
    assert_eq!(books(&env, &library.id), Ok(3), "without the link");
    assert!(!blobs.join(blob.file_name()).exists());
}

#[cfg(unix)]
#[test]
fn a_linked_new_segment_of_a_compaction_is_no_damaged_library() {
    let mut env = Env::new();
    let library = library_with_three_books(&mut env);
    let data = &library.data_folder;
    let segment = only_segment(data);
    let name = segment.file_name().unwrap().to_str().unwrap();
    let away = env.dir.path().join("segment-away");
    let link = data.join("log").join(STOPPED);
    let whole = fs::read(&segment).unwrap();
    fs::write(&away, &whole).unwrap();
    std::os::unix::fs::symlink(&away, &link).unwrap();
    stop_a_compaction(data, &[(STOPPED, name)], &[]);

    for what in ["a link to a whole segment", "a link to a missing file"] {
        let error = books(&env, &library.id).unwrap_err();
        assert_eq!(error.message, Fault::FileFailed.message(), "{what}");
        assert_ne!(error.kind, ryn_api::ErrorKind::Invalid, "{what}");
        assert_eq!(fs::read(&segment).unwrap(), whole, "{what}");
        assert!(link.is_symlink(), "{what}");
        if away.exists() {
            fs::rename(&away, env.dir.path().join("whole")).unwrap();
        }
    }

    fs::remove_file(&link).unwrap();
    fs::rename(env.dir.path().join("whole"), &link).unwrap();
    assert_eq!(books(&env, &library.id), Ok(3), "without the link");
}
