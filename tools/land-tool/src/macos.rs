//! The build check for macOS: `cargo clippy --workspace --all-targets -- -D warnings` in the
//! macOS VM, the one slot of the pool `readwyn-macos`. A check of the target
//! `aarch64-apple-darwin` on Linux does not work: the C code of `aws-lc-sys` needs the
//! compiler of Apple, and the build script of GPUI needs `xcrun metal` and the macOS SDK.
//!
//! The check uses the one folder of the builds through `orchard ssh`
//! (`docs/platforms/vm-macos.md`, "The disk of the VM"): it replaces `~/readwyn-check/tree`
//! with the tree of the commit, without `site/` and `prototypes/`, which no build reads,
//! and builds with `CARGO_TARGET_DIR=~/readwyn-check/target` (`build_script`).
//! `tar -xm` gives each file the time of the unpack, so cargo checks each crate of the tree
//! again. The dependencies stay warm only while each build of the folder uses the same
//! cargo variables: a build with other variables (another profile, other `RUSTFLAGS`)
//! builds them again. Rule: a tool that builds in this folder uses `build_script`. If the
//! VM has less than [`MIN_FREE_GIB`] free, the cleanup of [`space`] runs first; if the space is still
//! under the limit, the check builds nothing, and its note names the free space and the
//! largest folders. If the cleanup removed something, the note of the check names it.
//!
//! The holder of the lease is the tree of the landings (`tree`, the holder `landing`), which
//! only `tools/land` uses. The check waits for the VM in at most [`WAITS`] waits of [`WAIT`]
//! each, with one `dc-lease claim` that keeps its place in the queue for all its waits; the
//! output names each wait, and the record names the wait in which the VM came. The check
//! releases the lease at its end, also after a signal. If `ryn-land` dies (SIGKILL), a
//! [`Watch`] ends the claim and each command in the VM, and releases the lease.
//!
//! If the VM does not come in the waits (the Mac is off, or other holders keep the VM), the
//! check gives [`AFTER_THE_LAST_WAIT`]. If the VM does not answer after the claim, the build
//! passes `BUILD_LIMIT`, the VM has too little free space, or the owner closed the pool
//! (`dc-lease` ends the claim, the probe, or the build with `crate::lease::CLOSED`), the check
//! says "not checked" with the reason, and the landing goes on. After a closed pool the check
//! makes no other claim. No option turns the check off.

use std::cell::Cell;
use std::ffi::OsStr;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use crate::git::Git;
use crate::lease::{self, MACOS_POOL as POOL, OWNER_CLOSED};
use crate::record::{Check, Outcome};
use crate::step::{self, End, Logs, Watch};

/// The cleanup of the disk of the VM before a build: the one home for `tools/land`,
/// `ryn-journeys`, and `tools/repair`.
#[path = "space.rs"]
pub mod space;

/// The folders that no build reads.
const NOT_SENT: [&str; 2] = ["site", "prototypes"];

/// The folder of the builds through `orchard ssh` in the VM.
const VM_FOLDER: &str = "$HOME/readwyn-check";

/// Clippy of the workspace in the tree of `~/readwyn-check`, with the one set of cargo
/// variables of the builds through `orchard ssh`: the toolchain of the Linux work containers
/// (the VM has a newer default toolchain whose new lints would fail a check that passes on
/// Linux), the target folder `~/readwyn-check/target`, and `CARGO_INCREMENTAL=0`. Rule: each
/// command of clippy in this folder is this text (`build_script`, the finding of
/// `tools/repair`), so that the dependencies stay warm.
pub const CLIPPY: &str = "CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=$HOME/readwyn-check/target cargo +1.97.0 clippy --workspace --all-targets -- -D warnings";

/// The build of the app after [`CLIPPY`], with the same cargo variables: clippy compiles each
/// crate but links nothing, and this build links the program `readwyn` of `ryn-app` for
/// macOS. On 2026-12-20 it took 96 s after the clippy and added 3.4 GiB to the target folder.
pub const BUILD_APP: &str = "CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=$HOME/readwyn-check/target cargo +1.97.0 build -p ryn-app --bin readwyn";

