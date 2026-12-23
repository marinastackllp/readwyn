use super::*;

#[test]
fn journey_lines_read_each_run_and_its_record() {
    let output = "\
build: 17 s
read-continue-1: PASS read-continue in 8.3 s
first-books-1: FAIL first-books at step \"see the duplicate skipped\" in 9.0 s: no control
  record: /tree/target/journeys/1/linux/first-books-1
navigate-1: NOT RUN navigate at step \"start\" in 1.0 s: the app did not start
3 runs: 1 PASS, 1 FAIL, 1 NOT RUN; records in /tree/target/journeys/1/linux
";
    let lines = journey_lines(output);
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[0].id, "read-continue");
    assert_eq!(lines[0].verdict, Verdict::Pass);
    assert_eq!(lines[1].verdict, Verdict::Fail);
    assert_eq!(
        lines[1].record.as_deref(),
        Some("/tree/target/journeys/1/linux/first-books-1")
    );
    assert_eq!(lines[2].id, "navigate");
    assert_eq!(lines[2].verdict, Verdict::NotRun);
    assert!(lines.iter().all(|l| l.error.is_empty()));
}

#[test]
fn journey_lines_read_a_run_of_the_macos_batch_without_an_answer() {
    // `tools/journeys/src/batch.rs`, `not_run_line`.
    let lines = journey_lines(
        "first-books-2: NOT RUN first-books (another holder replaced the app in the VM 3 times)\n",
    );
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].id, "first-books");
    assert_eq!(lines[0].verdict, Verdict::NotRun);
    // The line before had no id.
    assert_eq!(
        journey_lines("first-books-2: NOT RUN: the VM did not answer\n"),
        []
    );
}

#[test]
fn journey_lines_read_the_id_of_a_run_that_did_not_run() {
    // `tools/journeys/src/host_tests.rs` makes this line.
    let lines =
        journey_lines("first-books-2: NOT RUN first-books (incus: exit 1; no such instance)\n");
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].id, "first-books");
    assert_eq!(lines[0].verdict, Verdict::NotRun);
}

const FAILED: &str = "\
build: 140 s
gate-1: FAIL gate at step \"see the same page\" in 41.0 s: the page is 1, not 4
  record: /land/landing/target/journeys/9-1/linux/gate-1
1 runs: 0 PASS, 1 FAIL, 0 NOT RUN; records in /land/landing/target/journeys/9-1/linux
";

fn open() -> Result<Option<String>, String> {
    Ok(None)
}

fn closed() -> Result<Option<String>, String> {
    Ok(Some(
        "closed since 2026-12-19 08:00:00 UTC (3 min) by user@machine: the owner needs the CPU"
            .to_owned(),
    ))
}

fn no_status() -> Result<Option<String>, String> {
    Err("dc-lease status readwyn-linux-desktop: exit status 1".to_owned())
}

#[test]
fn a_failed_run_names_the_step_and_the_record_folder_from_the_root_of_the_tree() {
    let run = run_of(
        End::Exit(Some(1)),
        FAILED,
        Path::new("/land/landing"),
        &open,
    );
    assert_eq!(
        run,
        Ended::Fail(
            "gate-1: FAIL gate at step \"see the same page\" in 41.0 s: the page is 1, not 4; \
             record target/journeys/9-1/linux/gate-1 of the tree of the landings"
                .to_owned()
        )
    );
}

