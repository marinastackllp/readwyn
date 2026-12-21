use super::*;

fn lines(text: &str) -> Vec<String> {
    text.lines().map(str::to_owned).collect()
}

/// The panic of a test on macOS, as `macos-tests` keeps it.
const PANIC: &str = "\
---- store::tests::a_kept_finding_stays stdout ----

thread 'store::tests::a_kept_finding_stays' (260889) panicked at tools/repair-tool/src/store_tests.rs:412:5:
assertion `left == right` failed
  left: 3
 right: 4
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
test result: FAILED. 211 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.31s";

#[test]
fn the_mark_holds_each_line_once_sorted_and_without_empty_lines() {
    let output = lines("b\n\na\nb\n   \na");
    assert_eq!(mark(&output), vec!["a".to_owned(), "b".to_owned()]);
}

#[test]
fn a_commit_of_7_to_40_hex_characters_is_masked_and_a_number_or_a_word_stays() {
    // `land-check` names commits with 10 characters.
    for (old, new) in [
        ("c194f09", "a92ff84"),
        ("99ac9100e0", "d6a91990d1"),
        (
            "cc9637a70e1b2c3d4e5f60718293a4b5c6d7e8f",
            "b8a461704f0e1d2c3b4a59687766554433221100",
        ),
    ] {
        let line = |commit: &str| format!("macOS not checked: {commit} the tests of ryn-land");
        assert_eq!(mark_line(&line(old)), mark_line(&line(new)), "{old} {new}");
        assert_eq!(
            mark_line(&line(old)),
            "macOS not checked: # the tests of ryn-land"
        );
    }
    // A number of 7 digits and a word of hex letters are no commit.
    assert_eq!(mark_line("left: 1234567"), "left: 1234567");
    assert_ne!(mark_line("left: 1234567"), mark_line("left: 1234568"));
    assert_eq!(mark_line("the word facade"), "the word facade");
}

#[test]
fn ansi_codes_a_session_id_and_a_temporary_folder_are_masked() {
    assert_eq!(
        mark_line("\x1b[1m\x1b[31merror\x1b[0m: could not compile"),
        "error: could not compile"
    );
    assert_eq!(
        mark_line("session 7016915f-f8f7-4300-aff6-cc3c13017bc2 ended"),
        mark_line("session 4f79fcbf-ee56-4e6e-8b7a-a363066077ed ended")
    );
    // A session id in a path does not end the path.
    let scratch = |root: &str| {
        mark_line(&format!(
            "see {root}/-home-ubuntu--t3-worktrees-readwyn-sid-b0381ba9-7f788bbd273973d2/\
             5d3f9ba9-11b0-4ef5-a81d-29cd47dd148d/scratchpad/review_sweep.rs (cases)"
        ))
    };
    assert_eq!(
        scratch("/tmp/claude-1000"),
        "see scratchpad/review_sweep.rs (cases)"
    );
    assert_eq!(scratch("/tmp/claude-1000"), scratch("/var/folders/zz/T"));
    assert_eq!(
        mark_line("/var/folders/x3/8ck3h6/T/.tmpyDiApa/git: sh ended with exit status: 1"),
        mark_line("/private/var/folders/q1/zz9/T/.tmpngfolJ/git: sh ended with exit status: 1")
    );
}

#[test]
fn a_path_in_another_tree_home_or_worktree_gives_the_same_line() {
    let place = |root: &str| {
        mark_line(&format!(
            "error: {root}/crates/ryn-ui/src/shell.rs: no file"
        ))
    };
    let home = place("/home/ubuntu/Projects/readwyn/.git/repair/daily-check");
    assert_eq!(home, "error: crates/ryn-ui/src/shell.rs: no file");
    for root in [
        "/Users/sid/Projects/readwyn",
        "/home/ubuntu/.worktrees/readwyn/owner-x-any",
        "~/Projects/readwyn",
    ] {
        assert_eq!(place(root), home, "{root}");
    }
    assert_eq!(
        mark_line(r"error: C:\Users\me\readwyn\crates\ryn-ui\src\shell.rs: no file"),
        home
    );
}