/// The free space of the VM, in GiB, below which no build runs: the one limit of each build
/// in the macOS VM (`tools/repair`, `ryn-journeys`).
pub use crate::MIN_FREE_GIB;

/// One wait of the check for the VM: the queue of the pool and the start of the VM, in one
/// `dc-lease claim`. The decision of the owner, 2026-12-20: "each wait lasts 10m for
/// landings, and retry the wait 10 times (so that we can know which wait its at etc)". The
/// pool gives the holder `landing` the priority, so a landing waits for one hold of another
/// session and the start of the VM. During the waits the landing holds the turn
/// `readwyn-land`, and each landing in its queue waits too: [`WAITS`] times [`WAIT`] is the
/// wait that one landing can cost that queue.
pub const WAIT: Duration = Duration::from_secs(600);

/// How many waits of [`WAIT`] the check makes for the VM (the decision of [`WAIT`]).
pub const WAITS: u32 = 10;

/// What the check gives if the VM did not come in the last of the [`WAITS`]: the one place
/// of that rule. The owner did not decide it (2026-12-20), so it keeps the rule before the
/// waits: the landing goes on without the macOS check. `Outcome::Fail` would stop the landing.
pub const AFTER_THE_LAST_WAIT: Outcome = Outcome::NotChecked;

/// How long the copy and the build may take. Then the check says "not checked".
const BUILD_LIMIT: Duration = Duration::from_secs(45 * 60);

/// How long one command in the VM may take after the wait: the probe, and each command of
/// the cleanup. The removal of the whole target folder (40 GiB) is the longest.
const COMMAND_LIMIT: Duration = Duration::from_secs(600);

/// The line that the VM prints before the build.
const BUILD_STARTS: &str = "ryn-land: the build starts";

/// The free space in KiB of the last line of `df -Pk` (the fourth column): the one parse of
/// `df -Pk` of the tools (`tools/repair`, `ryn-journeys`, `crate::host_disk`).
pub fn free_kib(df: &str) -> Option<u64> {
    let line = df.lines().rev().find(|l| !l.trim().is_empty())?;
    line.split_whitespace().nth(3)?.parse().ok()
}

/// The free space in GiB of the last line of `df -Pk` ([`free_kib`]).
pub fn free_gib(df: &str) -> Option<u64> {
    free_kib(df).map(|kib| kib / 1024 / 1024)
}

/// The line that the VM prints after the build, before the status of clippy. Without it,
/// clippy did not run (`tools/repair` reads it too).
pub const BUILD_ENDED: &str = "ryn-land: the build ended with status ";

/// A command of the VM, under the lease of `holder`: `dc-lease run readwyn-macos --
/// orchard ssh vm $READWYN_VM REMOTE`. `orchard ssh` exits with 0 if REMOTE exits with 0,
/// and with 1 if REMOTE fails or the connection fails (checked on 2026-12-18): only a line
/// that the VM prints can give the status of REMOTE.
fn in_vm(vm: &Vm, holder: &Path, remote: &str) -> Command {
    let mut command = Command::new(&vm.program);
    command
        .args(["run", POOL, "--repo"])
        .arg(holder)
        .args([
            "--",
            "sh",
            "-c",
            "exec orchard ssh vm \"$READWYN_VM\" \"$1\"",
            "sh",
            remote,
        ])
        .current_dir(holder);
    command
}

/// The note of a check that a stop of the landing ended.
const STOPPED: &str = "stopped";

/// The program of the leases and the wait for the VM: `Vm::real` in a landing, other values
/// in the tests of this crate.
pub(crate) struct Vm {
    pub program: String,
    /// One wait for the VM ([`WAIT`]): each wait of the check, the claim of
    /// `tools/land macos-space`.
    pub wait: Duration,
    /// How many waits the check makes ([`WAITS`]). `tools/land macos-space` makes one.
    pub waits: u32,
    /// The limit of each command in the VM after the wait ([`COMMAND_LIMIT`]).
    pub command_limit: Duration,
    /// Where the scripts of the cleanup run: the VM in a landing, a stand-in folder in a test.
    pub place: space::Where,
}

