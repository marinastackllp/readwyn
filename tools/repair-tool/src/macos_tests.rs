use std::os::unix::process::CommandExt as _;
use std::path::Path;
use std::process::Command;

use super::*;
use crate::cut::Joined;
use crate::detectors::tests::context;
use crate::finding::Observation;
use crate::run::TIMED_OUT;

fn macos(context: &Context, host_full: Option<&str>) -> Outcome {
    let all = Joined::default();
    super::macos(context, host_full, &all);
    all.outcome()
}

fn clippy_and_tests(context: &Context, total: Duration) -> Outcome {
    let all = Joined::default();
    super::clippy_and_tests(context, None, total, &all);
    all.outcome()
}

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

fn context_with(dir: &Path, claim: &str) -> Context {
    Context {
        dc_lease: stand_in(dir, claim),
        ..context(dir)
    }
}

fn part_ids(outcome: &Outcome) -> Vec<String> {
    outcome
        .found
        .iter()
        .map(Observation::id)
        .filter(|id| id != "journeys-list-any")
        .collect()
}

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
    assert_eq!(outcome.passed, []);
}

/// A command of the stand-in. Its parent is `timeout -k 30 LIMIT dc-lease ...`.
fn write_limit(dir: &Path) -> String {
    format!("ps -o args= -p $PPID >> '{}'", dir.join("limits").display())
}

fn limits(dir: &Path) -> Vec<u64> {
    let text = std::fs::read_to_string(dir.join("limits")).expect("the limits");
    text.lines()
        .map(|line| {
            let limit = line.split_whitespace().nth(3).and_then(|l| l.parse().ok());
            limit.unwrap_or_else(|| panic!("no limit in {line}"))
        })
        .collect()
}

#[test]
fn a_macos_vm_without_a_lease_in_the_limit_gives_a_not_run_finding_of_each_part() {
    let dir = tempfile::tempdir().expect("temp");
    let claim = format!("{}; exit {TIMED_OUT}", write_limit(dir.path()));
    let outcome = clippy_and_tests(&logged_context(dir.path(), &claim), MACOS_TIME);
    assert_eq!(part_ids(&outcome), EACH_PART[1..]);
    for part in &outcome.found {
        let why = part.output.join(" ");
        assert!(
            why.contains("no lease of readwyn-macos after a wait of "),
            "{why}"
        );
        assert!(why.contains("it passed its time limit"), "{why}");
        assert!(why.contains("readwyn-vm  other  held"), "{why}");
        assert_eq!(part.cause, Some(crate::finding::Cause::Machine), "{why}");
    }
    assert_eq!(limits(dir.path()), [1; 5], "the wait of the context is 1 s");
}

#[test]
fn a_run_that_does_not_wait_for_the_vm_leaves_no_claim_in_the_queue() {
    let dir = tempfile::tempdir().expect("temp");
    let pid = dir.path().join("pid");
    let claim = format!(
        "case \"$*\" in *--no-wait*) exit 75;; esac; echo $$ > '{}'; exec sleep 100",
        pid.display()
    );
    let busy = no_wait(dir.path(), &claim);
    let start = Instant::now();
    let why = hold_limit(&busy, PART_LIMIT, PART_LIMIT).expect_err("no hold");
    let took = start.elapsed();
    let waits = std::fs::read_to_string(&pid).is_ok_and(|pid| {
        Command::new("kill")
            .args(["-0", pid.trim()])
            .status()
            .expect("kill")
            .success()
    });
    assert!(!waits, "the claim is in the queue after {took:?}");
    assert!(took < Duration::from_secs(30), "{took:?}");
    assert!(why.contains("no lease of readwyn-macos"), "{why}");
}