#[test]
fn a_run_that_did_not_run_gives_its_reason_and_a_closed_pool_the_reason_of_the_owner() {
    let tree = Path::new("/land/landing");
    let no_slot = "build: 90 s\nryn-journeys: no free slot of readwyn-linux-desktop within \
                   600 s (dc-lease status readwyn-linux-desktop)\n";
    assert_eq!(
        run_of(End::Exit(Some(2)), no_slot, tree, &open),
        Ended::NotRun(
            "no free slot of readwyn-linux-desktop within 600 s (dc-lease status \
             readwyn-linux-desktop)"
                .to_owned()
        )
    );
    let vm = "build: 90 s\nNOT RUN: the VM did not start: the VM readwyn-linux-desktop-2 \
              shows no desktop session\n0 runs: 0 PASS, 0 FAIL, 0 NOT RUN\n";
    assert_eq!(
        run_of(End::Exit(Some(2)), vm, tree, &open),
        Ended::NotRun(
            "the VM did not start: the VM readwyn-linux-desktop-2 shows no desktop session"
                .to_owned()
        )
    );
    let black = "gate-1: NOT RUN gate at step \"empty home\" in 61.0 s: the screen of the \
                 session is black: the session draws nothing\n";
    assert!(matches!(
        run_of(End::Exit(Some(2)), black, tree, &open),
        Ended::NotRun(_)
    ));
    // The runner says NOT RUN for a closed pool, and `dc-lease` gives 69: the note names the
    // reason of the owner, and no user or machine.
    for code in [2, lease::CLOSED] {
        assert_eq!(
            run_of(End::Exit(Some(code)), "", tree, &closed),
            Ended::NotRun(
                "the owner closed the pool readwyn-linux-desktop: the owner needs the CPU"
                    .to_owned()
            )
        );
    }
    // A 69 that the status cannot explain stays a close; a 69 of an open pool is a failure.
    assert_eq!(
        run_of(End::Exit(Some(lease::CLOSED)), "", tree, &no_status),
        Ended::NotRun("the owner closed the pool readwyn-linux-desktop".to_owned())
    );
    assert!(matches!(
        run_of(End::Exit(Some(lease::CLOSED)), "x\n", tree, &open),
        Ended::Fail(_)
    ));
    assert_eq!(
        run_of(End::TimedOut, "", tree, &open),
        Ended::NotRun("the run passed its time limit of 45 min".to_owned())
    );
}

#[test]
fn a_not_run_for_a_reason_outside_the_closed_list_is_a_failure() {
    let tree = Path::new("/land/landing");
    // The install failed, or the guest says NOT RUN for another reason: the landing stops.
    for text in [
        "build: 90 s\nNOT RUN: incus file push: exit status: 1\n",
        "gate-1: NOT RUN gate at step \"empty home\" in 1.0 s: the keyring did not open\n",
        "",
    ] {
        let run = run_of(End::Exit(Some(2)), text, tree, &open);
        let Ended::Fail(why) = run else {
            panic!("{text:?} gave {run:?}");
        };
        assert!(
            why.starts_with("the runner says NOT RUN for a reason"),
            "{why}"
        );
    }
}

#[test]
fn a_failed_release_build_is_a_failure_that_names_the_build() {
    let text = "build: FAIL gate at step \"the release build and the package\": \
                tools/readwyn-linux box cargo build --release -p ryn-app: exit status: 101\n\
                1 runs: 0 PASS, 1 FAIL, 0 NOT RUN\n";
    let run = run_of(End::Exit(Some(1)), text, Path::new("/t"), &open);
    let Ended::Fail(why) = run else {
        panic!("{run:?}");
    };
    assert!(
        why.starts_with("build: FAIL gate at step \"the release build and the package\""),
        "{why}"
    );
}

