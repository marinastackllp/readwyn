//! `tools/repair detect`: the run of the detectors on one commit, in the tree of the daily
//! check, and the record of what they found.
//!
//! The tree of the daily check is the detached worktree `repair/daily-check` of the common
//! git folder of the clone, one for each clone, as the tree of the landings of `tools/land`
//! is. It is internal to the tool, so the tool makes it with `git worktree add`. The tree is
//! the holder of the leases of the detectors (`dc-lease`), so the work container and the
//! VMs of the daily check are not the ones of a session, and the build stays warm from one
//! daily check to the next. The Linux detectors release the leases of the tree when they
//! end, and the macOS detectors release the lease of the VM when they end.
//!
//! On SIGINT, SIGTERM, or SIGHUP (`ryn_land::signals`), the run ends the process group of
//! each running command, releases each lease of the tree, and exits with 130. Its mark
//! `<git common folder>/repair/<tree>.running` stays: the next run releases each lease of
//! the tree first, also after a kill that no signal handler saw. The lock
//! `<tree>.lock` beside it lets one run at a time use the tree, whatever its state folder.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::detectors::{self, Context, Outcome};
use crate::finding::{Observation, Why};
use crate::macos;
use crate::say;
use crate::store::{Pass, Run, Store, Tally};
use std::sync::Mutex;

/// The detectors that `--only` can name.
pub const DETECTORS: [&str; 8] = [
    "owner",
    "landings",
    "land-check",
    "co-change",
    "gate",
    "windows-clippy",
    "journeys-linux",
    "macos",
];

/// The detectors of `--only LIST`: the names of `LIST`, split at `,`, each of [`DETECTORS`].
pub fn only(list: &str) -> Result<Vec<String>, String> {
    let only: Vec<String> = list.split(',').map(str::to_owned).collect();
    match only.iter().find(|o| !DETECTORS.contains(&o.as_str())) {
        Some(bad) => Err(format!("no detector {bad}: {}", DETECTORS.join(", "))),
        None => Ok(only),
    }
}

/// The options of `tools/repair detect`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// The commit to check: a ref of the clone. Default: `origin/main` after a fetch.
    pub commit: Option<String>,
    /// Only these detectors (`DETECTORS`).
    pub only: Option<Vec<String>>,
    /// How long the macOS detectors wait for the lease of the VM.
    pub mac_wait: Duration,
    /// The folder name of the tree in `<git common folder>/repair/`. Another name is another
    /// tree, and another holder of the leases: a check of a scratch branch beside the daily
    /// check.
    pub tree: String,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            commit: None,
            only: None,
            mac_wait: Duration::from_secs(60 * 60),
            tree: "daily-check".to_owned(),
        }
    }
}

impl Options {
    fn runs(&self, detector: &str) -> bool {
        self.only
            .as_ref()
            .is_none_or(|only| only.iter().any(|o| o == detector))
    }
}

/// `git ARGS` in `dir`: its output without the end of the line, or the error.
pub fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let mut command = std::process::Command::new("git");
    command.args(args).current_dir(dir);
    let done = ryn_api::child::run(&mut command, None, Duration::from_secs(10 * 60))
        .map_err(|e| format!("git {}: {e}", args.join(" ")))?;
    if !done.status.success() {
        return Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&done.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&done.stdout).trim().to_owned())
}

/// The pools whose leases the tree of a run can hold.
const POOLS: [&str; 3] = [
    macos::MACOS_POOL,
    detectors::LINUX_POOLS[0],
    detectors::LINUX_POOLS[1],
];

/// The path of the tree `name` of the clone of `repo`: `<git common folder>/repair/<name>`.
fn tree_path(repo: &Path, name: &str) -> Result<PathBuf, String> {
    let common = PathBuf::from(git(
        repo,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )?);
    Ok(common.join("repair").join(name))
}

/// The tree of the daily check at `commit`: made once, then reset, and cleaned of each
/// untracked and ignored file except `target/`.
fn tree_at(repo: &Path, name: &str, commit: &str) -> Result<PathBuf, String> {
    let tree = tree_path(repo, name)?;
    if !tree.join(".git").exists() {
        if let Some(parent) = tree.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let path = tree.to_string_lossy().into_owned();
        git(repo, &["worktree", "add", "-q", "--detach", &path, commit])?;
    }
    git(&tree, &["checkout", "-q", "-f", "--detach", commit])?;
    git(&tree, &["clean", "-q", "-ffdx", "-e", "/target/"])?;
    Ok(tree)
}

