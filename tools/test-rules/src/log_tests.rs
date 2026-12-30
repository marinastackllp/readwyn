use super::*;

const PASS: &str = "\
running 2 tests
test a ... ok
test b ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

EXIT:0
";

const FAIL: &str = "\
running 2 tests
test a ... ok
test b ... FAILED

test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s

EXIT:101
";

const NONE_PASSED: &str = "\
running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.00s

EXIT:0
";

const SKIP: &str = "\
window: skipped: this test opens windows; run it with tools/readwyn-vm test
EXIT:0
";

#[test]
fn a_log_that_passed_tests_passes() {
    assert_eq!(check_target(PASS), Ok(2));
    assert_eq!(check_binary(PASS), Ok(2));
}

#[test]
fn a_log_with_a_failed_test_fails() {
    assert!(check_target(FAIL).is_err());
    assert!(check_binary(FAIL).is_err());
    let lying = FAIL.replace("EXIT:101", "EXIT:0");
    assert!(check_binary(&lying).is_err());
}

#[test]
fn a_target_that_passed_0_tests_fails() {
    let err = check_target(NONE_PASSED).unwrap_err();
    assert!(err.contains("0 tests passed"), "{err}");
    assert_eq!(check_binary(NONE_PASSED), Ok(0));
}

#[test]
fn a_skip_line_fails() {
    let err = check_target(SKIP).unwrap_err();
    assert!(err.contains("skipped"), "{err}");
    let mixed = PASS.replace("EXIT:0", "skipped: 7zz is missing\nEXIT:0");
    assert!(check_binary(&mixed).is_err());
}

#[test]
fn a_log_without_a_result_line_fails() {
    let err = check_binary("EXIT:0\n").unwrap_err();
    assert!(err.contains("no test ran"), "{err}");
}

#[test]
fn a_log_without_an_exit_line_fails() {
    let err = check_target(&PASS.replace("EXIT:0\n", "")).unwrap_err();
    assert!(err.contains("EXIT"), "{err}");
    assert!(check_binary(&PASS.replace("EXIT:0", "EXIT:TIMEOUT")).is_err());
}

#[test]
fn the_result_line_gives_the_sums() {
    assert_eq!(
        summary(
            "test result: FAILED. 12 passed; 1 failed; 3 ignored; 2 measured; 5 filtered out; finished in 0.20s"
        ),
        Some(Summary {
            ok: false,
            passed: 12,
            failed: 1,
            ignored: 3,
            measured: 2,
            filtered: 5
        })
    );
    assert_eq!(summary("test a ... ok"), None);
    assert_eq!(summary("test result: ok."), None);
}

#[test]
fn a_skip_line_has_one_of_two_forms() {
    assert!(is_skip_line("skipped: 7zz is missing"));
    assert!(is_skip_line("capture: skipped: this binary opens a window"));
    assert!(!is_skip_line("test the_skipped_rows_count ... ok"));
    assert!(!is_skip_line("3 rows skipped"));
}

#[test]
fn a_run_passes_if_each_binary_passes_and_a_test_passed() {
    assert_eq!(check_run([("a", PASS), ("b", NONE_PASSED)]), Ok(2));
}

#[test]
fn a_run_without_a_passed_test_fails() {
    assert!(check_run([("a", NONE_PASSED), ("b", NONE_PASSED)]).is_err());
    assert!(check_run([]).is_err());
}

#[test]
fn a_run_names_each_binary_that_did_not_pass() {
    let err = check_run([("a", PASS), ("b", FAIL), ("c", SKIP)]).unwrap_err();
    assert!(err.contains("2 of 3"), "{err}");
    assert!(err.contains("b: "), "{err}");
    assert!(err.contains("c: "), "{err}");
    assert!(!err.contains("a: "), "{err}");
}

