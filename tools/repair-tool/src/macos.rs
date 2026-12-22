//! The macOS detectors (`journeys` on macOS, `macos-clippy`, `macos-tests`, and `macos-disk`
//! for a disk that the cleanup before a build cannot free), in parts. Each
//! part takes its own lease of the VM, holds it for the limit of the part at most, and
//! releases it: one hold of the macOS VM lasts 20 minutes at most (`PART_LIMIT`), so that
//! the landings and the journey runs of the other sessions get the VM between two parts.
//! The one exception is the group `rest` of the tests (`REST_LIMIT`). No hold lasts past the
//! end of the run (`run_end`): a part that would not get its shortest useful hold before it
//! does not claim the VM.
//!
//! The parts: the journeys; clippy of the workspace; and for each group of `TEST_GROUPS`,
//! the build and the run of its tests. Each part of clippy and of the tests has a hard time
//! limit: a watchdog in the VM ends each of its commands at the limit of its part
//! (`watched`), the part releases the lease, and the part gives a finding `not-run` with the
//! reason. The journeys take no lease here: the batch of `ryn-journeys run macos` takes one
//! hold for its build and one for each run of a journey, each within 20 minutes, and runs
//! each journey of the list: this module stops it on the host only at `journeys_limit`,
//! which grows with the number of journeys. The time of the other parts starts after it.
//!
//! While the owner closed the pool `readwyn-macos` (`dc-lease status`, read by
//! [`pool_closed`] into `Context::macos_closed`), no part runs: one finding `not-run`
//! (`macos-closed-macos-not-run`), and no claim. If a claim or a command of a part ends with
//! `ryn_land::lease::CLOSED` (the owner closed the pool during the run), no later part
//! claims the VM, and the run gives the same finding.
//!
//! Between two parts, another session can replace `~/readwyn-check/tree`: each build through
//! `orchard ssh` replaces the tree (`docs/platforms/vm-macos.md`, "The disk of the VM"). The
//! clippy part sends the tree of the commit itself (`ryn_land::macos::build_script`), and
//! each part of the tests reads the marker `.repair-commit` of the tree first, and sends the
//! tree again if the marker is not the commit of this run. A part never tests the tree of
//! another session.

use std::cell::Cell;
use std::sync::LazyLock;
use std::time::{Duration, Instant};

use ryn_land::lease::OWNER_CLOSED;
use ryn_land::macos::space::{Space, Where, make_space};

use crate::detectors::{Context, Outcome, diagnostics_or_tail, journeys, tail};
use crate::finding::{Kind, Observation, Why, last_lines};
use crate::parse;
use crate::run::{self, Ended};
use crate::store::Pass;

/// The pool of the macOS VM.
pub use ryn_land::lease::MACOS_POOL;

/// The command that shows the closed state of the pool, also in a finding.
const STATUS: &str = "dc-lease status readwyn-macos";

/// The line of the close of the pool `readwyn-macos` in `dc-lease status` of the program
/// `program` (`ryn_land::lease::status_line`), or `None` if the pool is open or the status
/// does not answer: then the first claim gives `ryn_land::lease::CLOSED`.
pub fn pool_closed(program: &str) -> Option<String> {
    ryn_land::lease::status_line(program, MACOS_POOL)
        .ok()
        .flatten()
}

/// Why no macOS part ran: the owner closed the pool. `line` is the line of `dc-lease
/// status`, if the run read it.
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

