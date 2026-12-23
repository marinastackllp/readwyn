//! The settings file: a value that this version does not know (written by a newer
//! version) loses only its own key.

#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{DeviceOptions, OnDeviceConnect, ReaderSettings, Script, ScriptFontUse};
use support::Env;

#[test]
fn an_unknown_value_in_the_settings_keeps_the_other_settings() {
    let env = Env::new();
    let file = env.paths.settings_file();
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    // The settings of a user, as a newer version of the app wrote them: one accent that
    // this version does not have ("rose"). Every other value is one that this version
    // writes itself.
    let stored = r#"{
  "device": {
    "skip_finished_when_reopened": true,
    "convert_to_kepub": false,
    "merge": false
  },
  "appearance": {
    "scheme": "dark",
    "accent": "rose"
  },
  "dictionary_order": [
    "Oxford Learner"
  ],
  "speak_voices": {
    "en": "natural-heart"
  },
  "year_review_closed": [
    2025
  ]
}"#;
    std::fs::write(&file, stored).unwrap();

    // The user changes one setting of the reader.
    env.core
        .set_reader_settings(ReaderSettings {
            always_one_page: true,
            ..ReaderSettings::default()
        })
        .unwrap();

    let after = std::fs::read_to_string(&file).unwrap();
    for kept in [
        "Oxford Learner",
        "natural-heart",
        "2025",
        "skip_finished_when_reopened\": true",
    ] {
        assert!(
            after.contains(kept),
            "`Settings::load` gives the defaults when one value does not read, \
             and `set_reader_settings` saved them over the file: `{kept}` is gone. \
             The file is now:\n{after}"
        );
    }
}

#[test]
fn a_setting_of_a_newer_version_survives_a_save() {
    let env = Env::new();
    let file = env.paths.settings_file();
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    // The settings of a user, as a newer Readwyn wrote them: the values of this version,
    // and one setting that this version does not have yet (here a yearly reading goal).
    let stored = r#"{
  "dictionary_order": [
    "Oxford Learner"
  ],
  "reading_goal": {
    "books": 24
  }
}"#;
    std::fs::write(&file, stored).unwrap();

    // The user opens this Readwyn and changes one setting of the reader.
    env.core
        .set_reader_settings(ReaderSettings {
            always_one_page: true,
            ..ReaderSettings::default()
        })
        .unwrap();

    let after = std::fs::read_to_string(&file).unwrap();
    assert!(
        after.contains("Oxford Learner"),
        "the test needs the known settings to stay; the file is now:\n{after}"
    );
    assert!(
        after.contains("reading_goal") && after.contains("24"),
        "the setting `reading_goal` that a newer Readwyn wrote is gone after one change of \
         a reader setting in this Readwyn: `Settings::from_text` drops a key that this version \
         does not know, and `Settings::save` writes the file without it. Back in the newer \
         Readwyn, the setting is at its default. The file is now:\n{after}"
    );
}

#[test]
fn a_reader_setting_of_a_newer_version_survives_a_change_of_another_reader_setting() {
    let env = Env::new();
    let file = env.paths.settings_file();
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    // A newer Readwyn wrote a reader setting that this version does not know, and a value
    // of a known reader setting that this version does not read.
    std::fs::write(
        &file,
        r#"{"reader": {"font_size": 21.0, "page_turn": "fold", "line_numbers": true}}"#,
    )
    .unwrap();

    let mut settings = env.core.reader_settings().unwrap();
    assert_eq!(
        settings.font_size,
        Some(21.0),
        "the other reader values load"
    );
    settings.always_one_page = true;
    env.core.set_reader_settings(settings).unwrap();

    let after: serde_json::Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    assert_eq!(after["reader"]["always_one_page"], true, "{after}");
    assert_eq!(after["reader"]["font_size"], 21.0, "{after}");
    assert_eq!(after["reader"]["line_numbers"], true, "{after}");
    assert_eq!(after["reader"]["page_turn"], "fold", "{after}");
}