#[test]
fn a_time_a_duration_a_thread_id_a_place_and_the_counts_of_a_summary_are_masked() {
    for (old, new) in [
        (
            "at 2026-12-19T03:12:44Z it ended",
            "at 2026-12-20 04:01:09.5+01:00 it ended",
        ),
        (
            "FAIL calibre-import in 13.1 s",
            "FAIL calibre-import in 9 s",
        ),
        ("after 10.2 s: no control", "after 250ms: no control"),
        (
            "thread 'a::b' (260889) panicked",
            "thread 'a::b' (31) panicked",
        ),
        ("at src/store.rs:412:5:", "at src/store.rs:398:17:"),
        (
            "test result: FAILED. 211 passed; 1 failed; finished in 2.31s",
            "test result: FAILED. 210 passed; 2 failed; finished in 0.4s",
        ),
        ("running 211 tests", "running 3 tests"),
    ] {
        assert_eq!(mark_line(old), mark_line(new), "{old} | {new}");
    }
}

#[test]
fn a_relative_path_and_an_absolute_path_of_one_file_give_the_same_line() {
    assert_eq!(
        mark_line("panicked at crates/ryn-ui/src/shell.rs:12:5:"),
        mark_line("panicked at /x/crates/ryn-ui/src/shell.rs:40:9:")
    );
    assert_eq!(
        mark_line("panicked at crates/ryn-ui/src/shell.rs:12:5:"),
        "panicked at crates/ryn-ui/src/shell.rs:#:"
    );
    // Words with one slash stay as they are.
    assert_eq!(mark_line("8/10 passed and/or"), "8/10 passed and/or");
}

#[test]
fn the_digits_of_an_assertion_or_a_value_stay() {
    for (old, new) in [
        ("  left: 3", "  left: 4"),
        (" right: 0.25", " right: 0.5"),
        ("expected 12 books, found 11", "expected 13 books, found 11"),
        ("open of book 3 gave 2 pages", "open of book 3 gave 5 pages"),
    ] {
        assert_ne!(mark_line(old), mark_line(new), "{old} | {new}");
    }
    let changed = PANIC.replace("  left: 3", "  left: 5");
    assert!(!shows_only(&lines(PANIC), &lines(&changed)));
}

#[test]
fn a_changed_panic_text_is_another_fault() {
    let a = "thread 'a' (1) panicked at src/a.rs:1:1:\nthe book has no title\nnote: run";
    let b = "thread 'a' (2) panicked at src/a.rs:1:1:\nthe book has no author\nnote: run";
    assert!(!shows_only(&lines(a), &lines(b)));
    assert!(fault_lines(&lines(a)).contains("the book has no title"));
}

#[test]
fn each_form_of_a_fault_line_carries_the_fault() {
    for line in [
        "thread 'a' (1) panicked at src/a.rs:1:1:",
        "FAIL read-continue at step \"quit\"",
        "error[E0425]: cannot find function",
        "error: test failed, to rerun pass `-p ryn-repair --lib`",
        "--> src/a.rs:1:1",
        "left: 3",
        "right: 4",
        "assertion `left == right` failed",
        "open of book 3 gave 2 pages",
        "expected 12 books, found 11",
        "---- a::b stdout ----",
        "thread 'a::b' has overflowed its stack",
        "fatal runtime error: stack overflow, aborting",
        "test a::b has been running for over 60 seconds",
        "Diff in /x/crates/a/src/b.rs:12:",
        "warning: build failed, waiting for other jobs to finish...",
        "/tmp/.tmpAbc123/git: sh ended with exit status: 1",
        "process didn't exit successfully: `x` (signal: 11, SIGSEGV: invalid memory reference)",
        "Aborted (core dumped)",
        "Killed: 9",
    ] {
        assert!(carries(line), "{line}");
        assert_eq!(fault_lines(&lines(line)).len(), 1, "{line}");
    }
    for line in [
        "Compiling ryn-repair",
        "running 3 tests",
        "note: run with `RUST_BACKTRACE=1`",
    ] {
        assert!(!carries(line), "{line}");
    }
}

/// The output of a failed test with a header and a panic, as `macos-tests` keeps it.
fn test_output() -> Vec<String> {
    lines(&format!("Compiling ryn-repair\nrunning 212 tests\n{PANIC}"))
}