impl Vm {
    fn real() -> Vm {
        Vm {
            program: crate::dc_lease_program(),
            wait: WAIT,
            waits: WAITS,
            command_limit: COMMAND_LIMIT,
            place: space::Where::vm_over_orchard_ssh(),
        }
    }
}

fn check_of(outcome: Outcome, start: Instant, note: Option<String>) -> Check {
    Check {
        name: "macos".to_owned(),
        outcome,
        seconds: Some(step::seconds(start)),
        note,
    }
}

/// Runs the check for the commit `tip`. `tree` is the tree of the landings: it reads the
/// commits, and it holds the lease. Each line of the waits goes to the output.
pub(crate) fn check(
    tree: &Git,
    tip: &str,
    logs: &Logs,
    stop: &AtomicBool,
) -> Result<Check, String> {
    check_in(&Vm::real(), tree, tip, logs, stop, &mut |line| {
        println!("  {line}")
    })
}

/// `check` with the values of `vm`. `say` gets the line of each wait.
pub(crate) fn check_in(
    vm: &Vm,
    tree: &Git,
    tip: &str,
    logs: &Logs,
    stop: &AtomicBool,
    say: &mut dyn FnMut(&str),
) -> Result<Check, String> {
    let start = Instant::now();
    check_with(vm, tree, |watch| {
        let waited = match wait_for_vm(vm, tree, logs, stop, watch, say)? {
            Waited::Came(n) => n,
            Waited::Stopped => return Ok(check_of(Outcome::Fail, start, Some(STOPPED.to_owned()))),
            Waited::Closed => {
                return Ok(check_of(
                    Outcome::NotChecked,
                    start,
                    Some(OWNER_CLOSED.to_owned()),
                ));
            }
            Waited::NotCame { outcome, note } => return Ok(check_of(outcome, start, Some(note))),
        };
        let check = probe_and_build(vm, tree, tip, logs, stop, watch, start)?;
        Ok(with_wait(check, waited, vm.waits))
    })
}

/// How the waits for the VM ended.
#[derive(Debug, PartialEq, Eq)]
enum Waited {
    /// The claim got the VM in this wait.
    Came(u32),
    /// A stop of the landing ended the wait.
    Stopped,
    /// The owner closed the pool.
    Closed,
    /// The VM did not come: the outcome of the check, and its note.
    NotCame { outcome: Outcome, note: String },
}

/// The line of the output at the start of wait `n` of `waits`: it names the holder of the VM
/// (`dc-lease status`).
pub fn wait_line(n: u32, waits: u32, status: Result<String, String>) -> String {
    let holder = match status {
        Ok(text) => match lease::slot_holders(&text).join(", ") {
            holders if holders.is_empty() => "none".to_owned(),
            holders => holders,
        },
        Err(e) => format!("unknown: {e}"),
    };
    format!("macos: wait {n} of {waits} for the VM (holder: {holder})")
}

/// The note of a check after the VM came in wait `n` of `waits`.
pub fn came_in(n: u32, waits: u32) -> String {
    format!("the VM came in wait {n} of {waits}")
}

/// The note of a check whose VM did not come in `n` waits of `wait`: in whole minutes, or in
/// milliseconds for a wait of the tests that is not a whole minute.
pub fn waits_note(n: u32, wait: Duration) -> String {
    let span = if wait.as_secs() >= 60 && wait.as_secs().is_multiple_of(60) {
        format!("{} min", wait.as_secs() / 60)
    } else {
        format!("{} ms", wait.as_millis())
    };
    format!("the macOS VM did not answer in {n} waits of {span}")
}