#[test]
fn failed_tests_reads_the_failed_lines_of_nextest_once() {
    let log = "\
        PASS [   0.010s] (    1/10867) ryn-api tests::a
        FAIL [ 120.209s] (  981/10867) ryn-sync::checks goodreads::caps_the_bytes
  stdout ───

    running 1 test
    test goodreads::caps_the_bytes ... FAILED

     SIGSEGV [   0.500s] (  982/10867) ryn-core health::tests::opens
        SLOW [  79.212s] (  797/10867) ryn-ui-layout::checks book::resized
     Summary [ 474.123s] 10867 tests run: 10865 passed, 2 failed, 81 skipped
        FAIL [ 120.209s] (  981/10867) ryn-sync::checks goodreads::caps_the_bytes
error: test run failed
";
    assert_eq!(
        failed_tests(log),
        [
            "ryn-sync::checks goodreads::caps_the_bytes",
            "ryn-core health::tests::opens"
        ]
    );
    assert!(failed_tests(PASS).is_empty());
}

#[test]
fn failed_tests_reads_each_word_of_nextest_for_a_failure() {
    for word in [
        "FAIL",
        "FAIL + LEAK",
        "LEAK-FAIL",
        "XFAIL",
        "TIMEOUT",
        "ABORT",
        "ABORT SIG 34",
        "SIGSEGV",
    ] {
        let log = format!(
            "        FAIL [   0.100s] ( 4/10) ryn-a::checks t1\n\
             {word:>12} [   0.231s] ( 5/10) ryn-core books::adds\n"
        );
        assert_eq!(
            failed_tests(&log),
            ["ryn-a::checks t1", "ryn-core books::adds"],
            "{word}"
        );
    }
    for word in ["PASS", "LEAK", "SLOW", "TIMEOUT-PASS"] {
        let log = format!("{word:>12} [   0.231s] ( 5/10) ryn-core books::adds\n");
        assert!(failed_tests(&log).is_empty(), "{word}");
    }
}

#[test]
fn a_result_of_cargo_test_has_the_name_of_its_binary_and_test() {
    let log = "\
     Running unittests src/lib.rs (/Users/admin/t/target/debug/deps/ryn_core-0123abcd)
running 3 tests
test books::adds ... ok
test books::drops ... FAILED
test books::slow ... ignored
test result: FAILED. 1 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out
error: test failed, to rerun pass `-p ryn-core --lib`
     Running tests/checks/main.rs (target/debug/deps/checks-89abcdef)
running 2 tests
test accessibility::reads ... ok
test accessibility::writes ... FAILED
    test books::indented ... ok
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out
error: test failed, to rerun pass `-p ryn-core --test checks`
   Doc-tests ryn_core
running 2 tests
test src/lib.rs - Book (line 3) ... ok
test src/lib.rs - Shelf (line 9) ... FAILED
test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out
error: doctest failed, to rerun pass `-p ryn-core --doc`
";
    assert_eq!(
        passed_tests(log),
        [
            "ryn_core books::adds",
            "checks accessibility::reads",
            "ryn_core doc src/lib.rs - Book (line 3)",
        ]
    );
    assert_eq!(
        failed_tests(log),
        [
            "ryn_core books::drops",
            "checks accessibility::writes",
            "ryn_core doc src/lib.rs - Shelf (line 9)",
        ]
    );
}

#[test]
fn a_binary_ended_only_if_each_of_its_runs_printed_its_result_line() {
    let log = "\
     Running unittests src/lib.rs (/Users/admin/t/target/debug/deps/ryn_land-0123abcd)
running 1 test
test tests::a_disk_with_space_builds_and_the_note_names_only_the_wait ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
     Running unittests src/main.rs (/Users/admin/t/target/debug/deps/ryn_land-4567abcd)
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
     Running tests/device_through_another_mac.rs (target/debug/deps/device_through_another_mac-89abcdef)
running 1 test
test a_second_send ... ignored, APFS finds a name in any Unicode form by design
test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out
     Running tests/checks/main.rs (target/debug/deps/checks-0123abcd)
running 3 tests
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
     Running tests/checks/main.rs (target/debug/deps/checks-4567abcd)
running 2 tests
error: test failed, to rerun pass `-p ryn-b --test checks`
Caused by: process didn't exit successfully (signal: 11, SIGSEGV: invalid memory reference)
     Running tests/crashed.rs (target/debug/deps/crashed-0123abcd)
running 1 test
   Doc-tests ryn_land
running 0 tests
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
";
    assert_eq!(
        ended_binaries(log),
        ["ryn_land", "device_through_another_mac", "ryn_land doc"]
    );
}

