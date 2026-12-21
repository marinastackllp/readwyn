//! A setting of the server that `server.json` cannot keep changes nothing: the server and
//! the file agree, and the app folder that is gone is not made again (`docs/storage.md`,
//! "A folder that is gone").

use super::server_upload_space_and_cleanup_tests::server;
use super::*;
#[cfg(unix)]
use ryn_api::fault::Fault;

#[cfg(unix)]
#[test]
fn a_setting_without_its_app_folder_fails_and_changes_nothing() {
    let home = tempfile::tempdir().unwrap();
    let server = server(home.path());
    let app = server.app_support.clone();
    let before = server.config();
    let away = home.path().join("away");
    fs::rename(&app, &away).unwrap();

    let sharing = server.set_reader_app_sharing(!before.opds).unwrap_err();
    let icon = server.set_menu_bar_icon(!before.menu_bar_icon).unwrap_err();

    assert_eq!(sharing.message, Fault::FolderGone.message());
    assert_eq!(icon.message, Fault::FolderGone.message());
    assert!(!app.exists(), "the app folder was made again");
    assert_eq!(server.config(), before);
    fs::rename(&away, &app).unwrap();
    assert_eq!(ServerConfig::load(&app), before);
}

#[test]
fn a_setting_that_the_file_keeps_changes_the_server() {
    let home = tempfile::tempdir().unwrap();
    let server = server(home.path());
    let on = !server.config().menu_bar_icon;

    server.set_menu_bar_icon(on).unwrap();

    assert_eq!(server.config().menu_bar_icon, on);
    assert_eq!(ServerConfig::load(&server.app_support).menu_bar_icon, on);
}