/// Waits for the VM: `dc-lease claim` of the pool for `tree`, in at most `vm.waits` waits of
/// `vm.wait`. One claim stays in the queue for all its waits, so a new wait keeps the place
/// of the landing. Each wait lasts `vm.wait`: after a claim that fails (not a close of the
/// owner), the check waits for the rest of that wait, and a new claim starts the next wait.
/// A stop or a signal ends the rest at once. The log `macos-wait` has the line of each wait
/// (`say` gets it too) and the output of the claims. Each claim runs under `watch`.
///
/// The line of each wait asks `dc-lease status` ([`lease::status`]), which can take up to
/// [`lease::STATUS_LIMIT`] (30 s) without a check of `stop` or of the time limit. That is
/// accepted: the claim waits in its own process, so its place in the queue does not change,
/// and a stop or the end of the waits comes at most 30 s late, once in each wait of 10 min.
fn wait_for_vm(
    vm: &Vm,
    tree: &Git,
    logs: &Logs,
    stop: &AtomicBool,
    watch: &Watch,
    say: &mut dyn FnMut(&str),
) -> Result<Waited, String> {
    let (_, file) = logs.create("macos-wait")?;
    // The logs of an earlier probe and build: a check that ends in its waits has none.
    for step in ["macos-probe", "macos"] {
        let _ = std::fs::remove_file(logs.path(step));
    }
    let mut say = |line: &str| {
        use std::io::Write;
        // One write: a line of the claim cannot come between the text and its newline.
        let _ = (&file).write_all(format!("{line}\n").as_bytes());
        say(line);
    };
    let begin = Instant::now();
    let mut used = 0;
    loop {
        let before = used;
        let mut claim = Command::new(&vm.program);
        claim
            .args(["claim", POOL, "--repo"])
            .arg(&tree.dir)
            .current_dir(&tree.dir);
        let (end, n) = step::run_in_waits(
            &mut claim,
            &file,
            vm.wait,
            vm.waits - before,
            stop,
            Some(watch),
            &mut |n| {
                say(&wait_line(
                    before + n,
                    vm.waits,
                    lease::status(&vm.program, POOL),
                ))
            },
        );
        used = before + n;
        let failed = match end {
            _ if end.passed() => return Ok(Waited::Came(used)),
            End::Stopped => return Ok(Waited::Stopped),
            End::Exit(code) if lease::closed_after(code, &vm.program, POOL) => {
                return Ok(Waited::Closed);
            }
            End::TimedOut => {
                return Ok(Waited::NotCame {
                    outcome: AFTER_THE_LAST_WAIT,
                    note: waits_note(used, vm.wait),
                });
            }
            End::NoStart => {
                return Ok(Waited::NotCame {
                    outcome: Outcome::NotChecked,
                    note: format!(
                        "the macOS VM did not answer: {}; wait {used} of {}",
                        end.describe(),
                        vm.waits
                    ),
                });
            }
            End::Exit(_) => end.describe(),
        };
        // A failed claim: the wait lasts its full time, then the next claim starts.
        say(&format!(
            "macos: the claim of wait {used} of {} failed: {failed}; the rest of the wait \
             comes first",
            vm.waits
        ));
        if step::pause_until(begin + vm.wait.saturating_mul(used), stop) {
            return Ok(Waited::Stopped);
        }
        if used >= vm.waits {
            return Ok(Waited::NotCame {
                outcome: AFTER_THE_LAST_WAIT,
                note: format!(
                    "the macOS VM did not answer: {failed}; wait {used} of {}",
                    vm.waits
                ),
            });
        }
    }
}

/// The log of the last step of the check that ran, for the output of a failed check: the
/// build (`macos`), else the probe (`macos-probe`), else the waits (`macos-wait`). The
/// waits remove the logs of an earlier probe and build.
pub(crate) fn log_of_last_step(logs: &Logs) -> std::path::PathBuf {
    ["macos", "macos-probe"]
        .into_iter()
        .map(|step| logs.path(step))
        .find(|path| path.exists())
        .unwrap_or_else(|| logs.path("macos-wait"))
}

/// `check` with the wait in its note ([`came_in`]): a check that passed or did not run. A
/// failed check keeps its note, and so does a close of the owner, whose note is the rule.
fn with_wait(check: Check, n: u32, waits: u32) -> Check {
    let came = came_in(n, waits);
    let note = match (check.outcome, check.note) {
        (Outcome::Fail, note) => note,
        (_, Some(note)) if note == OWNER_CLOSED => Some(note),
        (_, Some(note)) => Some(format!("{note}; {came}")),
        (_, None) => Some(came),
    };
    Check { note, ..check }
}