const CHILD_START: &str = "\
     Running unittests src/lib.rs (/Users/admin/t/target/repair-tests/debug/deps/ryn_convert-0123abcd)
running 3 tests
test a::first ... ok

running 1 test
";

#[test]
fn the_result_line_of_a_child_process_ends_no_run() {
    let crashed = format!(
        "{CHILD_START}\
test a::child ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.14s

thread 'a::deep' has overflowed its stack
fatal runtime error: stack overflow, aborting
error: test failed, to rerun pass `-p ryn-convert --lib`
"
    );
    assert!(ended_binaries(&crashed).is_empty());
    let whole = format!(
        "{CHILD_START}\
test a::child ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.14s

test a::child ... ok
test a::third ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.10s
"
    );
    assert!(ended_binaries(&whole).is_empty());
}

const RUN_START: &str = "\
     Running unittests src/lib.rs (/Users/admin/t/target/repair-tests/debug/deps/ryn_convert-0123abcd)

running 3 tests
test a::first ... ok
";

const FAILED_END: &str = "
failures:
    a::q

test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.10s
";

#[test]
fn each_form_of_a_part_of_a_child_before_a_failed_line_ends_no_run() {
    let forms = [
        (
            "A: the start of the result line of a child",
            format!(
                "{RUN_START}\nrunning 1 test\ntest a::c ... ok\n\ntest result: test a::q ... FAILED\n\
                 ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out\ntest a::c ... ok\n{FAILED_END}"
            ),
        ),
        (
            "E: the result line of a child up to its ok",
            format!(
                "{RUN_START}\nrunning 1 test\ntest a::c ... ok\n\ntest result: oktest a::q ... FAILED\n\
                 . 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out\ntest a::c ... ok\n{FAILED_END}"
            ),
        ),
        (
            "B: an ignored line joins a name of a child, and the ok of the child the line FAILED",
            "     Running unittests src/lib.rs (target/debug/deps/ryn_convert-0123abcd)\n\n\
             running 4 tests\ntest a::first ... ok\n\nrunning 1 test\n\
             test a::i ... ignoredtest a::c ... \noktest a::q ... FAILED\n\n\
             test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out\n\
             test a::c ... ok\n\nfailures:\n    a::q\n\n\
             test result: FAILED. 2 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out\n"
                .to_owned(),
        ),
        (
            "a part of a line of a child that is no test process",
            format!("{RUN_START}progress 50%test a::q ... FAILED\ntest a::c ... ok\n{FAILED_END}"),
        ),
        (
            "a carriage return before the line",
            format!("{RUN_START}x\rtest a::q ... FAILED\ntest a::c ... ok\n{FAILED_END}"),
        ),
        (
            "a child with 0 filtered out and the count of the parent, then a crash",
            format!(
                "{RUN_START}\nrunning 1 test\ntest a::c ... ok\ntest a::d ... ok\ntest a::e ... ok\n\n\
                 test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n\n\
                 thread 'a::deep' has overflowed its stack\nfatal runtime error: stack overflow, aborting\n"
            ),
        ),
    ];
    for (form, log) in &forms {
        let joined = ["A:", "E:"].iter().any(|name| form.starts_with(name));
        assert_eq!(
            failed_tests(log).contains(&"ryn_convert a::q".to_owned()),
            joined,
            "{form}: {:?}",
            failed_tests(log)
        );
        assert!(ended_binaries(log).is_empty(), "{form}");
    }
}

