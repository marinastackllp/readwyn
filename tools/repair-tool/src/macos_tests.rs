use std::os::unix::process::CommandExt as _;
use std::path::Path;
use std::process::Command;

use super::*;
use crate::detectors::tests::context;
use crate::finding::Observation;

/// A stand-in `dc-lease` in `dir` that writes each call to `dir/calls`. Its claim runs
/// `claim` (a shell command), and each other command prints a line of a held slot.
fn stand_in(dir: &Path, claim: &str) -> String {
    let fake = dir.join("dc-lease");
    ryn_test_rules::script::write(
        &fake,
        &format!(
            "#!/bin/sh\necho \"$*\" >> '{}'\nif [ \"$1\" = claim ]; then {claim}; fi\n\
             echo \"readwyn-vm  other  held\"\n",
            dir.join("calls").display()
        ),
    );
    fake.to_string_lossy().into_owned()
}

/// The context of a test in `dir`, with the stand-in `dc-lease` whose claim runs `claim`.
fn context_with(dir: &Path, claim: &str) -> Context {
    Context {
        dc_lease: stand_in(dir, claim),
        ..context(dir)
    }
}

/// The ids of the findings of `outcome` without the fault of `ryn-journeys list`: the
/// temporary folder of a test has no workspace.
fn part_ids(outcome: &Outcome) -> Vec<String> {
    outcome
        .found
        .iter()
        .map(Observation::id)
        .filter(|id| id != "journeys-list-any")
        .collect()
}

/// The ids of the not-run findings of each part.
const EACH_PART: [&str; 6] = [
    "journeys-run-macos-not-run",
    "macos-clippy-clippy-macos-not-run",
    "macos-tests-convert-run-macos-not-run",
    "macos-tests-core-run-macos-not-run",
    "macos-tests-3d-run-macos-not-run",
    "macos-tests-rest-run-macos-not-run",
];

#[test]
fn a_full_host_disk_gives_a_not_run_finding_of_each_part() {
    let dir = tempfile::tempdir().expect("temp");
    let outcome = macos(
        &context_with(dir.path(), "exit 1"),
        Some("the disk of the host has 3 GiB free"),
    );
    let ids: Vec<String> = outcome.found.iter().map(Observation::id).collect();
    assert_eq!(ids, EACH_PART);
    assert!(outcome.found.iter().all(|f| f.kind == Kind::NotRun));
    // No pass: no part claimed, so the run does not know that the pool is open.
    assert_eq!(outcome.passed, []);
}

#[test]
fn a_macos_vm_without_a_lease_in_the_limit_gives_a_not_run_finding_of_each_part() {
    let dir = tempfile::tempdir().expect("temp");
    std::fs::create_dir_all(dir.path().join("logs")).expect("logs");
    // The claim waits for ever, as the claim of a slot that another session holds.
    let outcome = macos(&context_with(dir.path(), "sleep 600"), None);
    assert_eq!(part_ids(&outcome), EACH_PART);
    // The journeys take no lease here: the batch of `ryn-journeys` takes its own holds.
    let clippy = outcome.found.iter().find(|f| f.detector == "macos-clippy");
    let why = clippy.expect("clippy").output.join(" ");
    assert!(why.contains("no lease of readwyn-macos"), "{why}");
    assert!(why.contains("readwyn-vm  other  held"), "{why}");
    // The message names the real time of the wait: 1 s, the `mac_wait` of the context.
    assert!(why.contains("after a wait of 1 s"), "{why}");
    assert!(
        outcome
            .found
            .iter()
            .filter(|f| f.detector != "journeys")
            .all(|f| f.cause == Some(crate::finding::Cause::Machine))
    );
}

#[test]
fn no_part_starts_later_than_the_part_limit_before_the_end_of_the_macos_time() {
    let dir = tempfile::tempdir().expect("temp");
    let logs = dir.path().join("logs");
    std::fs::create_dir_all(&logs).expect("logs");
    // A macOS time shorter than one part: a part that started now would end after it.
    let total = PART_LIMIT - Duration::from_secs(1);
    let start = Instant::now();
    let outcome = macos_within(&context_with(dir.path(), "exit 1"), None, total);
    assert!(start.elapsed() < Duration::from_secs(5));
    assert_eq!(part_ids(&outcome), EACH_PART);
    for part in outcome.found.iter().filter(|f| f.detector != "journeys") {
        let why = part.output.join(" ");
        assert!(why.contains("the macOS time of the run ended"), "{why}");
    }
    // No claim of the VM: no command of a part wrote a log.
    let ran: Vec<String> = std::fs::read_dir(&logs)
        .expect("logs")
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("macos-claim"))
        .collect();
    assert!(ran.is_empty(), "{ran:?}");
}

/// The decision of the owner of 2026-12-21: the part `rest` of the tests holds the VM up to
/// 1 hour, each other part 20 minutes. With a macOS time of 30 minutes, each part of 20
/// minutes claims the VM, and the part `rest` does not start: it would end after the time.
#[test]
fn the_part_rest_of_the_tests_starts_no_later_than_one_hour_before_the_end_of_the_macos_time() {
    let dir = tempfile::tempdir().expect("temp");
    std::fs::create_dir_all(dir.path().join("logs")).expect("logs");
    let outcome = macos_within(
        &context_with(dir.path(), "exit 1"),
        None,
        Duration::from_secs(30 * 60),
    );
    assert_eq!(part_ids(&outcome), EACH_PART);
    for part in outcome.found.iter().filter(|f| f.detector != "journeys") {
        let why = part.output.join(" ");
        if part.name == "rest/run" {
            assert!(why.contains("the macOS time of the run ended"), "{why}");
            assert!(why.contains("60 minutes before its end"), "{why}");
        } else {
            assert!(
                why.contains("no lease of readwyn-macos"),
                "{}: {why}",
                part.name
            );
        }
    }
}

/// A hold of the part `rest` keeps its time after 20 minutes: its commands and the
/// watchdog in the VM get the time up to 1 hour. A hold of another part has no time left.
#[test]
fn a_hold_of_the_part_rest_has_time_left_after_20_minutes_and_ends_within_1_hour() {
    let dir = tempfile::tempdir().expect("temp");
    let context = context(dir.path());
    let hold_of = |limit: Duration, held: Duration| Hold {
        context: &context,
        part: "tests rest".into(),
        limit,
        start: Instant::now() - held,
        waited: 0,
        released: true,
        closed: std::cell::Cell::new(false),
    };
    let rest = hold_of(REST_LIMIT, PART_LIMIT);
    let left = rest.left();
    assert!(left > Duration::from_secs(35 * 60), "{left:?}");
    assert!(left <= REST_LIMIT - PART_LIMIT - END_RESERVE, "{left:?}");
    assert_eq!(rest.clean_limit(), CLEAN_LIMIT);
    assert_eq!(hold_of(PART_LIMIT, PART_LIMIT).left(), Duration::ZERO);
    assert_eq!(hold_of(REST_LIMIT, REST_LIMIT).left(), Duration::ZERO);
    let why = hold_of(REST_LIMIT, REST_LIMIT).why_not_ended("the tests", &rest.no_time("x"));
    assert!(why.text.contains("60 minutes at most"), "{}", why.text);
}

