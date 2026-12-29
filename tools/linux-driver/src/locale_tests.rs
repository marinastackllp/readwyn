use super::*;

fn region(text: &str) -> String {
    let locale = Locale::parse(text).unwrap();
    format!("{}_{}", locale.language, locale.region)
}

#[test]
fn each_language_of_the_app_gets_a_locale() {
    for (tag, posix) in [
        ("ta", "ta_IN"),
        ("de", "de_DE"),
        ("fr", "fr_FR"),
        ("es", "es_ES"),
        ("ja", "ja_JP"),
        ("nl", "nl_NL"),
        ("it", "it_IT"),
        ("ko", "ko_KR"),
        ("pl", "pl_PL"),
        ("zh-Hans", "zh_CN"),
        ("zh-Hant", "zh_TW"),
        ("pt-BR", "pt_BR"),
        ("en", "en_US"),
    ] {
        assert_eq!(region(tag), posix, "{tag}");
    }
}

#[test]
fn a_region_or_a_locale_of_the_system_is_kept() {
    assert_eq!(region("de-AT"), "de_AT");
    assert_eq!(region("pt-PT"), "pt_PT");
    assert_eq!(region("zh-TW"), "zh_TW");
    assert_eq!(region("zh-Hant-HK"), "zh_HK");
    assert_eq!(region("ta_LK.UTF-8"), "ta_LK");
    assert_eq!(region("sv_SE"), "sv_SE");
}

#[test]
fn a_language_without_a_known_region_or_a_bad_tag_fails() {
    assert!(Locale::parse("sv").is_err());
    assert!(Locale::parse("x").is_err());
    assert!(Locale::parse("").is_err());
    assert!(Locale::parse("zh-Latn").is_err());
}

#[test]
fn the_environment_names_the_locale() {
    let env = Locale::parse("ta").unwrap().env();
    assert_eq!(
        env,
        [
            ("LANGUAGE".to_owned(), "ta_IN:ta".to_owned()),
            ("LANG".to_owned(), "ta_IN.UTF-8".to_owned()),
            ("LC_ALL".to_owned(), "ta_IN.UTF-8".to_owned()),
            ("LC_MESSAGES".to_owned(), "ta_IN.UTF-8".to_owned()),
        ]
    );
}

#[test]
fn chinese_has_no_fallback_without_a_region() {
    let env = Locale::parse("zh-Hant").unwrap().env();
    assert_eq!(env[0].1, "zh_TW");
}

#[cfg(unix)]
#[test]
fn the_locale_is_made_only_if_the_system_does_not_list_it() {
    let script = generate_script(&Locale::parse("ta").unwrap());
    for (listed, made) in [
        ("C ta_IN.utf8", ""),
        ("C ta_IN ta_LK.utf8", "ta_IN.UTF-8\n"),
    ] {
        let stubs = format!(
            "locale() {{ printf '%s\\n' {listed}; }}\nlocale-gen() {{ echo \"$@\" >&2; }}\n"
        );
        let output = std::process::Command::new("bash")
            .args(["-c", &format!("{stubs}{script}")])
            .output()
            .unwrap();
        assert!(output.status.success(), "{listed}: {output:?}");
        assert_eq!(String::from_utf8_lossy(&output.stderr), made, "{listed}");
    }
}

#[test]
fn the_capture_binary_gets_the_folder_of_the_language_of_the_app() {
    for (tag, folder) in [
        ("ta", "ta"),
        ("de-AT", "de"),
        ("ja_JP.UTF-8", "ja"),
        ("zh-Hans", "zh-Hans"),
        ("zh_SG", "zh-Hans"),
        ("zh-Hant", "zh-Hant"),
        ("zh-HK", "zh-Hant"),
        ("pt-BR", "pt-BR"),
        ("pt-PT", "pt-BR"),
        ("en", "en"),
    ] {
        assert_eq!(Locale::parse(tag).unwrap().app_language(), folder, "{tag}");
    }
}
