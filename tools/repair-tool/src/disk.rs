use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use ryn_land::host_disk::{self, Ended, Host, KIB_IN_GIB, LIMIT_GIB, Made, Worktree};

use crate::finding::{Decision, Finding, Kind, Observation, State};
use crate::store::{Pass, Run, Store, Tally, holds_landing};

pub const DETECTOR: &str = "host-disk";
pub const NAME: &str = "free-space";

const ROWS: usize = 12;

const STILL_LESS: &str = " GiB free, still less than ";

const DU_LIMIT: Duration = Duration::from_secs(120);
const TABLE_LIMIT: Duration = Duration::from_secs(600);

const CLEAN_LIMIT: Duration = Duration::from_secs(1800);

pub fn made_for(finding: &Finding) -> Option<Made> {
    let why = ended_why(finding)?;
    let ended = match finding.state {
        State::Escalated => Ended::Escalated,
        _ => Ended::Landed,
    };
    let branch = format!("{}{}", host_disk::REPAIR_PREFIX, finding.id);
    if !finding.attempts.iter().any(|a| a.branch == branch) {
        return None;
    }
    Made::new(&finding.id, ended, &why)
}

pub fn ended_why(finding: &Finding) -> Option<String> {
    let named = match finding.answer.as_ref().map(|a| &a.decision) {
        Some(Decision::Landed(commit)) if !finding.landing_attempt() => Some(commit),
        _ => None,
    };
    match finding.state {
        State::Landed | State::Confirmed if let Some(commit) = named => Some(format!(
            "the fix {commit} that the owner named for {} landed",
            finding.id
        )),
        State::Confirmed if !finding.landing_attempt() => Some(format!(
            "{} was confirmed without a landing of its repair",
            finding.id
        )),
        State::Landed | State::Confirmed => Some(format!(
            "the repair of {} landed{}",
            finding.id,
            finding
                .landing
                .as_deref()
                .map(|c| format!(" as {c}"))
                .unwrap_or_default()
        )),
        State::Escalated => Some(format!("{} went to the owner", finding.id)),
        State::Kept => Some(format!("the owner kept {} as it is", finding.id)),
        State::Open | State::InRepair => None,
    }
}

pub fn ended(findings: &[Finding]) -> Vec<Made> {
    findings.iter().filter_map(made_for).collect()
}

pub fn on_end(host: &Host, finding: &Finding) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(made) = made_for(finding) {
        host_disk::remove_worktrees(host, &[made], false, &mut |l| lines.push(l.to_owned()));
    }
    lines
}

#[derive(Debug, Default)]
pub struct Cleanup {
    pub lines: Vec<String>,
    pub found: Vec<Observation>,
    pub passed: Vec<Pass>,
}

pub fn clean(
    host: &Host,
    findings: &[Finding],
    limit_kib: u64,
    du: &dyn Fn(&Path) -> Option<u64>,
    sessions: &Path,
    dry_run: bool,
) -> Cleanup {
    let mut cleanup = Cleanup::default();
    let lines = &mut cleanup.lines;
    let made = ended(findings);
    let worktrees =
        host_disk::remove_worktrees(host, &made, dry_run, &mut |l| lines.push(l.to_owned()));
    let free = if dry_run || worktrees.removed.is_empty() {
        worktrees.free_kib.or_else(|| (host.free_kib)().ok())
    } else {
        host.free_after_removal(limit_kib)
    };
    let Some(free) = free else {
        lines.push("the measure of the free space of the host failed".into());
        return cleanup;
    };
    let gib = |kib: u64| kib / KIB_IN_GIB;
    lines.push(format!(
        "the disk of the host: {} GiB free after the worktrees of the ended repairs, the \
         limit {} GiB",
        gib(free),
        gib(limit_kib)
    ));
    if dry_run {
        let rung = host_disk::clean_targets(host, "origin/main", limit_kib, true, &mut |l| {
            lines.push(l.to_owned())
        });
        lines.push(format!(
            "a dry run: {} worktrees and {} build folders would go; the build folders go only \
             under the limit",
            worktrees.removed.len(),
            rung.removed.len()
        ));
        return cleanup;
    }
    if free >= limit_kib {
        cleanup
            .passed
            .push(Pass::these(DETECTOR, "any", vec![NAME.into()]));
        return cleanup;
    }
    let rung = host_disk::clean_targets(host, "origin/main", limit_kib, false, &mut |l| {
        lines.push(l.to_owned())
    });
    let after = rung.free_kib.unwrap_or(free);
    if after >= limit_kib {
        lines.push(format!(
            "the disk of the host: {} GiB free after the build folders",
            gib(after)
        ));
        cleanup
            .passed
            .push(Pass::these(DETECTOR, "any", vec![NAME.into()]));
        return cleanup;
    }
    let mut output = vec![
        format!(
            "the disk of the host had {} GiB free after the removal of the worktrees of the \
             ended repairs, less than {} GiB",
            gib(free),
            gib(limit_kib)
        ),
        format!(
            "the cleanup of the cargo output of the landed idle worktrees removed {} folders: \
             {}{STILL_LESS}{} GiB",
            rung.removed.len(),
            gib(after),
            gib(limit_kib)
        ),
    ];
    let worktrees = host.worktrees().unwrap_or_default();
    output.push(
        "the largest build folders (du -sk counts a block that copy-on-write clones share in \
         each folder):"
            .into(),
    );
    output.extend(table(&targets(&worktrees), du));
    output.push(format!(
        "the session folders of {} (the sessions own them: no tool removes them):",
        sessions.display()
    ));
    output.extend(table(&children(sessions), du));
    cleanup.found.push(
        Observation::new(
            DETECTOR,
            Kind::Fault,
            "any",
            NAME,
            &format!("df -Pk {}", host.main.display()),
        )
        .with_output(output),
    );
    cleanup
}

