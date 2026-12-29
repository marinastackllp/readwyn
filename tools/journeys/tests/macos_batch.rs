#![cfg(unix)]

use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

fn first_call_ends_by_sigterm(dir: &Path) -> String {
    let cut = dir.join("cut");
    format!(
        "[ -e '{0}' ] || {{ : > '{0}'; kill -TERM $$; }}",
        cut.display()
    )
}

fn wait_for(what: &str, is_there: impl Fn() -> bool) {
    let start = Instant::now();
    while !is_there() {
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "no sign of {what}"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn has_call(calls: &Path, call: &str) -> bool {
    std::fs::read_to_string(calls).is_ok_and(|c| c.contains(call))
}

/// One round of a stop of `tools/repair`.
fn stop_the_group(run: &std::process::Child) {
    let group = format!("-{}", run.id());
    let _ = Command::new("kill").args(["-TERM", "--", &group]).status();
}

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

fn run_closing(dir: &Path, path: &str, repeat: u32) -> (Option<i32>, String, Vec<String>) {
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
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    let calls = std::fs::read_to_string(dir.join("calls")).unwrap_or_default();
    let calls = calls.lines().map(|l| l.trim_end().to_owned()).collect();
    (out.status.code(), text, calls)
}

#[test]
fn a_macos_run_with_the_pool_closed_by_the_owner_claims_once_and_gives_not_run_at_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = closing_stand_in(dir.path(), 0);
    let (code, text, calls) = run_closing(dir.path(), &path, 2);
    assert_eq!(code, Some(2), "{text}");
    for round in 1..=2 {
        let line =
            format!("first-books-{round}: NOT RUN first-books (the owner closed the macOS VM)");
        assert!(text.lines().any(|l| l == line), "{line}\n{text}");
    }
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
    let path = closing_stand_in(dir.path(), 2);
    let (code, text, calls) = run_closing(dir.path(), &path, 3);
    assert_eq!(code, Some(2), "{text}");
    for round in 2..=3 {
        let line =
            format!("first-books-{round}: NOT RUN first-books (the owner closed the macOS VM)");
        assert!(text.lines().any(|l| l == line), "{line}\n{text}");
    }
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
    let program = dir.path().join("dc-lease");
    let script = std::fs::read_to_string(&program).unwrap();
    let open = script.replace("closed since", "box-1 free since");
    assert_ne!(open, script);
    ryn_test_rules::script::write(&program, &open);
    let (code, text, calls) = run_closing(dir.path(), &path, 1);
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
    // A failed start of `dc-lease` prints the same lines.
    let calls = std::fs::read_to_string(dir.path().join("calls")).unwrap_or_default();
    assert!(calls.lines().any(|l| l == "run readwyn-macos"), "{calls}");
}

#[test]
fn a_sigterm_during_a_hold_releases_the_lease_before_the_end() {
    let dir = tempfile::tempdir().unwrap();
    let calls = dir.path().join("calls");
    let program = dir.path().join("dc-lease");
    ryn_test_rules::script::write(
        &program,
        &format!(
            "#!/bin/sh\n\
             [ \"$1\" = run ] || {}\n\
             echo \"$1 $2\" >> '{}'\n\
             [ \"$1\" = run ] && exec sleep 30\n\
             exit 0\n",
            first_call_ends_by_sigterm(dir.path()),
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
    let start = Instant::now();
    wait_for("the hold", || has_call(&calls, "run readwyn-macos"));
    let killed = Command::new("kill")
        .args(["-TERM", &run.id().to_string()])
        .status()
        .unwrap();
    assert!(killed.success());
    let status = run.wait().unwrap();
    assert!(start.elapsed() < Duration::from_secs(25));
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
    let go_on = dir.path().join("go-on");
    let program = dir.path().join("dc-lease");
    ryn_test_rules::script::write(
        &program,
        &format!(
            "#!/bin/sh\necho \"$1 $2\" >> '{0}'\n[ \"$1\" = run ] && exec sleep 30\n\
             [ \"$1\" = release ] || exit 0\n\
             until [ -e '{1}' ]; do sleep 0.01; done\necho released >> '{0}'\n",
            calls.display(),
            go_on.display()
        ),
    );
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
    wait_for("the hold", || has_call(&calls, "run readwyn-macos"));
    stop_the_group(&run);
    wait_for("the release", || has_call(&calls, "release readwyn-macos"));
    stop_the_group(&run);
    stop_the_group(&run);
    std::fs::write(&go_on, "").unwrap();
    let status = run.wait().unwrap();
    let calls = std::fs::read_to_string(&calls).unwrap();
    assert_eq!(
        calls.lines().collect::<Vec<_>>(),
        ["run readwyn-macos", "release readwyn-macos", "released"],
        "{status}"
    );
}

fn run_build_in_a_stand_in_vm(dir: &Path, build: &str) -> (Option<i32>, String) {
    let home = dir.join("home");
    std::fs::create_dir_all(&home).unwrap();
    ryn_test_rules::script::write(
        &dir.join("dc-lease"),
        "#!/bin/sh\n\
         [ \"$1\" = run ] || exit 0\n\
         while [ \"$1\" != -- ]; do shift; done\n\
         shift\n\
         exec env READWYN_VM=vm-1 \"$@\"\n",
    );
    ryn_test_rules::script::write(&dir.join("git"), "#!/bin/sh\nexit 0\n");
    ryn_test_rules::script::write(
        &dir.join("make-app"),
        "#!/bin/sh\necho 'error[E0425]: cannot find value `x` in this scope' >&2\nexit 1\n",
    );
    ryn_test_rules::script::write(
        &dir.join("orchard"),
        &format!(
            "#!/bin/sh\n\
             case \"$4\" in\n\
             *'tools/make-app --sandbox'*)\n\
             \x20   tree=$(printf '%s' \"$4\" | sed -n 's/.*cd ~\\/\\([A-Za-z0-9._-]*\\).*/\\1/p' | head -n 1)\n\
             \x20   mkdir -p '{home}'/\"$tree\"/tools\n\
             \x20   cp '{dir}/make-app' '{home}'/\"$tree\"/tools/make-app\n\
             \x20   {build} ;;\n\
             *'ryn-disk: free'*) printf 'ryn-disk: free 999999999\\nryn-disk: end\\n' ;;\n\
             esac\n",
            home = home.display(),
            dir = dir.display(),
        ),
    );
    let out = Command::new(env!("CARGO_BIN_EXE_ryn-journeys"))
        .args(["run", "macos", "first-books", "--repeat", "2"])
        .env(
            "PATH",
            format!("{}:{}", dir.display(), std::env::var("PATH").unwrap()),
        )
        .env("STAND_IN_HOME", &home)
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

#[test]
fn a_macos_build_that_fails_is_a_fail_with_the_error_and_a_lost_vm_is_not_run() {
    let dir = tempfile::tempdir().unwrap();
    let (code, text) = run_build_in_a_stand_in_vm(
        dir.path(),
        "export HOME=\"$STAND_IN_HOME\"; exec sh -c \"$4\"",
    );
    assert_eq!(code, Some(1), "{text}");
    let lines = ryn_land::journey::journey_lines(&text);
    assert_eq!(lines.len(), 1, "{text}");
    assert!(
        lines[0].line.starts_with("build: FAIL first-books "),
        "{text}"
    );
    assert!(
        lines[0].error.iter().any(|l| l.contains("error[E0425]")),
        "{text}"
    );
    let record = lines[0].record.as_deref().unwrap();
    let kept = std::fs::read_to_string(Path::new(record).join("build-error.log")).unwrap();
    assert!(kept.contains("error[E0425]"), "{kept}");

    let dir = tempfile::tempdir().unwrap();
    let (code, text) =
        run_build_in_a_stand_in_vm(dir.path(), "echo 'the connection closed' >&2; exit 1");
    assert_eq!(code, Some(2), "{text}");
    assert!(
        text.contains("first-books-1: NOT RUN first-books ("),
        "{text}"
    );
}

fn run_part_in_a_stand_in_vm(dir: &Path, outcome: &str) -> Command {
    let run = dir.join("run");
    std::fs::create_dir_all(&run).unwrap();
    std::fs::write(run.join("stamp.txt"), "the stamp").unwrap();
    std::fs::write(dir.join("jobs"), "com.readwyn.journeys.navigate-K-1\n").unwrap();
    ryn_test_rules::script::write(&dir.join("sudo"), "#!/bin/sh\nexec \"$@\"\n");
    ryn_test_rules::script::write(
        &dir.join("launchctl"),
        &format!(
            "#!/bin/sh\n\
             jobs='{jobs}'\n\
             case \"$1\" in\n\
             print) sed 's/^/  71  -  /' \"$jobs\" ;;\n\
             bootout) grep -vxF \"${{2##*/}}\" \"$jobs\" > \"$jobs.new\"; mv \"$jobs.new\" \"$jobs\" ;;\n\
             esac\n",
            jobs = dir.join("jobs").display()
        ),
    );
    ryn_test_rules::script::write(
        &dir.join("orchard"),
        &format!(
            "#!/bin/sh\n\
             cd '{dir}' || exit 1\n\
             case \"$4\" in\n\
             *shasum*) echo 'the stamp' ;;\n\
             *'launchctl bootstrap'*) cp jobs jobs-at-the-start\n\
             \x20   printf 'com.readwyn.journeys.first-books-%s\\n' 1 10 >> jobs; touch started ;;\n\
             *'launchctl bootout'*) {cut}\n\
             \x20   [ ! -e signals ] || {{ echo end >> ends; until [ -e go-on ]; do sleep 0.01; done; }}\n\
             \x20   exec sh -c \"$4\" ;;\n\
             *outcome.txt*) printf '{outcome}' ;;\n\
             *'tar '*) exit 1 ;;\n\
             esac\n",
            cut = first_call_ends_by_sigterm(dir),
            dir = dir.display()
        ),
    );
    let mut command = Command::new(env!("CARGO_BIN_EXE_ryn-journeys"));
    command
        .args(["run", "macos", "first-books", "--inside"])
        .arg(&run)
        .args(["--part", "1:first-books"])
        .env("READWYN_VM", "vm-1")
        .env(
            "PATH",
            format!("{}:{}", dir.display(), std::env::var("PATH").unwrap()),
        )
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    command
}

#[test]
fn a_hold_ends_the_guest_of_a_stopped_run_before_it_starts_its_own() {
    let dir = tempfile::tempdir().unwrap();
    let status = run_part_in_a_stand_in_vm(dir.path(), "PASS first-books in 1.0 s")
        .status()
        .unwrap();
    assert!(status.success(), "{status}");
    let at_the_start = std::fs::read_to_string(dir.path().join("jobs-at-the-start")).unwrap();
    assert_eq!(at_the_start, "");
}

#[test]
fn a_signal_during_a_run_ends_the_guest_in_the_vm_before_the_end_of_the_hold() {
    let dir = tempfile::tempdir().unwrap();
    let mut command = run_part_in_a_stand_in_vm(dir.path(), "");
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    let mut run = command.spawn().unwrap();
    let there = |name: &str| dir.path().join(name).exists();
    wait_for("the start of the guest", || there("started"));
    std::fs::write(dir.path().join("signals"), "").unwrap();
    stop_the_group(&run);
    let ends = dir.path().join("ends");
    wait_for("the end of the guest", || has_call(&ends, "end\n"));
    stop_the_group(&run);
    stop_the_group(&run);
    std::fs::write(dir.path().join("go-on"), "").unwrap();
    run.wait().unwrap();
    let ends = std::fs::read_to_string(ends).unwrap();
    assert_eq!(ends, "end\n", "a signal to the group stopped the end");
    let jobs = std::fs::read_to_string(dir.path().join("jobs")).unwrap();
    assert_eq!(jobs, "com.readwyn.journeys.first-books-10\n");
}