/// A context in `dir` whose run of `tools/repair detect` started `ago` before now, with a
/// stand-in `dc-lease` whose claim passes.
fn started_ago(dir: &Path, ago: Duration) -> Context {
    std::fs::create_dir_all(dir.join("logs")).expect("logs");
    Context {
        started: Instant::now().checked_sub(ago).expect("uptime"),
        ..context_with(dir, "true")
    }
}

/// The run started so long ago that `left` is left before `run_end`.
fn ago_for(left: Duration) -> Duration {
    RUN_TIME - RUN_RESERVE - left
}

/// The limit of the hold of a part with `limit` and `least`, or why the part got none.
fn hold_limit(context: &Context, limit: Duration, least: Duration) -> Result<Duration, String> {
    let deadline = Instant::now() + MACOS_TIME;
    match Hold::take(context, "tests x", limit, least, deadline, None) {
        Ok(hold) => Ok(hold.limit),
        Err(Taken::Not(why)) => Err(why.text),
        Err(Taken::Closed) => Err("closed".into()),
    }
}

/// The claims of the stand-in `dc-lease` in `dir`.
fn claims(dir: &Path) -> usize {
    verbs(dir).iter().filter(|v| v.starts_with("claim")).count()
}

#[test]
fn the_part_rest_holds_the_vm_the_whole_hour_when_the_run_started_a_short_time_ago() {
    let dir = tempfile::tempdir().expect("temp");
    let context = started_ago(dir.path(), Duration::from_secs(60));
    assert_eq!(hold_limit(&context, REST_LIMIT, REST_LEAST), Ok(REST_LIMIT));
    assert_eq!(claims(dir.path()), 1);
}

/// On a day when the earlier parts take long, the part `rest` gets less than 1 hour: the
/// run ends at 2 hours, and a run that the end of its background task stops records no
/// macOS result.
#[test]
fn the_part_rest_holds_the_vm_until_the_end_of_the_run_when_that_end_is_near() {
    let dir = tempfile::tempdir().expect("temp");
    let left = Duration::from_secs(30 * 60);
    let context = started_ago(dir.path(), ago_for(left));
    let limit = hold_limit(&context, REST_LIMIT, REST_LEAST).expect("a hold");
    // The hold ends at the end of the run: the claim came after `left` was measured.
    assert!(limit <= left, "{limit:?}");
    assert!(limit > left - Duration::from_secs(60), "{limit:?}");
}

#[test]
fn the_part_rest_does_not_claim_the_vm_when_the_end_of_the_run_is_too_near() {
    let dir = tempfile::tempdir().expect("temp");
    let context = started_ago(dir.path(), ago_for(Duration::from_secs(10 * 60)));
    let why = hold_limit(&context, REST_LIMIT, REST_LEAST).expect_err("no hold");
    assert!(
        why.contains("the end of the run of tools/repair detect was too near"),
        "{why}"
    );
    assert!(why.contains("2 hours at most"), "{why}");
    assert!(why.contains("20 minutes at least"), "{why}");
    // The message is not the one of the 60 minutes of the part.
    assert!(!why.contains("60 minutes"), "{why}");
    assert_eq!(claims(dir.path()), 0);
}

/// The other parts keep their 20 minutes, and start only with 20 minutes before the end of
/// the run: a part that the end of the run would stop loses each macOS result of the run.
#[test]
fn the_other_parts_hold_the_vm_20_minutes_and_start_only_with_20_minutes_before_the_end_of_the_run()
{
    // The run started now, and the run started 30 minutes before its end.
    for ago in [Duration::ZERO, ago_for(Duration::from_secs(30 * 60))] {
        let dir = tempfile::tempdir().expect("temp");
        let context = started_ago(dir.path(), ago);
        for group in TEST_GROUPS.iter().filter(|g| g.name != "rest") {
            assert_eq!(group.least, PART_LIMIT, "{}", group.name);
            assert_eq!(
                hold_limit(&context, group.limit, group.least),
                Ok(PART_LIMIT),
                "{}",
                group.name
            );
        }
        assert_eq!(hold_limit(&context, PART_LIMIT, PART_LIMIT), Ok(PART_LIMIT));
    }
    let dir = tempfile::tempdir().expect("temp");
    let context = started_ago(dir.path(), ago_for(Duration::from_secs(19 * 60)));
    let why = hold_limit(&context, PART_LIMIT, PART_LIMIT).expect_err("no hold");
    assert!(why.contains("was too near"), "{why}");
    assert_eq!(claims(dir.path()), 0);
}

/// Only the part `rest` holds the VM longer than 20 minutes, and the macOS time of a run is
/// the sum of the limits of its parts: clippy and each group of the tests.
#[test]
fn only_the_part_rest_holds_the_vm_longer_than_20_minutes_and_the_macos_time_holds_each_part() {
    for group in TEST_GROUPS {
        let limit = if group.name == "rest" {
            REST_LIMIT
        } else {
            PART_LIMIT
        };
        assert_eq!(group.limit, limit, "{}", group.name);
    }
    assert_eq!(REST_LIMIT, Duration::from_secs(60 * 60));
    assert_eq!(PART_LIMIT, Duration::from_secs(20 * 60));
    let parts: Duration = TEST_GROUPS.iter().map(|group| group.limit).sum();
    assert_eq!(MACOS_TIME, PART_LIMIT + parts);
}

#[test]
fn each_package_of_the_groups_of_the_tests_is_a_package_of_the_workspace() {
    let Some(root) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    let out = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args(["metadata", "--no-deps", "--format-version", "1"])
        .current_dir(&root)
        .output()
        .expect("cargo metadata");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let metadata: serde_json::Value = serde_json::from_slice(&out.stdout).expect("json");
    let names: Vec<&str> = metadata["packages"]
        .as_array()
        .expect("packages")
        .iter()
        .filter_map(|p| p["name"].as_str())
        .collect();
    assert!(names.contains(&"ryn-repo-rules"), "{names:?}");
    for group in TEST_GROUPS {
        for package in group.packages {
            let group = group.name;
            assert!(names.contains(package), "{group}: {package} is no package");
        }
    }
}

#[test]
fn the_last_group_of_the_tests_is_the_rest_of_the_workspace() {
    let rest = group_packages(&[]);
    assert!(
        rest.starts_with("--workspace --exclude ryn-repo-rules"),
        "{rest}"
    );
    for group in TEST_GROUPS {
        for package in group.packages {
            assert!(rest.contains(&format!("--exclude {package}")), "{rest}");
        }
    }
    // The baseline of calibre runs in a group that ends inside one hold, not in the rest.
    assert!(rest.contains("--exclude ryn-pdf-eval"), "{rest}");
    assert_eq!(group_packages(&["ryn-a", "ryn-b"]), "-p ryn-a -p ryn-b");
    let command = group_command(&["ryn-core"]);
    assert!(
        command.ends_with("test -p ryn-core --no-fail-fast"),
        "{command}"
    );
}