pub fn record(repo: &Path, store: &Store, cleanup: Cleanup, now: &str) -> Result<Tally, String> {
    let main = crate::detect::git(repo, &["rev-parse", "--verify", "origin/main^{commit}"])?;
    let run = Run {
        main,
        now: now.to_owned(),
        found: cleanup.found,
        passed: cleanup.passed,
    };
    let _lock = store.lock()?;
    store.record(&run, &|landing, main| holds_landing(repo, landing, main))
}

pub fn free_gib(output: &[String]) -> Option<(u64, &String)> {
    output.iter().find_map(|line| {
        let (before, _) = line.split_once(STILL_LESS)?;
        Some((before.rsplit(' ').next()?.parse().ok()?, line))
    })
}

fn targets(worktrees: &[Worktree]) -> Vec<PathBuf> {
    worktrees
        .iter()
        .map(|w| w.path.join("target"))
        .filter(|t| std::fs::symlink_metadata(t).is_ok_and(|m| m.is_dir()))
        .collect()
}

fn children(folder: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| std::fs::symlink_metadata(p).is_ok_and(|m| m.is_dir()))
        .collect();
    paths.sort();
    paths
}

fn table(paths: &[PathBuf], du: &dyn Fn(&Path) -> Option<u64>) -> Vec<String> {
    let start = Instant::now();
    let mut sizes: Vec<(u64, &PathBuf)> = Vec::new();
    for path in paths {
        if start.elapsed() > TABLE_LIMIT {
            break;
        }
        if let Some(kib) = du(path) {
            sizes.push((kib, path));
        }
    }
    let measured = sizes.len();
    sizes.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(b.1)));
    let mut rows: Vec<String> = sizes
        .iter()
        .take(ROWS)
        .map(|(kib, path)| {
            format!(
                "  {:.1} GiB {}",
                *kib as f64 / KIB_IN_GIB as f64,
                path.display()
            )
        })
        .collect();
    if measured < paths.len() {
        rows.push(format!(
            "  ({measured} of {} folders measured in the time limit)",
            paths.len()
        ));
    }
    rows
}

pub fn du_kib(path: &Path) -> Option<u64> {
    let mut command = std::process::Command::new("du");
    command.arg("-sk").arg(path);
    let done = ryn_api::child::run(&mut command, None, DU_LIMIT).ok()?;
    String::from_utf8_lossy(&done.stdout)
        .split_whitespace()
        .next()?
        .parse()
        .ok()
}

/// Only `main.rs` calls this. A test makes its own [`Host`].
pub fn with_host<T>(repo: &Path, run: impl FnOnce(&Host) -> T) -> Result<T, String> {
    let main = host_disk::main_checkout("git", repo)?;
    let roots = host_disk::user_roots()?;
    let free = || host_disk::df_kib(&main);
    let start = Instant::now();
    let stop = || ryn_land::signals::signalled() || start.elapsed() > CLEAN_LIMIT;
    let host = Host {
        git: "git",
        main: &main,
        roots: &roots,
        repair_root: &roots[0],
        proc_dir: Path::new("/proc"),
        free_kib: &free,
        pause: &std::thread::sleep,
        now: SystemTime::now(),
        stop: &stop,
        holders: &host_disk::lease_holders,
    };
    Ok(run(&host))
}

pub fn session_folder() -> PathBuf {
    // SAFETY: getuid has no precondition and cannot fail.
    let uid = unsafe { libc::getuid() };
    Path::new("/tmp").join(format!("claude-{uid}"))
}

pub const LIMIT_KIB: u64 = LIMIT_GIB * KIB_IN_GIB;

#[cfg(test)]
#[path = "disk_tests.rs"]
mod tests;
