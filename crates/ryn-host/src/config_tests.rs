use super::*;

#[test]
fn a_path_without_a_folder_gives_an_error() {
    assert_eq!(
        replace_file(Path::new("/"), b"one").unwrap_err().kind,
        ryn_api::ErrorKind::Invalid
    );
}

#[test]
fn write_if_changed_leaves_an_equal_file_alone() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("a.json");
    assert!(write_if_changed(&file, b"one").unwrap());
    let modified = fs::metadata(&file).unwrap().modified().unwrap();
    std::thread::sleep(std::time::Duration::from_millis(20));
    assert!(!write_if_changed(&file, b"one").unwrap());
    assert_eq!(fs::metadata(&file).unwrap().modified().unwrap(), modified);
    assert!(write_if_changed(&file, b"two").unwrap());
}

/// A key that the settings do not hold changes nothing: the other values load, and the key
/// stays in the file.
#[test]
fn settings_load_their_values_and_keep_an_unknown_key() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    fs::create_dir_all(paths.settings_file().parent().unwrap()).unwrap();
    fs::write(
        paths.settings_file(),
        r#"{
                "device": {"skip_finished_when_reopened": false, "convert_to_kepub": true, "merge": true},
                "reader": {"font": "georgia", "font_size": 17.0, "margins": "medium",
                    "line_spacing": "loose", "page_turn": "curl", "page_theme": "app",
                    "always_one_page": false, "turn_on_side_click": true},
                "appearance": {"scheme": "light", "accent": "cobalt", "progress_under_covers": true,
                    "counts_in_sidebar": true, "larger_covers": false},
                "dictionary": null,
                "no_such_key": 1,
                "on_device_connect": "show-sync",
                "library_3d": {"look_speed": 0.0022, "controls_shown": true}
            }"#,
    )
    .unwrap();
    let settings = Settings::load(&paths);
    assert_eq!(settings.reader.font, ryn_api::ReaderFont::Georgia);
    assert_eq!(settings.reader.font_size, Some(17.0));
    assert_eq!(settings.reader.line_spacing, ryn_api::LineSpacing::Loose);
    assert_eq!(settings.reader.page_turn, ryn_api::PageTurn::Curl);
    assert_eq!(settings.appearance().accent, ryn_api::Accent::Cobalt);
    assert!(settings.library_3d.controls_shown);
    settings.save(&paths, &[]).unwrap();
    let saved: serde_json::Value =
        serde_json::from_slice(&fs::read(paths.settings_file()).unwrap()).unwrap();
    assert_eq!(saved.get("dictionary"), Some(&serde_json::Value::Null));
    assert_eq!(saved["no_such_key"], 1);
    assert_eq!(Settings::load(&paths), settings);
}

/// A file of the cache can be made again with its folders.
#[test]
fn a_cache_file_makes_its_folders() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("cache").join("one").join("a.json");
    assert!(write_cache_if_changed(&file, b"one").unwrap());
    assert!(!write_cache_if_changed(&file, b"one").unwrap());
    assert_eq!(fs::read(&file).unwrap(), b"one");
}

/// Settings whose file does not read are not saved: a save of the defaults with one change
/// would lose the other settings of the user. The step fails with the fault of the read,
/// and the file stays as it was.
#[test]
fn settings_that_did_not_read_are_not_saved() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    // A folder in place of the file: the read fails, and not because the file is missing.
    fs::create_dir_all(paths.settings_file()).unwrap();
    let mut settings = Settings::load(&paths);
    assert_eq!(settings.reader.font_size, None);
    settings.reader.font_size = Some(20.0);
    let error = settings.save(&paths, &[]).unwrap_err();
    assert_eq!(error.kind, ryn_api::ErrorKind::Io);
    assert!(paths.settings_file().is_dir());
    assert_eq!(fs::read_dir(&paths.app_support).unwrap().count(), 1);
}

