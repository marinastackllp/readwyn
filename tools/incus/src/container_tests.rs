use super::*;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn a_nextest_run_takes_the_profile_of_the_container_unless_it_names_one() {
    assert_eq!(
        cargo_words(&args(&["nextest", "run", "-p", "ryn-view"])),
        [
            "env",
            "RYN_REQUIRE_ALL=1",
            "READWYN_ESPEAK=/work/readwyn/.tools/espeak/out/container/espeak-ng",
            "READWYN_ESPEAK_DATA=/work/readwyn/.tools/espeak/out",
            "cargo",
            "nextest",
            "run",
            "--no-tests=fail",
            "--profile",
            "container",
            "-p",
            "ryn-view"
        ]
    );
    assert_eq!(
        cargo_words(&args(&["--config", "env.A=\"1\"", "nextest", "run"])),
        [
            "env",
            "RYN_REQUIRE_ALL=1",
            "READWYN_ESPEAK=/work/readwyn/.tools/espeak/out/container/espeak-ng",
            "READWYN_ESPEAK_DATA=/work/readwyn/.tools/espeak/out",
            "cargo",
            "--config",
            "env.A=\"1\"",
            "nextest",
            "run",
            "--no-tests=fail",
            "--profile",
            "container"
        ]
    );
    for named in [
        &["nextest", "run", "--profile", "default"][..],
        &["nextest", "run", "--profile=default"][..],
    ] {
        let words = cargo_words(&args(named));
        assert!(!words.contains(&"container".to_owned()), "{words:?}");
        assert_eq!(words.iter().filter(|w| w.contains("--profile")).count(), 1);
    }
}

#[test]
fn a_run_of_tests_requires_every_test() {
    assert_eq!(
        cargo_words(&args(&["test", "-p", "ryn-core"])),
        [
            "env",
            "RYN_REQUIRE_ALL=1",
            "READWYN_ESPEAK=/work/readwyn/.tools/espeak/out/container/espeak-ng",
            "READWYN_ESPEAK_DATA=/work/readwyn/.tools/espeak/out",
            "cargo",
            "test",
            "-p",
            "ryn-core"
        ]
    );
    assert_eq!(
        cargo_words(&args(&["+nightly", "--config", "env.A=\"1\"", "test"])),
        [
            "env",
            "RYN_REQUIRE_ALL=1",
            "READWYN_ESPEAK=/work/readwyn/.tools/espeak/out/container/espeak-ng",
            "READWYN_ESPEAK_DATA=/work/readwyn/.tools/espeak/out",
            "cargo",
            "+nightly",
            "--config",
            "env.A=\"1\"",
            "test"
        ]
    );
    let words = cargo_words(&args(&["nextest", "run", "--profile", "default"]));
    assert_eq!(&words[..2], ["env", "RYN_REQUIRE_ALL=1"]);
    assert_eq!(words[4], "cargo");
}

#[test]
fn a_nextest_run_that_runs_no_test_fails() {
    assert!(
        cargo_words(&args(&["nextest", "run", "-E", "test(nothing)"]))
            .contains(&"--no-tests=fail".to_owned())
    );
    for named in [
        &["nextest", "run", "--no-tests", "warn"][..],
        &["nextest", "run", "--no-tests=pass"][..],
    ] {
        let words = cargo_words(&args(named));
        assert!(!words.contains(&"--no-tests=fail".to_owned()), "{words:?}");
        assert_eq!(&words[..2], ["env", "RYN_REQUIRE_ALL=1"]);
    }
}

#[test]
fn a_run_of_tests_by_its_short_name_is_the_same_run() {
    let long = cargo_words(&args(&["test", "-p", "ryn-core"]));
    let mut short = cargo_words(&args(&["t", "-p", "ryn-core"]));
    let name = short.iter_mut().find(|w| *w == "t").unwrap();
    *name = "test".to_owned();
    assert_eq!(short, long);

    let long = cargo_words(&args(&["nextest", "run", "-p", "ryn-core"]));
    let mut short = cargo_words(&args(&["nextest", "r", "-p", "ryn-core"]));
    let name = short.iter_mut().find(|w| *w == "r").unwrap();
    *name = "run".to_owned();
    assert_eq!(short, long);
}

#[test]
fn a_command_that_runs_no_tests_does_not_require_every_test() {
    for words in [
        &["build", "--profile", "test"][..],
        &["clippy", "-p", "ryn-core", "--test", "corpus"],
        &["--color", "test", "build"],
        &["nextest", "list"],
        &["r", "-p", "ryn-app"],
    ] {
        let mut expected = vec!["cargo"];
        expected.extend_from_slice(words);
        assert_eq!(cargo_words(&args(words)), expected, "{words:?}");
    }
}

#[test]
fn the_words_of_another_cargo_run_get_the_same_rule() {
    assert_eq!(
        test_run_words(args(&["cargo", "test", "-p", "ryn-speech"])),
        [
            "env",
            "RYN_REQUIRE_ALL=1",
            "cargo",
            "test",
            "-p",
            "ryn-speech"
        ]
    );
    assert_eq!(
        test_run_words(args(&["cargo", "nextest", "run"])),
        [
            "env",
            "RYN_REQUIRE_ALL=1",
            "cargo",
            "nextest",
            "run",
            "--no-tests=fail"
        ]
    );
    assert_eq!(
        test_run_words(args(&["cargo", "build"])),
        ["cargo", "build"]
    );
}

#[test]
fn another_cargo_command_keeps_its_words() {
    assert_eq!(
        cargo_words(&args(&["clippy", "-p", "ryn-view", "--all-targets"])),
        ["cargo", "clippy", "-p", "ryn-view", "--all-targets"]
    );
    assert_eq!(
        cargo_words(&args(&["nextest", "list"])),
        ["cargo", "nextest", "list"]
    );
}

#[test]
fn a_run_of_tests_takes_the_espeak_ng_of_the_container() {
    let program = "READWYN_ESPEAK=/work/readwyn/.tools/espeak/out/container/espeak-ng";
    let data = "READWYN_ESPEAK_DATA=/work/readwyn/.tools/espeak/out";
    for run in [&["test", "-p", "ryn-tts"][..], &["nextest", "run"]] {
        let words = cargo_words(&args(run));
        assert_eq!(
            &words[..4],
            ["env", "RYN_REQUIRE_ALL=1", program, data],
            "{run:?}"
        );
        assert_eq!(words[4], "cargo");
    }
    let words = cargo_words(&args(&["build", "-p", "ryn-tts"]));
    assert!(!words.iter().any(|w| w.starts_with("READWYN_ESPEAK")));
    let words = test_run_words(args(&["cargo", "test"]));
    assert!(!words.iter().any(|w| w.starts_with("READWYN_ESPEAK")));
}
