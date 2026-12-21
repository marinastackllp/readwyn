//! Two copies of the app on one folder of the dictionaries: a copy finds the index that the
//! other copy installed, and a start removes the temporary file of a build that a stopped
//! process left (`docs/reading/dictionaries.md`, "Two copies of the app").

use super::*;

use crate::wordnet::test_files::cat;

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .expect("the folder reads")
        .map(|e| {
            e.expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

#[test]
fn a_copy_finds_the_index_that_the_other_copy_installed() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = WordNet::new(dir.path());
    let second = WordNet::new(dir.path());
    assert!(!second.available());
    first
        .install(&mut cat().as_bytes())
        .expect("the install works");
    assert!(
        second.available(),
        "the second copy does not find the index"
    );
    assert!(second.installed_at().is_some());
    assert!(second.entry("cat").is_some());
}

#[test]
fn an_index_of_another_format_stays_unavailable() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dictionary = WordNet::new(dir.path());
    fs::create_dir(dir.path().join(FOLDER)).expect("the folder of WordNet");
    fs::write(dictionary.file(), b"not an index").expect("a file that is no index");
    assert!(!dictionary.available());
    assert!(!dictionary.available());
    assert!(dictionary.entry("cat").is_none());
}

#[test]
fn a_start_removes_the_build_that_a_stopped_process_left_and_keeps_the_download() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let folder = dir.path().join(FOLDER);
    fs::create_dir(&folder).expect("the folder of WordNet");
    // A process with this ID never runs (`fs_temp::process_runs`).
    let left = format!(".{FILE}.{}-1.tmp", u32::MAX);
    assert_eq!(fs_temp::temporary_process(&left), Some(u32::MAX));
    fs::write(folder.join(&left), b"half an index").expect("the left build");
    fs::write(folder.join(PARTIAL), b"kept bytes").expect("the kept download");
    let dictionary = WordNet::new(dir.path());
    assert!(!dictionary.available());
    assert_eq!(names(&folder), [PARTIAL]);
}
