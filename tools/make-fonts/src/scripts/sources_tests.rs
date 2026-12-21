use super::*;

#[test]
fn each_script_has_a_ui_face_and_a_serif_face() {
    for script in Script::ALL {
        assert!(!of(script, false).expect("UI face").serif);
        assert!(of(script, true).expect("serif face").serif);
    }
    assert_eq!(SOURCES.len(), 2 * Script::ALL.len());
}

#[test]
fn a_source_is_named_by_the_last_part_of_its_path() {
    let jp = of(Script::Japanese, false).expect("Noto Sans JP");
    assert_eq!(jp.file_name(), "NotoSansJP[wght].ttf");
    assert_eq!(jp.folder(), "notosansjp");
    assert_eq!(jp.family, "Noto Sans JP");
}

#[test]
fn each_source_has_one_licence_file() {
    for source in SOURCES {
        let files = LICENCES
            .iter()
            .filter(|(_, folders)| folders.contains(&source.folder()))
            .count();
        assert_eq!(files, 1, "{}", source.path);
    }
}

#[test]
fn each_pin_is_a_sha256() {
    for source in SOURCES {
        assert_eq!(source.sha256.len(), 64, "{}", source.path);
        assert!(source.sha256.chars().all(|c| c.is_ascii_hexdigit()));
    }
}