/// The frame of the check: the release of the lease after `work`. A closed pool gives no
/// lease, but the tree can hold the lease of the probe when the build finds the pool
/// closed: the release runs after each check. `work` runs its commands under the watch
/// ([`release_watch`]).
pub(crate) fn check_with(
    vm: &Vm,
    tree: &Git,
    work: impl FnOnce(&Watch) -> Result<Check, String>,
) -> Result<Check, String> {
    // The tree of the landings holds the lease only for this check, also after a panic.
    let _release = Release { vm, holder: tree };
    let watch = release_watch(vm, &tree.dir)?;
    work(&watch)
}

/// The watch of the commands of a lease of `holder`: if `ryn-land` dies, it ends them and
/// releases the lease, as [`Release`] does at an ordered end.
fn release_watch(vm: &Vm, holder: &Path) -> Result<Watch, String> {
    Watch::start(&[
        OsStr::new(&vm.program),
        OsStr::new("release"),
        OsStr::new(POOL),
        OsStr::new("--repo"),
        holder.as_os_str(),
    ])
}

/// Releases the lease of the pool for `holder` when it is dropped.
struct Release<'a> {
    vm: &'a Vm,
    holder: &'a Git,
}

impl Drop for Release<'_> {
    fn drop(&mut self) {
        let _ = Command::new(&self.vm.program)
            .args(["release", POOL, "--repo"])
            .arg(&self.holder.dir)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

fn probe_and_build(
    vm: &Vm,
    tree: &Git,
    tip: &str,
    logs: &Logs,
    stop: &AtomicBool,
    watch: &Watch,
    start: Instant,
) -> Result<Check, String> {
    let (probe_log, file) = logs.create("macos-probe")?;
    let probe_script = format!(
        "{}echo ryn-land: the VM answers",
        space::probe_script(&vm.place)
    );
    let end = step::run_watched(
        &mut in_vm(vm, &tree.dir, &probe_script),
        &file,
        None,
        vm.command_limit,
        stop,
        Some(watch),
    );
    let probe = std::fs::read_to_string(&probe_log).unwrap_or_default();
    if end == End::Stopped {
        return Ok(check_of(Outcome::Fail, start, Some(STOPPED.to_owned())));
    }
    if matches!(end, End::Exit(code) if lease::closed_after(code, &vm.program, POOL)) {
        return Ok(check_of(
            Outcome::NotChecked,
            start,
            Some(OWNER_CLOSED.to_owned()),
        ));
    }
    if !end.passed() || !probe.contains("ryn-land: the VM answers") {
        return Ok(check_of(
            Outcome::NotChecked,
            start,
            Some(format!("the macOS VM did not answer: {}", end.describe())),
        ));
    }
    let closed = Cell::new(false);
    let space = space::make_space_for(
        &vm.place,
        &[],
        Ok(probe),
        &mut |script| in_vm_text(vm, &tree.dir, logs, stop, watch, script, &closed),
        MIN_FREE_GIB * 1024 * 1024,
        &space::host_name(),
        &|p| p.exists(),
    );
    if closed.get() {
        return Ok(check_of(
            Outcome::NotChecked,
            start,
            Some(OWNER_CLOSED.to_owned()),
        ));
    }
    match space {
        space::Space::Enough { note: cleaned, .. } => {
            // The note of the cleanup, if it ran, comes first.
            let (outcome, note) = build(vm, tree, tip, logs, stop, watch)?;
            let note = match (cleaned, note) {
                (Some(cleaned), Some(note)) => Some(format!("{cleaned}; {note}")),
                (cleaned, note) => cleaned.or(note),
            };
            Ok(check_of(outcome, start, note))
        }
        space::Space::Short { why, .. } | space::Space::Refused { why } => {
            Ok(check_of(Outcome::NotChecked, start, Some(why)))
        }
    }
}

/// Runs `script` in the VM under the lease of `holder` (`in_vm`) and gives its output, for
/// the cleanup of [`space`], under `watch`. A command that the owner's close ended sets
/// `closed`.
fn in_vm_text(
    vm: &Vm,
    holder: &Path,
    logs: &Logs,
    stop: &AtomicBool,
    watch: &Watch,
    script: &str,
    closed: &Cell<bool>,
) -> Result<String, String> {
    let (log, file) = logs.create("macos-space")?;
    let end = step::run_watched(
        &mut in_vm(vm, holder, script),
        &file,
        None,
        vm.command_limit,
        stop,
        Some(watch),
    );
    if matches!(end, End::Exit(code) if lease::closed_after(code, &vm.program, POOL)) {
        closed.set(true);
        return Err(OWNER_CLOSED.to_owned());
    }
    match std::fs::read_to_string(&log) {
        Ok(text) => space::answer(end.passed(), text, || end.describe()),
        Err(_) if !end.passed() => Err(end.describe()),
        Err(e) => Err(format!("{}: {e}", log.display())),
    }
}

/// `tools/land macos-space`: the cleanup of [`space`] to `limit_gib` free, under the lease
/// of the checkout of the current folder, which it releases at its end. It prints the answer
/// and gives the exit status: 0 if the disk has the space, 1 if not or if the cleanup did
/// not run, and `lease::CLOSED` if the owner closed the pool.
pub fn space_command(limit_gib: u64) -> Result<u8, String> {
    let git = Git::here()?;
    let logs = Logs {
        dir: git.folder("--git-dir")?.join("land"),
    };
    space_command_in(&Vm::real(), &git, &logs, limit_gib)
}

/// `space_command` with the values of `vm`, under the lease of `holder`, with the logs in
/// `logs`. The claim waits for the VM within one `vm.wait`; each command of the cleanup
/// then has `vm.command_limit`.
pub(crate) fn space_command_in(
    vm: &Vm,
    holder: &Git,
    logs: &Logs,
    limit_gib: u64,
) -> Result<u8, String> {
    let stop = AtomicBool::new(false);
    let _release = Release { vm, holder };
    let watch = release_watch(vm, &holder.dir)?;
    let (claim_log, file) = logs.create("macos-space-claim")?;
    let mut claim = Command::new(&vm.program);
    claim
        .args(["claim", POOL, "--repo"])
        .arg(&holder.dir)
        .current_dir(&holder.dir);
    let end = step::run_watched(&mut claim, &file, None, vm.wait, &stop, Some(&watch));
    if matches!(end, End::Exit(code) if lease::closed_after(code, &vm.program, POOL)) {
        println!("{OWNER_CLOSED}");
        return Ok(lease::CLOSED as u8);
    }
    if !end.passed() {
        let log = std::fs::read_to_string(&claim_log).unwrap_or_default();
        println!(
            "no lease of {POOL}: {}; {}",
            end.describe(),
            log.lines().take(4).collect::<Vec<_>>().join(" / ")
        );
        return Ok(1);
    }
    let closed = Cell::new(false);
    let mut run = |script: &str| in_vm_text(vm, &holder.dir, logs, &stop, &watch, script, &closed);
    let probe = run(&space::probe_script(&vm.place));
    let space = space::make_space_for(
        &vm.place,
        &[],
        probe,
        &mut run,
        limit_gib * 1024 * 1024,
        &space::host_name(),
        &|p| p.exists(),
    );
    if closed.get() {
        println!("{OWNER_CLOSED}");
        return Ok(lease::CLOSED as u8);
    }
    match space {
        space::Space::Enough { free_gib, note } => {
            println!(
                "{}",
                note.unwrap_or_else(|| format!(
                    "the macOS VM has {free_gib} GiB free: the cleanup removed nothing"
                ))
            );
            Ok(0)
        }
        space::Space::Short { why, .. } | space::Space::Refused { why } => {
            println!("{why}");
            Ok(1)
        }
    }
}

/// The command of the VM that replaces the tree of the commit `tip` in `~/readwyn-check`
/// with the archive on its input and runs [`CLIPPY`], then [`BUILD_APP`] if clippy passed.
/// The status of the first that fails is the status of the build. Rule: a tool that builds in this
/// folder uses it, so that the dependencies stay warm. The
/// unpack gives each file a new time, so cargo checks each crate of the workspace at each
/// build: on 2026-12-19, clippy of the workspace took 21 s with the incremental data, 29 s
/// without it, and 38 s for the first build without it, and each build with it added 3.2 GiB
/// to `debug/incremental`.
pub fn build_script(tip: &str) -> String {
    let vm_tree = format!("{VM_FOLDER}/tree");
    format!(
        "zsh -lc 'set -e; rm -rf {vm_tree}; mkdir -p {vm_tree}; cd {vm_tree}; tar -xmzf -; \
         echo {tip} > .land-commit; echo {BUILD_STARTS}; set +e; \
         {CLIPPY}; code=$?; [ $code -eq 0 ] && {{ {BUILD_APP}; code=$?; }}; \
         echo \"{BUILD_ENDED}$code\"; exit $code'"
    )
}

/// Sends the tree of `tip` and builds, in one call of the VM under `watch`: the outcome and
/// the note of the build ([`result_of_build`]).
fn build(
    vm: &Vm,
    tree: &Git,
    tip: &str,
    logs: &Logs,
    stop: &AtomicBool,
    watch: &Watch,
) -> Result<(Outcome, Option<String>), String> {
    let mut archive = Command::new("git");
    archive
        .current_dir(&tree.dir)
        .args(["archive", "--format=tar.gz", tip, "--", "."])
        .args(NOT_SENT.map(|d| format!(":(exclude){d}")));
    let mut archive_child = archive
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("git archive: {e}"))?;
    let input = archive_child.stdout.take().map(Stdio::from);
    let (log, file) = logs.create("macos")?;
    let end = step::run_watched(
        &mut in_vm(vm, &tree.dir, &build_script(tip)),
        &file,
        input,
        BUILD_LIMIT,
        stop,
        Some(watch),
    );
    let _ = archive_child.wait();
    let closed = matches!(end, End::Exit(code) if lease::closed_after(code, &vm.program, POOL));
    let log = std::fs::read_to_string(&log).unwrap_or_default();
    Ok(result_of_build(end, &log, closed))
}