/// The note of a failed build keeps the last lines of its error and names the run folder
/// with the whole error: the logs of the step go away with the worktree of the branch, and
/// the tree of the landings keeps only the newest run folders. The owner found the fault
/// owner-journey-build-failure-keeps-only-the-first-line-of-the-error-any.
#[test]
fn a_failed_build_keeps_the_last_lines_of_its_error_in_the_record() {
    let text = "\
build: FAIL gate at step \"the release build and the package\": the stage of the deb content: exit status: 1
  dc-lease: readwyn-linux: the slot is back at its snapshot
  curl: (6) Could not resolve host: archive.ubuntu.com
  Error: the download of the sysroot failed
  record: /t/target/journeys/1-2/linux
1 runs: 0 PASS, 1 FAIL, 0 NOT RUN
";
    let run = run_of(End::Exit(Some(1)), text, Path::new("/t"), &open);
    let Ended::Fail(why) = run.clone() else {
        panic!("{run:?}");
    };
    assert_eq!(
        why,
        "build: FAIL gate at step \"the release build and the package\": the stage of the deb \
         content: exit status: 1; record target/journeys/1-2/linux of the tree of the landings; \
         the error ends: dc-lease: readwyn-linux: the slot is back at its snapshot | curl: (6) \
         Could not resolve host: archive.ubuntu.com | Error: the download of the sysroot failed"
    );
    // The record of a landing whose second run passed keeps them.
    let (outcome, note) = outcome_of(&run, Some(&Ended::Pass));
    assert_eq!(outcome, Outcome::Pass);
    assert!(
        note.unwrap()
            .ends_with("Error: the download of the sysroot failed"),
    );
    // A long error keeps its last lines.
    let long: String = (1..=200)
        .map(|n| format!("  line {n} of the error\n"))
        .collect();
    let text = format!("build: FAIL gate at step \"x\": the build of readwyn\n{long}");
    let Ended::Fail(why) = run_of(End::Exit(Some(1)), &text, Path::new("/t"), &open) else {
        panic!("{text}");
    };
    assert!(why.ends_with(" | line 200 of the error"), "{why}");
    assert!(!why.contains("line 1 of the error"), "{why}");
    assert!(why.chars().count() < 1200, "{why}");
}

#[test]
fn the_landing_commit_names_no_address_of_a_failed_first_run() {
    let text = "\
build: FAIL gate at step \"the release build and the package\": the stage of the deb content: exit status: 1
  Error: Get \"https://192.0.2.7:8443/1.0/instances\": read tcp 192.0.2.1:5->192.0.2.7:8443: i/o timeout
  record: /t/target/journeys/1-2/linux
1 runs: 0 PASS, 1 FAIL, 0 NOT RUN
";
    let run = run_of(End::Exit(Some(1)), text, Path::new("/t"), &open);
    let (outcome, note) = outcome_of(&run, Some(&Ended::Pass));
    assert_eq!(outcome, Outcome::Pass);
    let check = Check {
        name: record::JOURNEY.to_owned(),
        outcome,
        seconds: Some(9),
        note,
    };
    let message = record::trailers("0123abcde of origin/main", std::slice::from_ref(&check));
    assert!(!message.contains("192.0.2."), "{message}");
    assert!(
        message.contains("the stage of the deb content"),
        "{message}"
    );
    assert!(message.contains("i/o timeout"), "{message}");
    // The log of the landings on this machine keeps the whole error.
    let line = crate::landings::line("t", "b", "c", &[check], &|_| Vec::new());
    assert!(line.contains("192.0.2.1:5->192.0.2.7:8443"), "{line}");
}

/// Only the last line under a FAIL line that starts with `record: ` is the record line: a
/// line of the error with these words stays in the error, with the lines after it.
#[test]
fn a_line_of_the_error_that_starts_with_record_stays_in_the_error() {
    let text = "\
build: FAIL gate at step \"x\": y
  error: one
  record: in the error
  error: the real cause
  record: /t/target/journeys/1-2/linux
1 runs: 0 PASS, 1 FAIL, 0 NOT RUN
";
    let lines = journey_lines(text);
    assert_eq!(
        lines[0].error,
        [
            "error: one",
            "record: in the error",
            "error: the real cause"
        ]
    );
    assert_eq!(
        lines[0].record.as_deref(),
        Some("/t/target/journeys/1-2/linux")
    );
    let Ended::Fail(why) = run_of(End::Exit(Some(1)), text, Path::new("/t"), &open) else {
        panic!("{text}");
    };
    assert!(
        why.ends_with("record: in the error | error: the real cause"),
        "{why}"
    );
    assert!(
        why.contains("record target/journeys/1-2/linux of the tree"),
        "{why}"
    );
}

