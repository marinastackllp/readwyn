use super::*;

#[test]
fn a_sentence_splits_into_clauses_with_their_marks() {
    assert_eq!(
        clauses("Hello, world. How are you? Fine; thanks!"),
        [
            ("Hello", Some(',')),
            ("world", Some('.')),
            ("How are you", Some('?')),
            ("Fine", Some(';')),
            ("thanks", Some('!')),
        ]
    );
    assert_eq!(
        clauses("No mark at the end"),
        [("No mark at the end", None)]
    );
    assert_eq!(
        clauses("Wait… then go."),
        [("Wait", Some('…')), ("then go", Some('.'))]
    );
}

#[test]
fn a_mark_before_a_closing_quote_ends_its_clause() {
    assert_eq!(
        clauses(
            "\"Ты правда думаешь, что он вернётся сегодня вечером?\" спросил Фома, складывая письмо пополам."
        ),
        [
            ("\"Ты правда думаешь", Some(',')),
            ("что он вернётся сегодня вечером", Some('?')),
            ("спросил Фома", Some(',')),
            ("складывая письмо пополам", Some('.')),
        ]
    );
    assert_eq!(
        clauses("«Да?» — спросил он. \"Go,\" she said, \"now!\")"),
        [
            ("«Да", Some('?')),
            ("— спросил он", Some('.')),
            ("\"Go", Some(',')),
            ("she said", Some(',')),
            ("\"now", Some('!')),
        ]
    );
    assert_eq!(
        clauses("It was rock.'n'roll, then."),
        [("It was rock.'n'roll", Some(',')), ("then", Some('.'))]
    );
}

#[test]
fn a_mark_inside_a_number_or_a_word_does_not_split() {
    assert_eq!(
        clauses("It cost 3.50 or 1,000 in the U.S. then."),
        [("It cost 3.50 or 1,000 in the U.S. then", Some('.'))]
    );
}

#[test]
fn the_language_switches_of_espeak_go_away() {
    assert_eq!(clean("(en)wˈɜːld(fr) ɛ bjɛ̃"), "wˈɜːld ɛ bjɛ̃");
    assert_eq!(clean("  hˈaʊ ɑːɹ juː "), "hˈaʊ ɑːɹ juː");
}

#[test]
fn each_language_of_kokoro_has_an_espeak_ng_voice_with_its_data() {
    let mut languages = Vec::new();
    for pack in crate::catalog::packs() {
        if pack.engine != crate::catalog::Engine::Kokoro {
            continue;
        }
        for language in pack.languages.iter().filter(|l| **l != "en") {
            let voice = kokoro_voice(language).expect(language);
            let dictionary = format!("espeak-ng-data/{language}_dict");
            assert_eq!(voice.split('-').next(), Some(*language));
            assert!(
                pack.all_files().iter().any(|f| f.name == dictionary),
                "{dictionary}"
            );
            languages.push(*language);
        }
    }
    assert_eq!(languages, ["es", "fr", "pt", "it"]);
    assert_eq!(kokoro_voice("de-DE"), None);
}

#[test]
fn espeak_ng_writes_ipa_with_the_marks_of_the_text() {
    let Some(espeak) = Espeak::new("fr-fr", None) else {
        ryn_test_rules::skip("espeak-ng is not found: the test does not run");
        return;
    };
    let ipa = espeak.phonemes("Bonjour, le monde.").expect("phonemes");
    assert!(ipa.starts_with("bɔ̃ʒˈuʁ, "), "{ipa}");
    assert!(ipa.ends_with('.'), "{ipa}");
    assert!(!ipa.contains('\n'), "{ipa}");
}

#[test]
fn a_full_width_mark_ends_a_clause_without_a_space() {
    assert_eq!(
        clauses("你好，世界。再见！"),
        [
            ("你好", Some('，')),
            ("世界", Some('。')),
            ("再见", Some('！'))
        ]
    );
}

/// The `VERSION` of `tools/espeak-build`.
const SHIPPED: &str = "1.52.0";