#[test]
fn a_shorter_cut_and_the_noise_of_a_run_show_only_the_kept_fault() {
    let output = test_output();
    for cut in [1, 3] {
        assert!(shows_only(&output, &output[cut..]), "{cut} lines later");
        assert!(
            shows_only(&output, &output[..output.len() - cut]),
            "{cut} lines earlier"
        );
    }
    let noisy: Vec<String> = output
        .iter()
        .map(|l| {
            l.replace("260889", "4711")
                .replace("412:5", "418:9")
                .replace("2.31s", "7.9s")
        })
        .collect();
    assert!(shows_only(&output, &noisy));
}

#[test]
fn a_longer_window_with_a_fault_line_that_the_owner_did_not_see_is_another_fault() {
    let output = test_output();
    // The owner saw the output from the panic on; the new window also shows the header.
    let at = output
        .iter()
        .position(|l| l.contains("panicked at"))
        .expect("panic");
    assert!(!shows_only(&output[at..], &output));
    // A longer window with lines that carry no fault is the same fault.
    assert!(shows_only(&output[2..], &output));
}

/// `new` must not stay kept when the owner kept `PANIC`: each row is a case of the review.
fn escalates(new: &str) {
    assert!(!shows_only(&lines(PANIC), &lines(new)), "{new}");
}

#[test]
fn a_second_panic_also_in_a_spawned_thread_is_another_fault() {
    escalates(&format!(
        "{PANIC}\n---- store::tests::b stdout ----\nthread 'store::tests::b' (7) panicked at \
         src/b.rs:3:1:\nthe record is gone"
    ));
    escalates(&format!(
        "{PANIC}\nthread '<unnamed>' (12) panicked at src/worker.rs:9:5:\nthe worker stopped"
    ));
}

#[test]
fn a_second_compile_error_is_another_fault() {
    let saw = "error[E0425]: cannot find function `a`\n --> src/a.rs:1:1";
    let new = format!("{saw}\nerror[E0308]: mismatched types\n --> src/b.rs:2:2");
    assert!(shows_only(&lines(saw), &lines(saw)));
    assert!(!shows_only(&lines(saw), &lines(&new)));
}

#[test]
fn a_stop_of_the_process_after_the_header_is_another_fault() {
    escalates(
        "---- store::tests::a_kept_finding_stays stdout ----\nthread \
         'store::tests::a_kept_finding_stays' has overflowed its stack\nfatal runtime error: \
         stack overflow, aborting",
    );
    escalates(
        "---- store::tests::a_kept_finding_stays stdout ----\nerror: test failed, to rerun \
         pass `-p ryn-repair --lib`\nprocess didn't exit successfully (signal: 6, SIGABRT)",
    );
    escalates(
        "---- store::tests::a_kept_finding_stays stdout ----\ntest \
         store::tests::a_kept_finding_stays has been running for over 60 seconds",
    );
}

#[test]
fn a_journey_that_fails_at_another_step_is_another_fault() {
    let saw = "navigate-1: FAIL navigate at step \"open the library\" in 3.1 s: no control\n\
               | 4 | open the library | **FAIL**: no control | 3.1 s |";
    let new = format!(
        "{saw}\nnavigate-2: FAIL navigate at step \"go back\" in 2.0 s: no control\n\
         | 7 | go back | **FAIL**: no control | 2.0 s |"
    );
    assert!(!shows_only(&lines(saw), &lines(&new)));
    let other = saw.replace("open the library", "go back");
    assert!(!shows_only(&lines(saw), &lines(&other)));
}

#[test]
fn a_new_diff_or_a_panic_after_a_fmt_check_is_another_fault() {
    let saw = "Diff in /x/crates/a/src/b.rs:12:\n-    let a = 1;\n+    let a=1;";
    assert!(shows_only(&lines(saw), &lines(&saw.replace("/x/", "/y/"))));
    let diff = format!("{saw}\nDiff in /x/crates/a/src/c.rs:3:\n-x\n+ x");
    assert!(!shows_only(&lines(saw), &lines(&diff)));
    let panic = format!("{saw}\nthread 'main' (1) panicked at src/fmt.rs:1:1:\nno rustfmt");
    assert!(!shows_only(&lines(saw), &lines(&panic)));
}