/// Runs `script` under the watchdog in its own process group, so that the `kill -TERM 0` of
/// the watchdog ends only the processes of the test, never the test runner. The standard
/// library makes the group (`setpgid(2)`), because macOS has no program `setsid`.
fn run_watched(script: &str, limit: Duration) -> (String, Duration) {
    let start = Instant::now();
    let out = Command::new("sh")
        .args(["-c", &watched(script, limit)])
        .process_group(0)
        .output()
        .expect("sh");
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        start.elapsed(),
    )
}

#[test]
fn a_command_within_its_limit_gives_its_status() {
    let (out, took) = run_watched("echo hello; false", Duration::from_secs(30));
    assert_eq!(parse::status(&out), Some(1), "{out}");
    assert!(out.contains("hello"), "{out}");
    // The watchdog does not keep the output open.
    assert!(took < Duration::from_secs(10), "{took:?}");
}

/// The processes of the process group `group` that are still alive after the end of its
/// leader. `ps -A -o pid=,pgid=` gives the same columns on macOS and on Linux. A process
/// that got its signal can take a short time to end, so the list must stay empty for a
/// moment, not only once.
fn processes_left_in(group: u32) -> Vec<String> {
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        let out = Command::new("ps")
            .args(["-A", "-o", "pid=,pgid=,stat=,args="])
            .output()
            .expect("ps");
        let left: Vec<String> = String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter(|line| {
                let mut columns = line.split_whitespace();
                let pgid = columns.nth(1).and_then(|p| p.parse::<u32>().ok());
                // A zombie (`Z`) holds no resource and goes when init reaps it.
                let zombie = columns.next().is_some_and(|stat| stat.starts_with('Z'));
                pgid == Some(group) && !zombie
            })
            .map(str::to_owned)
            .collect();
        if left.is_empty() || Instant::now() > deadline {
            return left;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

#[test]
fn a_command_within_its_limit_leaves_no_process_of_its_watchdog() {
    // owner-repair-watchdog-leaves-its-sleep-process-any: `kill $watchdog` ended the subshell
    // of the watchdog and not its `sleep`, which stayed until the limit.
    let child = Command::new("sh")
        .args(["-c", &watched("echo hello", Duration::from_secs(30))])
        .process_group(0)
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("sh");
    let group = child.id();
    let out = child.wait_with_output().expect("sh");
    assert_eq!(
        parse::status(&String::from_utf8_lossy(&out.stdout)),
        Some(0)
    );
    let left = processes_left_in(group);
    assert!(left.is_empty(), "left in the group: {left:?}");
    // As in the VM: `perl` gives the shell its own group, with the number of the shell.
    let child = Command::new("sh")
        .args([
            "-c",
            &in_own_group("sh -c", "exit 3", Duration::from_secs(30)),
        ])
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("sh");
    let group = child.id();
    let out = child.wait_with_output().expect("sh");
    assert_eq!(
        parse::status(&String::from_utf8_lossy(&out.stdout)),
        Some(3)
    );
    let left = processes_left_in(group);
    assert!(left.is_empty(), "left in the group: {left:?}");
}

#[test]
fn the_watchdog_ends_a_command_and_its_children_at_the_limit() {
    let dir = tempfile::tempdir().expect("temp");
    let child_mark = dir.path().join("child");
    // A child that would write its mark after 4 s: the watchdog ends it at 1 s.
    let script = format!("(sleep 4; touch {}) & sleep 30", child_mark.display());
    let (out, took) = run_watched(&script, Duration::from_secs(1));
    assert_eq!(parse::status(&out), None, "no status line: {out}");
    assert!(took < Duration::from_secs(10), "{took:?}");
    std::thread::sleep(Duration::from_secs(5));
    assert!(!child_mark.exists(), "the child of the command ended too");
}

#[test]
fn the_watchdog_of_the_vm_ends_only_the_processes_of_its_script() {
    // As in the VM, without `setsid`: the command shares the process group of this test
    // until `perl` gives it its own. A watchdog of the wrong group would end this test.
    let start = Instant::now();
    let out = Command::new("sh")
        .args([
            "-c",
            &in_own_group("sh -c", "sleep 30", Duration::from_secs(1)),
        ])
        .output()
        .expect("sh");
    let out = String::from_utf8_lossy(&out.stdout).into_owned();
    assert_eq!(parse::status(&out), None, "no status line: {out}");
    assert!(start.elapsed() < Duration::from_secs(10));
    let out = Command::new("sh")
        .args([
            "-c",
            &in_own_group("sh -c", "exit 3", Duration::from_secs(30)),
        ])
        .output()
        .expect("sh");
    assert_eq!(
        parse::status(&String::from_utf8_lossy(&out.stdout)),
        Some(3)
    );
}

#[test]
fn the_watchdog_names_no_variable_that_zsh_reads_only() {
    // zsh in the VM refused `status=$?` ("read-only variable: status") on 2026-12-18.
    let script = watched("true", Duration::from_secs(5));
    for name in ["status=", "pipestatus=", "ERRNO=", "HISTCMD="] {
        assert!(!script.contains(name), "{name} in {script}");
    }
}

/// The line of `dc-lease status readwyn-macos` of a pool that the owner closed.
const CLOSED_LINE: &str =
    "closed since 2026-12-19 08:00:00 UTC (3 min) by user@machine, with --now: a test";

/// The status of the pool closed with [`CLOSED_LINE`].
fn closed_status() -> String {
    format!("readwyn-macos:\n  {CLOSED_LINE}\n  readwyn-vm  free")
}

#[test]
fn a_closed_macos_pool_gives_one_not_run_finding_and_runs_no_command() {
    let dir = tempfile::tempdir().expect("temp");
    let logs = dir.path().join("logs");
    std::fs::create_dir_all(&logs).expect("logs");
    let context = Context {
        macos_closed: Some(CLOSED_LINE.to_owned()),
        ..context(dir.path())
    };
    let outcome = macos(&context, None);
    let ids: Vec<String> = outcome.found.iter().map(Observation::id).collect();
    assert_eq!(ids, ["macos-closed-macos-not-run"]);
    let found = &outcome.found[0];
    let why = found.output.join(" ");
    assert!(why.contains("the owner closed the macOS VM"), "{why}");
    assert!(why.contains(CLOSED_LINE), "{why}");
    assert_eq!(found.cause, Some(crate::finding::Cause::Machine));
    assert_eq!(found.command, "dc-lease status readwyn-macos");
    assert!(outcome.passed.is_empty());
    // Each command of a detector writes its log: no log, no call of `dc-lease`.
    let ran: Vec<_> = std::fs::read_dir(&logs).expect("logs").flatten().collect();
    assert!(ran.is_empty(), "{ran:?}");
}

#[test]
fn a_test_of_a_group_keeps_the_name_without_the_group_and_its_pass_confirms_it() {
    let log = "     Running unittests src/lib.rs (target/debug/deps/ryn_core-0123abcd)\n\
               running 2 tests\n\
               test a::works ... ok\n\
               test a::fails ... FAILED\n\
               test result: FAILED. 1 passed; 1 failed\n\
               ryn-repair: status 101\n";
    let outcome = test_results("cargo test -p ryn-core", "core/run", log, 101, &[]);
    let names: Vec<&str> = outcome.found.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["ryn_core a::fails"]);
    let Pass { names: passed, .. } = &outcome.passed[0];
    assert_eq!(
        passed,
        &crate::store::Names::These(vec!["ryn_core a::works".into(), "core/run".into()])
    );
}

/// The packages of a stand-in workspace: `ryn-core` is in the group `core`, `ryn-convert` in
/// the group `convert`, the others in the group `rest`, and both `ryn-core` and `ryn-client`
/// have a test binary `checks`.
fn stand_in_members() -> Vec<crate::parse::Member> {
    let member = |name: &str, targets: &[&str]| crate::parse::Member {
        name: name.into(),
        folder: format!("crates/{name}"),
        targets: targets.iter().map(|t| (*t).to_owned()).collect(),
    };
    vec![
        member("ryn-land", &["ryn_land", "ryn_land"]),
        member(
            "ryn-client",
            &["ryn_client", "device_through_another_mac", "checks"],
        ),
        member("ryn-crash", &["crashed"]),
        member("ryn-core", &["ryn_core", "checks"]),
        member("ryn-convert", &["ryn_convert"]),
        member("ryn-repo-rules", &["ryn_repo_rules"]),
    ]
}

#[test]
fn the_binaries_of_a_group_are_only_its_own() {
    let members = stand_in_members();
    let rest = group_binaries(&[], &members);
    assert_eq!(
        rest,
        [
            "ryn_land",
            "ryn_client",
            "device_through_another_mac",
            "crashed"
        ]
    );
    assert_eq!(group_binaries(&["ryn-core"], &members), ["ryn_core"]);
    assert_eq!(
        group_binaries(&["ryn-convert", "ryn-pdf-eval"], &members),
        ["ryn_convert"]
    );
}

/// A stand-in state folder with an `open` finding of `macos-tests` with no attempt for each
/// test of `open`, and a `landed` finding (landing `l1`) for each test of `landed`. Then one
/// run of the group of `packages` with the output `log` and the status `status`, on a commit
/// that holds `l1`. Gives the store, the tally of the run, and the id of a test.
fn after_a_run_of_a_group(
    packages: &[&str],
    open: &[&str],
    landed: &[&str],
    log: &str,
    status: i32,
) -> (
    tempfile::TempDir,
    crate::store::Store,
    crate::store::Tally,
    impl Fn(&str) -> String + use<>,
) {
    let dir = tempfile::tempdir().expect("temp");
    let store = crate::store::Store::open(dir.path()).expect("store");
    let command = group_command(packages);
    let finding = move |name: &str| {
        Observation::new(
            "macos-tests",
            Kind::Fault,
            "macos",
            name,
            &group_command(&[]),
        )
        .with_output(vec![format!("---- {name} stdout ----")])
    };
    let first = crate::store::Run {
        main: "c1".into(),
        now: "t1".into(),
        found: open.iter().chain(landed).map(|n| finding(n)).collect(),
        passed: vec![],
    };
    store.record(&first, &|_, _| false).expect("first run");
    let id = move |name: &str| finding(name).id();
    for name in landed {
        let branch = format!("repair/{}", id(name));
        store.start(&id(name), &branch, "t").expect("start");
        store
            .landed(&id(name), "l1", "t", &|_| {
                Ok(crate::store::Changes::default())
            })
            .expect("landed");
    }
    let own = group_binaries(packages, &stand_in_members());
    let outcome = test_results(&command, "group/run", log, status, &own);
    let second = crate::store::Run {
        main: "c2".into(),
        now: "t2".into(),
        found: outcome.found,
        passed: outcome.passed,
    };
    let tally = store.record(&second, &|_, _| true).expect("second run");
    (dir, store, tally, id)
}

/// The output of a run of the group `rest`, in the form of the log of 2026-12-22, with the
/// test lines `tests` of the lib of `ryn_land` and its result line `ryn_land_result`.
fn rest_log(tests: &str, ryn_land_result: &str, end: &str) -> String {
    format!(
        "\
     Running unittests src/lib.rs (/Users/admin/readwyn-check/target/repair-tests/debug/deps/ryn_land-964b418f04b3bad3)

{tests}
{ryn_land_result}

     Running unittests src/main.rs (/Users/admin/readwyn-check/target/repair-tests/debug/deps/ryn_land-f6907619a7818e6d)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/device_through_another_mac.rs (/Users/admin/readwyn-check/target/repair-tests/debug/deps/device_through_another_mac-5be04ed96169d277)

running 1 test
test a_second_send_keeps_a_decomposed_name ... ignored, APFS finds a name in any Unicode form by design

test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 16.70s

     Running tests/checks/main.rs (/Users/admin/readwyn-check/target/repair-tests/debug/deps/checks-0123abcd)

running 4 tests

test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
{end}"
    )
}

const GONE: &str = "ryn_land tests::a_disk_with_space_builds_without_a_note";
const IGNORED: &str = "device_through_another_mac a_second_send_keeps_a_decomposed_name";
const OTHER_GROUP: &str = "checks core::gone";
const NAMED: &str = "ryn_land tests::passes_again";

/// Owner finding `owner-repair-finding-of-a-test-that-no-longer-runs-never-ends-any`: a
/// finding of a test that is gone (renamed) stayed `open`, and a landed finding of a test that
/// its repair made `ignored` stayed `landed`, after each run of the group `rest` of
/// 2026-12-22, because a run passed only the tests that it named `ok`. A run of the group
/// with status 0 confirms them now. A test of a binary name of another group stays as it is.
#[test]
fn a_group_that_ran_to_its_end_confirms_a_test_that_is_ignored_or_gone() {
    let log = rest_log(
        "running 2 tests\n\
         test tests::a_disk_with_space_builds_and_the_note_names_only_the_wait ... ok\n\
         test tests::passes_again ... ok",
        "test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.63s",
        "ryn-repair: status 0\n",
    );
    let open = [GONE, OTHER_GROUP, NAMED];
    let (_dir, store, tally, id) = after_a_run_of_a_group(&[], &open, &[IGNORED], &log, 0);
    let mut confirmed = tally.confirmed.clone();
    confirmed.sort();
    let mut expected = vec![id(GONE), id(IGNORED), id(NAMED)];
    expected.sort();
    assert_eq!(confirmed, expected);

    let record = |name: &str| store.need(&id(name)).expect("record");
    let note = |name: &str| record(name).notes.last().cloned().unwrap_or_default();
    assert!(note(GONE).contains("without a repair"), "{}", note(GONE));
    assert!(note(GONE).contains("ignored or gone"), "{}", note(GONE));
    assert!(
        note(IGNORED).contains("holds the landing l1"),
        "{}",
        note(IGNORED)
    );
    assert!(
        note(IGNORED).contains("ignored or gone"),
        "{}",
        note(IGNORED)
    );
    assert!(!note(NAMED).contains("ignored or gone"), "{}", note(NAMED));
    assert_eq!(record(OTHER_GROUP).state, crate::finding::State::Open);
}

/// A run of the group with another status than 0 (a test failed, a binary crashed) passes no
/// binary: it confirms only the tests that it named `ok`, and finds each failed test again.
#[test]
fn a_run_of_a_group_with_a_failure_confirms_only_the_tests_that_it_named() {
    let fails = "ryn_land tests::still_fails";
    let crashed = "crashed a_test";
    let log = rest_log(
        "running 3 tests\n\
         test tests::a_disk_with_space_builds_and_the_note_names_only_the_wait ... ok\n\
         test tests::passes_again ... ok\n\
         test tests::still_fails ... FAILED\n\nfailures:\n    tests::still_fails",
        "test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.63s",
        "     Running tests/crashed.rs (/Users/admin/readwyn-check/target/repair-tests/debug/deps/crashed-0123abcd)\n\n\
         running 1 test\n\
         error: test failed, to rerun pass `-p ryn-crash --test crashed`\n\
         ryn-repair: status 101\n",
    );
    let open = [GONE, fails, crashed, NAMED];
    let (_dir, store, tally, id) = after_a_run_of_a_group(&[], &open, &[IGNORED], &log, 101);
    assert_eq!(tally.confirmed, [id(NAMED)]);
    assert_eq!(tally.again, [id(fails)]);
    for name in [GONE, crashed] {
        assert_eq!(
            store.need(&id(name)).expect("record").state,
            crate::finding::State::Open,
            "{name}"
        );
    }
    assert_eq!(
        store.need(&id(IGNORED)).expect("record").state,
        crate::finding::State::Landed
    );
}

/// The start of a run of `ryn_convert` in the form of the log of the group `convert` of
/// 2026-12-22 (lines 218 to 227): a test starts a child test process with a filter, which
/// writes to the same output.
const CHILD_START: &str = "\
     Running unittests src/lib.rs (/Users/admin/readwyn-check/target/repair-tests/debug/deps/ryn_convert-0123abcd)

running 3 tests
test a::first ... ok

running 1 test
";

/// The review of the repair of the owner finding
/// `owner-repair-finding-of-a-test-that-no-longer-runs-never-ends-any`: the line of a child
/// test process joined the line `FAILED` of the parent, so the run did not find the failed
/// test, and the result line of the parent made the binary count as ended. The binary gets no
/// pass, and the finding stays `open`.
#[test]
fn a_test_that_fails_after_a_joined_line_of_a_child_stays_open() {
    let still = "ryn_convert a::still_fails";
    let log = format!(
        "{CHILD_START}\
test a::child ... test a::still_fails ... FAILED
ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.14s

failures:
    a::still_fails

test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.10s
ryn-repair: status 101
"
    );
    let packages = ["ryn-convert", "ryn-pdf-eval"];
    let (_dir, store, tally, id) = after_a_run_of_a_group(&packages, &[still], &[], &log, 101);
    assert!(tally.confirmed.is_empty(), "{:?}", tally.confirmed);
    assert_eq!(
        store.need(&id(still)).expect("record").state,
        crate::finding::State::Open
    );
}

/// The same review: the child printed its result line, then the parent aborted and printed
/// none, so a test that never ran counted as gone. The binary gets no pass.
#[test]
fn a_test_that_a_crash_after_a_child_kept_from_running_stays_open() {
    let not_reached = "ryn_convert a::not_reached";
    let log = format!(
        "{CHILD_START}\
test a::child ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.14s

thread 'a::deep' has overflowed its stack
fatal runtime error: stack overflow, aborting
error: test failed, to rerun pass `-p ryn-convert --lib`
ryn-repair: status 101
"
    );
    let packages = ["ryn-convert", "ryn-pdf-eval"];
    let (_dir, store, tally, id) =
        after_a_run_of_a_group(&packages, &[not_reached], &[], &log, 101);
    assert!(tally.confirmed.is_empty(), "{:?}", tally.confirmed);
    assert_eq!(
        store.need(&id(not_reached)).expect("record").state,
        crate::finding::State::Open
    );
}

/// The second review of the same repair: a part of a child test process joined the whole
/// line `FAILED` of the parent (form A: the start of the result line of the child; form B: the
/// `ok` of the child, after an ignored line of the parent that took the name of the child), so
/// the run did not find `ryn_convert a::q` again. The binary gets no pass, and the finding
/// stays `open`.
#[test]
fn a_test_that_fails_after_a_part_of_a_child_stays_open() {
    let q = "ryn_convert a::q";
    let form_a = format!(
        "{CHILD_START}test a::c ... ok\n\ntest result: test a::q ... FAILED\n\
         ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out\ntest a::c ... ok\n\n\
         failures:\n    a::q\n\n\
         test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out\n\
         ryn-repair: status 101\n"
    );
    let form_b = "     Running unittests src/lib.rs (/Users/admin/readwyn-check/target/repair-tests/debug/deps/ryn_convert-0123abcd)\n\n\
         running 4 tests\ntest a::first ... ok\n\nrunning 1 test\n\
         test a::i ... ignoredtest a::c ... \noktest a::q ... FAILED\n\n\
         test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out\n\
         test a::c ... ok\n\nfailures:\n    a::q\n\n\
         test result: FAILED. 2 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out\n\
         ryn-repair: status 101\n"
        .to_owned();
    let packages = ["ryn-convert", "ryn-pdf-eval"];
    for log in [form_a, form_b] {
        let (_dir, store, tally, id) = after_a_run_of_a_group(&packages, &[q], &[], &log, 101);
        assert!(tally.confirmed.is_empty(), "{:?}: {log}", tally.confirmed);
        assert_eq!(
            store.need(&id(q)).expect("record").state,
            crate::finding::State::Open
        );
    }
}

/// The start of a run of 3 tests of `ryn_convert`.
const CONVERT_START: &str = "     Running unittests src/lib.rs (/Users/admin/readwyn-check/target/repair-tests/debug/deps/ryn_convert-0123abcd)\n\n\
                             running 3 tests\ntest a::first ... ok\n";

/// The third review of the same repair: a carriage return and spaces after `FAILED` (T2), and
/// a part of a child before the line `FAILED` with a line `FAILED` of the child (T8), hid the
/// failed test from `failed_tests`, while the run counted as ended. The run ends with status
/// 101 and libtest calls it `FAILED`: no pass, and the finding stays `open`.
#[test]
fn a_hidden_failure_confirms_nothing() {
    let q = "ryn_convert a::q";
    let end = "\nfailures:\n    a::q\n\n\
               test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out\n\
               ryn-repair: status 101\n";
    let t2 = format!("{CONVERT_START}test a::q ... FAILED\r    \r\ntest a::c ... ok\n{end}");
    let t8 = format!(
        "{CONVERT_START}progress 50%test a::q ... FAILED\ntest fixture::x ... FAILED\n\
         test a::c ... ok\n{end}"
    );
    let packages = ["ryn-convert", "ryn-pdf-eval"];
    for log in [t2, t8] {
        let (_dir, store, tally, id) = after_a_run_of_a_group(&packages, &[q], &[], &log, 101);
        assert!(tally.confirmed.is_empty(), "{:?}: {log}", tally.confirmed);
        assert_eq!(
            store.need(&id(q)).expect("record").state,
            crate::finding::State::Open
        );
    }
}

/// The same review (T15): a whole result line of another process, then a crash. The run gives
/// no pass of the binary.
#[test]
fn a_crash_after_a_result_line_passes_no_binary() {
    let log = format!(
        "{CONVERT_START}test a::c ... ok\ntest a::q ... ok\n\n\
         test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n\n\
         thread 'a::deep' has overflowed its stack\nfatal runtime error: stack overflow, aborting\n\
         error: test failed, to rerun pass `-p ryn-convert --lib`\nryn-repair: status 101\n"
    );
    let outcome = test_results("c", "convert/run", &log, 101, &["ryn_convert".into()]);
    assert!(
        outcome
            .passed
            .iter()
            .all(|p| !matches!(p.names, crate::store::Names::Binaries(_))),
        "{:?}",
        outcome.passed
    );
}

#[test]
fn a_script_with_single_quotes_runs_unchanged_under_the_watchdog() {
    // `ryn_land::macos::build_script` has single quotes.
    let script = "echo 'a  b'; echo \"it's\"; sh -c 'exit 4'";
    let out = Command::new("sh")
        .args([
            "-c",
            &in_own_group("sh -c", script, Duration::from_secs(30)),
        ])
        .output()
        .expect("sh");
    let out = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(out.starts_with("a  b\nit's\n"), "{out}");
    assert_eq!(parse::status(&out), Some(4), "{out}");
}

#[test]
fn the_script_of_the_cleanup_runs_under_the_watchdog_of_the_vm() {
    // The scripts of `ryn_land::macos::space` are here-documents of `/bin/sh`: in the
    // subshell of the watchdog they keep their lines and give the status line after them.
    use ryn_land::macos::space::{STAND_IN_MARKER, Where, probe_script};
    let folder = tempfile::tempdir().expect("temp");
    std::fs::write(folder.path().join(STAND_IN_MARKER), "").expect("marker");
    let place = Where::StandIn(folder.path().to_path_buf());
    let out = Command::new("sh")
        .args([
            "-c",
            &in_own_group("sh -c", &probe_script(&place), Duration::from_secs(30)),
        ])
        .output()
        .expect("sh");
    let out = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(out.contains("ryn-disk: now "), "{out}");
    assert!(out.contains("ryn-disk: end\n"), "{out}");
    assert_eq!(parse::status(&out), Some(0), "{out}");
}

#[test]
fn a_disk_that_the_cleanup_cannot_free_gives_its_own_finding_with_the_largest_folders() {
    let mut outcome = Outcome::default();
    let why = "the macOS VM has 12 GiB free after the cleanup; a build needs 30 GiB: no build \
               ran; the cleanup removed ~/readwyn-check/target; the largest folders: 15 GiB \
               /System/Library/AssetsV2/x";
    let got = disk_outcome(
        Space::Short {
            why: why.into(),
            full: true,
        },
        &mut outcome,
    );
    assert_eq!(got.map_err(|w| w.text), Err(why.to_owned()));
    assert_eq!(outcome.found.len(), 1);
    let found = &outcome.found[0];
    assert_eq!(found.id(), "macos-disk-full-macos-not-run");
    assert_eq!(found.command, DISK_COMMAND);
    assert!(
        found
            .output
            .iter()
            .any(|l| l == "the largest folders: 15 GiB /System/Library/AssetsV2/x"),
        "{:?}",
        found.output
    );

    // A cleanup that could not run (a build outside the lease) is no finding of the disk.
    let mut outcome = Outcome::default();
    let short = Space::Short {
        why: "a build outside the lease runs".into(),
        full: false,
    };
    assert!(disk_outcome(short, &mut outcome).is_err());
    assert!(outcome.found.is_empty());
    assert!(outcome.passed.is_empty());

    // A cleanup that refused to run (its guard) is no finding of the disk either.
    let mut outcome = Outcome::default();
    let refused = Space::Refused {
        why: "the cleanup of the macOS VM refused to run: the machine is not a VM: no build ran"
            .into(),
    };
    assert_eq!(
        disk_outcome(refused, &mut outcome).map_err(|w| w.text),
        Err(
            "the cleanup of the macOS VM refused to run: the machine is not a VM: no build ran"
                .to_owned()
        )
    );
    assert!(outcome.found.is_empty());
    assert!(outcome.passed.is_empty());

    // A disk with the space confirms the finding, and the line names what the cleanup removed.
    let mut outcome = Outcome::default();
    let enough = Space::Enough {
        free_gib: 31,
        note: Some("the cleanup of the macOS VM removed ~/journeys-tree-a: 31 GiB free".into()),
    };
    assert!(disk_outcome(enough, &mut outcome).is_ok());
    assert!(outcome.found.is_empty());
    assert_eq!(
        outcome.lines,
        ["macos-disk macos: the cleanup of the macOS VM removed ~/journeys-tree-a: 31 GiB free"]
    );
    assert_eq!(outcome.passed.len(), 1);
}

#[test]
fn the_build_script_of_tools_land_prints_the_line_after_clippy() {
    let script = ryn_land::macos::build_script("c1");
    assert!(script.contains(ryn_land::macos::BUILD_ENDED), "{script}");
    assert!(script.contains("clippy --workspace"), "{script}");
    // The command of a finding of clippy is the command of the build, with its variables.
    assert!(script.contains(ryn_land::macos::CLIPPY), "{script}");
    assert_eq!(
        *CLIPPY,
        format!("cd ~/readwyn-check/tree && {}", ryn_land::macos::CLIPPY)
    );
    assert!(CLIPPY.contains("CARGO_INCREMENTAL=0 "), "{}", *CLIPPY);
}

/// A home folder for `finish_tree`, with the tree of the tests in `readwyn-check/tree`:
/// stand-in fetch scripts that write a file into `.tools`, and a stand-in `cargo` in
/// `bin` that writes its folder and its arguments to `cargo-call` and ends with `status`.
/// The `PATH` that the second value gives finds the stand-in `cargo` first.
fn tree_home(status: u8) -> (tempfile::TempDir, String) {
    let home = tempfile::tempdir().expect("temp");
    let tools = home.path().join("readwyn-check/tree/tools");
    std::fs::create_dir_all(&tools).expect("tools");
    for (script, folder) in [
        ("fetch-tools", "epubcheck"),
        ("fetch-library3d-assets", "library3d"),
    ] {
        let path = tools.join(script);
        ryn_test_rules::script::write(
            &path,
            &format!("#!/bin/sh\nmkdir -p .tools/{folder} && touch .tools/{folder}/fetched\n"),
        );
    }
    let bin = home.path().join("bin");
    std::fs::create_dir_all(&bin).expect("bin");
    ryn_test_rules::script::write(
        &bin.join("cargo"),
        &format!(
            "#!/bin/sh\npwd -P > \"$HOME/cargo-call\"\necho \"$*\" >> \"$HOME/cargo-call\"\nexit {status}\n"
        ),
    );
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    (home, path)
}

/// Runs `finish_tree` in `home` with the `PATH` `path`.
fn run_finish_tree(home: &Path, path: &str) -> std::process::Output {
    Command::new("sh")
        .arg("-c")
        .arg(finish_tree("c1"))
        .env("HOME", home)
        .env("PATH", path)
        .output()
        .expect("sh")
}

/// The tree of the tests in the VM has the tools and the assets of the 3D library in its
/// `.tools`, kept beside the tree: the tests of `ryn-scene3d` need the models. The end of
/// the tree runs in a home folder of its own.
#[test]
fn the_tree_of_the_tests_gets_the_tools_and_the_assets_of_the_3d_library() {
    let (home, path) = tree_home(0);
    let out = run_finish_tree(home.path(), &path);
    assert!(out.status.success(), "{out:?}");
    let kept = home.path().join("readwyn-check/dot-tools");
    for folder in ["epubcheck", "library3d"] {
        assert!(
            kept.join(folder).join("fetched").is_file(),
            "no {folder} in {}",
            kept.display()
        );
    }
    let marker = std::fs::read_to_string(home.path().join("readwyn-check/tree/.repair-commit"))
        .expect("marker");
    assert_eq!(marker.trim(), "c1");
}

/// The tree of the tests in the VM gets the crates of every target into the cargo cache of
/// the VM. A build on macOS downloads only the crates of macOS, and the test
/// `linux_dependencies` of `ryn-core` reads the dependencies of the Linux targets with
/// `cargo metadata --offline`: without the crates of Linux, it failed with "failed to
/// download `accesskit_unix`" (2026-12-19).
#[test]
fn the_tree_of_the_tests_gets_the_crates_of_every_target() {
    let (home, path) = tree_home(0);
    let out = run_finish_tree(home.path(), &path);
    assert!(out.status.success(), "{out:?}");
    let call = std::fs::read_to_string(home.path().join("cargo-call")).expect("no cargo call");
    let mut lines = call.lines();
    let tree = home
        .path()
        .join("readwyn-check/tree")
        .canonicalize()
        .expect("tree");
    assert_eq!(lines.next().map(Path::new), Some(tree.as_path()), "{call}");
    let args: Vec<&str> = lines.next().unwrap_or_default().split(' ').collect();
    assert!(args.contains(&"fetch"), "{call}");
    assert!(!args.iter().any(|a| a.starts_with("--target")), "{call}");
}

/// A failed fetch of the crates is no tree of this run: the marker stays away, so the next
/// part sends the tree again.
#[test]
fn a_failed_fetch_of_the_crates_writes_no_marker() {
    let (home, path) = tree_home(101);
    let out = run_finish_tree(home.path(), &path);
    assert!(!out.status.success(), "{out:?}");
    assert!(
        !home
            .path()
            .join("readwyn-check/tree/.repair-commit")
            .exists()
    );
}

/// The VM keeps the private files of a commit in the store of `ryn_test_rules::private`, so
/// a test there finds them without a variable. The unpack of a send leaves the folder of
/// the commit whole or absent, and the check passes only for a whole folder.
#[test]
fn the_private_files_of_a_commit_unpack_into_the_store_of_the_vm() {
    let home = tempfile::tempdir().expect("temp");
    let files = tempfile::tempdir().expect("temp");
    std::fs::create_dir_all(files.path().join("corpus")).expect("corpus");
    std::fs::write(files.path().join("AGENTS.md"), "rules").expect("file");
    std::fs::write(files.path().join("corpus/a.epub"), "a book").expect("file");
    let sh = |script: &str| {
        Command::new("sh")
            .arg("-c")
            .arg(script)
            .env("HOME", home.path())
            .status()
            .expect("sh")
            .success()
    };
    assert!(!sh(&private_present("c1")));
    let send = format!(
        "tar -czf - -C {} . | ( {} )",
        files.path().display(),
        private_unpack("c1")
    );
    assert!(sh(&send));
    assert!(sh(&private_present("c1")));
    let store = ryn_test_rules::private::store_of(None, Some(home.path().into())).expect("store");
    assert_eq!(
        std::fs::read_to_string(store.join("c1/corpus/a.epub")).expect("the book"),
        "a book"
    );
    // The files of another commit are not there, and no folder of a send in work stays.
    assert!(!sh(&private_present("c2")));
    let names: Vec<_> = std::fs::read_dir(&store)
        .expect("store")
        .map(|e| e.expect("entry").file_name())
        .collect();
    assert_eq!(names, ["c1"]);
}

/// A hold whose part has no time left, with no lease to release.
fn spent_hold(context: &Context) -> Hold<'_> {
    Hold {
        context,
        part: "tests x".into(),
        limit: PART_LIMIT,
        start: Instant::now() - PART_LIMIT,
        waited: 0,
        released: true,
        closed: std::cell::Cell::new(false),
    }
}

