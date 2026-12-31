//! An entry of `/proc` that this user cannot read keeps no worktree. On the T3 server they were
//! services of other users, `systemd --user`, `(sd-pam)`, and `gpg-agent`; each process of a
//! session is readable.

use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

/// Under it, `tools/repair detect` builds nothing. It also leaves room for the database of the T3
/// server.
pub const FLOOR_GIB: u64 = 20;

/// `target/debug` has 2.5 GiB and `target/journeys` 1.3 GiB, rounded up.
pub const WORKTREE_GIB: u64 = 4;

/// 5 repairs and 5 reviews at one time.
pub const PEAK_WORKTREES: u64 = 10;

/// The trees of the daily check (1.8 GiB) and of the landings (0.4 GiB), rounded up.
pub const TREES_GIB: u64 = 3;

pub const LIMIT_GIB: u64 = FLOOR_GIB + PEAK_WORKTREES * WORKTREE_GIB + TREES_GIB;

/// Live work was at most 2 hours old, and idle landed worktrees were 10 hours old or older.
pub const QUIET: Duration = Duration::from_secs(12 * 60 * 60);

/// A session runs these builds from its worktree.
pub const KEPT: [&str; 2] = ["journeys", "agent-guard"];

pub const REPAIR_PREFIX: &str = "repair/";

pub const REVIEW_SUFFIX: &str = "-review";

pub const KIB_IN_GIB: u64 = 1024 * 1024;

const GIT_LIMIT: Duration = Duration::from_secs(120);

/// ZFS shows freed blocks in `df` only after the commit of their transaction group, each 5 s.
const FREED_LIMIT: Duration = Duration::from_secs(15);

/// `git cow remove --warm` gives the build folder of the worktree to the extra checkout first.
const REMOVE_LIMIT: Duration = Duration::from_secs(600);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Worktree {
    pub path: PathBuf,
    pub head: Option<String>,
    pub branch: Option<String>,
    pub locked: bool,
}

pub fn parse_worktrees(out: &[u8]) -> Vec<Worktree> {
    let mut list = Vec::new();
    let mut entry: Option<Worktree> = None;
    for field in out.split(|b| *b == 0) {
        if field.is_empty() {
            list.extend(entry.take());
            continue;
        }
        let (key, value) = match field.iter().position(|b| *b == b' ') {
            Some(at) => (&field[..at], &field[at + 1..]),
            None => (field, &field[field.len()..]),
        };
        if key == b"worktree" {
            list.extend(entry.take());
            entry = Some(Worktree {
                path: PathBuf::from(OsStr::from_bytes(value)),
                head: None,
                branch: None,
                locked: false,
            });
            continue;
        }
        let Some(entry) = entry.as_mut() else {
            continue;
        };
        match key {
            b"HEAD" => entry.head = std::str::from_utf8(value).ok().map(str::to_owned),
            b"branch" => {
                entry.branch = std::str::from_utf8(value)
                    .ok()
                    .and_then(|b| b.strip_prefix("refs/heads/"))
                    .map(str::to_owned);
            }
            b"locked" => entry.locked = true,
            _ => {}
        }
    }
    list.extend(entry);
    list
}

/// The first is the repair root. The home folder comes from the passwd database, so that a variable
/// cannot move the roots.
pub fn user_roots() -> Result<Vec<PathBuf>, String> {
    let home = ryn_api::home::passwd_home().ok_or("the passwd database names no home folder")?;
    let home = PathBuf::from(home);
    let roots = vec![
        home.join(".worktrees/readwyn"),
        home.join(".t3/worktrees/readwyn"),
    ];
    check_roots(&roots)?;
    Ok(roots)
}

pub fn check_roots(roots: &[PathBuf]) -> Result<(), String> {
    for root in roots {
        let parts = root.components().count().saturating_sub(1);
        if !root.is_absolute() || !normal(root) || parts < 2 {
            return Err(format!(
                "{} is no root of the worktrees: it must be absolute, with two parts or more, \
                 and no . or ..",
                root.display()
            ));
        }
    }
    Ok(())
}