#[test]
fn an_empty_output_or_one_with_only_lines_without_a_fault_is_another_fault() {
    escalates("");
    // Three lines of the old output that carry no fault: the fault changed its form.
    escalates("Compiling ryn-repair\nrunning 212 tests\nnote: run with `RUST_BACKTRACE=1`");
}

#[test]
fn without_a_fault_line_that_the_owner_saw_the_whole_marks_decide() {
    let saw = lines("the disk has 3 GiB free\nunder the limit\nthe largest folders: a, b");
    assert!(fault_lines(&saw).is_empty());
    // Within what the owner saw, also with the noise of a run: kept.
    assert!(shows_only(&saw, &saw[1..]));
    assert!(shows_only(&saw, &lines("under the limit\x1b[0m")));
    // A line that the owner did not see: another fault.
    let more = lines("the disk has 3 GiB free\nunder the limit\nthe largest folders: a, b, c");
    assert!(!shows_only(&saw, &more));
    let changed = lines("the disk has 2 GiB free\nunder the limit");
    assert!(!shows_only(&saw, &changed));
    // A fault line that the owner did not see, and an empty output: another fault.
    assert!(!shows_only(
        &saw,
        &lines("under the limit\nerror: the disk is full")
    ));
    assert!(!shows_only(&saw, &[]));
    // A fault line whose mark is a line that the owner saw: the word of the fault is in a
    // folder that the mark drops.
    let log = lines("the log is /home/u/logs/run.txt");
    let failed = lines("the log is /tmp/FAILED-runs/logs/run.txt");
    assert_eq!(mark(&log), mark(&failed));
    assert!(!shows_only(&log, &failed));
    assert!(!shows_only(&saw, &lines("\n  \n")));
}

/// The log of a failed test of the gate under nextest (`parse_tests.rs`), with the progress
/// counter `counter`, the time `seconds`, and the thread id `thread`.
fn nextest_log(counter: &str, seconds: &str, thread: &str) -> String {
    format!(
        "\
        FAIL [   {seconds}s] ({counter}) ryn-hash tests::known
  stdout ───

    running 1 test
    test tests::known ... FAILED

  stderr ───

    thread 'tests::known' ({thread}) panicked at crates/ryn-hash/src/lib_tests.rs:42:5:
    assertion `left == right` failed

        FAIL [   0.020s] ( 3528/10867) ryn-hash tests::parts
  stdout ───
    other output
────────────
"
    )
}

#[test]
fn the_progress_counter_of_nextest_is_noise_and_the_name_of_the_test_is_not() {
    let gate = |log: &str, test: &str| crate::parse::test_output(log, test);
    let saw = gate(
        &nextest_log(" 3526/10867", "0.029", "114725"),
        "ryn-hash tests::known",
    );
    assert_eq!(mark_line(&saw[0]), "FAIL [# s] (#/#) ryn-hash tests::known");
    // The next run: 4 more tests in the tree, another order, time, and thread.
    let again = gate(
        &nextest_log("3530/10871", "10.031", "9"),
        "ryn-hash tests::known",
    );
    assert!(shows_only(&saw, &again));
    // Another test with the same counter is another fault.
    let other = vec!["FAIL [   0.029s] ( 3526/10867) ryn-hash tests::parts".to_owned()];
    assert!(!shows_only(&saw, &other));
}

#[test]
fn each_result_of_nextest_that_is_a_fault_carries_it_and_its_try_is_noise() {
    for word in [
        "FAIL",
        "SIGSEGV",
        "SIGABRT",
        "TIMEOUT",
        "LEAK",
        "LEAK-FAIL",
        "ABORT",
        "TRY 2 FAIL",
        "FLAKY 2/3",
    ] {
        let line = format!("{word} [   0.010s] (   3/10) ryn-a tests::t");
        assert!(carries(&line), "{line}");
        assert_eq!(fault_lines(&lines(&line)).len(), 1, "{line}");
    }
    for word in ["PASS", "SLOW", "START", "RETRY"] {
        let line = format!("{word} [   0.010s] (   3/10) ryn-a tests::t");
        assert!(!carries(&line), "{line}");
    }
    assert_eq!(
        mark_line("TRY 2 FAIL [   0.010s] (   3/10) ryn-a tests::t"),
        mark_line("TRY 3 FAIL [   0.200s] (  41/11) ryn-a tests::t")
    );
    assert_eq!(
        mark_line("FLAKY 2/3 [   0.010s] (   3/10) ryn-a tests::t"),
        "FLAKY #/# [# s] (#/#) ryn-a tests::t"
    );
}