#[test]
fn a_part_with_no_time_left_starts_no_command_of_the_vm() {
    let dir = tempfile::tempdir().expect("temp");
    let logs = dir.path().join("logs");
    std::fs::create_dir_all(&logs).expect("logs");
    let context = context(dir.path());
    let hold = spent_hold(&context);
    let start = Instant::now();
    let ended = hold.vm("macos-x", "true");
    assert_eq!(ended.status, None);
    assert!(hold.ready_to_build(&mut Outcome::default()).is_err());
    assert!(
        start.elapsed() < Duration::from_secs(2),
        "{:?}",
        start.elapsed()
    );
    let ran: Vec<_> = std::fs::read_dir(&logs).expect("logs").flatten().collect();
    assert!(ran.is_empty(), "{ran:?}");
}

#[test]
fn a_part_with_no_time_left_sends_no_tree() {
    let dir = tempfile::tempdir().expect("temp");
    let logs = dir.path().join("logs");
    std::fs::create_dir_all(&logs).expect("logs");
    let context = context_with(dir.path(), "true");
    let hold = spent_hold(&context);
    let start = Instant::now();
    // `send` runs `send_and_run` with the time that the part still has: none.
    let why = hold.send().expect_err("no time");
    assert!(
        start.elapsed() < Duration::from_secs(2),
        "{:?}",
        start.elapsed()
    );
    let ended = hold.send_and_run("macos-send", "true", Duration::ZERO);
    assert_eq!(ended.status, None);
    assert!(
        ended.error.as_deref() == Some("the part has no time left"),
        "{:?} {why:?}",
        ended.error
    );
    assert!(!dir.path().join("calls").exists(), "a call of dc-lease");
    let ran: Vec<_> = std::fs::read_dir(&logs).expect("logs").flatten().collect();
    assert!(ran.is_empty(), "{ran:?}");
}

