use super::*;
use crate::config::Settings;

/// `settings.json` of a build of 2026-12-12.
const EARLY: &str = r#"{
  "device": {"convert_to_kepub": true, "kindle_content_type": "PDOC"},
  "devices": {"kindle:1": {"kindle_content_type": "PDOC"}},
  "reader": {"font": "Georgia", "font_size": 17.0, "margins": "Wide", "line_spacing": "Loose",
    "letter_spacing": "Wider", "word_spacing": "Wide", "style": "Easy", "view": "Scroll",
    "page_turn": "Curl", "page_theme": "HighContrast", "always_one_page": true},
  "appearance": {"scheme": "light", "accent": "cobalt", "accessibility": {"larger_text": true}},
  "speak_voices": {"en": "natural-heart"},
  "a_key_of_a_newer_build": "Kept"
}"#;

fn paths(settings: &str) -> (tempfile::TempDir, Paths) {
    let home = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(home.path());
    fs::create_dir_all(&paths.app_support).unwrap();
    fs::write(paths.settings_file(), settings).unwrap();
    (home, paths)
}

#[test]
fn the_early_settings_read_after_the_upgrade() {
    let (_home, paths) = paths(EARLY);
    upgrade(&paths).unwrap();
    let settings = Settings::load(&paths);
    let reader = serde_json::to_value(settings.reader).unwrap();
    for (key, value) in [
        ("font", "georgia"),
        ("margins", "wide"),
        ("line_spacing", "loose"),
        ("letter_spacing", "wider"),
        ("word_spacing", "wide"),
        ("style", "easy"),
        ("view", "scroll"),
        ("page_turn", "curl"),
        ("page_theme", "high-contrast"),
    ] {
        assert_eq!(reader[key], value, "{key}");
    }
    assert!(settings.reader.always_one_page);
    let pdoc = ryn_api::KindleContentType::Pdoc;
    assert_eq!(settings.device.kindle_content_type, pdoc);
    assert_eq!(settings.devices["kindle:1"].kindle_content_type, pdoc);
    assert!(settings.appearance().accessibility.larger_text.is_on());
    let file = fs::read_to_string(paths.settings_file()).unwrap();
    assert!(file.contains("a_key_of_a_newer_build") && file.contains("Kept"));
    let copy = paths.upgrade_backups_folder().join("settings.json");
    assert_eq!(fs::read_to_string(copy).unwrap(), EARLY);
}

#[test]
fn an_added_font_keeps_its_number() {
    let (_home, paths) = paths(r#"{"reader": {"font": {"Added": 7}}}"#);
    upgrade(&paths).unwrap();
    assert_eq!(
        Settings::load(&paths).reader.font,
        ryn_api::ReaderFont::Added(7)
    );
}

#[test]
fn settings_of_today_and_a_file_that_does_not_parse_stay() {
    let today = r#"{"reader": {"font": "georgia", "page_theme": "high-contrast"}}"#;
    for text in [today, "{ not json"] {
        let (_home, paths) = paths(text);
        upgrade(&paths).unwrap();
        assert_eq!(fs::read_to_string(paths.settings_file()).unwrap(), text);
        assert!(!paths.upgrade_backups_folder().exists());
    }
}
