//! The waits of the macOS check for the VM, with a stand-in `dc-lease` and waits of
//! milliseconds: no test waits real minutes.

use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use super::{AFTER_THE_LAST_WAIT, Vm, WAIT, WAITS, Waited, came_in, wait_for_vm, waits_note};
use crate::git::Git;
use crate::record::{Check, Outcome};
use crate::step::{Logs, Watch};

/// The line of `dc-lease status readwyn-macos` of the stand-in: another session holds the
/// VM, and the tree of the landings waits.
const STATUS: &str = "readwyn-macos:\n  readwyn-vm  sid-other  held 3 min, idle 4 s\n  \
                      waiting: landing (ticket 9, 1 s)\n";

/// A stand-in `dc-lease` in `dir` whose claim runs `claim` (a shell text). Each call adds its
/// first argument to `dir/calls`.
fn stand_in(dir: &Path, claim: &str, wait: Duration) -> Vm {
    let program = dir.join("dc-lease");
    ryn_test_rules::script::write(
        &program,
        &format!(
            "#!/bin/sh\necho \"$1\" >> '{calls}'\n\
             [ \"$1\" = status ] && {{ printf '{STATUS}'; exit 0; }}\n\
             [ \"$1\" = claim ] && {{ {claim}; }}\nexit 0\n",
            calls = dir.join("calls").display(),
        ),
    );
    Vm {
        program: program.display().to_string(),
        wait,
        waits: WAITS,
        command_limit: Duration::from_secs(5),
        place: super::space::Where::StandIn(dir.to_owned()),
    }
}

/// The waits of `vm` for the tree `dir`: how they ended, and the lines of the output.
fn waits_of(vm: &Vm, dir: &Path) -> (Waited, Vec<String>) {
    let tree = Git {
        dir: dir.to_owned(),
    };
    let logs = Logs {
        dir: dir.join("logs"),
    };
    let mut lines = Vec::new();
    let watch = Watch::start::<&str>(&[]).unwrap();
    let waited = wait_for_vm(
        vm,
        &tree,
        &logs,
        &AtomicBool::new(false),
        &watch,
        &mut |line| lines.push(line.to_owned()),
    )
    .unwrap();
    (waited, lines)
}

