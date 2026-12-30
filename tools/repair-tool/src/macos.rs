//! Between two parts, another session can replace `~/readwyn-check/tree`, and a test can write into
//! it. Each part unpacks the tree of the commit again.

use std::cell::Cell;
use std::collections::BTreeSet;
use std::sync::LazyLock;
use std::time::{Duration, Instant};

use ryn_land::lease::OWNER_CLOSED;
use ryn_land::macos::space::{Space, Where, make_space};

use crate::cut::Parts;
use crate::detectors::{
    Context, Outcome, diagnostics_or_tail, journeys, machine_failed, part, tail,
};
use crate::finding::{Kind, Observation, Why, last_lines};
use crate::objects;
use crate::parse;
use crate::run::{self, Ended};
use crate::store::{Names, Pass};

pub use ryn_land::lease::MACOS_POOL;

const STATUS: &str = "dc-lease status readwyn-macos";

/// `None` also if the status does not answer: then the first claim gives `ryn_land::lease::CLOSED`.
pub fn pool_closed(program: &str) -> Option<String> {
    ryn_land::lease::status_line(program, MACOS_POOL)
        .ok()
        .flatten()
}

fn closed_why(line: Option<&str>) -> Why {
    let shown = line.map_or_else(
        || "dc-lease ended a claim or a command with 69".to_owned(),
        |line| format!("{STATUS}: {line}"),
    );
    Why::machine(format!(
        "{OWNER_CLOSED} ({shown}): no macOS part runs, and the run asks for no lease of \
         {MACOS_POOL} again"
    ))
}

/// The other sessions get the VM between two parts.
pub const PART_LIMIT: Duration = Duration::from_secs(20 * 60);
/// The owner allowed this part 1 hour: its tests did not end in 20 minutes on 2 of 3 daily checks.
pub const REST_LIMIT: Duration = Duration::from_secs(60 * 60);
/// The part ended in 752 s and in 761 s, but one hold of 936 s was too short.
pub const REST_LEAST: Duration = Duration::from_secs(20 * 60);
/// The time limit of the background task that runs `tools/repair detect`. A run that this limit
/// stops loses the result of the part that runs then.
pub const RUN_TIME: Duration = Duration::from_secs(2 * 60 * 60);
const RUN_RESERVE: Duration = Duration::from_secs(5 * 60);
/// 45 s for the start of `dc-lease run` and `orchard ssh`, and the 30 s of `timeout -k`.
const HOST_GRACE: Duration = Duration::from_secs(45 + 30);
const CLEAN_LIMIT: Duration = Duration::from_secs(60);
const SHORTEST_WAIT: Duration = Duration::from_secs(1);
/// The start of the VM takes about 30 s.
const CLAIM_LIMIT_NO_WAIT: Duration = Duration::from_secs(5 * 60);
const RELEASE_LIMIT: Duration = Duration::from_secs(30);
const RELEASE_TIME: Duration = Duration::from_secs(30 + 30);
const END_RESERVE: Duration = HOST_GRACE
    .saturating_add(CLEAN_LIMIT)
    .saturating_add(HOST_GRACE)
    .saturating_add(RELEASE_TIME);
pub const MACOS_TIME: Duration = Duration::from_secs(140 * 60);
const JOURNEYS_BUILD: Duration = Duration::from_secs(60 * 60);

/// This limit only ends a batch that hangs. A total limit of 40 minutes left 5 of 14 journeys NOT
/// RUN.
pub fn journeys_limit(count: usize, mac_wait: Duration) -> Duration {
    let count = u32::try_from(count.max(1)).unwrap_or(u32::MAX);
    JOURNEYS_BUILD + mac_wait + (PART_LIMIT + mac_wait).saturating_mul(count)
}
const SHORT_LIMIT: Duration = Duration::from_secs(60);

/// The upload tests of `ryn-server` and `ryn-client` need 5 % of the volume free: 9 GiB of the 181
/// GiB.
const VM_TEST_FREE_GIB: u64 = 15;

const DISK: (&str, &str) = ("macos-disk", "full");
pub const DISK_COMMAND: &str = "tools/land macos-space";

pub static CLIPPY_AND_APP: LazyLock<String> = LazyLock::new(|| {
    format!(
        "cd ~/readwyn-check/tree && {} && {}",
        ryn_land::macos::CLIPPY,
        ryn_land::macos::BUILD_APP
    )
});