fn normal(path: &Path) -> bool {
    path.components()
        .skip_while(|c| matches!(c, Component::RootDir))
        .all(|c| matches!(c, Component::Normal(_)))
}

pub fn allowed(path: &Path, roots: &[PathBuf]) -> Result<(), String> {
    if !path.is_absolute() || !normal(path) {
        return Err("its path is not absolute, or has a . or ..".into());
    }
    let (Some(parent), Some(name)) = (path.parent(), path.file_name()) else {
        return Err("its path has no parent folder".into());
    };
    if name.as_bytes().starts_with(b".") {
        return Err("its name starts with .".into());
    }
    if !roots.iter().any(|root| root == parent) {
        return Err("it is no folder of the roots of the worktrees".into());
    }
    let meta = std::fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if !meta.is_dir() {
        return Err("it is no folder (a link or a file)".into());
    }
    let real = std::fs::canonicalize(path).map_err(|e| e.to_string())?;
    if real != path {
        return Err(format!("its real path is {}", real.display()));
    }
    Ok(())
}

#[derive(Debug, Default)]
pub struct Processes {
    pub folders: Vec<PathBuf>,
    pub arguments: Vec<OsString>,
}

pub fn processes(proc_dir: &Path) -> Result<Processes, String> {
    let entries = std::fs::read_dir(proc_dir).map_err(|e| {
        format!(
            "{}: {e}: no check of the processes is possible",
            proc_dir.display()
        )
    })?;
    let mut found = Processes::default();
    for entry in entries.flatten() {
        let name = entry.file_name();
        if name.is_empty() || !name.as_bytes().iter().all(u8::is_ascii_digit) {
            continue;
        }
        let dir = entry.path();
        for link in ["cwd", "exe"] {
            if let Ok(target) = std::fs::read_link(dir.join(link)) {
                found.folders.push(target);
            }
        }
        if let Ok(line) = std::fs::read(dir.join("cmdline")) {
            found.arguments.extend(
                line.split(|b| *b == 0)
                    .filter(|a| !a.is_empty())
                    .map(|a| OsStr::from_bytes(a).to_owned()),
            );
        }
    }
    if found.folders.is_empty() {
        return Err(format!(
            "{} names no working folder of a process: no check of the processes is possible",
            proc_dir.display()
        ));
    }
    Ok(found)
}

pub fn process_in<'a>(path: &Path, processes: &'a Processes) -> Option<&'a Path> {
    let inside = |p: &Path| p.starts_with(path);
    if let Some(folder) = processes.folders.iter().find(|f| inside(f)) {
        return Some(folder);
    }
    processes.arguments.iter().find_map(|arg| {
        let whole = Path::new(arg.as_os_str());
        if inside(whole) {
            return Some(whole);
        }
        let bytes = arg.as_bytes();
        let at = bytes.iter().position(|b| *b == b'=')?;
        let value = Path::new(OsStr::from_bytes(&bytes[at + 1..]));
        inside(value).then_some(value)
    })
}

fn git_folder(path: &Path) -> Result<PathBuf, String> {
    let dot_git = path.join(".git");
    let meta = std::fs::symlink_metadata(&dot_git).map_err(|e| format!(".git: {e}"))?;
    if meta.is_dir() {
        return Ok(dot_git);
    }
    let text = std::fs::read_to_string(&dot_git).map_err(|e| format!(".git: {e}"))?;
    let folder = text
        .lines()
        .find_map(|l| l.strip_prefix("gitdir: "))
        .map(|f| PathBuf::from(f.trim()))
        .ok_or(".git names no git folder")?;
    if folder.is_absolute() {
        Ok(folder)
    } else {
        Ok(path.join(folder))
    }
}

fn changed(path: &Path) -> Option<SystemTime> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    let seconds = u64::try_from(meta.ctime()).ok()?;
    let nanos = u32::try_from(meta.ctime_nsec()).unwrap_or(0);
    Some(SystemTime::UNIX_EPOCH + Duration::new(seconds, nanos))
}

