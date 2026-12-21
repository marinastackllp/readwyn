use super::*;
use ryn_api::fault::Fault;

/// The comic `name` of `corpus/comics` of the private files (`ryn_test_rules::private`), or
/// `None` after a skip if the private files are absent. The caller returns.
fn corpus(name: &str) -> Option<PathBuf> {
    ryn_test_rules::private::file(&format!("corpus/comics/{name}"))
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// The name of a temporary file of a process that does not run.
fn stopped_temporary(name: &str) -> String {
    format!(".{name}.999999999-1.tmp")
}

#[test]
fn a_folder_is_made_only_below_a_folder_that_is_there() {
    let dir = tempfile::tempdir().unwrap();
    let comics = dir.path().join("library").join("comics");
    // Two folders are missing: the cache folder of the library went away.
    let error = ryn_host::config::make_folders(&comics, 1).unwrap_err();
    assert_eq!(error.message, Fault::FolderGone.message());
    assert!(!dir.path().join("library").exists());
    // With two levels, both folders are made.
    ryn_host::config::make_folders(&comics, 2).unwrap();
    assert!(comics.is_dir());
    // A folder that is there is no error.
    ryn_host::config::make_folders(&comics, 1).unwrap();
}

#[test]
fn a_reading_copy_in_a_cache_that_went_away_makes_no_folder() {
    let Some(harbour) = corpus("harbour-sketches.cbt") else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let comics = dir.path().join("library").join("comics");
    let error = reading_copy_in(&comics, "abc", &harbour, Format::Cbt).unwrap_err();
    assert_eq!(error.message, Fault::FolderGone.message());
    assert!(names(dir.path()).is_empty());
}

#[test]
fn a_reading_copy_of_a_missing_archive_says_that_the_file_is_gone_and_leaves_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let comics = dir.path().join("comics");
    let error =
        reading_copy_in(&comics, "abc", &dir.path().join("gone.cbt"), Format::Cbt).unwrap_err();
    assert_eq!(error.message, Fault::FileGone.message());
    assert!(names(&comics).is_empty());
}

#[test]
fn a_reading_copy_leaves_only_the_copy_and_sweeps_a_copy_that_a_stopped_process_left() {
    let Some(harbour) = corpus("harbour-sketches.cbt") else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let comics = dir.path().join("comics");
    std::fs::create_dir(&comics).unwrap();
    std::fs::write(comics.join(stopped_temporary("abc.cbz")), b"half").unwrap();
    let copy = reading_copy_in(&comics, "abc", &harbour, Format::Cbt).unwrap();
    assert_eq!(copy, comics.join("abc.cbz"));
    assert_eq!(names(&comics), ["abc.cbz"]);
}

#[test]
fn the_sweep_of_a_library_removes_the_temporary_files_of_a_stopped_process_only() {
    let dir = tempfile::tempdir().unwrap();
    let library = LibraryId("lib".into());
    let comics = comics_folder(dir.path(), &library);
    let pages = comics.join("pages").join("abc");
    std::fs::create_dir_all(&pages).unwrap();
    let running = ryn_api::fs_temp::temporary_name("abc.cbz");
    for (folder, name) in [
        (&comics, stopped_temporary("abc.cbz")),
        (&comics, running.clone()),
        (&comics, "abc.json".to_owned()),
        (&pages, stopped_temporary("0.jpg")),
        (&pages, "1.jpg".to_owned()),
    ] {
        std::fs::write(folder.join(name), b"x").unwrap();
    }
    sweep(dir.path(), &library);
    assert_eq!(names(&comics), {
        let mut kept = vec![running, "abc.json".to_owned(), "pages".to_owned()];
        kept.sort();
        kept
    });
    assert_eq!(names(&pages), ["1.jpg"]);
}