/// The note goes into `git commit-tree -m`, which refuses a NUL byte, and into one line of
/// `landings.log`: it has no control character.
#[test]
fn the_note_of_a_failed_run_has_no_control_character() {
    let text = "build: FAIL gate at step \"x\": y\n  a\0b\x1b[31m\u{2028}c\n  record: /t/r\n";
    let Ended::Fail(why) = run_of(End::Exit(Some(1)), text, Path::new("/t"), &open) else {
        panic!("{text}");
    };
    assert!(why.ends_with("a b [31m c"), "{why:?}");
    assert!(
        !why.chars().any(|c| c.is_control() || c == '\u{2028}'),
        "{why:?}"
    );
    assert!(
        std::process::Command::new("true")
            .arg(&why)
            .status()
            .is_ok()
    );
}

#[test]
fn a_runner_that_does_not_start_is_a_failure() {
    assert!(matches!(
        run_of(End::NoStart, "", Path::new("/t"), &open),
        Ended::Fail(_)
    ));
}

#[test]
fn a_failure_of_the_runner_itself_is_a_failure() {
    // cargo fails to build the runner: exit status 101.
    let run = run_of(
        End::Exit(Some(101)),
        "error: could not compile `ryn-journeys`\n",
        Path::new("/t"),
        &open,
    );
    assert_eq!(
        run,
        Ended::Fail("exit status 101: error: could not compile `ryn-journeys`".to_owned())
    );
}

#[test]
fn the_step_passes_fails_or_is_not_checked_from_its_two_runs() {
    let fail = |why: &str| Ended::Fail(why.to_owned());
    assert_eq!(outcome_of(&Ended::Pass, None), (Outcome::Pass, None));
    assert_eq!(
        outcome_of(&Ended::NotRun("no slot".into()), None),
        (Outcome::NotChecked, Some("no slot".into()))
    );
    assert_eq!(
        outcome_of(&fail("one"), Some(&Ended::Pass)),
        (
            Outcome::Pass,
            Some("passed at the second run; the first run: one".into())
        )
    );
    assert_eq!(
        outcome_of(&fail("one"), Some(&fail("two"))),
        (Outcome::Fail, Some("two; the first run: one".into()))
    );
    // A run that ran and failed is never "not checked".
    assert_eq!(
        outcome_of(&fail("one"), Some(&Ended::NotRun("no slot".into()))),
        (
            Outcome::Fail,
            Some("one; the second run did not run: no slot".into())
        )
    );
    assert_eq!(
        outcome_of(&Ended::Stopped, None),
        (Outcome::Fail, Some("stopped".into()))
    );
}

#[test]
fn the_runner_runs_the_journey_gate_with_a_slot_wait() {
    let command = command(None);
    let words: Vec<String> = std::iter::once(command.get_program())
        .chain(command.get_args())
        .map(|w| w.to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        words.join(" "),
        "cargo run -q -p ryn-journeys -- run linux gate --slot-wait 600"
    );
    // The journey exists.
    let root = ryn_test_rules::tree::tool_root();
    assert!(root.join("tools/journeys/journeys/gate.json").is_file());
}

#[test]
fn the_tree_keeps_the_newest_run_folders_without_their_builds() {
    let dir = tempfile::tempdir().unwrap();
    let runs = dir.path();
    for seconds in 100..(100 + KEPT_RUNS as u64 + 3) {
        let bin = runs.join(format!("{seconds}-7/linux/bin"));
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(bin.join("journeys-root.tgz"), "x").unwrap();
        std::fs::create_dir_all(runs.join(format!("{seconds}-7/linux/gate-1"))).unwrap();
    }
    std::fs::create_dir_all(runs.join("plants/1-1")).unwrap();
    prune(runs);
    let mut left: Vec<String> = std::fs::read_dir(runs)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    left.sort();
    assert_eq!(left.len(), KEPT_RUNS + 1, "{left:?}");
    assert_eq!(left[0], "103-7");
    assert!(left.contains(&"plants".to_owned()));
    // The records stay, the builds go.
    assert!(runs.join("122-7/linux/gate-1").is_dir());
    assert!(!runs.join("122-7/linux/bin").exists());
    assert!(!runs.join("102-7").exists());
}
