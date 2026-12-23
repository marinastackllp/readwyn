//! A check of the target `aarch64-apple-darwin` on Linux does not work: the C code of `aws-lc-sys`
//! needs the compiler of Apple, and the build script of GPUI needs `xcrun metal` and the macOS SDK.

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

#[path = "space.rs"]
pub mod space;

const NOT_SENT: [&str; 2] = ["site", "prototypes"];

const VM_FOLDER: &str = "$HOME/readwyn-check";

/// The VM has a newer default toolchain whose new lints would fail a check that passes on Linux.
/// Each command of clippy in this folder is this text, so that the dependencies stay warm.
pub const CLIPPY: &str = "CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=$HOME/readwyn-check/target cargo +1.97.0 clippy --workspace --all-targets -- -D warnings";

/// Clippy compiles each crate but links nothing.
pub const BUILD_APP: &str = "CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=$HOME/readwyn-check/target cargo +1.97.0 build -p ryn-app --bin readwyn";

pub use crate::MIN_FREE_GIB;

/// The owner chose 10 waits of 10 min. During the waits the landing holds the turn `readwyn-land`,
/// and each landing in its queue waits too.
pub const WAIT: Duration = Duration::from_secs(600);

pub const WAITS: u32 = 10;

pub const AFTER_THE_LAST_WAIT: Outcome = Outcome::NotChecked;

const BUILD_LIMIT: Duration = Duration::from_secs(45 * 60);

/// The removal of the whole target folder (40 GiB) is the longest command.
const COMMAND_LIMIT: Duration = Duration::from_secs(600);

const BUILD_STARTS: &str = "ryn-land: the build starts";

pub fn free_kib(df: &str) -> Option<u64> {
    let line = df.lines().rev().find(|l| !l.trim().is_empty())?;
    line.split_whitespace().nth(3)?.parse().ok()
}

pub fn free_gib(df: &str) -> Option<u64> {
    free_kib(df).map(|kib| kib / 1024 / 1024)
}

pub const BUILD_ENDED: &str = "ryn-land: the build ended with status ";

/// `orchard ssh` exits with 1 if REMOTE fails or the connection fails: only a line that the VM
/// prints can give the status of REMOTE.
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

const STOPPED: &str = "stopped";

pub(crate) struct Vm {
    pub program: String,
    pub wait: Duration,
    pub waits: u32,
    pub command_limit: Duration,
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

#[derive(Debug, PartialEq, Eq)]
enum Waited {
    Came(u32),
    Stopped,
    Closed,
    NotCame { outcome: Outcome, note: String },
}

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

pub fn came_in(n: u32, waits: u32) -> String {
    format!("the VM came in wait {n} of {waits}")
}

pub fn waits_note(n: u32, wait: Duration) -> String {
    let span = if wait.as_secs() >= 60 && wait.as_secs().is_multiple_of(60) {
        format!("{} min", wait.as_secs() / 60)
    } else {
        format!("{} ms", wait.as_millis())
    };
    format!("the macOS VM did not answer in {n} waits of {span}")
}

/// One claim stays in the queue for all its waits, so a new wait keeps the place of the landing.
fn wait_for_vm(
    vm: &Vm,
    tree: &Git,
    logs: &Logs,
    stop: &AtomicBool,
    watch: &Watch,
    say: &mut dyn FnMut(&str),
) -> Result<Waited, String> {
    let (_, file) = logs.create("macos-wait")?;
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

pub(crate) fn log_of_last_step(logs: &Logs) -> std::path::PathBuf {
    ["macos", "macos-probe"]
        .into_iter()
        .map(|step| logs.path(step))
        .find(|path| path.exists())
        .unwrap_or_else(|| logs.path("macos-wait"))
}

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

/// The release runs also after a closed pool: the tree can hold the lease of the probe when the
/// build finds the pool closed.
pub(crate) fn check_with(
    vm: &Vm,
    tree: &Git,
    work: impl FnOnce(&Watch) -> Result<Check, String>,
) -> Result<Check, String> {
    let _release = Release { vm, holder: tree };
    let watch = release_watch(vm, &tree.dir)?;
    work(&watch)
}

fn release_watch(vm: &Vm, holder: &Path) -> Result<Watch, String> {
    Watch::start(&[
        OsStr::new(&vm.program),
        OsStr::new("release"),
        OsStr::new(POOL),
        OsStr::new("--repo"),
        holder.as_os_str(),
    ])
}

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

pub fn space_command(limit_gib: u64) -> Result<u8, String> {
    let git = Git::here()?;
    let logs = Logs {
        dir: git.folder("--git-dir")?.join("land"),
    };
    space_command_in(&Vm::real(), &git, &logs, limit_gib)
}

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

/// The unpack gives each file a new time, so cargo checks each crate of the workspace at each
/// build.
/// With the incremental data, clippy of the workspace took 21 s, and 29 s without it, but each
/// build with it added 3.2 GiB to `debug/incremental`.
pub fn build_script(tip: &str) -> String {
    let vm_tree = format!("{VM_FOLDER}/tree");
    format!(
        "zsh -lc 'set -e; rm -rf {vm_tree}; mkdir -p {vm_tree}; cd {vm_tree}; tar -xmzf -; \
         echo {tip} > .land-commit; echo {BUILD_STARTS}; set +e; \
         {CLIPPY}; code=$?; [ $code -eq 0 ] && {{ {BUILD_APP}; code=$?; }}; \
         echo \"{BUILD_ENDED}$code\"; exit $code'"
    )
}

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