#[test]
fn the_end_of_a_part_fits_in_its_reserve() {
    // The last command of the work ends by `left()` plus its host grace; then the clean
    // with its host grace, and the release.
    assert!(END_RESERVE >= HOST_GRACE + CLEAN_LIMIT + HOST_GRACE + RELEASE_TIME);
}

#[test]
fn the_macos_lease_goes_back_after_the_journeys_and_before_the_claim_of_clippy() {
    let dir = tempfile::tempdir().expect("temp");
    std::fs::create_dir_all(dir.path().join("logs")).expect("logs");
    let context = context_with(dir.path(), "exit 1");
    macos(&context, None);
    let calls = std::fs::read_to_string(dir.path().join("calls")).expect("calls");
    let calls: Vec<&str> = calls.lines().collect();
    let tree = dir.path().display();
    assert_eq!(
        calls.first().copied(),
        Some(format!("release readwyn-macos --repo {tree}").as_str()),
        "{calls:?}"
    );
    assert!(calls[1].starts_with("claim readwyn-macos"), "{calls:?}");
}

/// A stand-in `dc-lease` in `dir` that writes the first line of each call but `status` to
/// `dir/calls` (a script of the VM has many lines): its `status` prints `status`, and the
/// command `verb` ends with 69 and the message of a closed pool. Each other command gives a
/// slot.
fn closing_stand_in(dir: &Path, verb: &str, status: &str) -> String {
    let fake = dir.join("dc-lease");
    ryn_test_rules::script::write(
        &fake,
        &format!(
            "#!/bin/sh\nif [ \"$1\" = status ]; then printf '%s\\n' '{status}'; exit 0; fi\n\
             echo \"$*\" | head -n 1 >> '{}'\n\
             if [ \"$1\" = {verb} ]; then echo 'readwyn-macos is closed by the owner: a test. \
             Do not retry.' >&2; exit 69; fi\necho readwyn-vm\n",
            dir.join("calls").display()
        ),
    );
    fake.to_string_lossy().into_owned()
}

