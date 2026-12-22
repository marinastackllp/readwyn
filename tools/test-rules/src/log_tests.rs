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
    // A FAILED result line fails also after an exit line of 0.
    let lying = FAIL.replace("EXIT:101", "EXIT:0");
    assert!(check_binary(&lying).is_err());
}

#[test]
fn a_target_that_passed_0_tests_fails() {
    let err = check_target(NONE_PASSED).unwrap_err();
    assert!(err.contains("0 tests passed"), "{err}");
    // In a run of many binaries, one binary without tests is normal.
    assert_eq!(check_binary(NONE_PASSED), Ok(0));
}

#[test]
fn a_skip_line_fails() {
    let err = check_target(SKIP).unwrap_err();
    assert!(err.contains("skipped"), "{err}");
    // A skip line beside passed tests fails too.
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
            "test result: ok. 12 passed; 0 failed; 3 ignored; 0 measured; 0 filtered out; finished in 0.20s"
        ),
        Some(Summary {
            ok: true,
            passed: 12,
            failed: 0,
            ignored: 3,
            measured: 0,
            filtered: 0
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
}

#[test]
fn failed_tests_names_the_binary_of_a_failed_test_of_cargo_test() {
    let log = "\
     Running unittests src/lib.rs (target/debug/deps/ryn_api-0123abcd)

running 2 tests
test child::tests::a ... ok
test child::tests::b ... FAILED
     Running tests/checks.rs (target/debug/deps/checks-89ef0123)
test books::adds ... FAILED
   Doc-tests ryn_api
test src/lib.rs - f (line 3) ... FAILED
";
    assert_eq!(
        failed_tests(log),
        [
            "ryn_api child::tests::b",
            "checks books::adds",
            "ryn_api doc src/lib.rs - f (line 3)"
        ]
    );
}

#[test]
fn failed_tests_of_a_passed_run_is_empty() {
    assert!(failed_tests(PASS).is_empty());
}

#[test]
fn the_passed_tests_of_cargo_test_have_the_names_of_the_failed_tests() {
    let log = "\
     Running unittests src/lib.rs (/Users/admin/t/target/debug/deps/ryn_core-0123abcd)
running 3 tests
test books::adds ... ok
test books::drops ... FAILED
test books::slow ... ignored
     Running tests/checks/main.rs (target/debug/deps/checks-89abcdef)
test accessibility::reads ... ok
    test books::indented ... ok
   Doc-tests ryn_core
test src/lib.rs - Book (line 3) ... ok
";
    assert_eq!(
        passed_tests(log),
        [
            "ryn_core books::adds",
            "checks accessibility::reads",
            "ryn_core doc src/lib.rs - Book (line 3)",
        ]
    );
    assert_eq!(failed_tests(log), ["ryn_core books::drops"]);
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

/// The start of a run of `ryn_convert` in the form of the log of the group `convert` of
/// 2026-12-22: a test starts a child test process with a filter, which writes to the same
/// output.
const CHILD_START: &str = "\
     Running unittests src/lib.rs (/Users/admin/t/target/repair-tests/debug/deps/ryn_convert-0123abcd)
running 3 tests
test a::first ... ok

running 1 test
";

#[test]
fn the_result_line_of_a_child_process_ends_no_run() {
    // The child prints its result line, then the parent aborts (a stack overflow).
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
    // The parent ends after the child: also then the run gives no pass, because the second
    // line `running` shows a child, whose parts can join the lines of the parent.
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

/// The start of a run of `ryn_convert` of 3 tests, without a child.
const RUN_START: &str = "\
     Running unittests src/lib.rs (/Users/admin/t/target/repair-tests/debug/deps/ryn_convert-0123abcd)

running 3 tests
test a::first ... ok
";

/// The end of a run of 3 tests in which `a::q` failed.
const FAILED_END: &str = "
failures:
    a::q

test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.10s
";

/// The second review of the repair of the owner finding
/// `owner-repair-finding-of-a-test-that-no-longer-runs-never-ends-any`: in each of these
/// forms, a part of a child joins the line `FAILED` of the parent, `failed_tests` does not
/// name `ryn_convert a::q`, and the run must give no pass.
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
        assert!(
            !failed_tests(log).contains(&"ryn_convert a::q".to_owned()),
            "{form}: {:?}",
            failed_tests(log)
        );
        assert!(ended_binaries(log).is_empty(), "{form}");
    }
}

/// Runs that libtest calls good give a pass: an ignored test with a reason, a test that
/// should panic, CRLF lines, a doc test, and no test.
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
    // A run with a failed test gives no pass, also when each of its lines is whole.
    let failed = format!("{RUN_START}test a::q ... FAILED\ntest a::c ... ok\n{FAILED_END}");
    assert_eq!(failed_tests(&failed), ["ryn_convert a::q"]);
    assert!(ended_binaries(&failed).is_empty());
}

/// The third review of the repair of the owner finding
/// `owner-repair-finding-of-a-test-that-no-longer-runs-never-ends-any`: in each of these
/// forms, a part of another process hides or replaces the line `FAILED` of `a::q`, or a crash
/// comes after a whole result line, and `failed_tests` does not name `ryn_convert a::q`. A
/// run gives no pass, because libtest did not call it good, or because a line shows an abort.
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
        assert!(
            !failed_tests(log).contains(&"ryn_convert a::q".to_owned()),
            "{form}: {:?}",
            failed_tests(log)
        );
        assert!(ended_binaries(log).is_empty(), "{form}");
    }
}

#[test]
fn a_test_line_that_joins_the_line_of_a_child_ends_no_run() {
    // The line of the child joins the line `FAILED` of the parent, so `failed_tests` cannot
    // name the failed test.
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
    assert_eq!(
        failed_tests(&glued),
        ["ryn_convert a::child ... test a::still_fails"]
    );
    assert!(ended_binaries(&glued).is_empty());
    // A test line that the child cut before its result.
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
fn a_filtered_run_ends_no_run() {
    let filtered = "\
     Running unittests src/lib.rs (target/debug/deps/ryn_core-0123abcd)
running 1 test
test a::one ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 41 filtered out
";
    assert!(ended_binaries(filtered).is_empty());
    // A result line whose sums are not the number of the tests of the run.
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
