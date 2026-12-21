//! `ryn-journeys run macos` with a stand-in for `dc-lease`: the run takes one hold for the
//! build and one for each run, and releases the lease after each (`src/batch.rs`). When
//! `dc-lease` ends a hold with 69 (the owner closed the pool), it claims no more. No test
//! reads the state of a real pool: each one has its stand-in.
#![cfg(unix)]

use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

/// A stand-in for `dc-lease` in `dir` that logs its calls to `dir/calls`, and the `PATH`
/// that finds it. `dc-lease run POOL --repo REPO -- ME run ARGS --inside RUN --part PART`:
/// the stand-in writes the answer of the part, as the step under the lease does.
fn stand_in(dir: &Path) -> String {
    let program = dir.join("dc-lease");
    ryn_test_rules::script::write(
        &program,
        &format!(
            "#!/bin/sh\n\
             echo \"$1 $2 $(echo \"$*\" | sed -n 's/.*--part \\([^ ]*\\).*/\\1/p')\" >> '{}'\n\
             [ \"$1\" = run ] || exit 0\n\
             while [ \"$1\" != --inside ]; do shift; done\n\
             case \"$4\" in build) echo built;; *) echo PASS;; esac > \"$2/answer.txt\"\n",
            dir.join("calls").display()
        ),
    );
    format!("{}:{}", dir.display(), std::env::var("PATH").unwrap())
}

/// `ryn-journeys run macos first-books --repeat 2` with the stand-in of `dir`: whether it
/// passed, and its output.
fn run_macos(dir: &Path) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_ryn-journeys"))
        .args(["run", "macos", "first-books", "--repeat", "2"])
        .env("PATH", stand_in(dir))
        .output()
        .unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), text)
}

#[test]
fn a_macos_run_takes_one_hold_for_the_build_and_one_for_each_run() {
    let dir = tempfile::tempdir().unwrap();
    let (passed, text) = run_macos(dir.path());
    assert!(passed, "{text}");
    let calls = std::fs::read_to_string(dir.path().join("calls")).unwrap();
    assert_eq!(
        calls.lines().collect::<Vec<_>>(),
        [
            "run readwyn-macos build",
            "release readwyn-macos ",
            "run readwyn-macos 1:first-books",
            "release readwyn-macos ",
            "run readwyn-macos 2:first-books",
            "release readwyn-macos ",
        ],
        "{text}"
    );
    assert!(text.contains("2 runs: 2 PASS"), "{text}");
}

/// A stand-in for `dc-lease` in `dir` that logs its calls to `dir/calls` as [`stand_in`]
/// does: the holds before the hold number `open_holds + 1` answer as [`stand_in`], and each
/// later `run` ends with 69 and the message of a closed pool, as `dc-lease` does after
/// `dc-lease close readwyn-macos --now`. The `PATH` that finds it.
fn closing_stand_in(dir: &Path, open_holds: usize) -> String {
    let calls = dir.join("calls");
    let program = dir.join("dc-lease");
    ryn_test_rules::script::write(
        &program,
        &format!(
            "#!/bin/sh\n\
             echo \"$1 $2 $(echo \"$*\" | sed -n 's/.*--part \\([^ ]*\\).*/\\1/p')\" >> '{calls}'\n\
             [ \"$1\" = status ] && {{ echo \"  closed since 2026-12-19 08:00:00 UTC (1 min) by \
             user@machine: a test\"; exit 0; }}\n\
             [ \"$1\" = run ] || exit 0\n\
             if [ \"$(grep -c '^run ' '{calls}')\" -gt {open_holds} ]; then\n\
             \x20 echo 'readwyn-macos is closed by the owner: a test. Do not retry.' >&2; exit 69\n\
             fi\n\
             while [ \"$1\" != --inside ]; do shift; done\n\
             case \"$4\" in build) echo built;; *) echo PASS;; esac > \"$2/answer.txt\"\n",
            calls = calls.display()
        ),
    );
    format!("{}:{}", dir.display(), std::env::var("PATH").unwrap())
}