#[test]
fn a_run_that_does_not_wait_for_the_vm_takes_a_free_vm_and_waits_for_its_start() {
    let dir = tempfile::tempdir().expect("temp");
    let free = no_wait(dir.path(), &write_limit(dir.path()));
    assert_eq!(hold_limit(&free, PART_LIMIT, PART_LIMIT), Ok(PART_LIMIT));
    let start_of_the_vm = 30;
    let limits = limits(dir.path());
    assert_eq!(limits.len(), 1, "{limits:?}");
    assert!(limits[0] >= 2 * start_of_the_vm, "{limits:?}");
}

#[test]
fn a_run_that_does_not_wait_for_the_vm_starts_no_journey_if_the_vm_is_busy() {
    let dir = tempfile::tempdir().expect("temp");
    let outcome = macos(&no_wait(dir.path(), "exit 75"), None);
    assert_eq!(part_ids(&outcome), EACH_PART);
    for part in &outcome.found {
        let why = part.output.join(" ");
        assert!(
            why.contains("no lease of readwyn-macos"),
            "{}: {why}",
            part.id()
        );
    }
}

#[test]
fn a_run_that_does_not_wait_for_the_vm_ends_at_its_first_claim_of_a_closed_pool() {
    let dir = tempfile::tempdir().expect("temp");
    let mut context = no_wait(dir.path(), "true");
    context.dc_lease = closing_stand_in(dir.path(), "claim", &closed_status());
    let outcome = macos(&context, None);
    assert_eq!(part_ids(&outcome), ["macos-closed-macos-not-run"]);
    assert_eq!(verbs(dir.path()), ["claim readwyn-macos"]);
}

#[test]
fn no_part_starts_later_than_the_part_limit_before_the_end_of_the_macos_time() {
    let dir = tempfile::tempdir().expect("temp");
    let logs = dir.path().join("logs");
    std::fs::create_dir_all(&logs).expect("logs");
    let total = PART_LIMIT - Duration::from_secs(1);
    let start = Instant::now();
    let outcome = clippy_and_tests(&context_with(dir.path(), "exit 1"), total);
    assert!(start.elapsed() < Duration::from_secs(5));
    assert_eq!(part_ids(&outcome), EACH_PART[1..]);
    for part in &outcome.found {
        let why = part.output.join(" ");
        assert!(why.contains("the macOS time of the run ended"), "{why}");
    }
    let ran: Vec<String> = std::fs::read_dir(&logs)
        .expect("logs")
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("macos-claim"))
        .collect();
    assert!(ran.is_empty(), "{ran:?}");
}