#[test]
fn removing_the_last_script_font_keeps_the_choice_of_a_newer_version() {
    let env = Env::new();
    let file = env.paths.settings_file();
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    // The settings as a newer Readwyn wrote them: the font of Tamil is the font of the
    // system (a value that this version reads), and the font of Japanese has a choice
    // that only the newer version has ("own-font"; this version reads only "readwyn" and
    // "system").
    let stored = r#"{
  "reader": {
    "always_one_page": true
  },
  "script_fonts": {
    "tamil": "system",
    "japanese": "own-font"
  }
}"#;
    std::fs::write(&file, stored).unwrap();

    // In this (older) version, the user removes the Readwyn font of Tamil
    // (Settings › Language). That removes only the choice for Tamil.
    env.core.remove_script_font(Script::Tamil).unwrap();

    let after = std::fs::read_to_string(&file).unwrap();
    let saved: serde_json::Value = serde_json::from_str(&after).unwrap();
    assert!(
        saved["script_fonts"].get("tamil").is_none(),
        "the removed entry goes. The file is now:\n{after}"
    );
    assert_eq!(
        saved["script_fonts"]["japanese"], "own-font",
        "the map became empty here and the save left it out with the font choice for \
         Japanese of the newer version, which the user did not change here. The file is \
         now:\n{after}"
    );
    assert_eq!(saved["reader"]["always_one_page"], true, "{after}");
}

#[test]
fn choosing_the_first_script_font_keeps_the_choice_of_a_newer_version() {
    let env = Env::new();
    let file = env.paths.settings_file();
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    // The settings as a newer Readwyn wrote them: the font of Japanese has a choice that
    // only the newer version has ("own-font"; this version reads only "readwyn" and
    // "system"). This version reads the map `script_fonts` as empty.
    let stored = r#"{
  "reader": {
    "always_one_page": true
  },
  "script_fonts": {
    "japanese": "own-font"
  }
}"#;
    std::fs::write(&file, stored).unwrap();

    // In this (older) version, the user chooses the font of the system for Tamil
    // (Settings › Language). That adds only the choice for Tamil.
    env.core
        .set_script_font_use(Script::Tamil, ScriptFontUse::System)
        .unwrap();

    let after = std::fs::read_to_string(&file).unwrap();
    let saved: serde_json::Value = serde_json::from_str(&after).unwrap();
    assert_eq!(
        saved["script_fonts"]["tamil"], "system",
        "the choice of the user goes to the file. The file is now:\n{after}"
    );
    assert_eq!(
        saved["script_fonts"]["japanese"], "own-font",
        "this version read `script_fonts` as empty, and the save wrote the map of this \
         version whole: the font choice for Japanese of the newer version, which the user \
         did not change here, is gone. The file is now:\n{after}"
    );
    assert_eq!(saved["reader"]["always_one_page"], true, "{after}");
}

#[test]
fn the_options_of_an_e_reader_stay_when_the_settings_do_not_read_for_a_moment() {
    let env = Env::new();
    let key = "kobo:N418170123456";
    let own = DeviceOptions {
        skip_finished_when_reopened: true,
        convert_to_kepub: false,
        merge: false,
        ..DeviceOptions::default()
    };
    env.core.set_device_options_for(key, own).unwrap();
    env.core
        .set_on_device_connect(OnDeviceConnect::Stay)
        .unwrap();

    // A folder in the place of the file gives a read error on each system, also as root.
    let file = env.paths.settings_file();
    let aside = file.with_extension("aside");
    std::fs::rename(&file, &aside).unwrap();
    std::fs::create_dir(&file).unwrap();
    let shown = env.core.device_options_for(key);
    let on_connect = env.core.on_device_connect();
    std::fs::remove_dir(&file).unwrap();
    std::fs::rename(&aside, &file).unwrap();

    // The Sync screen sends the options that it shows back whole, with one change.
    if let Ok(shown) = &shown {
        let changed = DeviceOptions {
            convert_to_kepub: !shown.convert_to_kepub,
            ..*shown
        };
        env.core.set_device_options_for(key, changed).unwrap();
    }
    assert_eq!(env.core.device_options_for(key).unwrap(), own);
    assert!(shown.is_err(), "the app showed {shown:?}");
    assert!(on_connect.is_err(), "the app took {on_connect:?}");
}
