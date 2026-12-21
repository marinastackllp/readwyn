//! The Readwyn fonts of the scripts in a capture (`capture_parts/readwyn_fonts.rs`): the
//! folder of `RYN_SCRIPT_FONTS` gives the faces and the families of each script. The capture
//! binary has no test harness, so its module is tested here.

#[allow(dead_code)]
#[path = "capture_parts/readwyn_fonts.rs"]
mod readwyn_fonts;

use std::path::{Path, PathBuf};

use readwyn_fonts::{family_of, fonts_in, is_serif};
use ryn_api::Script;

fn asset(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("assets/fonts")
        .join(name)
}

/// A new folder of this test: `files` are (path in the folder, bytes).
fn folder(name: &str, files: &[(&str, Vec<u8>)]) -> PathBuf {
    let folder =
        std::env::temp_dir().join(format!("ryn-capture-fonts-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    for (path, bytes) in files {
        let path = folder.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }
    folder
}

fn read(path: PathBuf) -> Vec<u8> {
    std::fs::read(path).unwrap()
}

#[test]
fn a_face_gives_the_family_that_the_text_system_knows() {
    assert_eq!(
        family_of(&read(asset("Geist-Regular.ttf"))).unwrap(),
        "Geist"
    );
    assert_eq!(
        family_of(&read(asset("script-names/japanese.ttf"))).unwrap(),
        "Readwyn Names Japanese"
    );
    assert!(family_of(b"not a font").is_err());
}

/// The serif faces of a Readwyn font draw the serif text of the design (Literata): "Noto
/// Serif JP", not "Noto Sans JP".
#[test]
fn a_family_with_the_word_serif_is_a_serif_family() {
    assert!(is_serif("Noto Serif JP"));
    assert!(is_serif("Noto Serif Tamil"));
    assert!(!is_serif("Noto Sans JP"));
    assert!(!is_serif("Literata"));
    assert!(!is_serif("Serifa Sans"));
}

/// Each script with a face in its folder has a Readwyn font. A file that is not a font, a
/// file of another kind, and a folder of no script count for nothing.
#[test]
fn the_folder_gives_the_readwyn_font_of_each_script_with_a_face() {
    let names = read(asset("script-names/japanese.ttf"));
    let geist = read(asset("Geist-Regular.ttf"));
    let dir = folder(
        "some",
        &[
            ("japanese/b-names.ttf", names.clone()),
            ("japanese/a-geist.TTF", geist.clone()),
            ("japanese/c-names-again.otf", names),
            ("japanese/README.txt", b"notes".to_vec()),
            ("korean/broken.ttf", b"not a font".to_vec()),
            ("unknown/geist.ttf", geist),
        ],
    );
    let fonts = fonts_in(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(fonts.len(), 1, "{fonts:?}");
    let font = &fonts[0];
    assert_eq!(font.script, Script::Japanese);
    let files: Vec<_> = font
        .files
        .iter()
        .map(|f| f.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(files, ["a-geist.TTF", "b-names.ttf", "c-names-again.otf"]);
    assert_eq!(font.families, ["Geist", "Readwyn Names Japanese"]);
    assert!(font.serif_families.is_empty());
}

/// Without the folder, or with empty folders, the capture has no Readwyn font: every
/// capture stays as it was.
#[test]
fn a_folder_without_faces_gives_no_readwyn_font() {
    let dir = folder("none", &[("japanese/README.txt", b"notes".to_vec())]);
    std::fs::create_dir_all(dir.join("tamil")).unwrap();
    let fonts = fonts_in(&dir);
    let gone = fonts_in(&dir.join("gone"));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(fonts.is_empty());
    assert!(gone.is_empty());
}