#[test]
fn a_run_that_libtest_calls_good_ended() {
    let runs = [
        format!(
            "{RUN_START}test a::i ... ignored, APFS finds a name\ntest a::of_the_test - should panic ... ok\n\
             test result: ok. 2 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out\n"
        ),
        format!(
            "{RUN_START}test a::b ... ok\ntest a::c ... ok\n\
             test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n"
        )
        .replace('\n', "\r\n"),
        "   Doc-tests ryn_convert\n\nrunning 2 tests\n\
         test crates/x/src/lib.rs - f (line 3) ... ok\n\
         test crates/x/src/lib.rs - g (line 9) - compile fail ... ok\n\n\
         test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n"
            .to_owned(),
        "     Running unittests src/lib.rs (target/debug/deps/ryn_convert-0123abcd)\n\n\
         running 0 tests\n\ntest result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n"
            .to_owned(),
    ];
    for log in &runs {
        let ended = ended_binaries(log);
        assert_eq!(ended.len(), 1, "{ended:?}: {log}");
    }
    let failed = format!("{RUN_START}test a::q ... FAILED\ntest a::c ... ok\n{FAILED_END}");
    assert_eq!(failed_tests(&failed), ["ryn_convert a::q"]);
    assert!(ended_binaries(&failed).is_empty());
}

#[test]
fn each_form_of_a_hidden_failure_or_a_crash_ends_no_run() {
    let panic_with = |message: &str| {
        format!(
            "\nfailures:\n\n---- a::q stdout ----\nthread 'a::q' panicked at src/a.rs:3:5:\n{message}\n\n\n\
             failures:\n    a::q\n\n\
             test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out\n"
        )
    };
    let crash = "\nthread 'a::deep' has overflowed its stack\n\
                 fatal runtime error: stack overflow, aborting\n\
                 error: test failed, to rerun pass `-p ryn-convert --lib`\n";
    let forms = [
        (
            "T2: white space and carriage returns after FAILED",
            format!("{RUN_START}test a::q ... FAILED\r    \r\ntest a::c ... ok\n{FAILED_END}"),
        ),
        (
            "T3: a space after FAILED",
            format!("{RUN_START}test a::q ... FAILED \ntest a::c ... ok\n{FAILED_END}"),
        ),
        (
            "T4: a tab after FAILED",
            format!("{RUN_START}test a::q ... FAILED\t\ntest a::c ... ok\n{FAILED_END}"),
        ),
        (
            "T6: a part of a child before the line",
            format!("{RUN_START}test xyztest a::q ... FAILED\ntest a::c ... ok\n{FAILED_END}"),
        ),
        (
            "T7: a lost line, and a line FAILED in a panic message",
            format!(
                "{RUN_START}progress 50%test a::q ... FAILED\ntest a::c ... ok\n{}",
                panic_with("the log:\ntest a::z ... FAILED")
            ),
        ),
        (
            "T8: a lost line, and a line FAILED of a child",
            format!(
                "{RUN_START}progress 50%test a::q ... FAILED\ntest fixture::x ... FAILED\n\
                 test a::c ... ok\n{FAILED_END}"
            ),
        ),
        (
            "T13: a part after ignored, a lost ignored line, and a line FAILED in a panic message",
            "     Running unittests src/lib.rs (target/debug/deps/ryn_convert-0123abcd)\n\n\
             running 3 tests\ntest a::first ... ok\nprogress 50%test a::i ... ignored\n\
             test a::q ... ignored, xFAILED\n\nfailures:\n\n---- a::q stdout ----\n\
             thread 'a::q' panicked at src/a.rs:3:5:\ntest a::z ... FAILED\n\n\nfailures:\n    a::q\n\n\
             test result: FAILED. 1 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out\n"
                .to_owned(),
        ),
        (
            "T15: a whole result line of a child, then a crash",
            format!(
                "{RUN_START}test a::c ... ok\ntest a::q ... ok\n\n\
                 test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n{crash}"
            ),
        ),
    ];
    for (form, log) in &forms {
        assert_eq!(
            failed_tests(log).contains(&"ryn_convert a::q".to_owned()),
            form.starts_with("T6:"),
            "{form}: {:?}",
            failed_tests(log)
        );
        assert!(ended_binaries(log).is_empty(), "{form}");
    }
}