/// The longest hold of the VM: one part.
pub const PART_LIMIT: Duration = Duration::from_secs(20 * 60);
/// The longest hold of the part of the group `rest` of the tests. Its tests went over the
/// 20 minutes of `PART_LIMIT` on 2 of 3 daily checks (finding
/// `macos-tests-rest-run-macos-not-run`; the build and the run of the tests took 739 s on
/// 2026-12-20), and the owner allowed this part 1 hour on 2026-12-21 ("It's ok take up to
/// 1h"). Each other part keeps `PART_LIMIT`.
pub const REST_LIMIT: Duration = Duration::from_secs(60 * 60);
/// The shortest useful hold of the part `rest`: the part ended in 752 s on 2026-12-20 and in
/// 761 s on 2026-12-21 (a measurement of the repair), and a hold of 936 s did not end it on
/// 2026-12-21. A shorter hold ends the tests in most runs, and only takes the VM from the
/// other sessions.
pub const REST_LEAST: Duration = Duration::from_secs(20 * 60);
/// The longest time of one run of `tools/repair detect`: step 3 of
/// `.claude/skills/repair/SKILL.md` runs it as a background task with the longest time limit
/// of such a task, 2 hours. The macOS detectors record their findings once, at the end of
/// all their parts: a run that the end of the task stops records no macOS result.
pub const RUN_TIME: Duration = Duration::from_secs(2 * 60 * 60);
/// The end of the run that the macOS parts leave free: the start of the background task
/// before `Context::started`, the record of the findings, and the releases of the leases.
const RUN_RESERVE: Duration = Duration::from_secs(5 * 60);
/// What the host adds to the limit of a command of the VM: 45 s for the start of
/// `dc-lease run` and `orchard ssh` before the watchdog, and the 30 s of `timeout -k` after it.
const HOST_GRACE: Duration = Duration::from_secs(45 + 30);
/// The time limit of the removal of the target folder of the tests (6 s on 2026-12-18).
const CLEAN_LIMIT: Duration = Duration::from_secs(60);
/// The time limit of `dc-lease release`, and its longest time with the 30 s of `timeout -k`.
const RELEASE_LIMIT: Duration = Duration::from_secs(30);
const RELEASE_TIME: Duration = Duration::from_secs(30 + 30);
/// The end of each part that its work leaves free: the host grace of the last command, the
/// removal of the target folder of the tests with its host grace, and the release. With it,
/// a part ends within its limit also when the VM hangs.
const END_RESERVE: Duration = Duration::from_secs(75 + 60 + 75 + 60);
/// The time of all the macOS parts of one run, with the waits for the VM: the limit of
/// clippy and of each group of the tests. Each claim starts the limit of its part before
/// its end, so the last part ends within it too. The end of the run (`run_end`) can end it
/// earlier.
pub const MACOS_TIME: Duration = Duration::from_secs(140 * 60);
/// The time of the build hold of the macOS journeys (the send, the build of the app and of
/// the guest, the install), without its wait for the VM.
const JOURNEYS_BUILD: Duration = Duration::from_secs(60 * 60);

/// The time limit of the batch of `count` macOS journeys: the build hold and, for each
/// journey, one hold of `PART_LIMIT` and one wait of `mac_wait` for the VM between two holds.
/// The batch releases the VM after each hold. No total limit leaves a journey NOT RUN while
/// the batch goes on: this limit only ends a batch that hangs. On 2026-12-19, a total limit
/// of 40 minutes left 5 of 14 journeys NOT RUN.
pub fn journeys_limit(count: usize, mac_wait: Duration) -> Duration {
    let count = u32::try_from(count.max(1)).unwrap_or(u32::MAX);
    JOURNEYS_BUILD + mac_wait + (PART_LIMIT + mac_wait).saturating_mul(count)
}
/// The time limit of `dc-lease status`.
const SHORT_LIMIT: Duration = Duration::from_secs(60);

/// Less free space than this, in GiB, after the build of the tests: the tests do not run.
/// The upload tests of `ryn-server` and `ryn-client` need 5 % of the volume free
/// (`docs/build-and-test.md`, "Free space for the upload tests"), 9 GiB of the 181 GiB of
/// the VM, and the tests write their own files.
const VM_TEST_FREE_GIB: u64 = 15;

/// The finding of a disk that the cleanup cannot free: detector, name, and the command that
/// runs the cleanup by hand. Its output names the largest folders, so that the owner sees
/// what fills the disk (`.claude/skills/repair/SKILL.md`, step 5: escalate it at once).
const DISK: (&str, &str) = ("macos-disk", "full");
pub const DISK_COMMAND: &str = "tools/land macos-space";

/// The marker of the tree in the VM: the commit of the last send of `tools/repair`.
const MARKER: &str = "~/readwyn-check/tree/.repair-commit";

/// The command of a finding of clippy: `ryn_land::macos::CLIPPY` in the tree of the builds
/// through `orchard ssh`. The part runs it with `ryn_land::macos::build_script`, the one
/// script of these builds.
pub static CLIPPY: LazyLock<String> =
    LazyLock::new(|| format!("cd ~/readwyn-check/tree && {}", ryn_land::macos::CLIPPY));