#[test]
fn the_part_rest_of_the_tests_starts_no_later_than_one_hour_before_the_end_of_the_macos_time() {
    let dir = tempfile::tempdir().expect("temp");
    std::fs::create_dir_all(dir.path().join("logs")).expect("logs");
    let outcome = clippy_and_tests(
        &context_with(dir.path(), "exit 1"),
        Duration::from_secs(30 * 60),
    );
    assert_eq!(part_ids(&outcome), EACH_PART[1..]);
    for part in &outcome.found {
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

fn logged_context(dir: &Path, claim: &str) -> Context {
    std::fs::create_dir_all(dir.join("logs")).expect("logs");
    context_with(dir, claim)
}

fn no_wait(dir: &Path, claim: &str) -> Context {
    Context {
        mac_wait: Duration::ZERO,
        ..logged_context(dir, claim)
    }
}

fn started_ago(dir: &Path, ago: Duration) -> Context {
    Context {
        started: Instant::now().checked_sub(ago).expect("uptime"),
        ..logged_context(dir, "true")
    }
}

fn ago_for(left: Duration) -> Duration {
    RUN_TIME - RUN_RESERVE - left
}

fn hold_limit(context: &Context, limit: Duration, least: Duration) -> Result<Duration, String> {
    let deadline = Instant::now() + MACOS_TIME;
    match Hold::take(context, "tests x", limit, least, deadline, None) {
        Ok(hold) => Ok(hold.limit),
        Err(Taken::Not(why)) => Err(why.text),
        Err(Taken::Closed) => Err("closed".into()),
    }
}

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

#[test]
fn the_part_rest_holds_the_vm_until_the_end_of_the_run_when_that_end_is_near() {
    let dir = tempfile::tempdir().expect("temp");
    let left = Duration::from_secs(30 * 60);
    let context = started_ago(dir.path(), ago_for(left));
    let limit = hold_limit(&context, REST_LIMIT, REST_LEAST).expect("a hold");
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
    assert!(!why.contains("60 minutes"), "{why}");
    assert_eq!(claims(dir.path()), 0);
}

#[test]
fn the_other_parts_hold_the_vm_20_minutes_and_start_only_with_20_minutes_before_the_end_of_the_run()
{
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
    let mut names = Vec::new();
    for folder in ["crates", "tools"] {
        for entry in std::fs::read_dir(root.join(folder)).expect("folder") {
            let manifest = entry.expect("entry").path().join("Cargo.toml");
            let Ok(text) = std::fs::read_to_string(manifest) else {
                continue;
            };
            let name = text.lines().find_map(|l| l.strip_prefix("name = "));
            names.push(name.expect("name").trim_matches('"').to_owned());
        }
    }
    assert!(names.contains(&"ryn-repo-rules".to_owned()), "{names:?}");
    for group in TEST_GROUPS {
        for package in group.packages {
            let group = group.name;
            let found = names.iter().any(|name| name == package);
            assert!(found, "{group}: {package} is no package");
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
    assert!(rest.contains("--exclude ryn-pdf-eval"), "{rest}");
    assert_eq!(group_packages(&["ryn-a", "ryn-b"]), "-p ryn-a -p ryn-b");
    let command = group_command(&["ryn-core"]);
    assert!(
        command.ends_with("test -p ryn-core --no-fail-fast"),
        "{command}"
    );
}

#[test]
fn each_group_of_the_tests_fails_a_test_that_skips() {
    let variable = format!(" {}=1 ", ryn_test_rules::REQUIRE_ALL);
    for group in TEST_GROUPS {
        let command = group_command(group.packages);
        let (before, _) = command.split_once(" cargo ").expect("cargo");
        assert!(format!("{before} ").contains(&variable), "{command}");
    }
}

/// The `kill -TERM 0` of the watchdog must not reach the test runner. macOS has no program
/// `setsid`.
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
    assert!(took < Duration::from_secs(10), "{took:?}");
}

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
    let script = "sleep 30 & echo started; sleep 30";
    let child = Command::new("sh")
        .args(["-c", &watched(script, Duration::from_secs(1))])
        .process_group(0)
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("sh");
    let group = child.id();
    let out = child.wait_with_output().expect("sh");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "started\n");
    let left = processes_left_in(group);
    assert!(left.is_empty(), "left in the group: {left:?}");
}

#[test]
fn the_watchdog_of_the_vm_ends_only_the_processes_of_its_script() {
    let script = in_own_group("sh -c", "echo started; sleep 30", Duration::from_secs(1));
    let out = Command::new("sh")
        .args(["-c", &format!("({script}); echo 'the other process'")])
        .process_group(0)
        .output()
        .expect("sh");
    let out = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out, "started\nthe other process\n");
}

#[test]
fn the_watchdog_names_no_variable_that_zsh_reads_only() {
    let script = watched("true", Duration::from_secs(5));
    for name in ["status=", "pipestatus=", "ERRNO=", "HISTCMD="] {
        assert!(!script.contains(name), "{name} in {script}");
    }
}

const CLOSED_LINE: &str =
    "closed since 2026-12-19 08:00:00 UTC (3 min) by user@machine, with --now: a test";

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
    let own = ["ryn_core".to_owned()];
    let outcome = test_results("cargo test -p ryn-core", "core/run", log, 101, &own);
    let names: Vec<&str> = outcome.found.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["ryn_core a::fails"]);
    let Pass { names: passed, .. } = &outcome.passed[0];
    assert_eq!(
        passed,
        &crate::store::Names::These(vec!["ryn_core a::works".into(), "core/run".into()])
    );
}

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

