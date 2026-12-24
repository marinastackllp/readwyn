use super::*;

fn error_of(words: &[&str]) -> String {
    let out = tempfile::tempdir().unwrap();
    let mut args = vec!["--out".to_owned(), out.path().display().to_string()];
    args.extend(words.iter().map(|w| w.to_string()));
    let error = run(args)
        .expect_err(&format!("{words:?} passed"))
        .to_string();
    assert_eq!(std::fs::read_dir(out.path()).unwrap().count(), 0);
    error
}

#[test]
fn an_argument_that_is_not_a_family_is_an_error_that_names_it() {
    for (words, wrong) in [
        (&["no-such-source", "geist"][..], "geist"),
        (&["no-such-source", "Geist", "Atkinson"], "Atkinson"),
        (&["no-such-source", "--derived"], "--derived"),
        (&["compare", "old-fonts", "new-fonts"], "old-fonts"),
        (&["scripts", "names", "fonts"], "names"),
    ] {
        let error = error_of(words);
        assert!(
            error.contains(&format!("{wrong} is not a family")),
            "{words:?}: {error}"
        );
    }
}

#[test]
fn a_family_that_is_made_from_another_face_names_its_flag() {
    for (family, flag) in [
        ("Geist Title", "--derived"),
        ("Geist Display", "--derived"),
        ("Geist Oblique", "--obliques"),
    ] {
        let error = error_of(&["no-such-source", family]);
        assert!(
            error.contains(family) && error.contains(flag),
            "{family}: {error}"
        );
    }
}

#[test]
fn each_family_of_the_sources_is_accepted() {
    for source in SOURCES {
        let error = error_of(&["no-such-source", source.0]);
        assert!(error.contains("cannot read"), "{}: {error}", source.0);
    }
}