#[test]
fn the_same_panic_in_a_file_of_the_same_name_in_another_crate_is_another_fault() {
    let panic = |path: &str| {
        lines(&format!(
            "---- tests::t stdout ----\nthread 'tests::t' (1) panicked at {path}:3:5:\nno book"
        ))
    };
    let saw = panic("crates/ryn-a/src/lib.rs");
    assert!(!shows_only(&saw, &panic("crates/ryn-b/src/lib.rs")));
    assert!(!shows_only(&saw, &panic("tools/land-tool/src/lib.rs")));
    assert!(!shows_only(
        &panic("vendor/gpui/src/window.rs"),
        &panic("vendor/blade/src/window.rs")
    ));
    // Another tree is still no other fault.
    assert!(shows_only(
        &saw,
        &panic("/home/ubuntu/.worktrees/readwyn/x/crates/ryn-a/src/lib.rs")
    ));
    assert!(shows_only(
        &saw,
        &panic("/Users/admin/readwyn-check/tree/crates/ryn-a/src/lib.rs")
    ));
    // The last root part decides: a tree under a folder `tools/` is still no other fault.
    assert!(shows_only(
        &saw,
        &panic("/home/ubuntu/.worktrees/readwyn/tools/crates/ryn-a/src/lib.rs")
    ));
}

/// One real output form of each detector (from the code and its tests), as two runs of one
/// fault with the noise that the detector has: `(detector, first run, second run)`.
const RUNS: [(&str, &str, &str); 8] = [
    (
        "gate (clippy, a step: diagnostics)",
        "error: unused variable: `x`\n  --> crates/ryn-a/src/lib.rs:3:9\n\
         error: could not compile `ryn-a` (lib) due to 1 previous error",
        "error: could not compile `ryn-a` (lib) due to 1 previous error\n\
         error: unused variable: `x`\n  --> crates/ryn-a/src/lib.rs:5:13",
    ),
    (
        "gate (fmt, a step: the last lines)",
        "Diff in /home/ubuntu/Projects/readwyn/.git/repair/daily-check/crates/ryn-a/src/lib.rs:12:\n\
         -    let a = 1;\n+    let a=1;",
        "Diff in /home/ubuntu/.worktrees/readwyn/x/crates/ryn-a/src/lib.rs:14:\n\
         -    let a = 1;\n+    let a=1;",
    ),
    (
        "gate (repo-rules, a step: the last lines)",
        "---- tests::each_crate_has_a_readme stdout ----\n\
         thread 'tests::each_crate_has_a_readme' (4242) panicked at tools/repo-rules/src/lib_tests.rs:88:5:\n\
         crates/ryn-x has no README.md\nfailures:\n    tests::each_crate_has_a_readme\n\
         test result: FAILED. 34 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s\n\
         error: test failed, to rerun pass `-p ryn-repo-rules --lib`",
        "    tests::each_crate_has_a_readme\n\
         test result: FAILED. 36 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s\n\
         error: test failed, to rerun pass `-p ryn-repo-rules --lib`\n\
         ---- tests::each_crate_has_a_readme stdout ----\n\
         thread 'tests::each_crate_has_a_readme' (77) panicked at tools/repo-rules/src/lib_tests.rs:90:5:\n\
         crates/ryn-x has no README.md\nfailures:",
    ),
    (
        "windows-clippy (diagnostics)",
        "error[E0432]: unresolved import `crate::git`\n  --> tools/land-tool/src/journey.rs:34:12\n\
         error: could not compile `ryn-land` (lib) due to 1 previous error",
        "error[E0432]: unresolved import `crate::git`\n  --> tools/land-tool/src/journey.rs:36:12\n\
         error: could not compile `ryn-land` (lib) due to 1 previous error",
    ),
    (
        "journeys (the line, the record, the last lines of steps.md)",
        "kindle-sync-1: FAIL kindle-sync at step \"press Add\" in 26.7 s: after 10.2 s: no control\n\
         record: /home/ubuntu/Projects/readwyn/.git/repair/daily-check/target/journeys/1797733849-1686558/macos/kindle-sync-1\n\
         # kindle-sync: FAIL in 26.7 s\n\n| # | Step | Result | Time |\n|---|---|---|---|\n\
         | 1 | start | ok: the main window after 1.2 s | 1.2 s |\n\
         | 2 | press Add | **FAIL**: after 10.2 s: no control | 10.2 s |",
        "kindle-sync-1: FAIL kindle-sync at step \"press Add\" in 31.0 s: after 10.0 s: no control\n\
         record: /home/ubuntu/Projects/readwyn/.git/repair/daily-check/target/journeys/1797820001-22/macos/kindle-sync-1\n\
         # kindle-sync: FAIL in 31.0 s\n\n| # | Step | Result | Time |\n|---|---|---|---|\n\
         | 1 | start | ok: the main window after 0.9 s | 0.9 s |\n\
         | 2 | press Add | **FAIL**: after 10.0 s: no control | 10.0 s |",
    ),
    (
        "macos-tests (the block of the test)",
        "---- host_disk::tests::a_link_stays stdout ----\n\n\
         thread 'host_disk::tests::a_link_stays' (260889) panicked at tools/test-rules/src/script.rs:36:5:\n\
         /private/var/folders/x3/8ck3h6js681b24d0_tw_p5dc0000gn/T/.tmpyDiApa/git: sh ended with exit status: 1",
        "---- host_disk::tests::a_link_stays stdout ----\n\n\
         thread 'host_disk::tests::a_link_stays' (31) panicked at tools/test-rules/src/script.rs:36:5:\n\
         /var/folders/q1/zz9/T/.tmpngfolJ/git: sh ended with exit status: 1",
    ),
    (
        "macos-tests (a run that gave no line: the last lines)",
        "\x1b[1m\x1b[31merror\x1b[0m: could not compile `ryn-ui` (lib) due to 2 previous errors\n\
         warning: build failed, waiting for other jobs to finish...",
        "error: could not compile `ryn-ui` (lib) due to 2 previous errors\n\
         warning: build failed, waiting for other jobs to finish...",
    ),
    (
        "land-check (a commit without a good record)",
        "0123456789 no record  a direct push",
        "0123456789 no record  a direct push",
    ),
];