#[test]
fn a_test_line_that_joins_the_line_of_a_child_ends_no_run() {
    let glued = format!(
        "{CHILD_START}\
test a::child ... test a::still_fails ... FAILED
ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.14s

failures:
    a::still_fails

test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.10s
"
    );
    assert_eq!(failed_tests(&glued), ["ryn_convert a::still_fails"]);
    assert!(ended_binaries(&glued).is_empty());
    let cut = format!(
        "{CHILD_START}\
test a::child ... 
test a::third ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
"
    );
    assert!(ended_binaries(&cut).is_empty());
}

#[test]
fn a_joined_line_keeps_a_name_that_holds_the_word_test() {
    for name in [
        "src/lib.rs - test (line 3)",
        "src/lib.rs - f::a_test (line 3) - compile fail",
        "a::the_test - should panic",
    ] {
        for before in ["", "a::child ... ", "a::i ... ignoredtest a::c ... "] {
            let start = if before.is_empty() { "" } else { "test " };
            let log = format!("   Doc-tests x\ntest {before}{start}{name} ... FAILED\n");
            assert_eq!(failed_tests(&log), [format!("x doc {name}")], "{log}");
        }
    }
}

const CHILD_OK: &str = "test a::q ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out
";

#[test]
fn a_test_passes_by_name_only_in_a_run_that_ended() {
    let start = format!("{CHILD_START}{CHILD_OK}");
    let good = "test a::q ... ok\ntest a::c ... ok\n\n\
                test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n";
    let bad = good.replace("ok. 3 passed; 0 failed", "FAILED. 2 passed; 1 failed");
    let overflow = "\nthread 'a::q' has overflowed its stack\n\
                    fatal runtime error: stack overflow, aborting\n";
    let rerun = "error: test failed, to rerun pass `-p ryn-convert --lib`\n";
    let signal = "Caused by:\n  process didn't exit successfully: `x` (signal: 6, SIGABRT)\n";
    let run = RUN_START;
    for (form, log, passes) in [
        (
            "the child passes, the parent crashes",
            format!("{start}{overflow}{rerun}{signal}"),
            false,
        ),
        ("no line of cargo", format!("{start}{overflow}"), false),
        (
            "T14: the ok of the child ends the line of the parent",
            format!(
                "{run}test a::c ... ok\ntest a::q ... \nrunning 1 test\n{CHILD_OK}{overflow}{rerun}"
            ),
            false,
        ),
        (
            "T22: the child filters nothing out",
            format!("{run}test a::c ... ok\n\nrunning 1 test\n{good}{overflow}"),
            false,
        ),
        (
            "a crash after the result",
            format!("{run}{good}{rerun}{signal}"),
            false,
        ),
        ("no result", format!("{run}test a::q ... ok\n"), false),
        (
            "a failed run with a child",
            format!("{start}{bad}{rerun}"),
            false,
        ),
        ("a good run with a child", format!("{start}{good}"), true),
        ("a good run", format!("{run}{good}"), true),
        ("a failed run", format!("{run}{bad}{rerun}"), true),
    ] {
        let passed = passed_tests(&log).contains(&"ryn_convert a::q".to_owned());
        assert_eq!(passed, passes, "{form}: {log}");
    }
}

