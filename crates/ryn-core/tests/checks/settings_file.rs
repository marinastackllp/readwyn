use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{DeviceOptions, OnDeviceConnect, Script, ScriptFontUse};

#[test]
fn a_change_of_a_reader_setting_keeps_what_a_newer_version_stored() {
    let env = Env::new();
    let file = env.paths.settings_file();
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let stored = serde_json::json!({
        "reader": {"font_size": 21.0, "page_turn": "fold", "line_numbers": true},
        "appearance": {"scheme": "dark", "accent": "rose"},
        "device": {"skip_finished_when_reopened": true, "convert_to_kepub": false, "merge": false},
        "dictionary_order": ["Oxford Learner"],
        "speak_voices": {"en": "natural-heart"},
        "year_review_closed": [2025],
        "reading_goal": {"books": 24},
    });
    std::fs::write(&file, stored.to_string()).unwrap();

    let mut settings = env.core.reader_settings().unwrap();
    assert_eq!(settings.font_size, Some(21.0), "a value of the reader");
    settings.always_one_page = true;
    env.core.set_reader_settings(settings).unwrap();

    let after: serde_json::Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    assert_eq!(after["reader"]["always_one_page"], true, "{after}");
    for (what, place) in [
        ("a value of the reader", "/reader/font_size"),
        ("an unknown value of the reader", "/reader/page_turn"),
        ("an unknown setting of the reader", "/reader/line_numbers"),
        ("an unknown value", "/appearance/accent"),
        ("a value beside an unknown value", "/appearance/scheme"),
        ("a group", "/device/skip_finished_when_reopened"),
        ("a list", "/dictionary_order"),
        ("a map", "/speak_voices"),
        ("the closed reviews", "/year_review_closed"),
        ("an unknown setting", "/reading_goal"),
    ] {
        assert_eq!(
            after.pointer(place),
            stored.pointer(place),
            "{what}, {place}: {after}"
        );
    }
}

#[test]
fn removing_the_last_script_font_keeps_the_choice_of_a_newer_version() {
    let env = Env::new();
    let file = env.paths.settings_file();
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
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
    let stored = r#"{
  "reader": {
    "always_one_page": true
  },
  "script_fonts": {
    "japanese": "own-font"
  }
}"#;
    std::fs::write(&file, stored).unwrap();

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

    let file = env.paths.settings_file();
    let aside = file.with_extension("aside");
    std::fs::rename(&file, &aside).unwrap();
    std::fs::create_dir(&file).unwrap();
    let shown = env.core.device_options_for(key);
    let on_connect = env.core.on_device_connect();
    std::fs::remove_dir(&file).unwrap();
    std::fs::rename(&aside, &file).unwrap();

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