#[test]
fn a_crashed_binary_is_a_fault_of_the_run_also_if_a_test_of_another_binary_failed() {
    let failed = |end: &str| {
        rest_log(
            "running 2 tests\n\
             test tests::passes_again ... ok\n\
             test tests::still_fails ... FAILED\n\nfailures:\n    tests::still_fails",
            "test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.63s\n\n\
             error: test failed, to rerun pass `-p ryn-land --lib`",
            end,
        )
    };
    let start = "     Running tests/crashed.rs (/Users/admin/readwyn-check/target/repair-tests/debug/deps/crashed-0123abcd)\n\n\
                 running 1 test\n";
    let rerun = "error: test failed, to rerun pass `-p ryn-crash --test crashed`\n";
    let signal = "\nCaused by:\n  process didn't exit successfully: `/Users/admin/readwyn-check/target/repair-tests/debug/deps/crashed-0123abcd` (signal: 6, SIGABRT: process abort signal)\n";
    let end = "error: 2 targets failed:\n    `-p ryn-land --lib`\n    `-p ryn-crash --test crashed`\n\
               ryn-repair: status 101\n";
    let result = |word: &str, passed: u8, failed: u8| {
        format!(
            "test result: {word}. {passed} passed; {failed} failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s\n\n"
        )
    };
    let run = "group/run";
    let still = "ryn_land tests::still_fails";
    for (form, crash) in [
        ("no result", rerun.to_owned()),
        ("a signal", format!("{rerun}{signal}")),
        (
            "a crash after the tests passed",
            format!("{}{rerun}{signal}", result("ok", 1, 0)),
        ),
        (
            "a crash after a test failed",
            format!(
                "test a_test ... FAILED\n\n{}{rerun}{signal}",
                result("FAILED", 0, 1)
            ),
        ),
    ] {
        let log = failed(&format!("{start}{crash}{end}"));
        let (_dir, store, tally, id) = after_a_run_of_a_group(&[], &[run, still], &[], &log, 101);
        assert!(tally.confirmed.is_empty(), "{form}: {:?}", tally.confirmed);
        assert!(tally.again.contains(&id(run)), "{form}: {:?}", tally.again);
        let output = store.need(&id(run)).expect("record").output.join("\n");
        assert!(
            output.starts_with("a crash of the test binary crashed:"),
            "{form}: {output}"
        );
        assert!(!output.contains("still_fails"), "{form}: {output}");
    }
    let log = failed("error: 1 target failed:\n    `-p ryn-land --lib`\nryn-repair: status 101\n");
    let (_dir, _store, tally, id) = after_a_run_of_a_group(&[], &[run, still], &[], &log, 101);
    assert_eq!(tally.confirmed, [id(run)]);
    assert_eq!(tally.again, [id(still)]);
}

#[test]
fn a_test_of_a_binary_of_two_groups_passes_only_the_finding_of_its_own_group() {
    let log = "     Running tests/checks/main.rs (target/debug/deps/checks-0123abcd)\n\
               running 1 test\ntest a::q ... ok\n\
               test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n";
    let core = ["ryn-core"];
    let shared = "checks a::q";
    let (_dir, store, tally, id) = after_a_run_of_a_group(&core, &[shared], &[], log, 0);
    assert!(tally.confirmed.is_empty(), "{:?}", tally.confirmed);
    let state = store.need(&id(shared)).expect("record").state;
    assert_eq!(state, crate::finding::State::Open);
    let (_dir, _store, tally, id) = after_a_run_of_a_group(&[], &[shared], &[], log, 0);
    assert_eq!(tally.confirmed, [id(shared)]);
}