/// The end of the tree of this run in `~/readwyn-check/tree`, after its unpack: the link
/// to `.tools` beside the tree, the crates of every target in the cargo cache of the VM
/// (`cargo fetch` without `--target`), its tools (`tools/fetch-tools`) and its assets of
/// the 3D library (`tools/fetch-library3d-assets`), and the marker last. A build on macOS
/// downloads only the crates of macOS, and the test `linux_dependencies` of `ryn-core`
/// reads the dependencies of the Linux targets with `cargo metadata --offline`: its module
/// comment says that it runs where cargo runs. The conversion tests need the tools. The
/// tests of `ryn-scene3d` need the models of the assets: without them the scene draws
/// simple shapes, and `the_floor_is_darker_at_the_foot_of_each_thing` fails
/// (`docs/build-and-test.md`, "Git worktrees"). A failed fetch is no tree of this run.
fn finish_tree(commit: &str) -> String {
    format!(
        "mkdir -p ~/readwyn-check/dot-tools \
         && ln -sfn ~/readwyn-check/dot-tools ~/readwyn-check/tree/.tools \
         && (cd ~/readwyn-check/tree && cargo +1.97.0 fetch && tools/fetch-tools && tools/fetch-library3d-assets) \
         && echo {commit} > {MARKER}"
    )
}

/// The folder of the private files of the commit `commit` of the private repository in the
/// VM: the folder of that commit in the store of `ryn_test_rules::private`, where the tests
/// find it without a variable (`docs/build-and-test.md`, "The private files").
fn private_folder(commit: &str) -> String {
    format!("~/.local/share/readwyn-private/{commit}")
}

/// The script that passes if the VM holds the private files of `commit`.
fn private_present(commit: &str) -> String {
    format!("test -f {}/AGENTS.md", private_folder(commit))
}

/// The script that unpacks the private files of `commit` from its input (`tar -cz`). The
/// folder gets its name only when it is whole: the files of a commit never change, so a
/// folder that exists needs no second send.
fn private_unpack(commit: &str) -> String {
    let folder = private_folder(commit);
    format!(
        "rm -rf {folder}.partial && mkdir -p {folder}.partial \
         && tar -xmzf - -C {folder}.partial && rm -rf {folder} && mv {folder}.partial {folder}"
    )
}

/// The start of a command of the tests. The tests build in `target/repair-tests`, a folder
/// that only `tools/repair` uses, without debug information and incremental files: with
/// them, the tests of the workspace filled 34 GiB of the 41 GiB free on the disk of the VM;
/// without them, 19 GiB (2026-12-18).
const TEST: &str = "cd ~/readwyn-check/tree && CARGO_TARGET_DIR=$HOME/readwyn-check/target/repair-tests CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 cargo +1.97.0 test";

/// The removal of the target folder of the tests. Each part of the tests removes it at its
/// end, in its own hold: no other session uses the folder, so no session loses a build, and
/// the next holder gets the free space back.
const REMOVE_TEST_TARGET: &str = "rm -rf ~/readwyn-check/target/repair-tests";

/// The groups of the tests, each one part. The run of the tests of the workspace took
/// 1635 s on 2026-12-18 (the sum of the times of the test binaries); `ryn-convert` took
/// 492 s, `ryn-core` 372 s, `ryn-scene3d`, `ryn-library3d`, `ryn-render3d`, and
/// `ryn-platform` 319 s, and the other packages 452 s. The build of the tests of the
/// workspace took 270 s. The last group has no packages: it is the rest of the workspace,
/// so a new package is in it. `ryn-pdf-eval` (the baseline of calibre, 90 s of tests) is in
/// the group `convert`, which ends inside one hold: on 2026-12-19 the part `convert` took
/// 474 s from the claim to its end, and the part `rest` stopped in the tests of
/// `ryn-ui-layout` when the time of the run ended (finding `macos-tests-rest-run-macos-not-run`).
/// A group of its own would build the dependencies again: each part removes its target folder.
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

/// One group of the tests: one part, with its own hold of the VM.
pub struct TestGroup {
    pub name: &'static str,
    /// The packages of `cargo test` (the rest of the workspace if empty).
    pub packages: &'static [&'static str],
    /// The longest hold of the part.
    pub limit: Duration,
    /// The shortest useful hold of the part. If the end of the run (`run_end`) leaves less,
    /// the part does not claim the VM.
    pub least: Duration,
}

/// The end of the macOS parts of a run: `RUN_TIME` after its start, less `RUN_RESERVE`. A
/// hold ends at this end at the latest.
pub fn run_end(context: &Context) -> Instant {
    context.started + RUN_TIME.saturating_sub(RUN_RESERVE)
}

