//! A removal of Open English WordNet while the app folder is gone: the folder of WordNet went away
//! with the app folder and comes back with it, so the removal did not happen. The removal
//! fails with the fault of a folder that is gone, never says that it worked
//! (`docs/storage.md`, "A folder that is gone").

use super::*;

use ryn_api::fault::Fault;

use crate::wordnet::test_files::cat;

#[test]
fn a_removal_while_the_app_folder_is_gone_fails_with_the_fault() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let app = dir.path().join("readwyn");
    let dictionaries = app.join("Dictionaries");
    fs::create_dir_all(&dictionaries).expect("the folder of the dictionaries");
    // The index of the copy that installs closes with it: Windows does not rename a
    // folder that holds an open file.
    WordNet::new(&dictionaries)
        .install(&mut cat().as_bytes())
        .expect("the install works");
    let away = dir.path().join("away");
    fs::rename(&app, &away).expect("the app folder goes away");
    let dictionary = WordNet::new(&dictionaries);
    let error = dictionary.remove().expect_err("the app folder is gone");
    assert_eq!(
        Fault::of_io(&dictionaries.join(FOLDER), &error),
        Some(Fault::FolderGone)
    );
    assert!(!app.exists(), "the removal made the app folder again");

    // The app folder comes back: Open English WordNet is still there.
    fs::rename(&away, &app).expect("the app folder comes back");
    assert!(dictionary.available(), "the index does not open again");
    assert!(WordNet::new(&dictionaries).available());
}