#[test]
fn the_mark_of_a_group_is_in_the_commands_of_no_other_group() {
    for group in TEST_GROUPS {
        let mark = group_mark(&group_command(group.packages));
        let holders: Vec<&str> = TEST_GROUPS
            .iter()
            .filter(|other| group_command(other.packages).contains(&mark))
            .map(|other| other.name)
            .collect();
        assert_eq!(holders, [group.name], "{mark}");
    }
}

const CONVERT_START: &str = "     Running unittests src/lib.rs (/Users/admin/readwyn-check/target/repair-tests/debug/deps/ryn_convert-0123abcd)\n\n\
                             running 3 tests\ntest a::first ... ok\n";

#[test]
fn a_test_that_the_log_does_not_show_as_passed_stays_open() {
    let open = "ryn_convert a::q";
    let child = "running 1 test\n";
    let child_end = "ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out\n";
    let end = "\nfailures:\n    a::q\n\n\
               test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out\n\
               ryn-repair: status 101\n";
    for (case, lines) in [
        (
            "its line joins the line of a test of a child process",
            format!(
                "\n{child}test a::child ... test a::q ... FAILED\nok\n\n\
                 test result: {child_end}{end}"
            ),
        ),
        (
            "a crash after a child process kept it from running",
            format!(
                "\n{child}test a::child ... ok\n\ntest result: {child_end}\n\
                 thread 'a::deep' has overflowed its stack\n\
                 fatal runtime error: stack overflow, aborting\n\
                 error: test failed, to rerun pass `-p ryn-convert --lib`\n\
                 ryn-repair: status 101\n"
            ),
        ),
        (
            "its line joins the result line of a child process",
            format!(
                "\n{child}test a::c ... ok\n\ntest result: test a::q ... FAILED\n\
                 {child_end}test a::c ... ok\n{end}"
            ),
        ),
        (
            "its line joins the last word of a child process",
            format!(
                "\n{child}test a::i ... ignoredtest a::c ... \noktest a::q ... FAILED\n\n\
                 test result: {child_end}test a::c ... ok\n{end}"
            ),
        ),
        (
            "a carriage return follows its line",
            format!("test a::q ... FAILED\r    \r\ntest a::c ... ok\n{end}"),
        ),
        (
            "its line follows a text without a line end",
            format!(
                "progress 50%test a::q ... FAILED\ntest fixture::x ... FAILED\n\
                 test a::c ... ok\n{end}"
            ),
        ),
    ] {
        let log = format!("{CONVERT_START}{lines}");
        let packages = ["ryn-convert", "ryn-pdf-eval"];
        let (_dir, store, tally, id) = after_a_run_of_a_group(&packages, &[open], &[], &log, 101);
        assert!(tally.confirmed.is_empty(), "{case}: {:?}", tally.confirmed);
        let state = store.need(&id(open)).expect("record").state;
        assert_eq!(state, crate::finding::State::Open, "{case}");
    }
}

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

    let mut outcome = Outcome::default();
    let short = Space::Short {
        why: "a build outside the lease runs".into(),
        full: false,
    };
    assert!(disk_outcome(short, &mut outcome).is_err());
    assert!(outcome.found.is_empty());
    assert!(outcome.passed.is_empty());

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
    assert!(script.contains(ryn_land::macos::CLIPPY), "{script}");
    let command = &*CLIPPY_AND_APP;
    let clippy = format!("cd ~/readwyn-check/tree && {} && ", ryn_land::macos::CLIPPY);
    assert!(command.starts_with(&clippy), "{command}");
    assert!(clippy.contains("CARGO_INCREMENTAL=0 "), "{clippy}");
}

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
            "#!/bin/sh\npwd -P >> \"$HOME/cargo-call\"\necho \"$*\" >> \"$HOME/cargo-call\"\n\
             case \"$*\" in *fetch) exit {status};; esac\n"
        ),
    );
    ryn_test_rules::script::write(
        &bin.join("brew"),
        &format!(
            "#!/bin/sh\necho \"$*\" >> \"$HOME/brew-call\"\nln -s /bin/sh '{}'\n",
            bin.join("7zz").display()
        ),
    );
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    (home, path)
}