fn is_shipped(line: &str) -> bool {
    line.split_whitespace().any(|word| word == SHIPPED)
}

/// espeak-ng 1.51, the package of Ubuntu 24.04, writes other pinyin ("Øe1_" for "你好").
fn shipped_pinyin() -> Option<Espeak> {
    let Some(espeak) = Espeak::pinyin("cmn", None) else {
        ryn_test_rules::skip("espeak-ng is not found: the test does not run");
        return None;
    };
    let out = Command::new(&espeak.program)
        .arg("--version")
        .output()
        .expect("espeak-ng --version");
    let line = String::from_utf8_lossy(&out.stdout);
    if !is_shipped(&line) {
        ryn_test_rules::skip(&format!(
            "espeak-ng is not the version {SHIPPED} ({}): the test does not run",
            line.trim()
        ));
        return None;
    }
    Some(espeak)
}

#[test]
fn espeak_ng_writes_pinyin_for_a_voice_that_learned_it() {
    let Some(espeak) = shipped_pinyin() else {
        return;
    };
    let symbols = espeak.phonemes("你好，世界。").expect("phonemes");
    assert_eq!(symbols, "ni2_hao3_，_shi4_jie4_。_");
}

#[test]
fn a_chinese_word_keeps_the_syllables_that_espeak_ng_does_not_know() {
    let Some(espeak) = shipped_pinyin() else {
        return;
    };
    for (word, symbols) in [
        ("兄弟", "xiong1_di4_"),
        ("弟兄", "di4_xiong1_"),
        ("英雄", "ying1_xiong2_"),
        ("贫穷", "pin2_qiong2_"),
        ("窘迫", "jiong3_po4_"),
        ("这儿", "zhe4_Øer2_"),
        ("花儿", "hua1_Øer2_"),
        ("嬰兒", "ying1_Øer2_"),
        ("他儿子", "ta1_Øer2_zi5_"),
        ("“兄弟", "xiong1_di4_"),
        ("看《熊猫》", "kan4_xiong2_mao1_"),
        ("有点儿冷。", "you2_dian3_Øer2_leng3_。_"),
    ] {
        assert_eq!(espeak.phonemes(word).expect("phonemes"), symbols, "{word}");
    }
}

#[cfg(unix)]
#[test]
fn the_english_codes_in_chinese_text_give_no_syllable() {
    let dir = tempfile::tempdir().expect("dir");
    let program = dir.path().join("espeak-ng");
    ryn_test_rules::script::write(
        &program,
        "#!/bin/sh\n\
         cat >/dev/null\n\
         echo \"th'A55_| s.w'o55_| (en)h@22loU11(cmn)_| ni35X'Au214_|\"\n",
    );
    let espeak = Espeak {
        program,
        data: None,
        voice: "cmn".to_owned(),
        pinyin: true,
    };
    assert_eq!(
        espeak.phonemes("他说hello你好").expect("phonemes"),
        "ta1_shuo1_ni2_hao3_"
    );
}

#[test]
fn a_time_in_chinese_text_reaches_espeak_ng_with_dian() {
    let phonemizer = crate::phonemes::Phonemizer::Espeak(Espeak {
        program: PathBuf::from(PROGRAM),
        data: None,
        voice: "cmn".to_owned(),
        pinyin: true,
    });
    assert_eq!(phonemizer.input("火车在3:15离开"), "火车在3点15离开");
    assert_eq!(phonemizer.input("比例为1:200"), "比例为1:二百");
    assert_eq!(phonemizer.input("比分是98:95"), "比分是98 95");
}

#[test]
fn the_data_of_a_pack_wins_over_the_data_of_the_program() {
    let dir = tempfile::tempdir().expect("dir");
    std::fs::create_dir(dir.path().join("espeak-ng-data")).expect("data");
    let Some(espeak) = Espeak::new("cs", Some(dir.path())) else {
        ryn_test_rules::skip("espeak-ng is not found: the test does not run");
        return;
    };
    assert_eq!(espeak.data(), Some(dir.path()));
    let empty = tempfile::tempdir().expect("dir");
    let espeak = Espeak::new("cs", Some(empty.path())).expect("espeak-ng is found above");
    assert_ne!(espeak.data(), Some(empty.path()));
}