/// Without these steps, tests fail in `ryn-core` (the crates of Linux: `fetch` has no `--target`),
/// `ryn-formats` (`7zz`), `ryn-tts` (espeak-ng), and `ryn-scene3d` (the 3D assets).
const FINISH_TREE: &str = "mkdir -p ~/readwyn-check/dot-tools \
         && ln -sfn ~/readwyn-check/dot-tools ~/readwyn-check/tree/.tools \
         && (cd ~/readwyn-check/tree \
         && (command -v 7zz >/dev/null || brew install -q sevenzip) \
         && cargo +1.97.0 fetch && CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=$HOME/readwyn-check/target cargo +1.97.0 run -q -p espeak-build && tools/fetch-tools && tools/fetch-library3d-assets)";

fn private_folder(commit: &str) -> String {
    format!("~/.local/share/readwyn-private/{commit}")
}

fn private_present(commit: &str) -> String {
    format!("test -f {}/AGENTS.md", private_folder(commit))
}

fn private_unpack(commit: &str) -> String {
    let folder = private_folder(commit);
    format!(
        "rm -rf {folder}.partial && mkdir -p {folder}.partial \
         && tar -xmzf - -C {folder}.partial && rm -rf {folder} && mv {folder}.partial {folder}"
    )
}

/// With debug information and incremental files, the tests filled 34 GiB of the 41 GiB free in the
/// VM; without them, 19 GiB.
const TEST: &str = "cd ~/readwyn-check/tree && CARGO_TARGET_DIR=$HOME/readwyn-check/target/repair-tests RYN_REQUIRE_ALL=1 RYN_WINDOW_TESTS=1 READWYN_ESPEAK=$HOME/readwyn-check/dot-tools/espeak/out/espeak-ng READWYN_ESPEAK_DATA=$HOME/readwyn-check/dot-tools/espeak/out CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 cargo +1.97.0 test";

const REMOVE_TEST_TARGET: &str = "rm -rf ~/readwyn-check/target/repair-tests";

/// Each group must end inside one hold. Each group builds the dependencies again, because each part
/// removes its target folder.
pub const TEST_GROUPS: [TestGroup; 4] = [
    TestGroup {
        name: "convert",
        packages: &["ryn-convert", "ryn-pdf-eval"],
        limit: PART_LIMIT,
        least: PART_LIMIT,
    },
    TestGroup {
        name: "core",
        packages: &["ryn-core"],
        limit: PART_LIMIT,
        least: PART_LIMIT,
    },
    TestGroup {
        name: "3d",
        packages: &[
            "ryn-scene3d",
            "ryn-library3d",
            "ryn-render3d",
            "ryn-platform",
        ],
        limit: PART_LIMIT,
        least: PART_LIMIT,
    },
    TestGroup {
        name: "rest",
        packages: &[],
        limit: REST_LIMIT,
        least: REST_LEAST,
    },
];

pub struct TestGroup {
    pub name: &'static str,
    /// Empty: the rest of the workspace.
    pub packages: &'static [&'static str],
    pub limit: Duration,
    pub least: Duration,
}

pub fn run_end(context: &Context) -> Instant {
    context.started + RUN_TIME.saturating_sub(RUN_RESERVE)
}

/// It reads the tree of a checkout with git, so it runs on the host.
const HOST_ONLY: &str = "ryn-repo-rules";

