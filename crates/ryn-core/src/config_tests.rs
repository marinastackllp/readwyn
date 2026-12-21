use super::*;
use ryn_add::import_marks::{import_marked, import_of_another_process, import_stopped};

#[test]
fn folder_names_keep_unicode() {
    assert_eq!(folder_name("Tamil Books / தமிழ்"), "Tamil Books _ தமிழ்");
    assert_eq!(folder_name("..hidden"), "hidden");
    assert_eq!(folder_name("   "), "Library");
}

/// A folder name works on every system (`docs/storage.md`, "Names of files"): Windows forbids
/// `* ? " < > |` and a dot or a space at the end, and a name has at most 255 bytes.
#[test]
fn folder_names_work_on_every_system() {
    assert_eq!(
        folder_name("Notes: A/B * \"C\" <D> | E?."),
        "Notes_ A_B _ _C_ _D_ _ E_"
    );
    assert_eq!(folder_name("CON"), "CON_");
    let long = folder_name(&"\u{66f8}".repeat(120));
    assert!(long.len() <= 240, "{}", long.len());
    assert!(long.starts_with('\u{66f8}'));
}

#[test]
fn device_id_is_created_once() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    let first = device_id(&paths).unwrap();
    assert_eq!(device_id(&paths).unwrap(), first);
    assert!(!first.contains(['.', '/']));
}

/// An ID file that does not read is not a missing ID: the call fails, and the file stays
/// (`docs/process.md`, "The data of the user"). A new ID would make this Mac another device
/// for its e-readers and its paired Macs, and another owner of its changes.
#[test]
fn an_id_file_that_does_not_read_stays() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    fs::create_dir_all(&paths.app_support).unwrap();
    let bad = [0xff, 0xfe, b'x'];
    for file in [paths.device_id_file(), paths.owner_file()] {
        fs::write(&file, bad).unwrap();
    }
    assert!(device_id(&paths).is_err());
    assert!(owner_id(&paths).is_err());
    for file in [paths.device_id_file(), paths.owner_file()] {
        assert_eq!(fs::read(&file).unwrap(), bad, "{}", file.display());
    }
}

/// An empty ID file holds no ID: the call makes one.
#[test]
fn an_empty_id_file_gets_an_id() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    fs::create_dir_all(&paths.app_support).unwrap();
    fs::write(paths.device_id_file(), "").unwrap();
    fs::write(paths.owner_file(), "\n").unwrap();
    assert_eq!(device_id(&paths).unwrap().len(), 32);
    assert_eq!(owner_id(&paths).unwrap().len(), 32);
}

/// A write never makes a folder of the app again: a folder that went away gives
/// `fault-folder-gone`, and nothing is made (`docs/storage.md`, "A folder that is gone").
#[test]
fn a_write_in_a_folder_that_is_gone_fails_and_makes_no_folder() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    let gone = ryn_api::fault::Fault::FolderGone.message();
    assert_eq!(
        replace_file(&paths.settings_file(), b"{}")
            .unwrap_err()
            .message,
        gone
    );
    let mut settings = Settings::load(&paths);
    settings
        .year_review_closed_by_library
        .insert(ryn_api::LibraryId("home".into()), vec![2026]);
    assert_eq!(settings.save(&paths, &[]).unwrap_err().message, gone);
    assert_eq!(make_folder(&paths.fonts_dir()).unwrap_err().message, gone);
    assert!(!paths.app_support.exists());
    // The first start makes the app folder.
    device_id(&paths).unwrap();
    assert!(paths.app_support.is_dir());
    // The settings that the app read while the folder was away stay unsaved.
    assert_eq!(settings.save(&paths, &[]).unwrap_err().message, gone);
    Settings::load(&paths).save(&paths, &[]).unwrap();
    make_folder(&paths.fonts_dir()).unwrap();
    make_folder(&paths.fonts_dir()).unwrap();
}

/// A file of JSON that an editor of Windows saved with a byte order mark (Notepad,
/// PowerShell 5.1 `Set-Content -Encoding UTF8`) loads as the same file without it.
#[test]
fn a_json_file_with_a_byte_order_mark_loads() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    fs::create_dir_all(paths.settings_file().parent().unwrap()).unwrap();
    fs::create_dir_all(paths.config_file().parent().unwrap()).unwrap();
    let mut settings = b"\xEF\xBB\xBF".to_vec();
    settings.extend_from_slice(br#"{"language": "ja", "on_device_connect": "show-sync"}"#);
    fs::write(paths.settings_file(), settings).unwrap();
    assert_eq!(Settings::load(&paths).language.as_deref(), Some("ja"));
    let mut registry = b"\xEF\xBB\xBF".to_vec();
    registry.extend_from_slice(&serde_json::to_vec(&Registry::default()).unwrap());
    fs::write(paths.registry_file(), registry).unwrap();
    assert!(Registry::load(&paths).is_ok());
}