/// The time now, in UTC.
pub fn now() -> time::OffsetDateTime {
    time::OffsetDateTime::now_utc()
}

/// A time as RFC 3339, to the second.
pub fn stamp(at: time::OffsetDateTime) -> String {
    let at = at.replace_nanosecond(0).unwrap_or(at);
    at.format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_default()
}

/// Why the host cannot build: its disk has less than `HOST_FREE_GIB` free.
fn host_full(tree: &Path, logs: &Path) -> Option<String> {
    let path = tree.to_string_lossy().into_owned();
    let df = crate::run::run(
        tree,
        logs,
        "host-df",
        &["df", "-Pk", &path],
        Duration::from_secs(60),
    );
    match ryn_land::macos::free_gib(&df.text) {
        Some(free) if free < detectors::HOST_FREE_GIB => Some(format!(
            "the disk of the host has {free} GiB free, less than {} GiB",
            detectors::HOST_FREE_GIB
        )),
        Some(_) => None,
        None => Some(format!("df of the host failed: {}", df.text.trim())),
    }
}

/// What a run of `tools/repair detect` did.
pub struct Report {
    pub commit: String,
    pub tally: Tally,
    pub lines: Vec<String>,
    pub released: Vec<String>,
    /// The reminders of the carried findings whose carrier landed or ended with no landing
    /// (`Store::all_reminders`), after the run.
    pub carried: Vec<String>,
    pub seconds: u64,
}

/// Runs the detectors on the commit of `options` from the clone of `repo`, and records the
/// findings in `store`.
pub fn detect(repo: &Path, store: &Store, options: &Options) -> Result<Report, String> {
    run_detect(repo, store, options, &machine(ryn_land::dc_lease_program()))
}

/// The machine of a run with the program `dc_lease`: it reads the closed state of the pool
/// `readwyn-macos` before each detector.
fn machine(dc_lease: String) -> Machine {
    Machine {
        macos_closed: macos::pool_closed(&dc_lease),
        dc_lease,
    }
}

/// What a run reads of the machine: the `dc-lease` program of its releases, and the line of
/// the close of the pool `readwyn-macos` (`macos::pool_closed`), if the owner closed it.
struct Machine {
    dc_lease: String,
    macos_closed: Option<String>,
}