/// No field has a default, so a test gives its own folders, its own `git`, its own clock, and its
/// own measure.
pub struct Host<'a> {
    pub git: &'a str,
    pub main: &'a Path,
    pub roots: &'a [PathBuf],
    pub repair_root: &'a Path,
    pub proc_dir: &'a Path,
    pub free_kib: &'a dyn Fn() -> Result<u64, String>,
    pub pause: &'a dyn Fn(Duration),
    pub now: SystemTime,
    pub stop: &'a dyn Fn() -> bool,
    pub holders: &'a dyn Fn() -> Result<Vec<String>, String>,
}

enum GitError {
    TimedOut(String),
    Failed(String),
}

impl GitError {
    fn text(&self) -> &str {
        match self {
            GitError::TimedOut(text) | GitError::Failed(text) => text,
        }
    }
}

impl Host<'_> {
    fn git_out(&self, args: &[&OsStr], limit: Duration) -> Result<Vec<u8>, GitError> {
        let mut command = Command::new(self.git);
        command.arg("-C").arg(self.main).args(args);
        let shown = args
            .iter()
            .map(|a| a.to_string_lossy())
            .collect::<Vec<_>>()
            .join(" ");
        let done = match ryn_api::child::run(&mut command, None, limit) {
            Ok(done) => done,
            Err(ryn_api::child::ChildError::TimedOut(_)) => {
                return Err(GitError::TimedOut(format!(
                    "git {shown} passed its time limit of {} s: the command that it started \
                     may still finish",
                    limit.as_secs()
                )));
            }
            Err(e) => return Err(GitError::Failed(format!("git {shown}: {e}"))),
        };
        if !done.status.success() {
            return Err(GitError::Failed(format!(
                "git {shown}: {}: {}",
                done.status,
                String::from_utf8_lossy(&done.stderr).trim()
            )));
        }
        Ok(done.stdout)
    }

    pub fn worktrees(&self) -> Result<Vec<Worktree>, String> {
        let words = ["worktree", "list", "--porcelain", "-z"].map(OsStr::new);
        self.git_out(&words, GIT_LIMIT)
            .map(|out| parse_worktrees(&out))
            .map_err(|e| e.text().to_owned())
    }

    fn in_base(&self, commit: &str, base: &str) -> bool {
        let words = ["merge-base", "--is-ancestor", commit, base].map(OsStr::new);
        self.git_out(&words, GIT_LIMIT).is_ok()
    }

    fn branch_head(&self, branch: &str) -> Option<String> {
        let reference = format!("refs/heads/{branch}");
        let words = ["rev-parse", "--verify", "-q", &reference].map(OsStr::new);
        self.git_out(&words, GIT_LIMIT)
            .ok()
            .map(|out| String::from_utf8_lossy(&out).trim().to_owned())
            .filter(|head| !head.is_empty())
    }

    pub fn why_busy(&self, worktree: &Worktree) -> Option<String> {
        if worktree.locked {
            return Some("it is locked (git worktree lock)".into());
        }
        let git = match git_folder(&worktree.path) {
            Ok(git) => git,
            Err(e) => return Some(format!("its git folder does not read: {e}")),
        };
        if let Ok(handles) = std::fs::read_dir(git.join("dc-lease")) {
            let handle = handles
                .flatten()
                .find(|e| e.path().extension() == Some(OsStr::new("json")));
            if let Some(handle) = handle {
                let name = worktree.path.file_name().unwrap_or_default();
                let shown = handle.path().display().to_string();
                match (self.holders)() {
                    Err(e) => {
                        return Some(format!(
                            "it holds the lease handle {shown}, and dc-lease status failed: {e}"
                        ));
                    }
                    Ok(holders) if holders.iter().any(|h| OsStr::new(h) == name) => {
                        return Some(format!(
                            "it holds the lease handle {shown}, and dc-lease status names it"
                        ));
                    }
                    // A lease that ended by its idle time leaves its handle.
                    Ok(_) => {}
                }
            }
        }
        let target = worktree.path.join("target");
        let mut watched = vec![git.join("HEAD"), git.join("index"), target.clone()];
        if let Ok(entries) = std::fs::read_dir(&target) {
            watched.extend(
                entries
                    .flatten()
                    .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
                    .map(|e| e.path()),
            );
        }
        let since = self
            .now
            .checked_sub(QUIET)
            .unwrap_or(SystemTime::UNIX_EPOCH);
        if let Some((path, at)) = watched
            .iter()
            .filter_map(|p| changed(p).map(|at| (p, at)))
            .max_by_key(|(_, at)| *at)
            && at > since
        {
            let hours = self.now.duration_since(at).unwrap_or_default().as_secs() / 3600;
            return Some(format!(
                "{} changed {hours} h ago, less than {} h",
                path.display(),
                QUIET.as_secs() / 3600
            ));
        }
        match processes(self.proc_dir) {
            Err(e) => Some(e),
            Ok(found) => process_in(&worktree.path, &found)
                .map(|p| format!("a process works in it ({})", p.display())),
        }
    }

    pub fn free_after_removal(&self, limit_kib: u64) -> Option<u64> {
        let step = Duration::from_secs(1);
        let mut waited = Duration::ZERO;
        loop {
            let free = (self.free_kib)().ok()?;
            if free >= limit_kib || waited >= FREED_LIMIT || (self.stop)() {
                return Some(free);
            }
            (self.pause)(step);
            waited += step;
        }
    }

    fn why_kept(&self, worktree: &Worktree) -> Option<String> {
        allowed(&worktree.path, self.roots)
            .err()
            .or_else(|| self.why_busy(worktree))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    Landed,
    Escalated,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Made {
    pub id: String,
    pub ended: Ended,
    pub why: String,
}

impl Made {
    pub fn new(id: &str, ended: Ended, why: &str) -> Option<Made> {
        let valid = !id.is_empty()
            && id.len() <= 100
            && !id.starts_with('-')
            && id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
        valid.then(|| Made {
            id: id.to_owned(),
            ended,
            why: why.to_owned(),
        })
    }

    /// A repair with more than one review numbers them: `-review1`, `-review2`.
    fn part(&self, branch: &str) -> Option<Part> {
        let rest = branch.strip_prefix(REPAIR_PREFIX)?.strip_prefix(&self.id)?;
        if rest.is_empty() {
            return Some(Part::Repair);
        }
        rest.strip_prefix(REVIEW_SUFFIX)?
            .bytes()
            .all(|b| b.is_ascii_digit())
            .then_some(Part::Review)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Repair,
    Review,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rung {
    pub removed: Vec<PathBuf>,
    pub free_kib: Option<u64>,
}

pub fn remove_worktrees(
    host: &Host,
    made: &[Made],
    dry_run: bool,
    say: &mut dyn FnMut(&str),
) -> Rung {
    let mut rung = Rung::default();
    if made.is_empty() {
        return rung;
    }
    if !host.roots.iter().any(|r| r == host.repair_root) {
        say(&format!(
            "no worktree goes: the repair root {} is no root",
            host.repair_root.display()
        ));
        return rung;
    }
    let worktrees = match host.worktrees() {
        Ok(list) => list,
        Err(e) => {
            say(&format!("no worktree goes: {e}"));
            return rung;
        }
    };
    for made in made {
        for worktree in &worktrees {
            let Some(branch) = worktree.branch.as_deref() else {
                continue;
            };
            let Some(part) = made.part(branch) else {
                continue;
            };
            if (host.stop)() {
                say("the cleanup stops: a signal, or the end of its time");
                return rung;
            }
            let name = branch.strip_prefix(REPAIR_PREFIX).unwrap_or(branch);
            let path = host.repair_root.join(name);
            let shown = worktree.path.display();
            if worktree.path != path {
                say(&format!(
                    "kept {shown}: the branch {branch} of a repair is not in {}",
                    path.display()
                ));
                continue;
            }
            if let Some(why) = host.why_kept(worktree) {
                say(&format!("kept {shown}: {why}"));
                continue;
            }
            let head = host
                .branch_head(branch)
                .unwrap_or_else(|| "an unknown commit".into());
            if dry_run {
                say(&format!(
                    "would remove the worktree {shown} of {branch} at {head}: {}",
                    made.why
                ));
                rung.removed.push(worktree.path.clone());
                continue;
            }
            let mut words = vec![OsStr::new("cow"), OsStr::new("remove")];
            // The last build of a review can hold altered code.
            if part == Part::Repair {
                words.push(OsStr::new("--warm"));
            }
            words.push(worktree.path.as_os_str());
            match host.git_out(&words, REMOVE_LIMIT) {
                Ok(_) => {}
                Err(e @ GitError::TimedOut(_)) => {
                    say(&format!("{shown} may still go: {}", e.text()));
                    continue;
                }
                Err(e) => {
                    say(&format!("kept {shown}: {}", e.text()));
                    continue;
                }
            }
            let fate = branch_fate(host, made.ended, branch, &head);
            say(&format!(
                "removed the worktree {shown}: {}; {fate}",
                made.why
            ));
            rung.removed.push(worktree.path.clone());
        }
    }
    rung.free_kib = (host.free_kib)().ok();
    rung
}

fn branch_fate(host: &Host, ended: Ended, branch: &str, head: &str) -> String {
    if host.branch_head(branch).is_none() {
        return format!("its branch {branch} at {head} is gone");
    }
    if ended == Ended::Escalated {
        return format!("its branch {branch} at {head} stays for the owner");
    }
    if !host.in_base(&format!("refs/heads/{branch}"), "origin/main") {
        return format!("its branch {branch} at {head} stays: it is not in origin/main");
    }
    let words = ["branch", "-d", branch].map(OsStr::new);
    match host.git_out(&words, GIT_LIMIT) {
        Ok(_) => format!("its branch {branch} at {head} is deleted"),
        Err(e) => format!("its branch {branch} at {head} stays: {}", e.text()),
    }
}

pub fn clean_targets(
    host: &Host,
    base: &str,
    limit_kib: u64,
    dry_run: bool,
    say: &mut dyn FnMut(&str),
) -> Rung {
    let mut rung = Rung {
        removed: Vec::new(),
        free_kib: (host.free_kib)().ok(),
    };
    if !dry_run {
        match rung.free_kib {
            None => {
                say("no build folder goes: the measure of the free space failed");
                return rung;
            }
            Some(free) if free >= limit_kib => return rung,
            Some(_) => {}
        }
    }
    let worktrees = match host.worktrees() {
        Ok(list) => list,
        Err(e) => {
            say(&format!("no build folder goes: {e}"));
            return rung;
        }
    };
    for worktree in &worktrees {
        if (host.stop)() {
            say("the cleanup stops: a signal, or the end of its time");
            break;
        }
        let path = worktree.path.display();
        let why_open = || match (&worktree.head, &worktree.branch) {
            (None, _) => Some("it has no head".to_owned()),
            (_, None) => Some("its head is detached".to_owned()),
            (Some(head), Some(branch)) if !host.in_base(head, base) => {
                Some(format!("its branch {branch} is not in {base}"))
            }
            _ => None,
        };
        let why = allowed(&worktree.path, host.roots)
            .err()
            .or_else(why_open)
            .or_else(|| host.why_busy(worktree));
        if let Some(why) = why {
            say(&format!("kept {path}: {why}"));
            continue;
        }
        let branch = worktree.branch.as_deref().unwrap_or_default();
        let target = worktree.path.join("target");
        let names = match cargo_output(&target) {
            Ok(names) => names,
            Err(e) => {
                say(&format!("kept {path}: {e}"));
                continue;
            }
        };
        if names.is_empty() {
            continue;
        }
        let why = format!(
            "cargo output; the branch {branch} is in {base}, and no work went on in it for {} h",
            QUIET.as_secs() / 3600
        );
        if dry_run {
            for name in &names {
                say(&format!(
                    "would remove {}: {why}",
                    target.join(name).display()
                ));
                rung.removed.push(target.join(name));
            }
            continue;
        }
        for (name, result) in remove_in(&target, &names) {
            let shown = target.join(&name);
            match result {
                Ok(()) => {
                    say(&format!("removed {}: {why}", shown.display()));
                    rung.removed.push(shown);
                }
                Err(e) => say(&format!("could not remove {}: {e}", shown.display())),
            }
        }
        rung.free_kib = host.free_after_removal(limit_kib);
        if let Some(free) = rung.free_kib {
            say(&format!("free: {} GiB", free / KIB_IN_GIB));
            if free >= limit_kib {
                say(&format!(
                    "the disk has {} GiB free or more: the cleanup ends",
                    limit_kib / KIB_IN_GIB
                ));
                break;
            }
        }
    }
    rung
}

/// Each entry that is no cargo output stays: the captures and their approved baselines, the logs,
/// the program of a gate, and each name that nobody foresaw.
pub fn cargo_output(target: &Path) -> Result<Vec<OsString>, String> {
    let meta = match std::fs::symlink_metadata(target) {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("{}: {e}", target.display())),
    };
    if !meta.is_dir() {
        return Err(format!(
            "{} is no folder (a link or a file)",
            target.display()
        ));
    }
    let is_dir = |p: &Path| std::fs::symlink_metadata(p).is_ok_and(|m| m.is_dir());
    let is_file = |p: &Path| std::fs::symlink_metadata(p).is_ok_and(|m| m.is_file());
    // Each layout of cargo writes `.cargo-lock` in a profile folder. The layout before cargo 1.100
    // also has `.fingerprint/`.
    let is_profile = |p: &Path| {
        is_dir(p) && (is_dir(&p.join(".fingerprint")) || is_file(&p.join(".cargo-lock")))
    };
    let entries = std::fs::read_dir(target).map_err(|e| format!("{}: {e}", target.display()))?;
    let mut names: Vec<OsString> = entries
        .flatten()
        .filter(|e| !KEPT.iter().any(|kept| e.file_name() == OsStr::new(kept)))
        .filter(|e| {
            let path = e.path();
            if !is_dir(&path) {
                return false;
            }
            is_profile(&path)
                || is_file(&path.join("CACHEDIR.TAG"))
                || std::fs::read_dir(&path)
                    .is_ok_and(|children| children.flatten().any(|child| is_profile(&child.path())))
        })
        .map(|e| e.file_name())
        .collect();
    names.sort();
    Ok(names)
}

/// Through an open handle, so that a `target` that becomes a link after the checks leads nowhere.
/// No cleanup runs on another system: it has no `/proc` for the check of the processes.
fn remove_in(target: &Path, names: &[OsString]) -> Vec<(OsString, std::io::Result<()>)> {
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::OpenOptionsExt;
        use std::os::unix::io::AsRawFd;
        let opened = std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_DIRECTORY)
            .open(target);
        let handle = match opened {
            Ok(handle) => handle,
            Err(e) => {
                return names
                    .iter()
                    .map(|n| (n.clone(), Err(std::io::Error::new(e.kind(), e.to_string()))))
                    .collect();
            }
        };
        let base = PathBuf::from(format!("/proc/self/fd/{}", handle.as_raw_fd()));
        if std::fs::read_link(&base).ok().as_deref() != Some(target) {
            let moved = || std::io::Error::other("the build folder moved during the cleanup");
            return names.iter().map(|n| (n.clone(), Err(moved()))).collect();
        }
        names
            .iter()
            .map(|name| (name.clone(), remove(&base.join(name))))
            .collect()
    }
    #[cfg(not(target_os = "linux"))]
    {
        names
            .iter()
            .map(|name| (name.clone(), remove(&target.join(name))))
            .collect()
    }
}

