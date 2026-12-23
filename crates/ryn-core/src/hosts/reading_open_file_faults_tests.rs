use super::*;

use std::path::PathBuf;
use std::sync::Arc;

use std::fs;

use ryn_api::calls::*;
use ryn_api::{FileOpening, OpenFile};
use ryn_fixtures::{BookSpec, books};
use ryn_reading::open_file::doors::FOLDER;

fn start(home: &Path) -> Core {
    Core::new(
        crate::config::Paths::for_home(home),
        crate::Services {
            clock: Arc::new(ryn_store::SystemClock),
            secrets: Arc::new(crate::MemorySecrets::default()),
            http: Arc::new(ryn_http::FakeHttp::new()),
            metadata_sources: Vec::new(),
            sync_services: Vec::new(),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: Arc::new(ryn_speech::Silent),
        },
    )
    .unwrap()
}

fn epub(title: &str) -> Vec<u8> {
    books::epub(&BookSpec::new(title, "Mary Shelley"))
}

fn user_file(dir: &Path, name: &str, bytes: &[u8]) -> PathBuf {
    let folder = dir.join("user");
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join(name);
    fs::write(&path, bytes).unwrap();
    path
}

fn outside(opening: FileOpening) -> OpenFile {
    match opening {
        FileOpening::Outside(file) => *file,
        other => panic!("the file should be outside the libraries: {other:?}"),
    }
}

fn names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .map(|entries| {
            entries
                .flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    names
}

#[test]
fn an_open_over_a_copy_that_is_already_there_works() {
    let dir = tempfile::tempdir().unwrap();
    let core = start(&dir.path().join("home"));
    let bytes = epub("Loose Leaves");
    let path = user_file(dir.path(), "outside.epub", &bytes);
    let opened = core.paths().cache_root.join(FOLDER);
    for folder in [
        opened.join("1"),
        opened.join(format!("{}-1", std::process::id())),
    ] {
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("outside.epub"), b"a part").unwrap();
        fs::write(folder.join("reading.epub"), b"").unwrap();
    }
    let file = outside(core.open_file(&path, None).unwrap());
    assert_eq!(fs::read(&file.copy).unwrap(), bytes);
    assert!(core.file_chapter(file.id, 0).is_ok());
}

#[test]
fn the_folder_of_a_copy_names_its_process() {
    let dir = tempfile::tempdir().unwrap();
    let core = start(&dir.path().join("home"));
    let path = user_file(dir.path(), "outside.epub", &epub("Loose Leaves"));
    let file = outside(core.open_file(&path, None).unwrap());
    let folder = format!("{}-{}", std::process::id(), file.id.0);
    assert!(
        file.copy
            .starts_with(core.paths().cache_root.join(FOLDER).join(folder)),
        "{}",
        file.copy.display()
    );
}

#[test]
fn the_start_removes_the_copies_of_a_stopped_process_only() {
    let dir = tempfile::tempdir().unwrap();
    let core = start(&dir.path().join("home"));
    let opened = core.paths().cache_root.join(FOLDER);
    let stopped = opened.join("99999999-1");
    let older = opened.join("1");
    #[cfg(unix)]
    let kept = vec![opened.join(format!("{}-1", std::os::unix::process::parent_id()))];
    #[cfg(not(unix))]
    let kept: Vec<PathBuf> = Vec::new();
    for folder in [&stopped, &older].into_iter().chain(kept.iter()) {
        fs::create_dir_all(folder).unwrap();
        fs::write(folder.join("outside.epub"), b"x").unwrap();
    }
    core.clear_opened_files();
    assert!(!stopped.exists());
    assert!(!older.exists());
    for folder in &kept {
        assert!(
            folder.join("outside.epub").is_file(),
            "{}",
            folder.display()
        );
    }
}

#[test]
fn an_open_removes_the_copies_of_a_stopped_process_and_keeps_its_own() {
    let dir = tempfile::tempdir().unwrap();
    let core = start(&dir.path().join("home"));
    let opened = core.paths().cache_root.join(FOLDER);
    let stopped = opened.join("99999999-1");
    fs::create_dir_all(&stopped).unwrap();
    fs::write(stopped.join("outside.epub"), b"x").unwrap();
    let first = user_file(dir.path(), "first.epub", &epub("The First"));
    let second = user_file(dir.path(), "second.epub", &epub("The Second"));
    let first = outside(core.open_file(&first, None).unwrap());
    let second = outside(core.open_file(&second, None).unwrap());
    assert!(!stopped.exists());
    assert!(first.copy.is_file());
    assert!(second.copy.is_file());
}

#[test]
fn a_close_after_the_folder_is_gone_works() {
    let dir = tempfile::tempdir().unwrap();
    let core = start(&dir.path().join("home"));
    let path = user_file(dir.path(), "outside.epub", &epub("Loose Leaves"));
    let file = outside(core.open_file(&path, None).unwrap());
    fs::remove_dir_all(core.paths().cache_root.join(FOLDER)).unwrap();
    core.close_file(file.id).unwrap();
    assert_eq!(
        names(&core.paths().cache_root.join(FOLDER)),
        Vec::<String>::new()
    );
}

#[test]
fn a_close_removes_only_its_own_folder() {
    let dir = tempfile::tempdir().unwrap();
    let core = start(&dir.path().join("home"));
    let first = user_file(dir.path(), "first.epub", &epub("The First"));
    let second = user_file(dir.path(), "second.epub", &epub("The Second"));
    let first = outside(core.open_file(&first, None).unwrap());
    let second = outside(core.open_file(&second, None).unwrap());
    core.close_file(first.id).unwrap();
    assert!(!first.copy.exists());
    assert!(second.copy.is_file());
}

#[test]
fn a_file_with_the_name_of_an_app_file_keeps_its_bytes_and_opens() {
    for name in ["reading.epub", "Reading.epub", "images"] {
        let dir = tempfile::tempdir().unwrap();
        let core = start(&dir.path().join("home"));
        let bytes = epub(name);
        let path = user_file(dir.path(), name, &bytes);
        let file = outside(core.open_file(&path, None).unwrap());
        assert!(fs::read(&file.copy).unwrap() == bytes, "{name}");
        assert!(core.file_chapter(file.id, 0).is_ok(), "{name}");
        let library = core.create_library("Home").unwrap().id;
        let report = core
            .add_books(&library, std::slice::from_ref(&file.copy))
            .unwrap();
        assert_eq!(report.added.len(), 1, "{name}: {report:?}");
        let book = report.added[0];
        core.close_file(file.id).unwrap();
        assert_eq!(
            core.open_file(&path, None).unwrap(),
            FileOpening::InLibrary { library, book },
            "{name}"
        );
    }
}