fn run_finish_tree(home: &Path, path: &str) -> std::process::Output {
    Command::new("sh")
        .arg("-c")
        .arg(FINISH_TREE)
        .env("HOME", home)
        .env("PATH", path)
        .output()
        .expect("sh")
}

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
}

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

#[test]
fn a_vm_without_7zz_gets_it_one_time_and_each_tree_makes_its_espeak_ng() {
    let (home, path) = tree_home(0);
    let bin = home.path().join("bin");
    for name in ["sh", "mkdir", "ln", "touch"] {
        let program = std::env::split_paths(&path)
            .map(|dir| dir.join(name))
            .find(|program| program.is_file())
            .expect(name);
        std::os::unix::fs::symlink(program, bin.join(name)).expect("link");
    }
    for _ in 0..2 {
        let out = run_finish_tree(home.path(), &bin.to_string_lossy());
        assert!(out.status.success(), "{out:?}");
    }
    let read = |name: &str| std::fs::read_to_string(home.path().join(name)).expect(name);
    assert_eq!(read("brew-call"), "install -q sevenzip\n");
    let calls = read("cargo-call");
    assert_eq!(
        calls.matches("run -q -p espeak-build\n").count(),
        2,
        "{calls}"
    );
    let command = group_command(&[]);
    assert!(
        command.contains(
            " READWYN_ESPEAK=$HOME/readwyn-check/dot-tools/espeak/out/espeak-ng \
             READWYN_ESPEAK_DATA=$HOME/readwyn-check/dot-tools/espeak/out "
        ),
        "{command}"
    );
}

#[test]
fn a_failed_fetch_of_the_crates_runs_no_later_step_and_fails() {
    let (home, path) = tree_home(101);
    let out = run_finish_tree(home.path(), &path);
    assert!(!out.status.success(), "{out:?}");
    assert!(
        !home
            .path()
            .join("readwyn-check/dot-tools/epubcheck")
            .exists()
    );
}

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
    assert!(!sh(&private_present("c2")));
    let names: Vec<_> = std::fs::read_dir(&store)
        .expect("store")
        .map(|e| e.expect("entry").file_name())
        .collect();
    assert_eq!(names, ["c1"]);
}

/// The VM reads the whole pack before its status, so an error of `git` comes first.
fn vm_that_answers(dir: &Path, step: &str, answer: &str) -> Context {
    std::fs::create_dir_all(dir.join("logs")).expect("logs");
    let file = dir.join(ryn_test_rules::private::COMMIT_FILE);
    std::fs::create_dir_all(file.parent().expect("parent")).expect("tools");
    std::fs::write(file, "0".repeat(40)).expect("commit");
    std::fs::write(dir.join("answer"), answer).expect("answer");
    crate::detect::git(dir, &["init", "-q"]).expect("init");
    let name = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let commit = ["commit", "-q", "--allow-empty", "-m", "c1"];
    crate::detect::git(dir, &[&name[..], &commit].concat()).expect("commit");
    crate::detect::git(dir, &["update-ref", "refs/tags/c1", "HEAD"]).expect("tag");
    let fake = dir.join("dc-lease");
    ryn_test_rules::script::write(
        &fake,
        &format!(
            "#!/bin/sh\ncat >/dev/null\ncase \"$*\" in\n\
             *ryn-disk*) printf 'ryn-disk: free 99999999\\nryn-disk: now 1\\nryn-disk: end\\n';;\n\
             *'{step}'*) cat '{}'; exit;;\n\
             esac\necho '{}0'\n",
            dir.join("answer").display(),
            parse::STATUS_LINE
        ),
    );
    Context {
        dc_lease: fake.to_string_lossy().into_owned(),
        ..context(dir)
    }
}