/// `ryn-journeys run macos first-books --repeat REPEAT` with the `PATH` `path`: its exit
/// status, its output, its time, and the calls of the stand-in in `dir`.
fn run_closing(
    dir: &Path,
    path: &str,
    repeat: u32,
) -> (Option<i32>, String, Duration, Vec<String>) {
    let start = Instant::now();
    let out = Command::new(env!("CARGO_BIN_EXE_ryn-journeys"))
        .args([
            "run",
            "macos",
            "first-books",
            "--repeat",
            &repeat.to_string(),
        ])
        .env("PATH", path)
        .output()
        .unwrap();
    let took = start.elapsed();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let calls = std::fs::read_to_string(dir.join("calls")).unwrap_or_default();
    let calls = calls.lines().map(|l| l.trim_end().to_owned()).collect();
    (out.status.code(), text, took, calls)
}

#[test]
fn a_macos_run_with_the_pool_closed_by_the_owner_claims_once_and_gives_not_run_at_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = closing_stand_in(dir.path(), 0);
    let (code, text, took, calls) = run_closing(dir.path(), &path, 2);
    // The status of "not run", not of a failed journey.
    assert_eq!(code, Some(2), "{text}");
    assert!(took < Duration::from_secs(5), "{took:?}\n{text}");
    for round in 1..=2 {
        let line =
            format!("first-books-{round}: NOT RUN first-books (the owner closed the macOS VM)");
        assert!(text.lines().any(|l| l == line), "{line}\n{text}");
    }
    // One claim, and the release of a lease that the checkout can hold: no retry, no wait.
    assert_eq!(
        calls,
        [
            "run readwyn-macos build",
            "release readwyn-macos",
            "status readwyn-macos"
        ],
        "{text}"
    );
}

#[test]
fn a_pool_closed_during_a_batch_keeps_the_finished_run_and_claims_no_more() {
    let dir = tempfile::tempdir().unwrap();
    // The build and the first run get the VM; then the owner closes the pool.
    let path = closing_stand_in(dir.path(), 2);
    let (code, text, took, calls) = run_closing(dir.path(), &path, 3);
    assert_eq!(code, Some(2), "{text}");
    assert!(took < Duration::from_secs(5), "{took:?}\n{text}");
    for round in 2..=3 {
        let line =
            format!("first-books-{round}: NOT RUN first-books (the owner closed the macOS VM)");
        assert!(text.lines().any(|l| l == line), "{line}\n{text}");
    }
    // The first run keeps its result.
    assert!(text.contains("3 runs: 1 PASS, 0 FAIL, 2 NOT RUN"), "{text}");
    assert_eq!(
        calls,
        [
            "run readwyn-macos build",
            "release readwyn-macos",
            "run readwyn-macos 1:first-books",
            "release readwyn-macos",
            "run readwyn-macos 2:first-books",
            "release readwyn-macos",
            "status readwyn-macos",
        ],
        "{text}"
    );
}

#[test]
fn a_hold_that_ends_with_69_while_the_pool_is_open_is_an_ordinary_failure() {
    let dir = tempfile::tempdir().unwrap();
    let path = closing_stand_in(dir.path(), 0);
    // The status shows the pool open: the 69 came from the command under the lease.
    let program = dir.path().join("dc-lease");
    let script = std::fs::read_to_string(&program).unwrap();
    let open = script.replace("closed since", "box-1 free since");
    assert_ne!(open, script);
    ryn_test_rules::script::write(&program, &open);
    let (code, text, _, calls) = run_closing(dir.path(), &path, 1);
    assert_eq!(code, Some(2), "{text}");
    assert!(!text.contains("the owner closed"), "{text}");
    assert!(
        text.contains("exit status 69, and the part build wrote no answer"),
        "{text}"
    );
    assert_eq!(
        calls[..3],
        [
            "run readwyn-macos build",
            "release readwyn-macos",
            "status readwyn-macos"
        ],
        "{text}"
    );
}

#[test]
fn a_claim_that_fails_gives_a_not_run_line_for_each_run_and_the_status_2() {
    let dir = tempfile::tempdir().unwrap();
    // A stand-in whose claim fails: `dc-lease run` exits with 1 and writes no answer.
    let program = dir.path().join("dc-lease");
    ryn_test_rules::script::write(
        &program,
        &format!(
            "#!/bin/sh\necho \"$1 $2\" >> '{}'\n[ \"$1\" = run ] && exit 1\nexit 0\n",
            dir.path().join("calls").display()
        ),
    );
    let out = Command::new(env!("CARGO_BIN_EXE_ryn-journeys"))
        .args(["run", "macos", "first-books", "--repeat", "2"])
        .env(
            "PATH",
            format!(
                "{}:{}",
                dir.path().display(),
                std::env::var("PATH").unwrap()
            ),
        )
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(2), "{text}");
    for round in 1..=2 {
        let start = format!("first-books-{round}: NOT RUN first-books (");
        assert!(
            text.lines().any(|l| l.starts_with(&start)),
            "{start}\n{text}"
        );
    }
    // The claim came from the stand-in: a failed start of `dc-lease` prints the same lines.
    let calls = std::fs::read_to_string(dir.path().join("calls")).unwrap_or_default();
    assert!(calls.lines().any(|l| l == "run readwyn-macos"), "{calls}");
}