#[cfg(unix)]
#[test]
fn a_clause_larger_than_the_pipe_buffer_completes() {
    let dir = tempfile::tempdir().expect("dir");
    let program = dir.path().join("espeak-ng");
    ryn_test_rules::script::write(&program, "#!/bin/sh\nexec cat\n");
    let espeak = Espeak {
        program,
        data: None,
        voice: "en".to_owned(),
        pinyin: false,
    };
    let clause = "word ".repeat(60_000);
    assert_eq!(clause.len(), 300_000);
    let ipa = espeak.run(&clause).expect("phonemes");
    assert_eq!(ipa, clause.trim_end());
}

#[test]
fn espeak_ng_reads_the_text_after_double_brackets_as_words() {
    let Some(espeak) = Espeak::new("en-us", None) else {
        ryn_test_rules::skip("espeak-ng is not found: the test does not run");
        return;
    };
    let ipa = |text: &str| espeak.phonemes(text).expect("phonemes");
    for (marked, plain) in [
        (
            "[[Then each of them went home.",
            "Then each of them went home.",
        ),
        (
            "[[[Then each of them went home.]]]",
            "Then each of them went home.",
        ),
        (
            "Then each [[of them]] went home.",
            "Then each [of them] went home.",
        ),
    ] {
        assert_eq!(ipa(marked), ipa(plain), "{marked}");
    }
}

#[cfg(unix)]
#[test]
fn a_link_to_the_command_line_finds_the_espeak_ng_of_the_app() {
    let dir = tempfile::tempdir().expect("dir");
    let contents = dir.path().join("Readwyn.app/Contents");
    let bin = dir.path().join("bin");
    for folder in [&contents.join("MacOS"), &contents.join("Helpers"), &bin] {
        std::fs::create_dir_all(folder).expect("folder");
    }
    let app = contents.join("MacOS/readwyn");
    let command = contents.join("Helpers/readwyn-cli");
    let espeak = contents.join("Helpers/espeak-ng");
    std::fs::write(&app, "").expect("app");
    std::fs::write(&espeak, "").expect("espeak-ng");
    std::os::unix::fs::symlink("../MacOS/readwyn", &command).expect("link");
    let link = bin.join("readwyn-cli");
    std::os::unix::fs::symlink(&command, &link).expect("link");

    let espeak = espeak.canonicalize().expect("espeak-ng");
    for program in [&app, &command, &link] {
        let found = helper_of(program).and_then(|p| p.canonicalize().ok());
        assert_eq!(found.as_ref(), Some(&espeak), "{}", program.display());
    }
}

/// The script loses letters of its arguments, as espeak-ng.exe does on Windows.
#[cfg(unix)]
#[test]
fn a_voice_in_a_folder_with_any_name_speaks() {
    let dir = tempfile::tempdir().expect("dir");
    let program = dir.path().join("espeak-ng");
    ryn_test_rules::script::write(
        &program,
        "#!/bin/sh\n\
         for word in \"$@\"; do\n\
         case $word in --path=*) data=${word#--path=};; esac\n\
         done\n\
         data=$(printf %s \"$data\" | LC_ALL=C tr -c ' -~' '?')\n\
         exec cat \"$data/espeak-ng-data/ipa\"\n",
    );
    let pack = dir.path().join("Иван王");
    std::fs::create_dir_all(pack.join("espeak-ng-data")).expect("data");
    std::fs::write(pack.join("espeak-ng-data/ipa"), "həlˈoʊ").expect("ipa");
    let espeak = Espeak {
        program,
        data: Some(pack),
        voice: "en-us".to_owned(),
        pinyin: false,
    };
    assert_eq!(espeak.phonemes("Hello.").expect("phonemes"), "həlˈoʊ.");
}