/// [`detect`] with the values of `machine`.
fn run_detect(
    repo: &Path,
    store: &Store,
    options: &Options,
    machine: &Machine,
) -> Result<Report, String> {
    let program = machine.dc_lease.as_str();
    let start = std::time::Instant::now();
    // The lock and the mark belong to the tree, not to the state folder: a run with another
    // `RYN_REPAIR_DIR` uses the same tree and the same leases.
    let tree_path = tree_path(repo, &options.tree)?;
    if let Some(parent) = tree_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let lock_path = tree_path.with_extension("lock");
    let lock = File::create(&lock_path).map_err(|e| format!("{}: {e}", lock_path.display()))?;
    if lock.try_lock().is_err() {
        return Err(format!(
            "another tools/repair detect runs in {}: wait for its end",
            tree_path.display()
        ));
    }
    // A run that did not end (a kill, the end of a background task) left its mark, and can
    // have left the leases of its tree: they go back first.
    let mark = tree_path.with_extension("running");
    let stale = std::fs::read_to_string(&mark).ok();
    let mut released = Vec::new();
    if stale.is_some() && tree_path.join(".git").exists() {
        let old = &tree_path;
        released.extend(release_with(program, old, &POOLS));
    }
    if let Err(e) = git(repo, &["fetch", "-q", "origin", "main"]) {
        say(&format!(
            "the fetch of origin/main failed, so the run reads the refs of this clone: {e}"
        ));
    }
    let reference = options.commit.as_deref().unwrap_or("origin/main");
    let commit = git(
        repo,
        &["rev-parse", "--verify", &format!("{reference}^{{commit}}")],
    )?;
    // `owner` and `landings` read only the state folder, and `co-change` reads only the
    // history of git: they need no tree.
    let needs_tree = [
        "land-check",
        "gate",
        "windows-clippy",
        "journeys-linux",
        "macos",
    ]
    .iter()
    .any(|d| options.runs(d));
    let tree = if needs_tree {
        tree_at(repo, &options.tree, &commit)?
    } else {
        repo.to_owned()
    };
    let at = now();
    let context = Context {
        tree: tree.clone(),
        commit: commit.clone(),
        logs: store.dir.join("logs"),
        state: store.dir.clone(),
        mac_wait: options.mac_wait,
        macos_closed: machine.macos_closed.clone(),
        dc_lease: machine.dc_lease.clone(),
        now: at,
        started: start,
    };
    let full = if needs_tree {
        say(&format!("the detectors of {commit} in {}", tree.display()));
        host_full(&tree, &context.logs)
    } else {
        say(&format!("the detectors of {commit}: they need no tree"));
        None
    };
    let full = full.as_deref();
    let recorder = Recorder {
        store,
        tree: &tree,
        commit: &commit,
        now: stamp(at),
        sums: Mutex::new((Tally::default(), Vec::new())),
    };
    // The detectors of a run that did not end have no record: the run itself is a finding.
    if let Some(last) = &stale {
        let why = format!(
            "the run of tools/repair detect that started at {} did not end: the detectors \
             that ran then have no record",
            last.trim()
        );
        let mut outcome = Outcome::default();
        outcome.found.push(Observation::not_run(
            "detect",
            "any",
            "run",
            "tools/repair detect",
            &Why::machine(why),
        ));
        recorder.record(outcome);
    }
    let _ = std::fs::write(&mark, format!("{} on {commit}\n", recorder.now));
    let watch = needs_tree.then(|| Watch::start(tree.clone(), program.to_owned()));
    for (name, detector) in [
        ("owner", detectors::owner as fn(&Context) -> Outcome),
        ("landings", detectors::landings),
        ("land-check", detectors::land_check),
        ("co-change", detectors::co_change),
    ] {
        if options.runs(name) {
            recorder.record(detector(&context));
        }
    }
    // Each side records each detector when it ends, and releases its leases at its end:
    // the Linux side does not keep a work container and a desktop VM while the macOS side
    // waits for its VM.
    std::thread::scope(|scope| {
        let mac = options.runs("macos").then(|| {
            scope.spawn(|| {
                recorder.record(macos::macos(&context, full));
                release_with(program, &tree, &[macos::MACOS_POOL])
            })
        });
        if options.runs("gate") {
            recorder.record(detectors::gate(&context, full));
        }
        if options.runs("windows-clippy") {
            recorder.record(detectors::windows_clippy(&context, full));
        }
        if options.runs("journeys-linux") {
            recorder.record(detectors::journeys(&context, "linux", full, &|_| {
                detectors::JOURNEYS_LIMIT
            }));
        }
        if needs_tree {
            released.extend(release_with(program, &tree, &detectors::LINUX_POOLS));
        }
        if let Some(mac) = mac {
            match mac.join() {
                Ok(pools) => released.extend(pools),
                Err(_) => recorder.line("macos: the thread of the macOS detectors panicked"),
            }
        }
    });
    drop(watch);
    // A later run that starts without the mark and ends closes the finding of the mark.
    if stale.is_none() {
        let mut ended = Outcome::default();
        ended
            .passed
            .push(Pass::these("detect", "any", vec!["run".into()]));
        recorder.record(ended);
    }
    let _ = std::fs::remove_file(&mark);
    let seconds = start.elapsed().as_secs();
    recorder.line(&format!("detect: {seconds} s in all"));
    let (tally, lines) = recorder
        .sums
        .into_inner()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let carried = store
        .all_reminders()
        .unwrap_or_else(|e| vec![format!("carried: the records could not be read: {e}")]);
    Ok(Report {
        commit,
        tally,
        lines,
        released,
        carried,
        seconds,
    })
}

/// Records the outcome of each detector when it ends, so that a run that stops keeps the
/// findings of the detectors that ended.
struct Recorder<'a> {
    store: &'a Store,
    tree: &'a Path,
    commit: &'a str,
    now: String,
    /// What the run recorded, and the lines of the detectors.
    sums: Mutex<(Tally, Vec<String>)>,
}

