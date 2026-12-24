use super::*;

#[test]
fn the_default_screens_are_those_of_macos_and_the_look_up_of_windows() {
    let script = "x\n    screens=\"${SCREENS:-library book reader}\"\n    y\n";
    let screens = default_screens(script).unwrap();
    assert_eq!(&screens[..3], ["library", "book", "reader"]);
    assert!(screens.contains(&"lookup-no-dictionary".to_owned()));
    assert!(!screens.iter().any(|s| s.starts_with("update-")));
}

#[test]
fn the_default_screens_leave_out_the_screens_with_the_materials_of_macos() {
    let script =
        "x\n    screens=\"${SCREENS:-library library-3d-walk library-3d-book sync}\"\n    y\n";
    let screens = default_screens(script).unwrap();
    assert_eq!(&screens[..2], ["library", "sync"]);
    assert!(!screens.iter().any(|s| s.starts_with("library-3d")));
}

#[test]
fn a_script_without_the_default_list_is_an_error() {
    assert!(default_screens("x\ny\n").is_err());
}

#[test]
fn the_pairs_go_in_batches_of_the_line_limit() {
    let themes = vec!["light".to_owned(), "dark".to_owned()];
    let screens: Vec<String> = (0..30).map(|i| format!("s{i}")).collect();
    let runs = batches(&themes, &screens);
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[0].len(), BATCH);
    assert_eq!(runs[0][0], "light:s0");
    assert_eq!(runs[1].last().map(String::as_str), Some("dark:s29"));
}

#[test]
fn the_default_list_of_readwyn_vm_is_found() {
    let Some(root) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    let script = std::fs::read_to_string(root.join("tools/readwyn-vm")).unwrap();
    assert!(default_screens(&script).unwrap().len() > 100);
}

#[test]
fn the_session_command_sets_the_folders_of_the_samples() {
    assert_eq!(env_prefix(&[]), "");
    assert_eq!(
        env_prefix(&[
            ("RYN_COMIC_PAGES", r"C:\work\comic-pages"),
            ("RYN_LANGUAGE", "ta"),
        ]),
        r#"set "RYN_COMIC_PAGES=C:\work\comic-pages" & set "RYN_LANGUAGE=ta" & "#
    );
}

#[test]
fn no_sample_folder_holds_covers() {
    assert!(
        SAMPLES
            .iter()
            .all(|(variable, ..)| !variable.contains("COVER"))
    );
}

#[test]
fn the_language_of_the_captures_comes_before_the_folder() {
    let args = |words: &[&str]| words.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        arguments(&args(&["--language", "ta", "out"])).unwrap(),
        Arguments {
            language: Some("ta".into()),
            out: "out".into()
        }
    );
    assert_eq!(
        arguments(&args(&["--language=zh-Hant"])).unwrap(),
        Arguments {
            language: Some("zh-Hant".into()),
            out: DEFAULT_OUT.into()
        }
    );
    assert_eq!(
        arguments(&args(&["out"])).unwrap(),
        Arguments {
            language: None,
            out: "out".into()
        }
    );
    assert!(arguments(&args(&["--language"])).is_err());
}

#[test]
fn a_capture_refuses_each_word_that_it_does_not_use() {
    let args = |words: &[&str]| words.iter().map(|w| (*w).to_owned()).collect::<Vec<_>>();
    for wrong in [
        &["out", "--language", "ta"][..],
        &["out", "--language=ta"],
        &["out", "other"],
        &["--lang=ta"],
    ] {
        assert!(arguments(&args(wrong)).is_err(), "{wrong:?}");
    }
}

#[test]
fn the_language_goes_to_the_capture_binary() {
    assert_eq!(
        env_prefix(&[(LANGUAGE_VARIABLE, "ta")]),
        r#"set "RYN_LANGUAGE=ta" & "#
    );
}

#[test]
fn a_run_empties_the_folder_of_the_captures_first() {
    let script = start_script();
    let remove = script.find(&format!("Remove-Item -Recurse -Force {}", ps::quote(OUT)));
    let make = script.find(&format!(
        "New-Item -ItemType Directory -Force {}",
        ps::quote(OUT)
    ));
    assert!(matches!((remove, make), (Some(r), Some(m)) if r < m));
}

#[test]
fn a_run_stops_the_captures_of_an_earlier_run_first() {
    let script = start_script();
    let stop = |name: &str| {
        script.find(&format!(
            "Get-Process -Name {name} -ErrorAction SilentlyContinue | Stop-Process -Force"
        ))
    };
    let remove = script.find("Remove-Item").unwrap();
    for name in ["ryn-win-session", "capture-*"] {
        assert!(
            matches!(stop(name), Some(s) if s < remove),
            "{name}: {script}"
        );
    }
}
