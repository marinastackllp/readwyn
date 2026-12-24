use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::detectors::{self, Context, Outcome};
use crate::finding::{Observation, Why};
use crate::macos;
use crate::say;
use crate::store::{MAIN, Pass, Run, Store, Tally};
use std::sync::Mutex;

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

pub fn only(list: &str) -> Result<Vec<String>, String> {
    let only: Vec<String> = list.split(',').map(str::to_owned).collect();
    match only.iter().find(|o| !DETECTORS.contains(&o.as_str())) {
        Some(bad) => Err(format!("no detector {bad}: {}", DETECTORS.join(", "))),
        None => Ok(only),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub commit: Option<String>,
    pub only: Option<Vec<String>>,
    pub mac_wait: Duration,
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

const POOLS: [&str; 3] = [
    macos::MACOS_POOL,
    detectors::LINUX_POOLS[0],
    detectors::LINUX_POOLS[1],
];

fn tree_path(repo: &Path, name: &str) -> Result<PathBuf, String> {
    let common = PathBuf::from(git(
        repo,
        &["rev-parse", "--path-format=absolute", "--git-common-dir"],
    )?);
    Ok(common.join("repair").join(name))
}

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

pub fn now() -> time::OffsetDateTime {
    time::OffsetDateTime::now_utc()
}

pub fn stamp(at: time::OffsetDateTime) -> String {
    let at = at.replace_nanosecond(0).unwrap_or(at);
    at.format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_default()
}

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

pub struct Report {
    pub commit: String,
    pub tally: Tally,
    pub lines: Vec<String>,
    pub released: Vec<String>,
    pub carried: Vec<String>,
    pub seconds: u64,
}

pub fn detect(repo: &Path, store: &Store, options: &Options) -> Result<Report, String> {
    run_detect(repo, store, options, &machine(ryn_land::dc_lease_program()))
}

fn machine(dc_lease: String) -> Machine {
    Machine {
        macos_closed: macos::pool_closed(&dc_lease),
        dc_lease,
    }
}

struct Machine {
    dc_lease: String,
    macos_closed: Option<String>,
}

fn run_detect(
    repo: &Path,
    store: &Store,
    options: &Options,
    machine: &Machine,
) -> Result<Report, String> {
    let program = machine.dc_lease.as_str();
    let start = std::time::Instant::now();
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
    // A run that was killed left its mark, and can have left the leases of its tree.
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
    let reference = options.commit.as_deref().unwrap_or(MAIN);
    let commit = git(
        repo,
        &["rev-parse", "--verify", &format!("{reference}^{{commit}}")],
    )?;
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
    // Each side releases its leases at its own end: the macOS side can wait long for its VM.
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

struct Recorder<'a> {
    store: &'a Store,
    tree: &'a Path,
    commit: &'a str,
    now: String,
    sums: Mutex<(Tally, Vec<String>)>,
}

impl Recorder<'_> {
    fn record(&self, outcome: Outcome) {
        let run = Run {
            main: self.commit.to_owned(),
            now: self.now.clone(),
            found: outcome.found,
            passed: outcome.passed,
        };
        let result = self.store.lock().and_then(|_lock| {
            self.store.record(&run, &|landing, main| {
                let holds =
                    || git(self.tree, &["merge-base", "--is-ancestor", landing, main]).is_ok();
                // Another clone can land the repair during the run. Without a fetch, nothing shows
                // that it did not land.
                holds()
                    || (main == MAIN
                        && (git(self.tree, &["fetch", "-q", "origin", "main"]).is_err() || holds()))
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