/// The package that no group of the tests holds: `ryn-repo-rules` reads the tree of a checkout
/// with git, so it runs on the host.
const HOST_ONLY: &str = "ryn-repo-rules";

/// The packages of `cargo test` for the group `packages` (the rest of the workspace if
/// empty), without [`HOST_ONLY`].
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

/// True if the package `name` is in the group of `packages` (the rest of the workspace if
/// empty): the packages of [`group_packages`].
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

/// The test binaries of the group of `packages` in the packages `members` of the workspace
/// (`cargo metadata`): each target name whose packages are all in the group. A name of two
/// groups (`checks`) is in no group: the run of one group says nothing of a test of the
/// other group.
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

/// The command of the tests of a group.
pub fn group_command(packages: &[&str]) -> String {
    format!("{TEST} {} --no-fail-fast", group_packages(packages))
}

/// The macOS detectors: each part under its own lease, until `MACOS_TIME` ends. If the owner
/// closed the pool (`Context::macos_closed`, or a claim that ends with 69), one finding
/// `not-run`, and no claim after it.
pub fn macos(context: &Context, host_full: Option<&str>) -> Outcome {
    macos_within(context, host_full, MACOS_TIME)
}

/// [`macos`] with the time `total` for all its parts.
pub fn macos_within(context: &Context, host_full: Option<&str>, total: Duration) -> Outcome {
    let mut outcome = Outcome::default();
    if let Some(line) = &context.macos_closed {
        outcome.not_run("macos", "macos", "closed", STATUS, &closed_why(Some(line)));
        return outcome;
    }
    // The journeys: the batch of `ryn-journeys` takes and releases its own holds, one for
    // each journey, and runs each journey of the list (`journeys_limit`).
    let mac_wait = context.mac_wait;
    outcome.join(journeys(context, "macos", host_full, &|count| {
        journeys_limit(count, mac_wait)
    }));
    // A stop of the journeys at their limit can end the host `ryn-journeys` before its own
    // release: the next part must not continue that hold as the same holder.
    release_vm(context);
    // The time of the other parts starts after the journeys: the journeys take no time of
    // clippy and of the tests.
    let deadline = Instant::now() + total;

    // Clippy of the workspace.
    let mut closed = false;
    // True after a claim of a part passed: only then the pool was open in this run.
    let mut claimed = false;
    match Hold::take(
        context, "clippy", PART_LIMIT, PART_LIMIT, deadline, host_full,
    ) {
        Err(Taken::Closed) => closed = true,
        Err(Taken::Not(why)) => outcome.not_run("macos-clippy", "macos", "clippy", &CLIPPY, &why),
        Ok(hold) => {
            claimed = true;
            closed = hold.join_into(&mut outcome, clippy(&hold));
            outcome.lines.push(hold.end());
        }
    }

    // The tests, one group in each part.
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
        let part = format!("tests {group}");
        match Hold::take(context, &part, limit, least, deadline, host_full) {
            Err(Taken::Closed) => closed = true,
            Err(Taken::Not(why)) => outcome.not_run(
                "macos-tests",
                "macos",
                &format!("{group}/run"),
                &command,
                &why,
            ),
            Ok(hold) => {
                claimed = true;
                let mut part = tests(&hold, group, packages, &command);
                part.join(clean(&hold, group));
                closed = hold.join_into(&mut outcome, part);
                outcome.lines.push(hold.end());
            }
        }
    }
    if closed {
        outcome.not_run("macos", "macos", "closed", STATUS, &closed_why(None));
    } else if claimed {
        // The pool was open for each part: the finding of the closed pool is confirmed.
        outcome
            .passed
            .push(Pass::these("macos", "macos", vec!["closed".into()]));
    }
    outcome
}

/// The outcome of the cleanup of the disk before a build (`ryn_land::macos::space`): the
/// line of what it removed, the pass of the finding `macos-disk-full-macos-not-run` if the
/// disk has the space, and the finding if the cleanup ran to its end and the disk is still
/// under the limit. `Err`: no build runs.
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