/// A file of settings that is missing in an app folder that is there gives the defaults, and
/// a save writes it.
#[test]
fn missing_settings_are_the_defaults_and_save() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    fs::create_dir_all(&paths.app_support).unwrap();
    let mut settings = Settings::load(&paths);
    assert_eq!(settings, Settings::default());
    settings
        .year_review_closed_by_library
        .insert(ryn_api::LibraryId("home".into()), vec![2026]);
    settings.save(&paths, &[]).unwrap();
    assert_eq!(
        Settings::load(&paths).year_review_closed_by_library,
        std::collections::BTreeMap::from([(ryn_api::LibraryId("home".into()), vec![2026])])
    );
}

/// A file of settings that does not read for a missing permission is not replaced.
#[cfg(unix)]
#[test]
fn settings_without_access_are_not_replaced() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    fs::create_dir_all(&paths.app_support).unwrap();
    let text = r#"{"reader": {"font_size": 17.0}}"#;
    fs::write(paths.settings_file(), text).unwrap();
    fs::set_permissions(paths.settings_file(), fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read(paths.settings_file()).is_ok() {
        // The superuser reads every file: the check needs a normal user.
        ryn_test_rules::skip("the test runs as the superuser, who reads every file");
        return;
    }
    let mut settings = Settings::load(&paths);
    settings
        .year_review_closed_by_library
        .insert(ryn_api::LibraryId("home".into()), vec![2026]);
    assert_eq!(
        settings.save(&paths, &[]).unwrap_err().message,
        ryn_api::fault::Fault::NoAccess.message()
    );
    fs::set_permissions(paths.settings_file(), fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(fs::read_to_string(paths.settings_file()).unwrap(), text);
}

/// A file of settings that does not read gives the error of its fault to a read for the
/// app, not the defaults: the app sends a value back whole, and its save through a later
/// read that works would replace the other settings of the user with the defaults.
#[test]
fn a_read_of_settings_that_do_not_read_gives_the_fault() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    fs::create_dir_all(&paths.app_support).unwrap();
    // A missing file: the defaults.
    assert_eq!(Settings::read(&paths).unwrap(), Settings::default());
    // A folder in place of the file: the read fails, and not because the file is missing.
    fs::create_dir_all(paths.settings_file()).unwrap();
    assert_eq!(
        Settings::read(&paths).unwrap_err().kind,
        ryn_api::ErrorKind::Io
    );
}

/// A value that this version does not read (an accent of a newer version) loses only its
/// own key, also inside a group of settings, and goes back to the file until the user
/// changes that setting here.
#[test]
fn a_value_of_a_newer_version_loses_only_its_key_and_stays_in_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    fs::create_dir_all(paths.settings_file().parent().unwrap()).unwrap();
    fs::write(
        paths.settings_file(),
        r#"{"appearance": {"scheme": "dark", "accent": "rose"}, "dictionary_order": ["Oxford"]}"#,
    )
    .unwrap();
    let mut settings = Settings::load(&paths);
    assert_eq!(settings.dictionary_order, ["Oxford"]);
    assert_eq!(settings.appearance().scheme, ryn_api::Scheme::Dark);
    assert_eq!(settings.appearance().accent, ryn_api::Accent::default());
    settings.reader.always_one_page = true;
    settings.save(&paths, &[]).unwrap();
    let saved: serde_json::Value =
        serde_json::from_slice(&fs::read(paths.settings_file()).unwrap()).unwrap();
    assert_eq!(saved["appearance"]["accent"], "rose");
    assert_eq!(saved["appearance"]["scheme"], "dark");
    assert_eq!(saved["dictionary_order"][0], "Oxford");
    assert_eq!(saved["reader"]["always_one_page"], true);

    // The user changes the scheme here: the accent of the newer version stays.
    let mut settings = Settings::load(&paths);
    settings.appearance = Some(ryn_api::Appearance {
        scheme: ryn_api::Scheme::Light,
        ..settings.appearance()
    });
    settings.save(&paths, &[]).unwrap();
    let saved: serde_json::Value =
        serde_json::from_slice(&fs::read(paths.settings_file()).unwrap()).unwrap();
    assert_eq!(saved["appearance"]["accent"], "rose");
    assert_eq!(saved["appearance"]["scheme"], "light");

    // The user picks an accent here: the new value wins.
    let mut settings = Settings::load(&paths);
    settings.appearance = Some(ryn_api::Appearance {
        accent: ryn_api::Accent::Mint,
        ..settings.appearance()
    });
    settings.save(&paths, &[]).unwrap();
    let saved: serde_json::Value =
        serde_json::from_slice(&fs::read(paths.settings_file()).unwrap()).unwrap();
    assert_eq!(saved["appearance"]["accent"], "mint");
    assert_eq!(
        Settings::load(&paths).appearance().accent,
        ryn_api::Accent::Mint
    );
}