impl Recorder<'_> {
    /// Records `outcome` in the store, and appends its lines to `runs.log`.
    fn record(&self, outcome: Outcome) {
        let run = Run {
            main: self.commit.to_owned(),
            now: self.now.clone(),
            found: outcome.found,
            passed: outcome.passed,
        };
        let result = self.store.lock().and_then(|_lock| {
            self.store.record(&run, &|landing, main| {
                git(self.tree, &["merge-base", "--is-ancestor", landing, main]).is_ok()
            })
        });
        for line in &outcome.lines {
            self.line(line);
        }
        let mut sums = self.sums.lock().unwrap_or_else(|p| p.into_inner());
        match result {
            Ok(tally) => {
                sums.0.extend(tally);
                if let Some(head) = &outcome.land_check_head
                    && let Err(e) = detectors::keep_land_check_head(&self.store.dir, head)
                {
                    sums.1
                        .push(format!("the head of land-check was not kept: {e}"));
                }
            }
            Err(e) => sums.1.push(format!("the record failed: {e}")),
        }
    }

    /// Keeps `line` for the report, and appends it to `runs.log` of the state folder with
    /// the time of the run and the commit. The lines give the time of each daily check.
    fn line(&self, line: &str) {
        use std::io::Write;
        let path = self.store.dir.join("runs.log");
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            let _ = writeln!(file, "{}\t{}\t{line}", self.now, self.commit);
        }
        let mut sums = self.sums.lock().unwrap_or_else(|p| p.into_inner());
        sums.1.push(line.to_owned());
    }
}

/// The watcher of the signals of a run: on a signal, it ends the process group of each
/// running command, releases each lease of the tree, and exits with 130. Its drop ends it.
struct Watch {
    done: std::sync::Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Watch {
    fn start(tree: PathBuf, program: String) -> Watch {
        let done = std::sync::Arc::new(AtomicBool::new(false));
        let seen = done.clone();
        let thread = std::thread::spawn(move || {
            while !seen.load(Ordering::Relaxed) {
                if ryn_land::signals::signalled() {
                    let stopped = crate::run::stop_children();
                    let released = release_with(&program, &tree, &POOLS);
                    say(&format!(
                        "a signal stopped tools/repair detect: it ended {} commands and \
                         released {}",
                        stopped.len(),
                        if released.is_empty() {
                            "no lease".to_owned()
                        } else {
                            released.join(", ")
                        }
                    ));
                    std::process::exit(130);
                }
                std::thread::sleep(Duration::from_millis(200));
            }
        });
        Watch {
            done,
            thread: Some(thread),
        }
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.done.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Releases the lease of each of `pools` that the tree holds, with the `dc-lease` program
/// `program`: the handle of a lease is `<git folder>/dc-lease/<pool>.json` of the holder.
/// Returns the pools.
fn release_with(program: &str, tree: &Path, pools: &[&str]) -> Vec<String> {
    let path = tree.to_string_lossy().into_owned();
    let handles = git(tree, &["rev-parse", "--path-format=absolute", "--git-dir"])
        .map(|dir| PathBuf::from(dir).join("dc-lease"))
        .unwrap_or_default();
    let mut released = Vec::new();
    for pool in pools {
        if !handles.join(format!("{pool}.json")).exists() {
            continue;
        }
        let mut command = std::process::Command::new(program);
        command.args(["release", pool, "--repo", &path]);
        if ryn_api::child::run(&mut command, None, Duration::from_secs(120))
            .is_ok_and(|done| done.status.success())
        {
            released.push((*pool).to_owned());
        }
    }
    released
}

impl Report {
    /// The lines of the report of the run.
    pub fn lines(&self) -> Vec<String> {
        let list = |ids: &[String]| {
            if ids.is_empty() {
                "none".to_owned()
            } else {
                ids.join(", ")
            }
        };
        let tally = &self.tally;
        let mut lines = vec![format!("the detectors of {}:", self.commit)];
        lines.extend(self.lines.iter().map(|line| format!("  {line}")));
        lines.extend([
            format!("new findings: {}", list(&tally.new)),
            format!("found again: {}", list(&tally.again)),
            format!(
                "landed repairs whose fault came back: {}",
                list(&tally.failed_repairs)
            ),
            format!(
                "fixes that the owner named, whose fault came back: {}",
                list(&tally.named_landings)
            ),
            format!("confirmed: {}", list(&tally.confirmed)),
            format!(
                "confirmed while carried (no answer needed): {}",
                list(&tally.carried_confirmed)
            ),
            format!("found again, kept by the owner: {}", list(&tally.kept)),
            format!(
                "kept by the owner, but the fault changed (escalated again): {}",
                list(&tally.kept_changed)
            ),
            format!(
                "carried findings whose carrier ended:{}",
                if self.carried.is_empty() { " none" } else { "" }
            ),
        ]);
        lines.extend(self.carried.iter().map(|line| format!("  {line}")));
        lines.extend([
            format!("leases released: {}", list(&self.released)),
            format!("{} s in all", self.seconds),
        ]);
        lines
    }

    pub fn print(&self) {
        for line in self.lines() {
            say(&line);
        }
    }
}

#[cfg(test)]
#[path = "detect_tests.rs"]
mod tests;