/// Clippy of the workspace, in one hold: `ryn_land::macos::build_script` replaces the tree
/// with the commit and runs clippy, then the part finishes the tree for the tests.
fn clippy(hold: &Hold) -> Outcome {
    let mut outcome = Outcome::default();
    let not_run = |outcome: &mut Outcome, why: &Why| {
        outcome.not_run("macos-clippy", "macos", "clippy", &CLIPPY, why);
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
    // The tree is the commit now: with its `.tools` and its marker, the tests use it.
    let commit = &hold.context.commit;
    hold.vm("macos-finish-tree", &finish_tree(commit));
    match parse::status(&clippy.text) {
        Some(status) => {
            if status != 0 {
                outcome.found.push(
                    Observation::new("macos-clippy", Kind::Fault, "macos", "clippy", &CLIPPY)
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

/// The build and the run of the tests of one group, in one hold. The name of a finding of a
/// test is the name of `ryn_test_rules::log::failed_tests`, without the group: a test that
/// moves to another group keeps its finding. A run confirms the finding of each test that
/// passed in it (`ryn_test_rules::log::passed_tests`), and, after a run with status 0, of
/// each test of a binary of the group that libtest called good ([`test_results`]).
fn tests(hold: &Hold, group: &str, packages: &[&str], command: &str) -> Outcome {
    let mut outcome = Outcome::default();
    let detector = format!("macos-tests {group}");
    let run_name = format!("{group}/run");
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
                 upload tests need 5 % of the volume (docs/build-and-test.md, \"Free space \
                 for the upload tests\")"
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

/// The findings and the passes of one run of the tests of a group: its output `text` and
/// its status. The caller gives them only if the build of the tests passed and the run gave
/// its status line (no stop at the time limit). A finding of a failed test has the name that
/// `ryn_test_rules::log::failed_tests` gives, without the group, and the run confirms each
/// test that passed in it. A failed run without a failed test (a crash of a test binary) is
/// one finding of the run.
///
/// If the run exited with status 0, it also passes each binary of `own` (the binaries of this
/// group only, [`group_binaries`]) that libtest called good in each of its runs
/// (`ryn_test_rules::log::ended_binaries`): it confirms a finding of a test of that binary,
/// also a test that is ignored or gone. Status 0 means that each test binary of the group
/// exited 0: no test failed and no binary crashed. A run with another status, and a binary
/// of another group, pass no test that the run did not name.
fn test_results(command: &str, run_name: &str, text: &str, status: i32, own: &[String]) -> Outcome {
    let mut outcome = Outcome::default();
    let failed = ryn_test_rules::log::failed_tests(text);
    for test in &failed {
        let name = test.rsplit(' ').next().unwrap_or(test);
        let one = format!("{command} -- --exact {name}");
        outcome.found.push(
            Observation::new("macos-tests", Kind::Fault, "macos", test, &one)
                .with_output(parse::test_output(text, test)),
        );
    }
    if status != 0 && failed.is_empty() {
        outcome.found.push(
            Observation::new("macos-tests", Kind::Fault, "macos", run_name, command)
                .with_output(last_lines(text, 40)),
        );
    }
    let mut passed = ryn_test_rules::log::passed_tests(text);
    if status == 0 || !failed.is_empty() {
        passed.push(run_name.to_owned());
    }
    outcome
        .passed
        .push(Pass::these("macos-tests", "macos", passed));
    if status != 0 {
        return outcome;
    }
    let ended: Vec<String> = ryn_test_rules::log::ended_binaries(text)
        .into_iter()
        .filter(|binary| {
            own.iter()
                .any(|o| o == binary.strip_suffix(" doc").unwrap_or(binary))
        })
        .collect();
    if !ended.is_empty() {
        outcome
            .passed
            .push(Pass::binaries("macos-tests", "macos", ended));
    }
    outcome
}

/// The removal of the target folder of the tests at the end of a part of the tests. A
/// removal that fails leaves the disk full for the next holder: a finding.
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

/// One hold of the VM: the lease of the tree of the daily check, from the claim to the
/// release. Its drop releases the lease too.
struct Hold<'a> {
    context: &'a Context,
    part: String,
    /// The longest hold of the part.
    limit: Duration,
    start: Instant,
    /// The time of the wait for the lease.
    waited: u64,
    released: bool,
    /// True after a command of the hold ended with `ryn_land::lease::CLOSED`: a close with
    /// `--now` ended the lease.
    closed: Cell<bool>,
}

/// Why a part does not claim the VM: the end of the run leaves less than `least`, its
/// shortest useful hold.
fn run_end_why(least: Duration) -> Why {
    Why::machine(format!(
        "the end of the run of tools/repair detect was too near: a run lasts {} hours at most \
         (the time limit of its background task), and this part needs a hold of {} minutes at \
         least",
        RUN_TIME.as_secs() / 3600,
        least.as_secs() / 60
    ))
}

/// Why a part got no hold.
enum Taken {
    /// The claim ended with `ryn_land::lease::CLOSED`.
    Closed,
    Not(Why),
}

impl<'a> Hold<'a> {
    /// Waits for the lease, until `context.mac_wait`, at most until `limit` (the longest hold
    /// of the part) before `deadline`, so that the part ends before the deadline, and at most
    /// until `least` (its shortest useful hold) before the end of the run (`run_end`). The
    /// hold lasts `limit`, or less if the end of the run comes first.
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
        let program = context.dc_lease.as_str();
        let tree = context.tree.to_string_lossy().into_owned();
        let label = format!("macos-claim-{}", part.replace(' ', "-"));
        let claim = run::run(
            &context.tree,
            &context.logs,
            &label,
            &[program, "claim", MACOS_POOL, "--repo", &tree],
            wait,
        );
        if ryn_land::lease::closed_after(claim.status, program, MACOS_POOL) {
            return Err(Taken::Closed);
        }
        if !claim.passed() {
            let status = run::run(
                &context.tree,
                &context.logs,
                "macos-status",
                &[program, "status", MACOS_POOL],
                SHORT_LIMIT,
            );
            return Err(Taken::Not(Why::machine(format!(
                "no lease of {MACOS_POOL} after a wait of {} s ({}); {}",
                claim.seconds,
                claim.why_not_run(wait),
                status.text.lines().take(4).collect::<Vec<_>>().join(" / ")
            ))));
        }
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
        // A claim that came late leaves less than the shortest useful hold: its drop releases
        // the VM at once.
        if hold.limit < least {
            return Err(Taken::Not(run_end_why(least)));
        }
        Ok(hold)
    }

    /// The time that the work of the part still has.
    fn left(&self) -> Duration {
        self.limit
            .saturating_sub(self.start.elapsed() + END_RESERVE)
    }

    /// The limit of the removal of the target folder of the tests: `CLEAN_LIMIT`, or less, so
    /// that the removal and the release end within the limit of the part.
    fn clean_limit(&self) -> Duration {
        CLEAN_LIMIT.min(
            self.limit
                .saturating_sub(self.start.elapsed() + HOST_GRACE + RELEASE_TIME),
        )
    }

    /// Runs `script` in the VM, with the time that the part still has.
    fn vm(&self, label: &str, script: &str) -> Ended {
        self.vm_for(label, script, self.left())
    }

    /// Runs `script` in the VM with the limit `limit` of the watchdog.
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

    /// Joins `part`, the outcome of this hold, into `outcome`, and gives true if the owner
    /// closed the pool during the hold: then the not-run findings of the part go, because
    /// the one finding of the closed pool names their cause.
    fn join_into(&self, outcome: &mut Outcome, mut part: Outcome) -> bool {
        let closed = self.closed.get();
        if closed {
            part.found.retain(|found| found.kind != Kind::NotRun);
        }
        outcome.join(part);
        closed
    }

    /// `ended` of a command of the hold: a close of the pool
    /// (`ryn_land::lease::closed_after`) marks the hold as closed.
    fn seen(&self, ended: Ended) -> Ended {
        if ryn_land::lease::closed_after(ended.status, &self.context.dc_lease, MACOS_POOL) {
            self.closed.set(true);
        }
        ended
    }

    /// A command of the VM that does not start: the part has no time left. A limit of 0
    /// would give the command the host grace and the `-k 30` of `timeout` beyond the part.
    fn no_time(&self, label: &str) -> Ended {
        let log = self.context.logs.join(format!("{label}.log"));
        Ended::not_started(log, "the part has no time left")
    }

    /// A command of the VM that does not start: the owner closed the pool during the hold,
    /// and no command claims it again.
    fn after_close(&self, label: &str) -> Ended {
        let log = self.context.logs.join(format!("{label}.log"));
        Ended::not_started(log, OWNER_CLOSED)
    }

    /// Why a command of the part has no status line: the watchdog ended it at the limit of
    /// the part, or the VM did not answer.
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

    /// The free space of the VM in GiB.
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

    /// The cleanup of the disk of the VM before a build (`ryn_land::macos::space`), in this
    /// hold.
    fn space(&self) -> Space {
        make_space(&Where::vm_over_orchard_ssh(), &[], &mut |script| {
            let ended = self.vm("macos-space", script);
            let passed = parse::status(&ended.text) == Some(0);
            ryn_land::macos::space::answer(passed, ended.text.clone(), || tail(&ended, 3))
        })
    }

    /// The free space for a build, and the tree of this run in `~/readwyn-check/tree`.
    fn ready_to_build(&self, outcome: &mut Outcome) -> Result<(), Why> {
        disk_outcome(self.space(), outcome)?;
        let marker = self.vm("macos-marker", &format!("cat {MARKER} 2>/dev/null; true"));
        if parse::status(&marker.text).is_none() {
            return Err(self.why_not_ended("the read of the marker of the tree", &marker));
        }
        if !marker.text.lines().any(|l| l.trim() == self.context.commit) {
            self.send()?;
        }
        self.private_files()
    }

    /// The private files that the tree of the run needs, in the store of the VM
    /// ([`private_folder`]). If the VM does not hold the files of that commit, this machine
    /// sends them: `ryn_test_rules::private::fetch` brings them here first. Without them, a
    /// test that needs a private file would skip, and no part of the tests may skip.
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

    /// Sends the whole tree of the commit to `~/readwyn-check/tree` of the VM, and finishes
    /// it (`finish_tree`). The tests read `site/` too (the voices of `ryn-tts`, the manual),
    /// unlike the build of the macOS check of `tools/land`.
    fn send(&self) -> Result<(), Why> {
        let unpack = format!(
            "rm -rf ~/readwyn-check/tree && mkdir -p ~/readwyn-check/tree \
             && tar -xmzf - -C ~/readwyn-check/tree && {}",
            finish_tree(&self.context.commit)
        );
        let send = self.send_and_run("macos-send", &unpack, self.left());
        match parse::status(&send.text) {
            Some(0) => Ok(()),
            Some(_) => Err(Why::machine(format!(
                "the send of the tree to the macOS VM failed (the unpack, cargo fetch, tools/fetch-tools, or tools/fetch-library3d-assets): {}",
                tail(&send, 3)
            ))),
            None => Err(self.why_not_ended("the send of the tree to the macOS VM", &send)),
        }
    }

    /// Runs `script` in the VM with the archive of the commit (`git archive --format=tar.gz`)
    /// on its input, with the limit `limit` of the watchdog.
    fn send_and_run(&self, label: &str, script: &str, limit: Duration) -> Ended {
        self.piped(
            label,
            "git -C \"$1\" archive --format=tar.gz \"$2\"",
            &self.context.commit,
            script,
            limit,
        )
    }

    /// Runs `script` in the VM with the output of `source`, a command of this machine, on
    /// its input, with the limit `limit` of the watchdog. In `source`, `$1` is the tree of
    /// the run and `$2` is `value`.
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

    /// Releases the lease, and gives the line of the hold for the log of the runs.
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

/// `dc-lease release readwyn-macos` for the tree of the run.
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

/// `script` as a command of the VM: in the login shell (`zsh -l`), under the watchdog of
/// `limit`, with the line of its status at the end. `perl`
/// (a part of macOS) gives the shell its own process group first, so that the watchdog ends
/// only the processes of the script, never a process of `orchard` in the VM.
fn vm_script(script: &str, limit: Duration) -> String {
    in_own_group("zsh -lc", script, limit)
}

/// `script` under the watchdog of `limit`, in `shell` (`zsh -lc` in the VM), in its own
/// process group.
fn in_own_group(shell: &str, script: &str, limit: Duration) -> String {
    format!(
        "exec perl -e 'setpgrp(0, 0); exec @ARGV' {shell} {}",
        ryn_api::command_line::shell_word(&watched(script, limit))
    )
}

/// `script` under a watchdog, in a subshell whose standard error goes to its standard output,
/// so that the lines of cargo and of the tests keep their order: at `limit`, the watchdog
/// ends each process of the process group of the shell, also the commands that `script`
/// started, and the status line does not come. Else the line `ryn-repair: status N` ends the
/// output. The watchdog writes to `/dev/null`, so it does not keep the connection open after
/// the end. The watchdog is one process (`perl`, a part of macOS), so that `kill $watchdog`
/// ends all of it: a subshell with a `sleep` lost only the subshell, and its `sleep` stayed
/// until the limit. The status is in `code`: zsh reads `status` only.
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