fn calls_of(dir: &Path) -> Vec<String> {
    std::fs::read_to_string(dir.join("calls"))
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// The lines of the output of waits 1 to `n`.
fn lines_to(n: u32) -> Vec<String> {
    (1..=n)
        .map(|i| format!("macos: wait {i} of 10 for the VM (holder: sid-other)"))
        .collect()
}

#[test]
fn the_waits_are_ten_of_ten_minutes_and_after_the_last_the_landing_goes_on() {
    assert_eq!(WAIT, Duration::from_secs(600));
    assert_eq!(WAITS, 10);
    assert_eq!(AFTER_THE_LAST_WAIT, Outcome::NotChecked);
    assert_eq!(
        waits_note(WAITS, WAIT),
        "the macOS VM did not answer in 10 waits of 10 min"
    );
}

#[test]
fn the_vm_in_the_first_wait_gives_one_line_and_wait_1() {
    let dir = tempfile::tempdir().unwrap();
    let vm = stand_in(dir.path(), "exit 0", Duration::from_millis(600));
    let (waited, lines) = waits_of(&vm, dir.path());
    assert_eq!(waited, Waited::Came(1));
    assert_eq!(lines, lines_to(1));
    assert_eq!(calls_of(dir.path()), ["status", "claim"]);
}

#[test]
fn the_vm_in_wait_4_keeps_one_claim_in_the_queue_and_names_each_wait() {
    let dir = tempfile::tempdir().unwrap();
    // Wait 4 is from 1.8 s to 2.4 s. The claim ends 2.1 s after its start at the earliest.
    // The wait of a claim is the wait of the last pass of the poll (every 100 ms) that saw it
    // run: a pass between 1.8 s and 2.0 s sees it run (0.2 s of margin for the poll), and a
    // slow machine can delay its end by 0.3 s before it counts in wait 5.
    let vm = stand_in(dir.path(), "sleep 2.1; exit 0", Duration::from_millis(600));
    let (waited, lines) = waits_of(&vm, dir.path());
    assert_eq!(waited, Waited::Came(4));
    assert_eq!(lines, lines_to(4));
    // One claim for the 4 waits: the landing keeps its place in the queue.
    let calls = calls_of(dir.path());
    assert_eq!(
        calls.iter().filter(|c| *c == "claim").count(),
        1,
        "{calls:?}"
    );
    assert_eq!(
        calls.iter().filter(|c| *c == "status").count(),
        4,
        "{calls:?}"
    );
}

#[test]
fn a_vm_that_never_comes_ends_after_10_waits_with_the_rule_after_the_last_wait() {
    let dir = tempfile::tempdir().unwrap();
    let wait = Duration::from_millis(150);
    let vm = stand_in(dir.path(), "exec sleep 30", wait);
    let (waited, lines) = waits_of(&vm, dir.path());
    assert_eq!(
        waited,
        Waited::NotCame {
            outcome: AFTER_THE_LAST_WAIT,
            note: waits_note(10, wait),
        }
    );
    assert_eq!(lines, lines_to(10));
    let calls = calls_of(dir.path());
    assert_eq!(
        calls.iter().filter(|c| *c == "claim").count(),
        1,
        "{calls:?}"
    );
}

/// The lines of the waits in `lines`, without the lines of a failed claim.
fn wait_lines(lines: &[String]) -> Vec<String> {
    lines
        .iter()
        .filter(|l| l.starts_with("macos: wait "))
        .cloned()
        .collect()
}

#[test]
fn a_claim_that_fails_waits_for_the_rest_of_its_wait_and_a_new_claim_starts_the_next() {
    let dir = tempfile::tempdir().unwrap();
    // The first two claims fail at once; the third gets the VM at the start of wait 3.
    let count = dir.path().join("count");
    let claim = format!(
        "echo x >> '{count}'; [ \"$(wc -l < '{count}')\" -ge 3 ] && exit 0; exit 1",
        count = count.display()
    );
    let wait = Duration::from_millis(300);
    let vm = stand_in(dir.path(), &claim, wait);
    let start = Instant::now();
    let (waited, lines) = waits_of(&vm, dir.path());
    assert_eq!(waited, Waited::Came(3));
    assert!(start.elapsed() >= wait * 2, "{:?}", start.elapsed());
    assert_eq!(wait_lines(&lines), lines_to(3));
    assert_eq!(
        lines[1],
        "macos: the claim of wait 1 of 10 failed: exit status 1; the rest of the wait comes first"
    );
}

#[test]
fn ten_failed_claims_take_ten_full_waits() {
    let dir = tempfile::tempdir().unwrap();
    let wait = Duration::from_millis(150);
    let vm = stand_in(dir.path(), "exit 1", wait);
    let start = Instant::now();
    let (waited, lines) = waits_of(&vm, dir.path());
    // Each wait lasts its full time: 10 waits, not 10 claims at once.
    assert!(start.elapsed() >= wait * 10, "{:?}", start.elapsed());
    assert_eq!(
        waited,
        Waited::NotCame {
            outcome: AFTER_THE_LAST_WAIT,
            note: "the macOS VM did not answer: exit status 1; wait 10 of 10".to_owned(),
        }
    );
    assert_eq!(wait_lines(&lines), lines_to(10));
    let calls = calls_of(dir.path());
    assert_eq!(
        calls.iter().filter(|c| *c == "claim").count(),
        10,
        "{calls:?}"
    );
    // The log of the waits names each wait too.
    let log = std::fs::read_to_string(dir.path().join("logs/macos-wait.log")).unwrap();
    for line in lines_to(10) {
        assert!(log.contains(&line), "{log}");
    }
}

#[test]
fn a_stop_during_the_rest_of_a_wait_ends_the_waits_at_once() {
    let dir = tempfile::tempdir().unwrap();
    let vm = stand_in(dir.path(), "exit 1", Duration::from_secs(60));
    let tree = Git {
        dir: dir.path().to_owned(),
    };
    let logs = Logs {
        dir: dir.path().join("logs"),
    };
    let stop = AtomicBool::new(false);
    let start = Instant::now();
    let waited = std::thread::scope(|scope| {
        scope.spawn(|| {
            std::thread::sleep(Duration::from_millis(500));
            stop.store(true, std::sync::atomic::Ordering::Relaxed);
        });
        let watch = Watch::start::<&str>(&[]).unwrap();
        wait_for_vm(&vm, &tree, &logs, &stop, &watch, &mut |_| {}).unwrap()
    });
    assert_eq!(waited, Waited::Stopped);
    assert!(
        start.elapsed() < Duration::from_secs(5),
        "{:?}",
        start.elapsed()
    );
    assert_eq!(calls_of(dir.path()), ["status", "claim"]);
}

/// A wait shorter than the poll of `step::run_in_waits` (a pass every 100 ms). A claim that
/// ends at once ends in wait 1, but the first pass that can see its end comes after the
/// border of wait 1: that is the case of a claim that ends in the last 100 ms of a wait of
/// 10 minutes. The margin: the stand-in claim must end before that pass, 100 ms after its
/// start; it takes a few ms, or 20 ms with its `sleep 0.02`.
const SHORTER_THAN_THE_POLL: Duration = Duration::from_millis(40);

#[test]
fn a_claim_that_fails_before_the_border_keeps_the_number_of_its_wait_and_the_next_wait_has_a_claim()
{
    let dir = tempfile::tempdir().unwrap();
    let vm = stand_in(dir.path(), "exit 1", SHORTER_THAN_THE_POLL);
    let (waited, lines) = waits_of(&vm, dir.path());
    assert_eq!(
        waited,
        Waited::NotCame {
            outcome: AFTER_THE_LAST_WAIT,
            note: "the macOS VM did not answer: exit status 1; wait 10 of 10".to_owned(),
        }
    );
    // Each wait has its own claim, and each failed claim names the wait of its start.
    assert_eq!(wait_lines(&lines), lines_to(10));
    let failed: Vec<String> = (1..=10)
        .map(|i| {
            format!(
                "macos: the claim of wait {i} of 10 failed: exit status 1; the rest of the wait \
                 comes first"
            )
        })
        .collect();
    let seen: Vec<String> = lines
        .iter()
        .filter(|l| l.starts_with("macos: the claim of wait "))
        .cloned()
        .collect();
    assert_eq!(seen, failed);
    let calls = calls_of(dir.path());
    assert_eq!(
        calls.iter().filter(|c| *c == "claim").count(),
        10,
        "{calls:?}"
    );
}

#[test]
fn a_claim_that_gets_the_vm_before_the_border_came_in_its_wait() {
    let dir = tempfile::tempdir().unwrap();
    // The claim runs 20 ms, so the first pass, at its start, does not see its end.
    let vm = stand_in(dir.path(), "sleep 0.02; exit 0", SHORTER_THAN_THE_POLL);
    let (waited, lines) = waits_of(&vm, dir.path());
    assert_eq!(waited, Waited::Came(1));
    assert_eq!(lines, lines_to(1));
}

#[test]
fn the_wait_line_names_the_holder_none_or_the_error_of_the_status() {
    assert_eq!(
        super::wait_line(3, 10, Ok(STATUS.to_owned())),
        "macos: wait 3 of 10 for the VM (holder: sid-other)"
    );
    assert_eq!(
        super::wait_line(1, 10, Ok("readwyn-macos:\n  readwyn-vm  free\n".to_owned())),
        "macos: wait 1 of 10 for the VM (holder: none)"
    );
    assert_eq!(
        super::wait_line(
            2,
            10,
            Err("dc-lease status readwyn-macos: exit status: 1".to_owned())
        ),
        "macos: wait 2 of 10 for the VM (holder: unknown: dc-lease status readwyn-macos: exit \
         status: 1)"
    );
}

#[test]
fn the_record_names_the_wait_of_a_check_that_passed_or_did_not_run() {
    let check = |outcome, note: Option<&str>| Check {
        name: "macos".to_owned(),
        outcome,
        seconds: Some(250),
        note: note.map(str::to_owned),
    };
    let passed = super::with_wait(check(Outcome::Pass, None), 4, 10);
    assert_eq!(
        passed.line(),
        "Land-check: macos pass 250 s (the VM came in wait 4 of 10)"
    );
    let unchecked = super::with_wait(
        check(
            Outcome::NotChecked,
            Some("the build in the macOS VM passed its time limit of 45 min"),
        ),
        2,
        10,
    );
    assert_eq!(
        unchecked.line(),
        "Land-check: macos not-checked 250 s (the build in the macOS VM passed its time limit of \
         45 min; the VM came in wait 2 of 10)"
    );
    // A failed build keeps its note, and the close of the owner keeps the note of its rule.
    assert_eq!(
        super::with_wait(check(Outcome::Fail, None), 2, 10).note,
        None
    );
    let closed = check(Outcome::NotChecked, Some(crate::lease::OWNER_CLOSED));
    assert_eq!(super::with_wait(closed.clone(), 2, 10), closed);
    assert_eq!(came_in(1, 10), "the VM came in wait 1 of 10");
}

/// The macOS check of `vm` for the tree `dir`, with a stop 0.5 s after its start: the check,
/// and the log that the output of the failed check names.
fn stopped_check(vm: &Vm, dir: &Path) -> (Check, std::path::PathBuf) {
    let tree = Git {
        dir: dir.to_owned(),
    };
    let logs = Logs {
        dir: dir.join("logs"),
    };
    let stop = AtomicBool::new(false);
    let check = std::thread::scope(|scope| {
        scope.spawn(|| {
            std::thread::sleep(Duration::from_millis(500));
            stop.store(true, std::sync::atomic::Ordering::Relaxed);
        });
        super::check_in(vm, &tree, "0123abcd", &logs, &stop, &mut |_| {}).unwrap()
    });
    (check, super::log_of_last_step(&logs))
}

#[test]
fn a_stop_during_the_probe_names_the_log_of_the_probe() {
    let dir = tempfile::tempdir().unwrap();
    // The claim gets the VM at once; the probe (`dc-lease run`) does not end.
    let mut vm = stand_in(dir.path(), "exit 0", Duration::from_secs(60));
    let program = dir.path().join("dc-lease");
    let text = std::fs::read_to_string(&program).unwrap();
    ryn_test_rules::script::write(
        &program,
        &text.replacen("exit 0\n", "[ \"$1\" = run ] && exec sleep 30\nexit 0\n", 1),
    );
    vm.command_limit = Duration::from_secs(60);
    let (check, log) = stopped_check(&vm, dir.path());
    assert_eq!(check.outcome, Outcome::Fail);
    assert_eq!(check.note.as_deref(), Some("stopped"));
    assert_eq!(log, dir.path().join("logs/macos-probe.log"));
    assert!(log.exists());
    assert!(calls_of(dir.path()).contains(&"run".to_owned()));
}

#[test]
fn a_stop_during_the_waits_names_the_log_of_the_waits_and_no_log_of_an_earlier_check() {
    let dir = tempfile::tempdir().unwrap();
    // The logs of the probe and of the build of an earlier check.
    std::fs::create_dir_all(dir.path().join("logs")).unwrap();
    for old in ["macos-probe.log", "macos.log"] {
        std::fs::write(dir.path().join("logs").join(old), "an earlier check\n").unwrap();
    }
    let vm = stand_in(dir.path(), "exec sleep 30", Duration::from_secs(60));
    let (check, log) = stopped_check(&vm, dir.path());
    assert_eq!(check.note.as_deref(), Some("stopped"));
    assert_eq!(log, dir.path().join("logs/macos-wait.log"));
    assert!(log.exists());
}

/// The variable that makes [`killed_check_child`] run: the folder of its stand-in.
const KILLED_CHECK: &str = "RYN_LAND_TEST_KILLED_CHECK";

/// The body of the child process of
/// [`a_sigkill_of_ryn_land_ends_its_claim_and_releases_the_lease`]: a check whose claim
/// waits in the queue. It runs only with [`KILLED_CHECK`].
#[test]
fn killed_check_child() {
    let Some(dir) = std::env::var_os(KILLED_CHECK) else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    let claim = format!(
        "echo $$ > '{}'; exec sleep 60",
        dir.join("claim.pid").display()
    );
    let vm = stand_in(&dir, &claim, Duration::from_secs(60));
    let tree = Git { dir: dir.clone() };
    let logs = Logs {
        dir: dir.join("logs"),
    };
    let _ = super::check_in(
        &vm,
        &tree,
        "tip",
        &logs,
        &AtomicBool::new(false),
        &mut |_| {},
    );
}

/// Whether the process `pid` still runs.
fn runs(pid: i32) -> bool {
    // SAFETY: kill(2) with the signal 0 sends nothing: it asks whether `pid` lives.
    unsafe { libc::kill(pid, 0) == 0 }
}

/// The fault of the owner `owner-land-tool-sigkill-leaves-an-orphan-claim-any`: a SIGKILL of
/// `ryn-land` alone runs no drop, so no code ended the claim, and it kept its place in the
/// queue of the VM until its idle limit. The watch of the check ends it and releases the
/// lease.
#[test]
fn a_sigkill_of_ryn_land_ends_its_claim_and_releases_the_lease() {
    let dir = tempfile::tempdir().unwrap();
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "macos::tests::killed_check_child", "--nocapture"])
        .env(KILLED_CHECK, dir.path())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let pid_file = dir.path().join("claim.pid");
    let start = Instant::now();
    let claim: i32 = loop {
        if let Some(pid) = std::fs::read_to_string(&pid_file)
            .ok()
            .and_then(|text| text.trim().parse().ok())
        {
            break pid;
        }
        assert!(
            start.elapsed() < Duration::from_secs(30),
            "the claim did not start"
        );
        std::thread::sleep(Duration::from_millis(50));
    };
    // SIGKILL of the check alone, as of the PID of `ryn-land`.
    child.kill().unwrap();
    child.wait().unwrap();
    let start = Instant::now();
    while (runs(claim) || !calls_of(dir.path()).contains(&"release".to_owned()))
        && start.elapsed() < Duration::from_secs(20)
    {
        std::thread::sleep(Duration::from_millis(50));
    }
    let orphan = runs(claim);
    if orphan {
        // SAFETY: as in `runs`; the claim of this test, which no other process reaps.
        unsafe {
            libc::kill(claim, libc::SIGKILL);
        }
    }
    assert!(
        !orphan,
        "the claim {claim} still runs after the SIGKILL of the check"
    );
    assert_eq!(
        calls_of(dir.path()),
        ["status", "claim", "release"],
        "the lease went back once"
    );
}