/// The calls of the stand-in in `dir` without the tree: `claim readwyn-macos`.
fn verbs(dir: &Path) -> Vec<String> {
    std::fs::read_to_string(dir.join("calls"))
        .unwrap_or_default()
        .lines()
        .map(|c| c.split_whitespace().take(2).collect::<Vec<_>>().join(" "))
        .collect()
}

#[test]
fn the_status_of_dc_lease_tells_a_closed_pool_from_an_open_one() {
    let dir = tempfile::tempdir().expect("temp");
    let status = format!("readwyn-macos:\n  {CLOSED_LINE}\n  readwyn-vm  free");
    let closed = closing_stand_in(dir.path(), "none", &status);
    assert_eq!(pool_closed(&closed).as_deref(), Some(CLOSED_LINE));
    let open = closing_stand_in(dir.path(), "none", "readwyn-macos:\n  readwyn-vm  free");
    assert_eq!(pool_closed(&open), None);
    // No `dc-lease`: the first claim tells.
    assert_eq!(
        pool_closed(&dir.path().join("none").display().to_string()),
        None
    );
    assert!(verbs(dir.path()).is_empty());
}

#[test]
fn a_claim_that_ends_with_69_stops_the_macos_parts_with_one_finding_of_the_closed_pool() {
    let dir = tempfile::tempdir().expect("temp");
    std::fs::create_dir_all(dir.path().join("logs")).expect("logs");
    let context = Context {
        dc_lease: closing_stand_in(dir.path(), "claim", &closed_status()),
        ..context(dir.path())
    };
    let start = Instant::now();
    let outcome = macos(&context, None);
    assert!(
        start.elapsed() < Duration::from_secs(5),
        "{:?}",
        start.elapsed()
    );
    // The journeys of the temporary folder do not run; no part claims after the 69.
    assert_eq!(
        part_ids(&outcome),
        ["journeys-run-macos-not-run", "macos-closed-macos-not-run"]
    );
    let why = outcome.found.last().expect("closed").output.join(" ");
    assert!(why.contains("the owner closed the macOS VM"), "{why}");
    assert_eq!(
        verbs(dir.path()),
        ["release readwyn-macos", "claim readwyn-macos"]
    );
    assert!(
        !outcome.passed.iter().any(|p| p.detector == "macos"),
        "{:?}",
        outcome.passed
    );
}