#[test]
fn a_sigterm_during_a_hold_releases_the_lease_before_the_end() {
    let dir = tempfile::tempdir().unwrap();
    let calls = dir.path().join("calls");
    // A stand-in whose hold lasts 30 s, as a build in the VM.
    let program = dir.path().join("dc-lease");
    ryn_test_rules::script::write(
        &program,
        &format!(
            "#!/bin/sh\necho \"$1 $2\" >> '{}'\n[ \"$1\" = run ] && exec sleep 30\nexit 0\n",
            calls.display()
        ),
    );
    let mut run = Command::new(env!("CARGO_BIN_EXE_ryn-journeys"))
        .args(["run", "macos", "first-books", "--repeat", "2"])
        .env(
            "PATH",
            format!(
                "{}:{}",
                dir.path().display(),
                std::env::var("PATH").unwrap()
            ),
        )
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let start = std::time::Instant::now();
    while !std::fs::read_to_string(&calls).is_ok_and(|c| c.contains("run readwyn-macos")) {
        assert!(start.elapsed() < std::time::Duration::from_secs(20));
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let killed = Command::new("kill")
        .args(["-TERM", &run.id().to_string()])
        .status()
        .unwrap();
    assert!(killed.success());
    let status = run.wait().unwrap();
    assert!(start.elapsed() < std::time::Duration::from_secs(25));
    let calls = std::fs::read_to_string(&calls).unwrap();
    let calls: Vec<&str> = calls.lines().collect();
    assert_eq!(
        calls,
        ["run readwyn-macos", "release readwyn-macos"],
        "{status}"
    );
}

#[test]
fn the_release_of_a_hold_ends_while_a_stop_signals_the_group_in_rounds() {
    let dir = tempfile::tempdir().unwrap();
    let calls = dir.path().join("calls");
    // A stand-in whose hold lasts 30 s, and whose release takes 1 s.
    let program = dir.path().join("dc-lease");
    ryn_test_rules::script::write(
        &program,
        &format!(
            "#!/bin/sh\necho \"$1 $2\" >> '{0}'\n[ \"$1\" = run ] && exec sleep 30\n\
             [ \"$1\" = release ] && sleep 1 && echo released >> '{0}'\nexit 0\n",
            calls.display()
        ),
    );
    // The run in a group of its own, as `timeout` makes one for each command of
    // `tools/repair`.
    let mut command = Command::new(env!("CARGO_BIN_EXE_ryn-journeys"));
    command
        .args(["run", "macos", "first-books", "--repeat", "2"])
        .env(
            "PATH",
            format!(
                "{}:{}",
                dir.path().display(),
                std::env::var("PATH").unwrap()
            ),
        )
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    let mut run = command.spawn().unwrap();
    let start = std::time::Instant::now();
    while !std::fs::read_to_string(&calls).is_ok_and(|c| c.contains("run readwyn-macos")) {
        assert!(start.elapsed() < std::time::Duration::from_secs(20));
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    // The rounds of a stop of `tools/repair`: SIGTERM to the group every 500 ms, while the
    // run lives, at most 10 rounds.
    let group = format!("-{}", run.id());
    for _ in 0..10 {
        let _ = Command::new("kill").args(["-TERM", "--", &group]).status();
        std::thread::sleep(std::time::Duration::from_millis(500));
        if run.try_wait().unwrap().is_some() {
            break;
        }
    }
    let status = run.wait().unwrap();
    let calls = std::fs::read_to_string(&calls).unwrap();
    assert_eq!(
        calls.lines().collect::<Vec<_>>(),
        ["run readwyn-macos", "release readwyn-macos", "released"],
        "{status}"
    );
}