pub fn group_packages(packages: &[&str]) -> String {
    if packages.is_empty() {
        let mut args = format!("--workspace --exclude {HOST_ONLY}");
        for group in TEST_GROUPS {
            for package in group.packages {
                args.push_str(&format!(" --exclude {package}"));
            }
        }
        args
    } else {
        packages
            .iter()
            .map(|p| format!("-p {p}"))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

fn in_group(packages: &[&str], name: &str) -> bool {
    if packages.is_empty() {
        name != HOST_ONLY
            && !TEST_GROUPS
                .iter()
                .any(|group| group.packages.contains(&name))
    } else {
        packages.contains(&name)
    }
}

/// A name of two groups (`checks`) is in no group: the run of one group says nothing of a test of
/// the other.
pub fn group_binaries(packages: &[&str], members: &[parse::Member]) -> Vec<String> {
    let mut binaries: Vec<String> = Vec::new();
    for member in members.iter().filter(|m| in_group(packages, &m.name)) {
        for target in &member.targets {
            let alone = members
                .iter()
                .filter(|other| other.targets.contains(target))
                .all(|other| in_group(packages, &other.name));
            if alone && !binaries.contains(target) {
                binaries.push(target.clone());
            }
        }
    }
    binaries
}

pub fn group_command(packages: &[&str]) -> String {
    format!("{TEST} {} --no-fail-fast", group_packages(packages))
}

/// The rest of the command changes with each package that moves to another group.
fn group_mark(command: &str) -> String {
    let mut words = command
        .split(' ')
        .skip_while(|word| !matches!(*word, "--workspace" | "-p"));
    match (words.next(), words.next()) {
        (Some("-p"), Some(package)) => format!("-p {package} "),
        (Some(all), _) => format!("{all} "),
        _ => String::new(),
    }
}

fn group_run(group: &str) -> String {
    format!("{group}/run")
}

fn group_part(group: &str) -> String {
    part("macos-tests", "macos", &group_run(group))
}

fn clippy_part() -> String {
    part("macos-clippy", "macos", "clippy")
}

pub fn parts() -> Vec<String> {
    let mut parts = vec![part("journeys", "macos", "run"), clippy_part()];
    parts.extend(TEST_GROUPS.iter().map(|group| group_part(group.name)));
    parts
}

/// The finding of the closed pool at the end of the run names the reason of a part that the close
/// stopped: until its record, the part has no result.
fn ended(part: String, closed: bool) -> Vec<String> {
    if closed { Vec::new() } else { vec![part] }
}

pub fn macos(context: &Context, host_full: Option<&str>, saver: &dyn Parts) {
    let mut rest = Outcome::default();
    if let Some(line) = &context.macos_closed {
        rest.not_run("macos", "macos", "closed", STATUS, &closed_why(Some(line)));
        return saver.end(&parts(), rest);
    }
    let mac_wait = context.mac_wait;
    let mut busy = None;
    if host_full.is_none() && mac_wait < SHORTEST_WAIT {
        match claim(context, "journeys", mac_wait) {
            Ok(_) => {}
            Err(Taken::Not(why)) => busy = Some(why.text),
            Err(Taken::Closed) => {
                rest.not_run("macos", "macos", "closed", STATUS, &closed_why(None));
                return saver.end(&parts(), rest);
            }
        }
    }
    let no_vm = host_full.or(busy.as_deref());
    let limit = |count| journeys_limit(count, mac_wait);
    journeys(context, "macos", no_vm, &limit, saver);
    // A stop at the limit can end `ryn-journeys` before its own release: the next part must not
    // continue that hold.
    release_vm(context);
    clippy_and_tests(context, host_full, MACOS_TIME, saver);
}

fn clippy_and_tests(
    context: &Context,
    host_full: Option<&str>,
    total: Duration,
    saver: &dyn Parts,
) {
    let deadline = Instant::now() + total;
    let mut rest = Outcome::default();
    let mut earlier = Earlier::default();
    let mut closed = false;
    let mut claimed = false;
    let mut part = Outcome::default();
    match Hold::take(
        context, "clippy", PART_LIMIT, PART_LIMIT, deadline, host_full,
    ) {
        Err(Taken::Closed) => closed = true,
        Err(Taken::Not(why)) => {
            part.not_run("macos-clippy", "macos", "clippy", &CLIPPY_AND_APP, &why)
        }
        Ok(hold) => {
            claimed = true;
            closed = hold.join_into(&mut part, clippy(&hold));
            part.lines.push(hold.end());
        }
    }
    earlier.take(&mut part);
    saver.end(&ended(clippy_part(), closed), part);

    for TestGroup {
        name: group,
        packages,
        limit,
        least,
    } in TEST_GROUPS
    {
        if closed {
            break;
        }
        let command = group_command(packages);
        let label = format!("tests {group}");
        let mut part = Outcome::default();
        match Hold::take(context, &label, limit, least, deadline, host_full) {
            Err(Taken::Closed) => closed = true,
            Err(Taken::Not(why)) => {
                part.not_run("macos-tests", "macos", &group_run(group), &command, &why);
            }
            Ok(hold) => {
                claimed = true;
                let mut ran = tests(&hold, group, packages, &command);
                ran.join(clean(&hold, group));
                closed = hold.join_into(&mut part, ran);
                part.lines.push(hold.end());
            }
        }
        earlier.take(&mut part);
        saver.end(&ended(group_part(group), closed), part);
    }
    if closed {
        rest.not_run("macos", "macos", "closed", STATUS, &closed_why(None));
    } else if claimed {
        rest.passed
            .push(Pass::these("macos", "macos", vec!["closed".into()]));
    }
    rest.passed.extend(earlier.disk_pass());
    saver.end(&parts(), rest);
}

/// Each part has its own record, but in one run a fault wins over a pass of the same name in a later
/// part. Each part reads the same disk: one run counts a full disk one time, and passes the disk
/// only if no part found it full.
#[derive(Default)]
struct Earlier {
    found: BTreeSet<(String, String)>,
    disk: Option<Pass>,
}

impl Earlier {
    fn take(&mut self, part: &mut Outcome) {
        let full = self.full();
        part.found.retain(|f| !full || f.detector != DISK.0);
        if let Some(at) = part.passed.iter().position(|p| p.detector == DISK.0) {
            self.disk = Some(part.passed.remove(at));
        }
        for pass in &mut part.passed {
            if let Names::These(names) | Names::OfCommand(names, _) = &mut pass.names {
                names.retain(|n| !self.found.contains(&(pass.detector.clone(), n.clone())));
            }
        }
        let found = part.found.iter();
        self.found
            .extend(found.map(|f| (f.detector.clone(), f.name.clone())));
    }

    fn full(&self) -> bool {
        self.found.iter().any(|(detector, _)| detector == DISK.0)
    }

    fn disk_pass(&mut self) -> Option<Pass> {
        self.disk.take().filter(|_| !self.full())
    }
}

pub fn disk_outcome(space: Space, outcome: &mut Outcome) -> Result<(), Why> {
    let (detector, name) = DISK;
    match space {
        Space::Enough { note, .. } => {
            if let Some(note) = note {
                outcome.lines.push(format!("{detector} macos: {note}"));
            }
            outcome
                .passed
                .push(Pass::these(detector, "macos", vec![name.into()]));
            Ok(())
        }
        Space::Refused { why } => Err(Why::machine(why)),
        Space::Short { why, full } => {
            let why = Why::machine(why);
            if full {
                let output = why.text.split("; ").map(str::to_owned).collect();
                outcome.found.push(
                    Observation::not_run(detector, "macos", name, DISK_COMMAND, &why)
                        .with_output(output),
                );
            }
            Err(why)
        }
    }
}

fn clippy(hold: &Hold) -> Outcome {
    let mut outcome = Outcome::default();
    let not_run = |outcome: &mut Outcome, why: &Why| {
        outcome.not_run("macos-clippy", "macos", "clippy", &CLIPPY_AND_APP, why);
    };
    let space = hold.space();
    if let Err(why) = disk_outcome(space, &mut outcome) {
        not_run(&mut outcome, &why);
        return outcome;
    }
    let script = ryn_land::macos::build_script(&hold.context.commit);
    let clippy = hold.send_and_run("macos-clippy", &script, hold.left());
    if !clippy.text.contains(ryn_land::macos::BUILD_ENDED) {
        let why = match parse::status(&clippy.text) {
            Some(_) => Why::machine(format!(
                "the send of the tree to the macOS VM failed before clippy: {}",
                tail(&clippy, 3)
            )),
            None => hold.why_not_ended("the send and clippy", &clippy),
        };
        not_run(&mut outcome, &why);
        return outcome;
    }
    // On a new VM, the downloads take minutes that the first group of the tests does not have.
    hold.vm("macos-finish-tree", FINISH_TREE);
    match parse::status(&clippy.text) {
        Some(status) => {
            if status != 0 {
                if let Some(why) = machine_failed(&clippy) {
                    not_run(&mut outcome, &why);
                    return outcome;
                }
                outcome.found.push(
                    Observation::new(
                        "macos-clippy",
                        Kind::Fault,
                        "macos",
                        "clippy",
                        &CLIPPY_AND_APP,
                    )
                    .with_output(diagnostics_or_tail(&clippy)),
                );
            }
            outcome
                .passed
                .push(Pass::these("macos-clippy", "macos", vec!["clippy".into()]));
            outcome.ran("macos-clippy", "macos", clippy.seconds);
        }
        None => not_run(&mut outcome, &hold.why_not_ended("clippy", &clippy)),
    }
    outcome
}

/// The name of the finding of a test has no group: a test that moves to another group keeps its
/// finding.
fn tests(hold: &Hold, group: &str, packages: &[&str], command: &str) -> Outcome {
    let mut outcome = Outcome::default();
    let detector = format!("macos-tests {group}");
    let run_name = group_run(group);
    let not_run = |outcome: &mut Outcome, why: &Why| {
        outcome.not_run("macos-tests", "macos", &run_name, command, why);
    };
    if let Err(why) = hold.ready_to_build(&mut outcome) {
        not_run(&mut outcome, &why);
        return outcome;
    }
    let build = hold.vm(
        &format!("macos-tests-{group}-build"),
        &command.replace("--no-fail-fast", "--no-run"),
    );
    match parse::status(&build.text) {
        Some(0) => {}
        Some(_) => {
            if let Some(why) = machine_failed(&build) {
                not_run(&mut outcome, &why);
                return outcome;
            }
            outcome.found.push(
                Observation::new("macos-tests", Kind::Fault, "macos", &run_name, command)
                    .with_output(diagnostics_or_tail(&build)),
            );
            outcome
                .passed
                .push(Pass::these("macos-tests", "macos", vec![run_name.clone()]));
            outcome.ran(&detector, "macos", build.seconds);
            return outcome;
        }
        None => {
            not_run(
                &mut outcome,
                &hold.why_not_ended("the build of the tests", &build),
            );
            return outcome;
        }
    }
    match hold.free_gib() {
        Ok(free) if free >= VM_TEST_FREE_GIB => {}
        Ok(free) => {
            let why = Why::machine(format!(
                "after the build of the tests, the disk of the macOS VM has {free} GiB free, \
                 less than the {VM_TEST_FREE_GIB} GiB that the run of the tests needs: the \
                 upload tests need 5 % of the volume"
            ));
            not_run(&mut outcome, &why);
            return outcome;
        }
        Err(why) => {
            not_run(&mut outcome, &why);
            return outcome;
        }
    }
    let tests = hold.vm(&format!("macos-tests-{group}"), command);
    let Some(status) = parse::status(&tests.text) else {
        not_run(&mut outcome, &hold.why_not_ended("the tests", &tests));
        return outcome;
    };
    let own = match crate::detectors::workspace_members(&hold.context.tree) {
        Ok(members) => group_binaries(packages, &members),
        Err(why) => {
            outcome.lines.push(format!(
                "{detector} macos: no pass of the test binaries that ran to their end: {why}"
            ));
            Vec::new()
        }
    };
    outcome.join(test_results(command, &run_name, &tests.text, status, &own));
    outcome.ran(&detector, "macos", build.seconds + tests.seconds);
    outcome
}

/// Only status 0 passes a whole binary, also its ignored and removed tests: then no test failed and
/// no binary crashed.
fn test_results(command: &str, run_name: &str, text: &str, status: i32, own: &[String]) -> Outcome {
    let mut outcome = Outcome::default();
    let failed = ryn_test_rules::log::failed_tests(text);
    for test in &failed {
        let name = test.rsplit(' ').next().unwrap_or(test);
        let one = format!("{command} -- --exact {name}");
        outcome.found.push(
            Observation::new("macos-tests", Kind::Fault, "macos", test, &one)
                .with_output(ryn_test_rules::log::test_output(text, test)),
        );
    }
    let mut crashed = Vec::new();
    if status != 0 {
        for (binary, lines) in ryn_test_rules::log::crashed_binaries(text) {
            crashed.push(format!("a crash of the test binary {binary}:"));
            crashed.extend(last_lines(&lines.join("\n"), 40));
        }
        if crashed.is_empty() && failed.is_empty() {
            crashed = last_lines(text, 40);
        }
    }
    if !crashed.is_empty() {
        outcome.found.push(
            Observation::new("macos-tests", Kind::Fault, "macos", run_name, command)
                .with_output(crashed),
        );
    }
    let is_own = |binary: &str| {
        own.iter()
            .any(|o| o == binary.strip_suffix(" doc").unwrap_or(binary))
    };
    let (mut passed, shared): (Vec<String>, Vec<String>) = ryn_test_rules::log::passed_tests(text)
        .into_iter()
        .partition(|test| is_own(ryn_test_rules::log::binary_of(test)));
    if status == 0 || !failed.is_empty() {
        passed.push(run_name.to_owned());
    }
    outcome
        .passed
        .push(Pass::these("macos-tests", "macos", passed));
    if !shared.is_empty() {
        outcome.passed.push(Pass::of_command(
            "macos-tests",
            "macos",
            shared,
            group_mark(command),
        ));
    }
    if status != 0 {
        return outcome;
    }
    let ended: Vec<String> = ryn_test_rules::log::ended_binaries(text)
        .into_iter()
        .filter(|binary| is_own(binary))
        .collect();
    if !ended.is_empty() {
        outcome
            .passed
            .push(Pass::binaries("macos-tests", "macos", ended));
    }
    outcome
}

fn clean(hold: &Hold, group: &str) -> Outcome {
    let mut outcome = Outcome::default();
    let name = format!("{group}/clean");
    let clean = hold.vm_for("macos-tests-clean", REMOVE_TEST_TARGET, hold.clean_limit());
    if parse::status(&clean.text) == Some(0) {
        outcome
            .passed
            .push(Pass::these("macos-tests", "macos", vec![name]));
    } else {
        let why = Why::machine(format!(
            "the removal of ~/readwyn-check/target/repair-tests failed, so the disk of the VM \
             stays full: {}",
            tail(&clean, 3)
        ));
        outcome.not_run("macos-tests", "macos", &name, REMOVE_TEST_TARGET, &why);
    }
    outcome
}

struct Hold<'a> {
    context: &'a Context,
    part: String,
    limit: Duration,
    start: Instant,
    waited: u64,
    released: bool,
    closed: Cell<bool>,
}

fn run_end_why(least: Duration) -> Why {
    Why::machine(format!(
        "the end of the run of tools/repair detect was too near: a run lasts {} hours at most \
         (the time limit of its background task), and this part needs a hold of {} minutes at \
         least",
        RUN_TIME.as_secs() / 3600,
        least.as_secs() / 60
    ))
}

enum Taken {
    Closed,
    Not(Why),
}

fn claim(context: &Context, part: &str, wait: Duration) -> Result<Ended, Taken> {
    let program = context.dc_lease.as_str();
    let tree = context.tree.to_string_lossy().into_owned();
    let label = format!("macos-claim-{}", part.replace(' ', "-"));
    let mut words = vec![program, "claim", MACOS_POOL, "--repo", &tree];
    let limit = if wait < SHORTEST_WAIT {
        words.push("--no-wait");
        CLAIM_LIMIT_NO_WAIT
    } else {
        wait
    };
    let claim = run::run(&context.tree, &context.logs, &label, &words, limit);
    if ryn_land::lease::closed_after(claim.status, program, MACOS_POOL) {
        return Err(Taken::Closed);
    }
    if claim.passed() {
        return Ok(claim);
    }
    let status = run::run(
        &context.tree,
        &context.logs,
        "macos-status",
        &[program, "status", MACOS_POOL],
        SHORT_LIMIT,
    );
    Err(Taken::Not(Why::machine(format!(
        "no lease of {MACOS_POOL} after a wait of {} s ({}); {}",
        claim.seconds,
        claim.why_not_run(limit),
        status.text.lines().take(4).collect::<Vec<_>>().join(" / ")
    ))))
}

impl<'a> Hold<'a> {
    fn take(
        context: &'a Context,
        part: &str,
        limit: Duration,
        least: Duration,
        deadline: Instant,
        host_full: Option<&str>,
    ) -> Result<Hold<'a>, Taken> {
        if let Some(why) = host_full {
            return Err(Taken::Not(Why::machine(why)));
        }
        let before = |end: Instant, hold: Duration| {
            end.checked_sub(hold).map_or(Duration::ZERO, |last| {
                last.saturating_duration_since(Instant::now())
            })
        };
        let by_deadline = before(deadline, limit);
        if by_deadline.is_zero() {
            return Err(Taken::Not(Why::machine(format!(
                "the macOS time of the run ended before this part: the part starts no later \
                 than {} minutes before its end",
                limit.as_secs() / 60
            ))));
        }
        let by_run_end = before(run_end(context), least);
        if by_run_end.is_zero() {
            return Err(Taken::Not(run_end_why(least)));
        }
        let wait = context.mac_wait.min(by_deadline).min(by_run_end);
        let claim = claim(context, part, wait)?;
        let start = Instant::now();
        let hold = Hold {
            context,
            part: part.to_owned(),
            limit: limit.min(run_end(context).saturating_duration_since(start)),
            start,
            waited: claim.seconds,
            released: false,
            closed: Cell::new(false),
        };
        if hold.limit < least {
            return Err(Taken::Not(run_end_why(least)));
        }
        Ok(hold)
    }

    fn left(&self) -> Duration {
        self.limit
            .saturating_sub(self.start.elapsed() + END_RESERVE)
    }

    fn clean_limit(&self) -> Duration {
        CLEAN_LIMIT.min(
            self.limit
                .saturating_sub(self.start.elapsed() + HOST_GRACE + RELEASE_TIME),
        )
    }

    fn vm(&self, label: &str, script: &str) -> Ended {
        self.vm_for(label, script, self.left())
    }

    fn vm_for(&self, label: &str, script: &str, limit: Duration) -> Ended {
        if limit.is_zero() {
            return self.no_time(label);
        }
        if self.closed.get() {
            return self.after_close(label);
        }
        let program = self.context.dc_lease.as_str();
        let tree = self.context.tree.to_string_lossy().into_owned();
        let remote = vm_script(script, limit);
        self.seen(run::run(
            &self.context.tree,
            &self.context.logs,
            label,
            &[
                program,
                "run",
                MACOS_POOL,
                "--repo",
                &tree,
                "--",
                "sh",
                "-c",
                "exec orchard ssh vm \"$READWYN_VM\" \"$1\"",
                "sh",
                &remote,
            ],
            limit + Duration::from_secs(45),
        ))
    }

    fn join_into(&self, outcome: &mut Outcome, mut part: Outcome) -> bool {
        let closed = self.closed.get();
        if closed {
            part.found.retain(|found| found.kind != Kind::NotRun);
        }
        outcome.join(part);
        closed
    }

    fn seen(&self, ended: Ended) -> Ended {
        if ryn_land::lease::closed_after(ended.status, &self.context.dc_lease, MACOS_POOL) {
            self.closed.set(true);
        }
        ended
    }

    /// A limit of 0 would still give the command the host grace and the `-k 30` of `timeout`.
    fn no_time(&self, label: &str) -> Ended {
        let log = self.context.logs.join(format!("{label}.log"));
        Ended::not_started(log, "the part has no time left")
    }

    fn after_close(&self, label: &str) -> Ended {
        let log = self.context.logs.join(format!("{label}.log"));
        Ended::not_started(log, OWNER_CLOSED)
    }

    fn why_not_ended(&self, what: &str, ended: &Ended) -> Why {
        if self.left().is_zero() {
            Why::machine(format!(
                "{what} passed the time limit of its part: the part holds the macOS VM {} \
                 minutes at most",
                self.limit.as_secs() / 60
            ))
        } else {
            Why::machine(format!("{what} did not end: {}", tail(ended, 3)))
        }
    }

    fn free_gib(&self) -> Result<u64, Why> {
        let probe = self.vm("macos-df", "df -Pk /System/Volumes/Data");
        let df: Vec<&str> = probe
            .text
            .lines()
            .filter(|l| !l.starts_with(parse::STATUS_LINE))
            .collect();
        match (
            parse::status(&probe.text),
            ryn_land::macos::free_gib(&df.join("\n")),
        ) {
            (Some(0), Some(free)) => Ok(free),
            _ => Err(Why::machine(format!(
                "the macOS VM did not answer: {}",
                tail(&probe, 3)
            ))),
        }
    }

    fn space(&self) -> Space {
        make_space(&Where::vm_over_orchard_ssh(), &[], &mut |script| {
            let ended = self.vm("macos-space", script);
            let passed = parse::status(&ended.text) == Some(0);
            ryn_land::macos::space::answer(passed, ended.text.clone(), || tail(&ended, 3))
        })
    }

    fn ready_to_build(&self, outcome: &mut Outcome) -> Result<(), Why> {
        disk_outcome(self.space(), outcome)?;
        self.send()?;
        self.private_files()
    }

    fn private_files(&self) -> Result<(), Why> {
        let commit = ryn_test_rules::private::commit(&self.context.tree).map_err(Why::machine)?;
        let present = self.vm("macos-private", &private_present(&commit));
        match parse::status(&present.text) {
            Some(0) => return Ok(()),
            Some(_) => {}
            None => {
                return Err(self.why_not_ended("the check of the private files", &present));
            }
        }
        let files = ryn_test_rules::private::fetch(&self.context.tree)
            .map_err(Why::machine)?
            .to_string_lossy()
            .into_owned();
        let send = self.piped(
            "macos-private-send",
            "tar -czf - -C \"$2\" .",
            &files,
            &private_unpack(&commit),
            self.left(),
        );
        match parse::status(&send.text) {
            Some(0) => Ok(()),
            Some(_) => Err(Why::machine(format!(
                "the send of the private files to the macOS VM failed: {}",
                tail(&send, 3)
            ))),
            None => Err(self.why_not_ended("the send of the private files to the macOS VM", &send)),
        }
    }

    /// The tests read `site/` too, unlike the build of the macOS check of `tools/land`.
    fn send(&self) -> Result<(), Why> {
        let unpack = format!(
            "rm -rf ~/readwyn-check/tree && mkdir -p ~/readwyn-check/tree \
             && tar -xmzf - -C ~/readwyn-check/tree && {FINISH_TREE}"
        );
        let send = self.send_and_run("macos-send", &unpack, self.left());
        match parse::status(&send.text) {
            Some(0) => Ok(()),
            Some(_) => Err(Why::machine(format!(
                "the send of the tree to the macOS VM failed (the unpack, brew install sevenzip, cargo fetch, espeak-build, tools/fetch-tools, or tools/fetch-library3d-assets): {}",
                tail(&send, 3)
            ))),
            None => Err(self.why_not_ended("the send of the tree to the macOS VM", &send)),
        }
    }

    /// `script` reads the `tar.gz` of the tree of the commit from stdin.
    fn send_and_run(&self, label: &str, script: &str, limit: Duration) -> Ended {
        let start = Instant::now();
        let tree = format!("{}^{{tree}}", self.context.commit);
        let reply = self.piped(
            &format!("{label}-ask"),
            "git -C \"$1\" rev-list --objects --no-object-names \"$2\"",
            &tree,
            &objects::ask(),
            limit,
        );
        if parse::status(&reply.text) != Some(0) {
            return reply;
        }
        let list = self.context.logs.join(format!("{label}-missing"));
        let written = std::fs::write(&list, objects::missing(&reply.text));
        let id = match written.map_err(|e| format!("{}: {e}", list.display())) {
            Ok(()) => crate::detect::git(&self.context.tree, &["rev-parse", "--verify", &tree]),
            Err(why) => Err(why),
        };
        match id {
            Ok(id) => self.piped(
                label,
                "git -C \"$1\" pack-objects -q --stdout < \"$2\"",
                &list.to_string_lossy(),
                &objects::unpack(&id, script),
                limit.saturating_sub(start.elapsed()),
            ),
            Err(why) => Ended::not_started(self.context.logs.join(format!("{label}.log")), &why),
        }
    }

    /// In `source`, `$1` is the tree of the run and `$2` is `value`.
    fn piped(
        &self,
        label: &str,
        source: &str,
        value: &str,
        script: &str,
        limit: Duration,
    ) -> Ended {
        if limit.is_zero() {
            return self.no_time(label);
        }
        if self.closed.get() {
            return self.after_close(label);
        }
        let tree = self.context.tree.to_string_lossy().into_owned();
        let program = self.context.dc_lease.as_str();
        let remote = vm_script(script, limit);
        self.seen(run::script(
            &self.context.tree,
            &self.context.logs,
            label,
            &format!(
                "{source} | \"$4\" run readwyn-macos --repo \"$1\" -- sh -c 'exec orchard ssh vm \"$READWYN_VM\" \"$1\"' sh \"$3\""
            ),
            &[&tree, value, &remote, program],
            limit + Duration::from_secs(45),
        ))
    }

    fn end(mut self) -> String {
        self.release();
        format!(
            "macos part {}: waited {} s for the VM, held it {} s",
            self.part,
            self.waited,
            self.start.elapsed().as_secs()
        )
    }

    fn release(&mut self) {
        if self.released {
            return;
        }
        self.released = true;
        release_vm(self.context);
    }
}