/// The outcome of the call that copies and builds, from how it ended and from its log.
/// `closed` is true if the call ended because the owner closed the pool
/// ([`lease::closed_after`]). Only the status line of the VM fails the check, also when a
/// close came after it: a lost connection and a pool that the owner closed (`dc-lease close
/// --now` during the build) give "not checked".
pub(crate) fn result_of_build(end: End, log: &str, closed: bool) -> (Outcome, Option<String>) {
    let built = log.contains(BUILD_STARTS);
    let status = log
        .lines()
        .rev()
        .find_map(|l| l.trim().strip_prefix(BUILD_ENDED))
        .and_then(|s| s.trim().parse::<i32>().ok());
    let minutes = BUILD_LIMIT.as_secs() / 60;
    match end {
        End::Stopped => (Outcome::Fail, Some(STOPPED.to_owned())),
        _ if end.passed() => (Outcome::Pass, None),
        End::TimedOut if built => (
            Outcome::NotChecked,
            Some(format!(
                "the build in the macOS VM passed its time limit of {minutes} min"
            )),
        ),
        End::TimedOut => (
            Outcome::NotChecked,
            Some(format!(
                "the copy to the macOS VM passed its time limit of {minutes} min"
            )),
        ),
        _ if status.is_some_and(|s| s != 0) => (Outcome::Fail, None),
        _ if closed => (Outcome::NotChecked, Some(OWNER_CLOSED.to_owned())),
        _ if built => (
            Outcome::NotChecked,
            Some(format!(
                "the connection to the macOS VM ended during the build: {}",
                end.describe()
            )),
        ),
        _ => (
            Outcome::NotChecked,
            Some(format!(
                "the copy to the macOS VM failed: {}",
                end.describe()
            )),
        ),
    }
}

#[cfg(test)]
#[path = "macos_tests.rs"]
mod tests;