/// A key that this version does not know inside a group of settings stays in the file
/// after a change of another setting of the group; a key that the user removed here goes.
#[test]
fn a_key_of_a_newer_version_inside_a_group_stays_and_a_removed_entry_goes() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    fs::create_dir_all(paths.settings_file().parent().unwrap()).unwrap();
    fs::write(
        paths.settings_file(),
        r#"{"device": {"merge": false, "send_covers": true},
            "devices": {"kobo-1": {"merge": false}, "kobo-2": {"merge": true}},
            "update_later": {"app": "2.0", "dictionaries": "7"}}"#,
    )
    .unwrap();
    let mut settings = Settings::load(&paths);
    assert!(!settings.device.merge);
    settings.device.convert_to_kepub = false;
    settings.devices.remove("kobo-1");
    settings.save(&paths, &[]).unwrap();
    let saved: serde_json::Value =
        serde_json::from_slice(&fs::read(paths.settings_file()).unwrap()).unwrap();
    assert_eq!(saved["device"]["send_covers"], true);
    assert_eq!(saved["device"]["convert_to_kepub"], false);
    assert_eq!(saved["device"]["merge"], false);
    assert!(saved["devices"].get("kobo-1").is_none(), "{saved}");
    assert_eq!(saved["devices"]["kobo-2"]["merge"], true);
    assert_eq!(saved["update_later"]["dictionaries"], "7", "{saved}");
}

/// A map that becomes empty here, which the file leaves out, keeps each entry that this
/// version did not read; the entries that the user removed here go.
#[test]
fn an_emptied_map_keeps_the_entries_of_a_newer_version() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    fs::create_dir_all(paths.settings_file().parent().unwrap()).unwrap();
    fs::write(
        paths.settings_file(),
        r#"{"script_fonts": {"tamil": "system", "japanese": "own-font"},
            "speak_voices": {"en": "Alex", "ta": {"engine": "new"}},
            "update_later": {"app": "2.0", "dictionaries": "7"},
            "devices": {"kobo-1": {"merge": false}, "kobo-9": 7},
            "library_3d": {"libraries": {"home": {"chosen": "hall"}, "work": 3}}}"#,
    )
    .unwrap();
    let mut settings = Settings::load(&paths);
    assert_eq!(settings.script_fonts.len(), 1);
    assert_eq!(settings.speak_voices.len(), 1);
    assert_eq!(settings.update_later.len(), 1);
    assert_eq!(settings.devices.len(), 1);
    assert_eq!(settings.library_3d.libraries.len(), 1);
    settings.script_fonts.clear();
    settings.speak_voices.clear();
    settings.update_later.clear();
    settings.devices.clear();
    settings.library_3d.libraries.clear();
    settings.save(&paths, &[]).unwrap();
    let saved: serde_json::Value =
        serde_json::from_slice(&fs::read(paths.settings_file()).unwrap()).unwrap();
    assert_eq!(
        saved["script_fonts"],
        serde_json::json!({"japanese": "own-font"})
    );
    assert_eq!(
        saved["speak_voices"],
        serde_json::json!({"ta": {"engine": "new"}})
    );
    assert_eq!(
        saved["update_later"],
        serde_json::json!({"dictionaries": "7"})
    );
    assert_eq!(saved["devices"], serde_json::json!({"kobo-9": 7}));
    assert_eq!(
        saved["library_3d"]["libraries"],
        serde_json::json!({"work": 3})
    );
    let again = Settings::load(&paths);
    assert!(again.script_fonts.is_empty());
    assert!(again.speak_voices.is_empty());
    assert!(again.update_later.is_empty());
    assert!(again.devices.is_empty());
    assert!(again.library_3d.libraries.is_empty());
}