#[test]
fn the_same_fault_of_each_detector_stays_kept_through_the_noise_of_its_runs() {
    for (detector, first, second) in RUNS {
        assert!(shows_only(&lines(first), &lines(second)), "{detector}");
    }
}

/// A known limit, the finding `owner-repair-kept-unstable-landings-finding-comes-back-each-landing-any`:
/// the output of `landings` is the list of its landings in 7 days, with no line of a fault, so
/// the whole marks decide. A run that only drops an old landing stays kept; a run with a new
/// landing of the test goes back to the owner.
#[test]
fn a_kept_finding_of_landings_comes_back_with_each_new_landing_a_known_limit() {
    let landing = |at: &str, branch: &str, tip: &str| {
        format!("2026-12-{at}:00:00Z sid/{branch} {tip}: failed in the gate")
    };
    let a = landing("18T10", "x", "5a1e0c0de1");
    let b = landing("19T11", "y", "a1d0c0de10");
    let c = landing("20T12", "z", "b0d0c0de20");
    let saw = vec![a.clone(), b.clone()];
    assert!(shows_only(&saw, std::slice::from_ref(&b)));
    assert!(!shows_only(&saw, &[a, b.clone(), c.clone()]));
    assert!(!shows_only(&saw, &[b, c]));
    // The same for the late journey `gate` of `landings`: each landing is a line.
    let journey = |at: &str, branch: &str, tip: &str| {
        format!("2026-12-{at}:00:00Z sid/{branch} {tip}: journey pass: on the second run")
    };
    let j1 = journey("18T10", "x", "5a1e0c0de1");
    let j2 = journey("19T11", "y", "a1d0c0de10");
    assert!(!shows_only(std::slice::from_ref(&j1), &[j1.clone(), j2]));
}