fn release_vm(context: &Context) {
    let tree = context.tree.to_string_lossy().into_owned();
    run::run(
        &context.tree,
        &context.logs,
        "macos-release",
        &[&context.dc_lease, "release", MACOS_POOL, "--repo", &tree],
        RELEASE_LIMIT,
    );
}

impl Drop for Hold<'_> {
    fn drop(&mut self) {
        self.release();
    }
}

fn vm_script(script: &str, limit: Duration) -> String {
    in_own_group("zsh -lc", script, limit)
}

/// With its own process group, the watchdog ends only the processes of the script, never one of
/// `orchard` in the VM.
fn in_own_group(shell: &str, script: &str, limit: Duration) -> String {
    format!(
        "exec perl -e 'setpgrp(0, 0); exec @ARGV' {shell} {}",
        ryn_api::command_line::shell_word(&watched(script, limit))
    )
}

/// The watchdog is one process: `kill` of a subshell leaves its `sleep` until the limit.
/// It writes to `/dev/null`, else it keeps the connection open.
/// The status is in `code`: `status` is read-only in zsh.
pub fn watched(script: &str, limit: Duration) -> String {
    format!(
        "perl -e 'sleep shift; kill TERM => 0' {} </dev/null >/dev/null 2>&1 & watchdog=$!; \
         ( {script} ) 2>&1; code=$?; kill $watchdog 2>/dev/null; echo \"{}$code\"",
        limit.as_secs().max(1),
        parse::STATUS_LINE
    )
}

#[cfg(test)]
#[path = "macos_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "macos_send_tests.rs"]
mod send_tests;