/// A device that the user removed here goes whole, also with a key of a newer version in
/// its options, and also if it was the last device.
#[test]
fn a_removed_device_goes_with_its_keys_of_a_newer_version() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    fs::create_dir_all(paths.settings_file().parent().unwrap()).unwrap();
    fs::write(
        paths.settings_file(),
        r#"{"devices": {"kobo-1": {"merge": false, "colour": true},
                        "kobo-2": {"merge": true, "colour": false}}}"#,
    )
    .unwrap();
    let mut settings = Settings::load(&paths);
    settings.devices.remove("kobo-1");
    settings.save(&paths, &[]).unwrap();
    let saved: serde_json::Value =
        serde_json::from_slice(&fs::read(paths.settings_file()).unwrap()).unwrap();
    assert!(saved["devices"].get("kobo-1").is_none(), "{saved}");
    assert_eq!(saved["devices"]["kobo-2"]["colour"], false, "{saved}");

    let mut settings = Settings::load(&paths);
    settings.devices.remove("kobo-2");
    settings.save(&paths, &[]).unwrap();
    let saved: serde_json::Value =
        serde_json::from_slice(&fs::read(paths.settings_file()).unwrap()).unwrap();
    assert!(saved.get("devices").is_none(), "{saved}");
    assert!(Settings::load(&paths).devices.is_empty());
}

/// A map that this version reads as empty, which the file leaves out, keeps each entry that
/// this version did not read when the user adds the first entry here.
#[test]
fn a_first_entry_in_a_map_read_as_empty_keeps_the_entries_of_a_newer_version() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    fs::create_dir_all(paths.settings_file().parent().unwrap()).unwrap();
    fs::write(
        paths.settings_file(),
        r#"{"script_fonts": {"japanese": "own-font"},
            "speak_voices": {"ta": {"engine": "new"}},
            "update_later": {"dictionaries": "7"},
            "service_syncs": {"store": "soon"},
            "devices": {"kobo-9": 7, "kobo-8": [1]},
            "library_3d": {"libraries": {"work": 3}}}"#,
    )
    .unwrap();
    let mut settings = Settings::load(&paths);
    assert!(settings.script_fonts.is_empty());
    assert!(settings.speak_voices.is_empty());
    assert!(settings.update_later.is_empty());
    assert!(settings.service_syncs.is_empty());
    assert!(settings.devices.is_empty());
    assert!(settings.library_3d.libraries.is_empty());
    settings
        .script_fonts
        .insert("tamil".into(), ryn_api::ScriptFontUse::System);
    settings.speak_voices.insert("en".into(), "Alex".into());
    settings
        .update_later
        .insert(ryn_api::UpdateKind::App, "2.0".into());
    settings
        .service_syncs
        .insert("books".into(), ryn_api::Timestamp(5));
    let merge_off = ryn_api::DeviceOptions {
        merge: false,
        ..Default::default()
    };
    settings.devices.insert("kobo-1".into(), merge_off);
    // A device of the same key as an entry that this version did not read: the options
    // of the user replace that entry.
    settings.devices.insert("kobo-8".into(), merge_off);
    settings.library_3d.libraries.insert(
        "home".into(),
        ryn_api::Library3dState {
            chosen: Some("hall".into()),
            ..Default::default()
        },
    );
    settings.save(&paths, &[]).unwrap();
    let saved: serde_json::Value =
        serde_json::from_slice(&fs::read(paths.settings_file()).unwrap()).unwrap();
    assert_eq!(
        saved["script_fonts"],
        serde_json::json!({"japanese": "own-font", "tamil": "system"})
    );
    assert_eq!(
        saved["speak_voices"],
        serde_json::json!({"en": "Alex", "ta": {"engine": "new"}})
    );
    assert_eq!(
        saved["update_later"],
        serde_json::json!({"app": "2.0", "dictionaries": "7"})
    );
    assert_eq!(
        saved["service_syncs"],
        serde_json::json!({"books": 5, "store": "soon"})
    );
    let options = serde_json::to_value(merge_off).unwrap();
    assert_eq!(
        saved["devices"],
        serde_json::json!({"kobo-1": options, "kobo-8": options, "kobo-9": 7})
    );
    assert_eq!(
        saved["library_3d"]["libraries"],
        serde_json::json!({"home": {"chosen": "hall"}, "work": 3})
    );
    let again = Settings::load(&paths);
    assert_eq!(again.script_fonts.len(), 1);
    assert_eq!(again.devices.len(), 2);
    assert_eq!(again.library_3d.libraries.len(), 1);
}

