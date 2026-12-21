//! The removal of Open English WordNet: one durable rename of its folder, then the delete. A stop
//! leaves Open English WordNet whole or gone, and a renamed folder that a stop left goes with the
//! next removal or the next start (`docs/reading/dictionaries.md`, "Open English WordNet: the download").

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

fn installed(dir: &Path) -> WordNet {
    let dictionary = WordNet::new(dir);
    dictionary
        .install(&mut cat().as_bytes())
        .expect("the install works");
    assert!(dictionary.available());
    dictionary
}

#[test]
fn a_removal_leaves_no_folder_of_wordnet() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dictionary = installed(dir.path());
    fs::write(dictionary.partial_path(), b"kept bytes").expect("the kept bytes");
    dictionary.remove().expect("the removal works");
    assert!(!dictionary.available());
    assert_eq!(names(dir.path()), Vec::<String>::new());
}

#[test]
fn a_removal_of_wordnet_that_is_not_there_works() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dictionary = WordNet::new(dir.path());
    assert!(dictionary.remove().is_ok());
    let gone = WordNet::new(&dir.path().join("Dictionaries"));
    assert!(gone.remove().is_ok());
    assert!(!dir.path().join("Dictionaries").exists());
}

#[test]
fn a_removal_deletes_a_renamed_folder_that_a_stop_left() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dictionary = installed(dir.path());
    let left = dir.path().join(fs_temp::temporary_name(FOLDER));
    fs::create_dir(&left).expect("the renamed folder");
    fs::write(left.join(FILE), b"an index").expect("a file in it");
    dictionary.remove().expect("the removal works");
    assert_eq!(names(dir.path()), Vec::<String>::new());
}

#[test]
fn a_start_deletes_a_renamed_folder_that_a_stop_left_and_keeps_other_folders() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let left = dir.path().join(fs_temp::temporary_name(FOLDER));
    fs::create_dir(&left).expect("the renamed folder");
    fs::create_dir(dir.path().join("Other")).expect("another folder");
    let _ = WordNet::new(dir.path());
    assert_eq!(names(dir.path()), ["Other"]);
}

#[cfg(unix)]
#[test]
fn a_removal_that_cannot_rename_keeps_the_index() {
    use std::os::unix::fs::PermissionsExt as _;

    let dir = tempfile::tempdir().expect("a temporary folder");
    let dictionary = installed(dir.path());
    let locked = fs::Permissions::from_mode(0o555);
    fs::set_permissions(dir.path(), locked).expect("the folder is read-only");
    // A user that the permissions do not stop (root) cannot test this.
    let probe = dir.path().join("probe");
    if fs::write(&probe, b"x").is_ok() {
        let _ = fs::remove_file(&probe);
        fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o755)).expect("open");
        ryn_test_rules::skip("the test runs as the superuser, who writes into a read-only folder");
        return;
    }
    let error = dictionary.remove().expect_err("the rename fails");
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o755)).expect("open");
    assert_eq!(
        ryn_api::fault::Fault::of_io(dir.path(), &error),
        Some(ryn_api::fault::Fault::NoAccess)
    );
    assert!(dictionary.available(), "the index closed");
    assert_eq!(names(dir.path()), [FOLDER]);
}
