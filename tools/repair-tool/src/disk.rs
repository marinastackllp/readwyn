//! The disk of the host in the repair run: `tools/repair clean`, and the removal of the
//! worktrees of a repair when it ends (`docs/process.md`, "The disk of the host"). The
//! cleanup itself is `ryn_land::host_disk`; this module decides which worktrees the repair
//! run made, from the records of the state folder, and makes the finding of the owner.
//!
//! The repair run makes two worktrees for each finding that it repairs: the repair subagent
//! makes `~/.worktrees/readwyn/<id>` on the branch `repair/<id>` (the only branch that
//! `tools/repair start` accepts), and the review subagent `~/.worktrees/readwyn/<id>-review`
//! on `repair/<id>-review` (`crate::task`). They go when the finding ended: landed,
//! confirmed, or escalated. A finding that is open or in repair keeps them: a later attempt
//! continues in them. The paths and the branches come from the id of the finding
//! (`host_disk::Made`), never from a text of a record.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use ryn_land::host_disk::{self, Ended, Host, KIB_IN_GIB, LIMIT_GIB, Made, Worktree};

use crate::finding::{Decision, Finding, Kind, Observation, State};
use crate::store::Pass;

/// The detector and the name of the finding of a host disk under [`LIMIT_GIB`]:
/// `host-disk-free-space-any`.
pub const DETECTOR: &str = "host-disk";
pub const NAME: &str = "free-space";

/// The rows of each table of the finding.
const ROWS: usize = 12;

/// The longest run of one `du -sk`, and of all of them for one table.
const DU_LIMIT: Duration = Duration::from_secs(120);
const TABLE_LIMIT: Duration = Duration::from_secs(600);

/// The longest run of one cleanup of `tools/repair`.
const CLEAN_LIMIT: Duration = Duration::from_secs(1800);

/// The worktrees that the repair run made for `finding`, if it ended ([`ended_why`]) and a
/// repair started (an attempt on `repair/<id>`).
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

/// Why the worktrees of `finding` go, or `None` while they stay: a finding that landed,
/// that was confirmed, that was escalated, or that the owner kept ended. A landing that the
/// owner named in an answer is no landing of a repair.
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

/// The worktrees of each finding of `findings` that ended.
pub fn ended(findings: &[Finding]) -> Vec<Made> {
    findings.iter().filter_map(made_for).collect()
}

/// The removal of the worktrees of `finding` on `host` when it ends (`tools/repair landed`
/// and `escalate`), with one line for each worktree. A finding that did not end, or that had
/// no repair, removes nothing. A worktree that stays waits for the next `tools/repair clean`.
pub fn on_end(host: &Host, finding: &Finding) -> Vec<String> {
    let mut lines = Vec::new();
    if let Some(made) = made_for(finding) {
        host_disk::remove_worktrees(host, &[made], false, &mut |l| lines.push(l.to_owned()));
    }
    lines
}

/// What a cleanup of the repair run did: its lines, and the outcome for the store (the
/// finding of the owner, or its pass).
#[derive(Debug, Default)]
pub struct Cleanup {
    pub lines: Vec<String>,
    pub found: Vec<Observation>,
    pub passed: Vec<Pass>,
}

/// The cleanup of the repair run on `host`: the worktrees of the findings that ended, then,
/// if the disk has less than `limit_kib` free, the build folders of the landed worktrees
/// (`host_disk::clean_targets`, base `origin/main`). Under the limit after both rungs, it
/// gives the finding of the owner, with the largest build folders of the worktrees (`du`)
/// and the session folders of `sessions` (named only: no tool removes them). Above it, it
/// gives the pass of that finding. A dry run removes nothing and records nothing: it names
/// what each rung would remove.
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
    let free = worktrees.free_kib.or_else(|| (host.free_kib)().ok());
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
             {} GiB free, still less than {} GiB",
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

/// The build folder of each worktree of `worktrees` that has one.
fn targets(worktrees: &[Worktree]) -> Vec<PathBuf> {
    worktrees
        .iter()
        .map(|w| w.path.join("target"))
        .filter(|t| std::fs::symlink_metadata(t).is_ok_and(|m| m.is_dir()))
        .collect()
}

/// The folders in `folder`, if it exists.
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

/// The largest folders of `paths` by `du` (KiB), at most [`ROWS`], each `  N GiB PATH`. The
/// measure stops after [`TABLE_LIMIT`], and the last row says how many it measured.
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

/// The size in KiB of `path` by `du -sk`, or `None` if it fails or passes [`DU_LIMIT`].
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

/// The host of this user from the clone of `repo`: its main checkout, the roots of
/// `host_disk::user_roots` (the first is the repair root), `/proc`, and the clock. `free`
/// measures the disk of the main checkout. The cleanup stops at a signal or after
/// [`CLEAN_LIMIT`]. Only `main.rs` calls it: a test makes its own [`Host`].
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
        now: SystemTime::now(),
        stop: &stop,
        holders: &host_disk::lease_holders,
    };
    Ok(run(&host))
}

/// The session folders of this user under `/tmp`: `/tmp/claude-<uid>`.
pub fn session_folder() -> PathBuf {
    // SAFETY: getuid has no precondition and cannot fail.
    let uid = unsafe { libc::getuid() };
    Path::new("/tmp").join(format!("claude-{uid}"))
}

/// The limit of the host in KiB ([`LIMIT_GIB`]).
pub const LIMIT_KIB: u64 = LIMIT_GIB * KIB_IN_GIB;

#[cfg(test)]
#[path = "disk_tests.rs"]
mod tests;