/// A `settings.json` that does not parse goes aside under a name that no later save
/// writes over, and then the save writes the new file. The app never deletes or
/// overwrites the file that did not parse.
#[test]
fn a_settings_file_that_does_not_parse_goes_aside_before_a_save() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    fs::create_dir_all(&paths.app_support).unwrap();
    let damaged = b"{\"language\": \"de\", not json".to_vec();
    fs::write(paths.settings_file(), &damaged).unwrap();
    let asides = || -> Vec<PathBuf> {
        let mut found: Vec<PathBuf> = fs::read_dir(&paths.app_support)
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| {
                p.file_name()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("settings.json.damaged-")
            })
            .collect();
        found.sort();
        found
    };
    Settings::update(&paths, |s| {
        s.language = Some("fr".into());
        Ok(())
    })
    .unwrap();
    let aside = asides();
    assert_eq!(aside.len(), 1, "{aside:?}");
    assert_eq!(fs::read(&aside[0]).unwrap(), damaged);
    assert_eq!(Settings::load(&paths).language.as_deref(), Some("fr"));
    // The new file parses: a later save writes no file aside.
    Settings::update(&paths, |s| {
        s.language = Some("it".into());
        Ok(())
    })
    .unwrap();
    assert_eq!(asides(), aside);
    // A second file that does not parse goes aside too, and the first stays.
    fs::write(paths.settings_file(), b"[1, 2").unwrap();
    Settings::update(&paths, |s| {
        s.language = Some("es".into());
        Ok(())
    })
    .unwrap();
    let both = asides();
    assert_eq!(both.len(), 2, "{both:?}");
    assert_eq!(fs::read(&aside[0]).unwrap(), damaged);
}

#[test]
fn a_config_file_that_is_there_and_does_not_read_gives_its_error() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    let file = paths.config_file();
    assert_eq!(AppConfig::load(&paths), AppConfig::default());
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, r#"{"goodreads_key":"K","goodreads_secret":"S",}"#).unwrap();
    let damaged = AppConfig::load(&paths);
    assert_eq!(damaged.fault, Some(unreadable_file_error(&file)));
    assert_eq!(damaged.goodreads_key, None);
    // A folder in place of the file: the read fails.
    fs::remove_file(&file).unwrap();
    fs::create_dir(&file).unwrap();
    assert!(AppConfig::load(&paths).fault.is_some());
    fs::remove_dir(&file).unwrap();
    fs::write(&file, r#"{"goodreads_key":"K"}"#).unwrap();
    let config = AppConfig::load(&paths);
    assert_eq!(config.goodreads_key.as_deref(), Some("K"));
    assert_eq!(config.fault, None);
}