fn remove(path: &Path) -> std::io::Result<()> {
    let result = match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => std::fs::remove_dir_all(path),
        Ok(_) => std::fs::remove_file(path),
        Err(e) => Err(e),
    };
    match result {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

pub fn df_kib(path: &Path) -> Result<u64, String> {
    let mut command = Command::new("df");
    command.arg("-Pk").arg(path);
    let done = ryn_api::child::run(&mut command, None, GIT_LIMIT)
        .map_err(|e| format!("df -Pk {}: {e}", path.display()))?;
    let text = String::from_utf8_lossy(&done.stdout);
    crate::macos::free_kib(&text).ok_or_else(|| {
        format!(
            "df -Pk {} gave no free space: {}",
            path.display(),
            String::from_utf8_lossy(&done.stderr).trim()
        )
    })
}

pub fn parse_holders(text: &str) -> Result<Vec<String>, String> {
    if !text
        .lines()
        .any(|l| !l.starts_with(' ') && l.ends_with(':'))
    {
        return Err("dc-lease status named no pool".into());
    }
    let mut holders = Vec::new();
    for line in text.lines().filter(|l| l.starts_with("  ")) {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("waiting: ") {
            holders.extend(rest.split(" (").next().map(str::to_owned));
            continue;
        }
        holders.extend(crate::lease::slot_holder(line).map(str::to_owned));
    }
    Ok(holders)
}

pub fn lease_holders() -> Result<Vec<String>, String> {
    let mut command = Command::new(crate::dc_lease_program());
    command.arg("status");
    let done = ryn_api::child::run(&mut command, None, GIT_LIMIT)
        .map_err(|e| format!("dc-lease status: {e}"))?;
    if !done.status.success() {
        return Err(format!(
            "dc-lease status: {}: {}",
            done.status,
            String::from_utf8_lossy(&done.stderr).trim()
        ));
    }
    parse_holders(&String::from_utf8_lossy(&done.stdout))
}

pub fn main_checkout(git: &str, dir: &Path) -> Result<PathBuf, String> {
    let mut command = Command::new(git);
    command
        .arg("-C")
        .arg(dir)
        .args(["worktree", "list", "--porcelain", "-z"]);
    let done = ryn_api::child::run(&mut command, None, GIT_LIMIT)
        .map_err(|e| format!("git worktree list: {e}"))?;
    if !done.status.success() {
        return Err(format!(
            "git worktree list: {}",
            String::from_utf8_lossy(&done.stderr).trim()
        ));
    }
    parse_worktrees(&done.stdout)
        .into_iter()
        .next()
        .map(|w| w.path)
        .ok_or_else(|| "git worktree list named no worktree".to_owned())
}

pub const LANDING_LIMIT: Duration = Duration::from_secs(600);

pub fn landing_check(host: &Host, limit_kib: u64) -> Vec<String> {
    let before = match (host.free_kib)() {
        Ok(free) => free,
        Err(e) => return vec![format!("host disk: {e}")],
    };
    if before >= limit_kib {
        return Vec::new();
    }
    let mut lines = vec![format!(
        "host disk: {} GiB free, less than {} GiB: the cleanup of the cargo output of the \
         landed worktrees runs",
        before / KIB_IN_GIB,
        limit_kib / KIB_IN_GIB
    )];
    let rung = clean_targets(host, "origin/main", limit_kib, false, &mut |line| {
        lines.push(format!("host disk: {line}"))
    });
    lines.push(format!(
        "host disk: {} folders removed; {} free",
        rung.removed.len(),
        rung.free_kib
            .map(|kib| format!("{} GiB", kib / KIB_IN_GIB))
            .unwrap_or_else(|| "an unknown space".into())
    ));
    lines
}

pub fn at_landing(dir: &Path, roots: &Result<Vec<PathBuf>, String>) -> Vec<String> {
    let start = std::time::Instant::now();
    let free = || df_kib(dir);
    match free() {
        Ok(kib) if kib >= LIMIT_GIB * KIB_IN_GIB => return Vec::new(),
        Ok(_) => {}
        Err(e) => return vec![format!("host disk: {e}")],
    }
    let roots = roots
        .clone()
        .and_then(|roots| check_roots(&roots).map(|()| roots));
    let (roots, main) = match roots.and_then(|r| main_checkout("git", dir).map(|m| (r, m))) {
        Ok(found) => found,
        Err(e) => return vec![format!("host disk: {e}")],
    };
    let Some(repair_root) = roots.first() else {
        return vec!["host disk: no root of the worktrees".into()];
    };
    let stop = || crate::signals::signalled() || start.elapsed() > LANDING_LIMIT;
    let host = Host {
        git: "git",
        main: &main,
        roots: &roots,
        repair_root,
        proc_dir: Path::new("/proc"),
        free_kib: &free,
        pause: &std::thread::sleep,
        now: SystemTime::now(),
        stop: &stop,
        holders: &lease_holders,
    };
    landing_check(&host, LIMIT_GIB * KIB_IN_GIB)
}

#[cfg(test)]
#[path = "host_disk_tests.rs"]
mod tests;