#[test]
fn a_close_now_during_a_part_ends_the_part_and_no_later_part_claims() {
    let dir = tempfile::tempdir().expect("temp");
    std::fs::create_dir_all(dir.path().join("logs")).expect("logs");
    // The claim gets the VM; then `dc-lease run` ends with 69, as after a close with `--now`.
    let context = Context {
        dc_lease: closing_stand_in(dir.path(), "run", &closed_status()),
        ..context(dir.path())
    };
    let start = Instant::now();
    let outcome = macos(&context, None);
    assert!(
        start.elapsed() < Duration::from_secs(5),
        "{:?}",
        start.elapsed()
    );
    assert_eq!(
        part_ids(&outcome),
        ["journeys-run-macos-not-run", "macos-closed-macos-not-run"]
    );
    // One command after the claim, and the release of the hold: the lease does not stay.
    assert_eq!(
        verbs(dir.path()),
        [
            "release readwyn-macos",
            "claim readwyn-macos",
            "run readwyn-macos",
            "release readwyn-macos"
        ]
    );
}

#[test]
fn a_command_that_ends_with_69_while_the_pool_is_open_does_not_stop_the_later_parts() {
    let dir = tempfile::tempdir().expect("temp");
    std::fs::create_dir_all(dir.path().join("logs")).expect("logs");
    let context = Context {
        dc_lease: closing_stand_in(dir.path(), "run", "readwyn-macos:\n  readwyn-vm  free"),
        ..context(dir.path())
    };
    let outcome = macos(&context, None);
    assert!(
        !part_ids(&outcome).contains(&"macos-closed-macos-not-run".to_owned()),
        "{:?}",
        part_ids(&outcome)
    );
    let claims = verbs(dir.path())
        .iter()
        .filter(|v| *v == "claim readwyn-macos")
        .count();
    assert_eq!(claims, 1 + TEST_GROUPS.len(), "{:?}", verbs(dir.path()));
}