fn hold_of(context: &Context) -> Hold<'_> {
    let mut hold = spent_hold(context);
    hold.start = Instant::now();
    hold
}

fn only_not_run_of_the_machine(outcome: &Outcome, id: &str, line: &str) {
    let ids: Vec<String> = outcome.found.iter().map(Observation::id).collect();
    assert_eq!(ids, [id]);
    let found = &outcome.found[0];
    assert_eq!(found.cause, Some(crate::finding::Cause::Machine));
    assert!(found.output.join("\n").contains(line), "{found:?}");
    assert_eq!(
        outcome.passed,
        [Pass::these(DISK.0, "macos", vec![DISK.1.into()])]
    );
}

#[test]
fn a_clippy_that_cannot_download_a_crate_is_not_run_and_no_fault_of_the_code() {
    let dir = tempfile::tempdir().expect("temp");
    let line = "error: failed to download from `https://static.crates.io/crates/x/1.0.0/download`";
    let context = vm_that_answers(
        dir.path(),
        "clippy --workspace",
        &format!(
            "{line}\n\nCaused by:\n  [6] Could not resolve host: static.crates.io\n\
             ryn-land: the build ended with status 101\nryn-repair: status 101\n"
        ),
    );
    let outcome = clippy(&hold_of(&context));
    only_not_run_of_the_machine(&outcome, "macos-clippy-clippy-macos-not-run", line);
}

#[test]
fn a_build_of_the_tests_on_a_full_disk_is_not_run_and_no_fault_of_the_code() {
    let dir = tempfile::tempdir().expect("temp");
    let line = "error: failed to write x.rmeta: No space left on device (os error 28)";
    let context = vm_that_answers(
        dir.path(),
        "--no-run",
        &format!("   Compiling x v1.0.0\n{line}\nryn-repair: status 101\n"),
    );
    let packages = ["ryn-core"];
    let command = group_command(&packages);
    let outcome = tests(&hold_of(&context), "core", &packages, &command);
    only_not_run_of_the_machine(&outcome, "macos-tests-core-run-macos-not-run", line);
}

