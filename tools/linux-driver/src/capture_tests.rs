use std::cell::{Cell, RefCell};
use std::collections::HashSet;

use super::*;

#[test]
fn the_default_screens_are_those_of_macos_and_those_of_linux() {
    let script = "x\n    screens=\"${SCREENS:-library book reader}\"\n    y\n";
    let screens = default_screens(script).unwrap_or_default();
    assert_eq!(&screens[..3], ["library", "book", "reader"]);
    assert!(screens.contains(&"lookup-no-dictionary".to_owned()));
    assert!(screens.contains(&"update-server".to_owned()));
    assert_eq!(screens.len(), 3 + LINUX_SCREENS.len());
}

#[test]
fn the_default_screens_leave_out_the_screens_of_macos_only() {
    let script = "x\n    screens=\"${SCREENS:-library library-3d-walk sync-access library-3d-book sync}\"\n    y\n";
    let screens = default_screens(script).unwrap_or_default();
    assert_eq!(&screens[..2], ["library", "sync"]);
    for screen in ["sync-access", "library-3d-walk", "library-3d-book"] {
        assert!(!screens.contains(&screen.to_owned()), "{screen}");
    }
}

#[test]
fn the_default_list_of_readwyn_vm_is_found() {
    let Some(root) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    let script = std::fs::read_to_string(root.join("tools/readwyn-vm")).unwrap();
    assert!(default_screens(&script).unwrap_or_default().len() > 100);
}

#[test]
fn a_script_without_the_default_list_is_an_error() {
    assert!(default_screens("x\n    screens=\"$SCREENS\"\n").is_err());
    assert!(default_screens("").is_err());
}

#[test]
fn a_capture_of_nothing_is_an_error() {
    let themes = vec!["light".to_owned(), "dark".to_owned()];
    let screens = vec!["library".to_owned(), "reader".to_owned(), "book".to_owned()];
    assert_eq!(asked(&themes, &screens), Ok(6));
    assert!(asked(&[], &screens).is_err());
    assert!(asked(&themes, &[]).is_err());
}

#[test]
fn only_the_pairs_without_a_capture_are_pending() {
    let themes = vec!["light".to_owned(), "dark".to_owned()];
    let screens = vec!["library".to_owned(), "reader".to_owned()];
    let pairs = pending(&themes, &screens, |stem| stem == "light-reader");
    assert_eq!(pairs, ["light:library", "dark:library", "dark:reader"]);
}

#[test]
fn a_screen_name_with_a_colon_keeps_it_in_the_file_stem() {
    let themes = vec!["light".to_owned()];
    let screens = vec!["a:b".to_owned()];
    let pairs = pending(&themes, &screens, |stem| stem == "light-a:b");
    assert!(pairs.is_empty());
}

#[test]
fn a_capture_goes_on_until_no_screen_of_the_default_list_is_pending() {
    let Some(root) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    let script = std::fs::read_to_string(root.join("tools/readwyn-vm")).unwrap();
    let screens = default_screens(&script).unwrap();
    let themes = vec!["light".to_owned(), "dark".to_owned()];
    let done = RefCell::new(HashSet::new());
    let left = in_attempts(
        || pending(&themes, &screens, |stem| done.borrow().contains(stem)),
        |_, pairs| {
            let session = pairs.iter().take(40).map(|pair| pair.replacen(':', "-", 1));
            done.borrow_mut().extend(session);
            Ok(Some(2))
        },
    );
    assert_eq!(left.map(|pairs| pairs.len()), Ok(0));
}

#[test]
fn a_capture_stops_after_five_attempts_in_a_row_without_a_new_screen() {
    let mut runs = Vec::new();
    let done = Cell::new(0);
    let left = in_attempts(
        || (done.get()..3).map(|n| n.to_string()).collect(),
        |attempt, _| {
            runs.push(attempt);
            if attempt == 2 {
                done.set(1);
            }
            Ok(Some(1))
        },
    );
    assert_eq!(left, Ok(vec!["1".to_owned(), "2".to_owned()]));
    assert_eq!(runs, (0..8).collect::<Vec<_>>());
}

#[test]
fn the_status_of_an_unknown_screen_stops_the_attempts() {
    assert!(stops_the_attempts(Some(3)));
    for code in [Some(0), Some(1), Some(2), None] {
        assert!(!stops_the_attempts(code), "{code:?}");
    }
}

fn script_fonts_folder(name: &str, files: &[&str]) -> PathBuf {
    let folder = std::env::temp_dir().join(format!(
        "ryn-linux-box-script-fonts-{name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&folder);
    for file in files {
        let path = folder.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"font").unwrap();
    }
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

#[test]
fn the_scripts_of_the_readwyn_fonts_are_the_folders_with_a_font_file() {
    let folder = script_fonts_folder(
        "some",
        &[
            "japanese/NotoSansJP-Regular.ttf",
            "japanese/NotoSerifJP-Regular.TTF",
            "korean/README.txt",
            "tamil/NotoSansTamil-Regular.otf",
            "unknown/Font.ttf",
        ],
    );
    let scripts = script_fonts_in(&folder);
    let _ = std::fs::remove_dir_all(&folder);
    assert_eq!(scripts.unwrap(), ["tamil", "japanese"]);
}

#[test]
fn a_folder_of_readwyn_fonts_without_a_font_of_a_script_is_an_error() {
    let folder = script_fonts_folder("none", &["NotoSansJP-Regular.ttf", "japanese/notes.txt"]);
    let scripts = script_fonts_in(&folder);
    let missing = script_fonts_in(&folder.join("gone"));
    let _ = std::fs::remove_dir_all(&folder);
    assert!(scripts.unwrap_err().contains("no font file"));
    assert!(missing.is_err());
}