#[test]
fn a_hold_that_a_close_ended_starts_no_command_of_the_vm() {
    let dir = tempfile::tempdir().expect("temp");
    let logs = dir.path().join("logs");
    std::fs::create_dir_all(&logs).expect("logs");
    let context = Context {
        dc_lease: closing_stand_in(dir.path(), "none", ""),
        ..context(dir.path())
    };
    // A hold with all its time left, after a command ended with 69.
    let hold = Hold {
        context: &context,
        part: "tests x".into(),
        limit: PART_LIMIT,
        start: Instant::now(),
        waited: 0,
        released: true,
        closed: std::cell::Cell::new(true),
    };
    let ended = hold.vm("macos-x", "true");
    assert_eq!(ended.status, None);
    assert_eq!(ended.error.as_deref(), Some(OWNER_CLOSED));
    let sent = hold.send_and_run("macos-y", "true", PART_LIMIT);
    assert_eq!(sent.status, None);
    assert!(verbs(dir.path()).is_empty(), "{:?}", verbs(dir.path()));
}

#[test]
fn the_time_of_the_macos_journeys_grows_with_their_number_and_ends_no_journey_early() {
    let wait = Duration::from_secs(60 * 60);
    // One hold of 20 minutes and one wait for the VM for each journey, after the build.
    for count in [1, 14, 16, 40] {
        let limit = journeys_limit(count, wait);
        let each = u32::try_from(count).expect("count") * (PART_LIMIT + wait);
        assert!(limit >= JOURNEYS_BUILD + each, "{count}: {limit:?}");
    }
    assert!(journeys_limit(16, wait) > journeys_limit(15, wait));
    // The total limit of 2026-12-19 (40 minutes) left 5 of 14 journeys NOT RUN.
    assert!(journeys_limit(14, Duration::ZERO) > Duration::from_secs(14 * 20 * 60));
}