#[test]
fn a_child_that_fails_in_a_test_that_passes_is_no_failed_test() {
    let child = "\nrunning 1 test\ntest a::q ... FAILED\n\nfailures:\n\n---- a::q stdout ----\n\n\
                 test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2 filtered out\n\n";
    let good = "test a::q ... ok\ntest a::b ... ok\n\n\
                test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n";
    let bad = good
        .replace("a::b ... ok", "a::b ... FAILED")
        .replace("ok. 3 passed; 0 failed", "FAILED. 2 passed; 1 failed");
    let rerun = "error: test failed, to rerun pass `-p ryn-convert --lib`\n";
    let start = format!("{RUN_START}test a::c ... ok\n{child}");
    let passed = format!("{start}{good}");
    assert_eq!(failed_tests(&passed), [""; 0]);
    let failed = format!("{start}{bad}{rerun}");
    let names = ["ryn_convert a::q", "ryn_convert a::b"];
    assert_eq!(failed_tests(&failed), names);
    assert_eq!(failed_tests(&format!("{passed}{failed}")), names);
    assert_eq!(failed_tests(&format!("{failed}{passed}")), names);
    let crashed = format!("{start}test a::q ... ok\n{rerun}");
    assert_eq!(failed_tests(&crashed), names[..1]);

    let fail = "        FAIL [   0.100s] (1/2) ryn-core books::adds\n";
    let output = "  stdout ───\n\n    running 1 test\n    test books::adds ... FAILED\n\n    \
                  test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 9 filtered out\n";
    let start = " Nextest run ID 0-1 with nextest profile: default\n    Starting 2 tests\n";
    for nextest in [fail.to_owned(), format!("{start}{fail}{output}{fail}")] {
        let log = format!("{passed}{nextest}");
        assert_eq!(failed_tests(&log), ["ryn-core books::adds"], "{log}");
    }
}

#[test]
fn each_run_of_the_doctests_of_a_crate_has_its_own_count() {
    let first = "   Doc-tests x\n\nrunning 2 tests\ntest src/a.rs - a (line 3) ... ok\n\
                 test src/a.rs - b (line 9) ... ok\n\n\
                 test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n\n";
    let second = "running 1 test\ntest src/a.rs - c (line 20) - compile fail ... ok\n\n\
                  test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n";
    let failed = second
        .replace("ok. 1 passed; 0 failed", "FAILED. 0 passed; 1 failed")
        .replace("... ok", "... FAILED");
    let rerun = "error: doctest failed, to rerun pass `-p x --doc`\n";
    let signal = "Caused by:\n  process didn't exit successfully: `x` (signal: 6, SIGABRT)\n";
    let child = "running 1 test\ntest src/a.rs - c (line 20) - compile fail ... ok\n";
    for (form, log, passes, ended) in [
        ("both pass", format!("{first}{second}"), 3, true),
        (
            "the second fails",
            format!("{first}{failed}{rerun}"),
            2,
            false,
        ),
        (
            "the second has no result",
            format!("{first}{child}{rerun}{signal}"),
            0,
            false,
        ),
        ("no line of cargo", format!("{first}{child}"), 0, false),
        (
            "a crash after both",
            format!("{first}{second}{rerun}{signal}"),
            0,
            false,
        ),
        (
            "a run inside a run",
            format!("{first}running 1 test\n{second}"),
            0,
            false,
        ),
        (
            "a lost test",
            format!("{first}{}", second.replace("1 test", "2 tests")),
            0,
            false,
        ),
    ] {
        assert_eq!(passed_tests(&log).len(), passes, "{form}: {log}");
        assert_eq!(!ended_binaries(&log).is_empty(), ended, "{form}: {log}");
    }
}

#[test]
fn a_filtered_run_ends_no_run() {
    let filtered = "\
     Running unittests src/lib.rs (target/debug/deps/ryn_core-0123abcd)
running 1 test
test a::one ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 41 filtered out
";
    assert!(ended_binaries(filtered).is_empty());
    let short = "\
     Running unittests src/lib.rs (target/debug/deps/ryn_core-0123abcd)
running 4 tests
test a::one ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
";
    assert!(ended_binaries(short).is_empty());
}

#[test]
fn the_binary_of_a_test_is_the_start_of_its_name() {
    assert_eq!(binary_of("ryn_land tests::a_disk"), "ryn_land");
    assert_eq!(
        binary_of("ryn_core doc src/lib.rs - Book (line 3)"),
        "ryn_core doc"
    );
    assert_eq!(binary_of("ryn_core doc"), "ryn_core");
    assert_eq!(binary_of("rest/run"), "rest/run");
}

