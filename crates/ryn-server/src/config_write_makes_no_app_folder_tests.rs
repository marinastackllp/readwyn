//! A write of `server.json` while the app folder is gone fails with the message of the
//! fault, and it never makes the app folder again (`docs/storage.md`, "A folder that is
//! gone").

use super::*;
use ryn_api::fault::Fault;

#[test]
fn a_write_into_a_gone_app_folder_fails_and_makes_no_folder() {
    let dir = tempfile::tempdir().unwrap();
    let app = dir.path().join("readwyn");

    let error = ServerConfig::default().write(&app).unwrap_err();

    assert_eq!(error.message, Fault::FolderGone.message());
    assert!(!app.exists(), "the app folder was made again");
}

#[test]
fn a_write_into_the_app_folder_replaces_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let config = ServerConfig {
        opds: true,
        ..ServerConfig::default()
    };

    config.write(dir.path()).unwrap();

    assert_eq!(ServerConfig::load(dir.path()), config);
    let names: Vec<String> = fs::read_dir(dir.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["server.json"], "a temporary file stayed");
}

#[test]
fn a_save_of_a_new_home_makes_the_app_folder() {
    let dir = tempfile::tempdir().unwrap();
    let app = dir.path().join("readwyn");

    ServerConfig::default().save(&app).unwrap();

    assert_eq!(ServerConfig::load(&app), ServerConfig::default());
}