#[test]
fn the_command_of_a_failed_build_of_the_app_builds_the_app() {
    let dir = tempfile::tempdir().expect("temp");
    let context = vm_that_answers(
        dir.path(),
        "clippy --workspace",
        "    Finished `dev` profile\nerror: linking with `cc` failed: exit status: 1\n\
         ryn-land: the build ended with status 101\nryn-repair: status 101\n",
    );
    let outcome = clippy(&hold_of(&context));
    let ids: Vec<String> = outcome.found.iter().map(Observation::id).collect();
    assert_eq!(ids, ["macos-clippy-clippy-macos"]);
    let command = &outcome.found[0].command;
    let steps = [ryn_land::macos::CLIPPY, ryn_land::macos::BUILD_APP].join(" && ");
    assert!(command.ends_with(&steps), "{command}");
}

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
fn the_macos_lease_goes_back_after_the_journeys_and_before_the_claim_of_clippy() {
    let dir = tempfile::tempdir().expect("temp");
    std::fs::create_dir_all(dir.path().join("logs")).expect("logs");
    let context = context_with(dir.path(), "exit 1");
    let outcome = macos(&context, None);
    assert_eq!(part_ids(&outcome), EACH_PART);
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
    let outcome = clippy_and_tests(&context, MACOS_TIME);
    assert_eq!(part_ids(&outcome), ["macos-closed-macos-not-run"]);
    let why = outcome.found.last().expect("closed").output.join(" ");
    assert!(why.contains("the owner closed the macOS VM"), "{why}");
    assert_eq!(verbs(dir.path()), ["claim readwyn-macos"]);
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
    let context = Context {
        dc_lease: closing_stand_in(dir.path(), "run", &closed_status()),
        ..context(dir.path())
    };
    let outcome = clippy_and_tests(&context, MACOS_TIME);
    assert_eq!(part_ids(&outcome), ["macos-closed-macos-not-run"]);
    assert_eq!(
        verbs(dir.path()),
        [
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
    let outcome = clippy_and_tests(&context, MACOS_TIME);
    assert!(
        !part_ids(&outcome).contains(&"macos-closed-macos-not-run".to_owned()),
        "{:?}",
        part_ids(&outcome)
    );
    let open = Pass::these("macos", "macos", vec!["closed".into()]);
    assert!(outcome.passed.contains(&open), "{:?}", outcome.passed);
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
    let minutes = |count: usize, wait: u64| {
        journeys_limit(count, Duration::from_secs(wait * 60)).as_secs() / 60
    };
    // 1 hour for the build, and for each journey 20 minutes and the wait for the VM.
    for (count, wait, least) in [(1, 60, 140), (14, 60, 1180), (16, 60, 1340), (14, 0, 340)] {
        let limit = minutes(count, wait);
        assert!(
            limit >= least,
            "{count} journeys, a wait of {wait} min: {limit} min"
        );
    }
}

#[test]
fn a_run_counts_a_full_disk_one_time_and_passes_it_only_if_no_part_found_it_full() {
    let full = || Outcome {
        found: vec![Observation::new(DISK.0, Kind::NotRun, "macos", DISK.1, "x")],
        ..Outcome::default()
    };
    let enough = || Outcome {
        passed: vec![Pass::these(DISK.0, "macos", vec![DISK.1.into()])],
        ..Outcome::default()
    };
    let run = |parts: [Outcome; 3]| {
        let mut disk = Earlier::default();
        let mut found = 0;
        for mut part in parts {
            disk.take(&mut part);
            assert!(part.passed.is_empty(), "a pass waits for the last part");
            found += part.found.len();
        }
        (found, disk.disk_pass().is_some())
    };
    assert_eq!(run([full(), enough(), full()]), (1, false));
    assert_eq!(run([enough(), enough(), enough()]), (0, true));
}

#[test]
fn a_test_that_failed_in_a_group_does_not_pass_by_its_name_in_a_later_group() {
    let log = |result: &str, end: &str| {
        format!(
            "     Running tests/checks.rs (target/debug/deps/checks-0123abcd)\nrunning 1 test\n\
             test a ... {result}\ntest result: {end}\n"
        )
    };
    let failed = log("FAILED", "FAILED. 0 passed; 1 failed");
    let mut first = test_results("x", "core/run", &failed, 101, &[]);
    let mut second = test_results("x", "3d/run", &log("ok", "ok. 1 passed; 0 failed"), 0, &[]);
    assert_eq!(first.found[0].name, "checks a");
    let mut earlier = Earlier::default();
    earlier.take(&mut first);
    earlier.take(&mut second);
    assert_eq!(first.found.len(), 1);
    assert_eq!(
        second.passed,
        [
            Pass::these("macos-tests", "macos", vec!["3d/run".into()]),
            Pass::of_command("macos-tests", "macos", vec![], String::new()),
        ]
    );
}

#[test]
fn the_passed_doctests_of_two_runs_of_one_crate_confirm_their_finding() {
    let log = "   Doc-tests ryn_land\n\nrunning 2 tests\n\
        test src/calls.rs - calls (line 32) ... ok\ntest src/calls.rs - calls::x (line 60) ... ok\n\n\
        test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n\n\
        running 1 test\ntest src/calls.rs - calls (line 8) - compile fail ... ok\n\n\
        test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s\n\n\
        all doctests ran in 0.41s; merged doctests compilation took 0.35s\nryn-repair: status 0\n";
    let names = [
        "ryn_land doc src/calls.rs - calls (line 32)",
        "ryn_land doc src/calls.rs - gone (line 4)",
    ];
    let (_dir, _store, tally, id) = after_a_run_of_a_group(&[], &names, &[], log, 0);
    assert_eq!(tally.confirmed, names.map(id));
}