/// A key of a newer version stays in `libraries.json`, in the file and in the entry of a
/// library, when the app writes the file again (`crate::kept_json`).
#[test]
fn a_rewrite_of_libraries_json_keeps_the_keys_of_a_newer_version() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    fs::create_dir_all(&paths.app_support).unwrap();
    let id = "0123456789abcdef0123456789abcdef";
    let held = serde_json::json!({
        "libraries": [{"id": id, "name": "Home", "data_folder": "/books/Home", "future": 2}],
        "future": 1,
    });
    fs::write(paths.registry_file(), serde_json::to_vec(&held).unwrap()).unwrap();
    let mut registry = Registry::load(&paths).unwrap();
    registry.libraries[0].name = "Home books".into();
    registry.save(&paths).unwrap();
    let after: serde_json::Value =
        serde_json::from_slice(&fs::read(paths.registry_file()).unwrap()).unwrap();
    assert_eq!(after["future"], 1, "{after}");
    assert_eq!(after["libraries"][0]["future"], 2, "{after}");
    assert_eq!(after["libraries"][0]["name"], "Home books", "{after}");
}

/// `library.json` with a byte order mark of UTF-8, as an editor of Windows saves it, gives
/// the mark of an import as each other field: one reader reads the file
/// ([`LibraryFile::parse`]).
#[test]
fn the_import_mark_of_library_json_reads_with_a_byte_order_mark() {
    let dir = tempfile::tempdir().unwrap();
    let mut bytes = b"\xEF\xBB\xBF".to_vec();
    bytes.extend_from_slice(
        br#"{"id": "0123456789abcdef0123456789abcdef", "format": 1, "importing": true, "importer": 4294967295}"#,
    );
    fs::write(dir.path().join(LIBRARY_FILE), &bytes).unwrap();
    assert!(import_stopped(dir.path()));
    assert!(import_marked(dir.path()).unwrap());
    assert!(!import_of_another_process(dir.path()));
}

/// An entry of `libraries.json` that does not read is left out, and each other library
/// reads: an entry without its data folder or with an empty one (the library would open in
/// the current folder; the wire leaves the data folder out for a Mac below Admin, the file
/// never does), and an entry without a name. The registry says which library did not read,
/// and a rewrite keeps each such entry in its place: the file never holds less.
#[test]
fn an_entry_of_libraries_json_that_does_not_read_is_left_out_and_kept() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    fs::create_dir_all(paths.registry_file().parent().unwrap()).unwrap();
    let held = serde_json::json!({"libraries": [
        {"id": "a", "name": "Atlas"},
        {"id": "b", "name": "Books", "data_folder": "/b"},
        {"id": "c", "name": "Comics", "data_folder": ""},
        {"id": "d", "data_folder": "/d", "future": 1},
        {"id": "e", "name": "Essays", "data_folder": "/e"},
    ]});
    fs::write(paths.registry_file(), serde_json::to_vec(&held).unwrap()).unwrap();
    let mut registry = Registry::load(&paths).unwrap();
    let ids: Vec<&str> = registry.libraries.iter().map(|l| l.id.0.as_str()).collect();
    assert_eq!(ids, ["b", "e"]);
    assert_eq!(
        registry.unread_messages(),
        [
            ryn_text::text!("core-library-unread", name = "Atlas"),
            ryn_text::text!("core-library-unread", name = "Comics"),
            ryn_text::text!("core-library-unread-nameless").to_owned(),
        ]
    );
    registry.libraries[0].name = "Books and more".into();
    registry.libraries.remove(1);
    registry.save(&paths).unwrap();
    let after: serde_json::Value =
        serde_json::from_slice(&fs::read(paths.registry_file()).unwrap()).unwrap();
    let expected = serde_json::json!([
        {"id": "a", "name": "Atlas"},
        {"id": "b", "name": "Books and more", "data_folder": "/b"},
        {"id": "c", "name": "Comics", "data_folder": ""},
        {"id": "d", "data_folder": "/d", "future": 1},
    ]);
    assert_eq!(after["libraries"], expected, "{after}");
    let again = Registry::load(&paths).unwrap();
    assert_eq!(again.unread_messages().len(), 3);
}