#[test]
fn test_output_takes_the_block_of_the_test_under_its_line_of_nextest() {
    let log = "\
        FAIL [   0.029s] ( 3526/10867) ryn-hash tests::known
  stdout ───

    running 1 test
    test tests::known ... FAILED

  stderr ───

    thread 'tests::known' (114725) panicked at crates/ryn-hash/src/lib_tests.rs:42:5:
    assertion `left == right` failed

        FAIL [   0.020s] ( 3528/10867) ryn-hash tests::parts
  stdout ───
    other output
────────────
        FAIL [   0.029s] ( 3526/10867) ryn-hash tests::known
";
    let out = test_output(log, "ryn-hash tests::known");
    assert_eq!(
        out[0],
        "FAIL [   0.029s] ( 3526/10867) ryn-hash tests::known"
    );
    assert!(out.iter().any(|l| l.contains("panicked at")), "{out:?}");
    assert!(!out.iter().any(|l| l.contains("other output")), "{out:?}");
    assert_eq!(
        out.last().map(String::as_str),
        Some("    assertion `left == right` failed")
    );
}

#[test]
fn test_output_starts_and_ends_at_a_failed_test_that_leaks() {
    let log = "\
 FAIL + LEAK [   0.231s] ( 5/10) ryn-core books::adds
  stdout ───
    no book

 FAIL + LEAK [   0.100s] ( 6/10) ryn-core books::drops
  stdout ───
    other output
";
    assert_eq!(
        test_output(log, "ryn-core books::adds"),
        [
            "FAIL + LEAK [   0.231s] ( 5/10) ryn-core books::adds",
            "  stdout ───",
            "    no book"
        ]
    );
}

#[test]
fn test_output_takes_the_block_of_the_same_test_in_the_same_binary_of_cargo_test() {
    let run = |running: &str, test: &str, mode: &str, header: &str, folder: &str| {
        format!(
            "{running}\n\nrunning 2 tests\ntest {test}_twice ... FAILED\n\
             test {test}{mode} ... FAILED\n\nfailures:\n\n\
             ---- {header}_twice stdout ----\n\n\
             thread '{test}_twice' (1) panicked at {folder}/long.rs:9:5:\nno list\n\n\
             ---- {header} stdout ----\n\n\
             thread '{test}' (2) panicked at {folder}/short.rs:29:5:\nno screen\n\n\n\
             failures:\n    {test}\n    {test}_twice\n\n\
             test result: FAILED. 0 passed; 2 failed\n\n\
             error: test failed, to rerun pass `-p x`\n"
        )
    };
    let linux = "     Running unittests src/main.rs (target/debug/deps/ryn_linux_box-0a1b)";
    let windows = "     Running unittests src/main.rs (target/debug/deps/ryn_windows-0c2d)";
    let doc = "   Doc-tests ryn_api";
    let log = [
        run(linux, "tests::x", "", "tests::x", "tools/linux-driver"),
        run(windows, "tests::x", "", "tests::x", "tools/windows-driver"),
        run(linux, "tests::p", " - should panic", "tests::p", "tools/p"),
        run(
            doc,
            "src/a.rs - f (line 3)",
            "",
            "src/a.rs - f (line 3)",
            "docs",
        ),
    ]
    .concat();
    for (test, folder) in [
        ("ryn_linux_box tests::x", "tools/linux-driver"),
        ("ryn_windows tests::x", "tools/windows-driver"),
        ("ryn_linux_box tests::p - should panic", "tools/p"),
        ("ryn_api doc src/a.rs - f (line 3)", "docs"),
    ] {
        assert!(failed_tests(&log).contains(&test.to_owned()));
        let out = test_output(&log, test);
        assert!(failed_block(&out[0]).is_some(), "{test}: {out:?}");
        let panics: Vec<&String> = out.iter().filter(|l| l.contains("panicked at")).collect();
        assert_eq!(panics.len(), 1, "{test}: {out:?}");
        assert!(
            panics[0].ends_with(&format!("panicked at {folder}/short.rs:29:5:")),
            "{test}: {out:?}"
        );
    }
}
