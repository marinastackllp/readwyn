//! The free space of the disk of the host, and the cleanup that makes it: the one cleanup of
//! `tools/land` and `tools/repair` (`docs/process.md`, "The disk of the host").
//!
//! Many sessions share the host, so each removal holds to these rules:
//!
//! - Each path comes from `git worktree list --porcelain -z` of the main checkout
//!   ([`Host::main`]), never from a variable or a pattern of names.
//! - A path is a direct child of one of the roots that the caller gives ([`Host::roots`]:
//!   in the tools, [`user_roots`]), its name does not start with `.` (the extra checkout of
//!   `git cow` is `<root>/.git-cow/<project>`), it is a folder and no link, and its real path
//!   is itself ([`allowed`]).
//! - A worktree stays while work can go on in it ([`Host::why_busy`]): it is `locked`, its
//!   git folder holds a lease handle of `dc-lease` (`<gitdir>/dc-lease/*.json`), its
//!   `HEAD`, its `index`, its `target/`, or a folder of `target/` changed in the last
//!   [`QUIET`], or a process of [`Host::proc_dir`] (`/proc`) has its working folder, its
//!   program, or one of its arguments inside it. The check runs again just before each
//!   removal. Without that folder (macOS), nothing goes: no check of the processes is
//!   possible. An entry of `/proc` that this user cannot read does not keep a worktree: on
//!   the T3 server on 2026-12-19 they were 14, the services of other users and three
//!   processes of the user that are not dumpable (`systemd --user`, `(sd-pam)`,
//!   `gpg-agent`); each process of a session (its shell, `claude`, `cargo`) is readable.
//! - A worktree with a detached head stays, and so does a worktree whose branch is not in
//!   the base (`origin/main`): its work is open.
//! - Nothing outside a worktree goes. No removal reads `/tmp`.
//!
//! Two rungs, each measured ([`Host::free_kib`]):
//!
//! - [`remove_worktrees`]: the worktrees of the repairs of `tools/repair` that ended
//!   ([`Made`]): only `<repair root>/<id>` on the branch `repair/<id>`, and
//!   `<repair root>/<id>-review` on `repair/<id>-review`, with `git cow remove --warm` from
//!   the main checkout. `git cow` deletes a merged branch itself (`git branch -d`). For a
//!   landed repair, the cleanup deletes the branch with `git branch -d` if it is in the
//!   base; the branch of an escalated repair stays, for the owner.
//! - [`clean_targets`]: the cargo output in `target/` of each other worktree that may go
//!   ([`cargo_output`]): a profile folder, a nested target folder, and a folder of a target
//!   triple. Each other entry stays (the captures, the logs, a program that a gate runs).
//!   It stops when the disk has [`LIMIT_GIB`] free.
//!
//! A dry run removes nothing, and names each path that would go and its reason.

use std::ffi::{OsStr, OsString};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

/// The floor of the free space of the host, in GiB: under it, `tools/repair detect` builds
/// nothing. It also leaves room for the database of the T3 server.
pub const FLOOR_GIB: u64 = 20;

/// The space of one worktree of a repair or a review, in GiB: `target/debug` 2.5 GiB and
/// `target/journeys` 1.3 GiB (2026-12-19), rounded up.
pub const WORKTREE_GIB: u64 = 4;

/// The worktrees of a repair run at its peak: 3 repairs and 3 reviews at one time.
pub const PEAK_WORKTREES: u64 = 6;

/// The trees of the daily check (1.8 GiB) and of the landings (0.4 GiB), rounded up.
pub const TREES_GIB: u64 = 3;

/// The free space of the disk of the host, in GiB, under which the cleanup runs: the floor
/// and the peak of one repair run, 20 + 6 × 4 + 3 = 47.
pub const LIMIT_GIB: u64 = FLOOR_GIB + PEAK_WORKTREES * WORKTREE_GIB + TREES_GIB;

/// The time without a change after which no work goes on in a worktree: 12 hours. Live work
/// was at most 2 hours old, and idle landed worktrees were 10 hours old or older (the
/// review of 2026-12-19).
pub const QUIET: Duration = Duration::from_secs(12 * 60 * 60);

/// The nested target folders of `target/` that the cleanup keeps: the builds of
/// `ryn-journeys` and of `tools/agent-guard`, which a session runs from its worktree.
pub const KEPT: [&str; 2] = ["journeys", "agent-guard"];

/// The start of the branch of a repair: `repair/<id>`.
pub const REPAIR_PREFIX: &str = "repair/";

/// The end of the branch and of the folder of the review of a repair: `repair/<id>-review`
/// in `<repair root>/<id>-review`.
pub const REVIEW_SUFFIX: &str = "-review";

/// KiB in one GiB, as `df -Pk` counts.
pub const KIB_IN_GIB: u64 = 1024 * 1024;

/// The longest run of one git command of the cleanup.
const GIT_LIMIT: Duration = Duration::from_secs(120);

/// The longest run of `git cow remove --warm`, which gives the build folder of the worktree
/// to the extra checkout first.
const REMOVE_LIMIT: Duration = Duration::from_secs(600);

/// One entry of `git worktree list --porcelain -z`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Worktree {
    pub path: PathBuf,
    /// The commit of its head, or `None` for a bare entry.
    pub head: Option<String>,
    /// Its branch without `refs/heads/`, or `None` for a detached head.
    pub branch: Option<String>,
    /// `git worktree lock` holds it.
    pub locked: bool,
}

/// The entries of the output of `git worktree list --porcelain -z`: fields that end with a
/// NUL, and an empty field after each entry.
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

/// The folders whose direct children are the worktrees of the sessions of the user of this
/// process: `~/.worktrees/readwyn` (the first: the repair root, where the repair run makes
/// its worktrees) and `~/.t3/worktrees/readwyn`, in the home folder of the passwd database.
/// A variable cannot move them.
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

/// Refuses a root that is not absolute, that has a `.` or `..` part, or that has less than
/// two parts below `/`.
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

/// True if each part of `path` after `/` is a name: no `.` and no `..`.
fn normal(path: &Path) -> bool {
    path.components()
        .skip_while(|c| matches!(c, Component::RootDir))
        .all(|c| matches!(c, Component::Normal(_)))
}

/// Ok if the cleanup may work in the worktree `path`: an absolute path without `.` or `..`,
/// a direct child of one of `roots` whose name does not start with `.`, a folder and no
/// link, whose real path is itself.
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

/// What the processes of `/proc` that this user can read point at: each working folder and
/// program, and each argument.
#[derive(Debug, Default)]
pub struct Processes {
    pub folders: Vec<PathBuf>,
    pub arguments: Vec<OsString>,
}

/// The processes of `proc_dir` (`/proc`). An error if the folder cannot be read or names no
/// working folder: then no check of the processes is possible.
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

/// The first path of `processes` that is `path` or inside it: a working folder, a program,
/// an argument, or the value of an argument `NAME=VALUE`.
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

/// The git folder of the worktree `path`: the folder that its file `.git` names, or its
/// folder `.git`.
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

/// The time of the last change (`ctime`) of `path`, if it exists and is no link.
fn changed(path: &Path) -> Option<SystemTime> {
    let meta = std::fs::symlink_metadata(path).ok()?;
    let seconds = u64::try_from(meta.ctime()).ok()?;
    let nanos = u32::try_from(meta.ctime_nsec()).unwrap_or(0);
    Some(SystemTime::UNIX_EPOCH + Duration::new(seconds, nanos))
}

/// The host that a cleanup works on. Each field is required: no field has a default, so a
/// test gives its own folders, its own `git`, its own clock, and its own measure.
pub struct Host<'a> {
    /// The program `git`.
    pub git: &'a str,
    /// The main checkout of the clone: each git command runs in it.
    pub main: &'a Path,
    /// The folders whose direct children the cleanup may change ([`allowed`]).
    pub roots: &'a [PathBuf],
    /// The root in which the repair run makes its worktrees: one of `roots`.
    pub repair_root: &'a Path,
    /// The folder of the processes (`/proc`).
    pub proc_dir: &'a Path,
    /// The free space of the disk, in KiB.
    pub free_kib: &'a dyn Fn() -> Result<u64, String>,
    /// The time against which [`QUIET`] counts.
    pub now: SystemTime,
    /// True if the cleanup must end now: a signal, or the end of its time.
    pub stop: &'a dyn Fn() -> bool,
    /// The holders and the waiters of each pool of `dc-lease` ([`lease_holders`]): the
    /// folder names of their checkouts. An error keeps each worktree with a lease handle.
    pub holders: &'a dyn Fn() -> Result<Vec<String>, String>,
}

/// Why a git command of the cleanup failed.
enum GitError {
    /// It did not end in its time: what it started can still run.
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

    /// The worktrees of the clone.
    pub fn worktrees(&self) -> Result<Vec<Worktree>, String> {
        let words = ["worktree", "list", "--porcelain", "-z"].map(OsStr::new);
        self.git_out(&words, GIT_LIMIT)
            .map(|out| parse_worktrees(&out))
            .map_err(|e| e.text().to_owned())
    }

    /// True if `commit` is in `base`. A failed command is false: the worktree stays.
    fn in_base(&self, commit: &str, base: &str) -> bool {
        let words = ["merge-base", "--is-ancestor", commit, base].map(OsStr::new);
        self.git_out(&words, GIT_LIMIT).is_ok()
    }

    /// The commit of the local branch `branch`, if it exists.
    fn branch_head(&self, branch: &str) -> Option<String> {
        let reference = format!("refs/heads/{branch}");
        let words = ["rev-parse", "--verify", "-q", &reference].map(OsStr::new);
        self.git_out(&words, GIT_LIMIT)
            .ok()
            .map(|out| String::from_utf8_lossy(&out).trim().to_owned())
            .filter(|head| !head.is_empty())
    }

    /// Why work can go on in `worktree` now, or `None`: it is locked, it holds a lease
    /// handle and `dc-lease status` names it, it changed in the last [`QUIET`], or a process works in it. It reads the
    /// processes again at each call.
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

    /// Why `worktree` stays, or `None` if a cleanup may change it now: [`allowed`] and not
    /// [`Host::why_busy`].
    fn why_kept(&self, worktree: &Worktree) -> Option<String> {
        allowed(&worktree.path, self.roots)
            .err()
            .or_else(|| self.why_busy(worktree))
    }
}

/// How a repair ended, which decides its branch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ended {
    /// The repair landed: its branch goes if it is in the base.
    Landed,
    /// The finding went to the owner: its branch stays, for the owner.
    Escalated,
}

/// The worktrees of one repair that ended: `<repair root>/<id>` on `repair/<id>`, and
/// `<repair root>/<id>-review` on `repair/<id>-review`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Made {
    pub id: String,
    pub ended: Ended,
    pub why: String,
}

impl Made {
    /// The made worktrees of a finding `id`, or `None` if `id` is no id of a finding:
    /// lowercase ASCII letters, digits, and `-`, at most 100, not at the start.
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

    /// Each branch and the one path of its worktree.
    fn worktrees(&self, repair_root: &Path) -> [(String, PathBuf); 2] {
        let review = format!("{}{REVIEW_SUFFIX}", self.id);
        [
            (
                format!("{REPAIR_PREFIX}{}", self.id),
                repair_root.join(&self.id),
            ),
            (format!("{REPAIR_PREFIX}{review}"), repair_root.join(review)),
        ]
    }
}

/// What a rung did: the removed (or, in a dry run, the named) paths, and the free space at
/// its end in KiB, if the measure gave it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Rung {
    pub removed: Vec<PathBuf>,
    pub free_kib: Option<u64>,
}

/// Removes the worktrees of each repair of `made` with `git cow remove --warm` from the main
/// checkout. A worktree stays if its path is not the one of its branch, if
/// [`Host::why_kept`] names a reason, or if `git cow remove` refuses it (uncommitted
/// changes). The branch of a landed repair goes with `git branch -d` if it is in
/// `origin/main`; each other branch stays. `say` gets one line for each worktree. A dry
/// run removes nothing.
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
        for (branch, path) in made.worktrees(host.repair_root) {
            if (host.stop)() {
                say("the cleanup stops: a signal, or the end of its time");
                return rung;
            }
            let Some(worktree) = worktrees
                .iter()
                .find(|w| w.branch.as_deref() == Some(branch.as_str()))
            else {
                continue;
            };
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
                .branch_head(&branch)
                .unwrap_or_else(|| "an unknown commit".into());
            if dry_run {
                say(&format!(
                    "would remove the worktree {shown} of {branch} at {head}: {}",
                    made.why
                ));
                rung.removed.push(worktree.path.clone());
                continue;
            }
            let words: [&OsStr; 4] = [
                OsStr::new("cow"),
                OsStr::new("remove"),
                OsStr::new("--warm"),
                worktree.path.as_os_str(),
            ];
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
            let fate = branch_fate(host, made.ended, &branch, &head);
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

/// What happens to the branch of a removed worktree: `git cow` deleted it if it was
/// merged; a landed repair loses it with `git branch -d` if it is in `origin/main`; each
/// other branch stays.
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

/// Removes the cargo output ([`cargo_output`]) in `target/` of each worktree whose branch
/// is in `base`, while the disk has less than `limit_kib` free. It measures after each
/// worktree, and stops at the limit. A dry run removes nothing and names each folder of
/// each worktree that may go, whatever the free space. `say` gets one line for each path and
/// for each worktree that stays, with its reason.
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
        // The path first: a worktree outside the roots costs no git command.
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
        rung.free_kib = (host.free_kib)().ok();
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

/// The entries of the build folder `target` that are cargo output, in the order of their
/// names: a profile folder (it holds `.fingerprint/` or the file `.cargo-lock`), a nested
/// target folder (it holds `CACHEDIR.TAG`, as `target/repair`), and a folder of a target
/// triple (it holds a profile folder). [`KEPT`] stays, and so does each other entry: a file, a
/// link, and each folder that is no cargo output (the captures and their approved baselines,
/// the logs, the program of a gate, and each name that nobody foresaw). An error if `target`
/// is a link or a file; none if it is missing.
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
    // Each layout of cargo writes `.cargo-lock` in a profile folder; the layout before
    // cargo 1.100 also has `.fingerprint/` (cargo 1.100: `build/<pkg>/<hash>/fingerprint`).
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

/// Removes each entry `names` of the folder `target`, through an open handle of `target`
/// (Linux: `/proc/self/fd/N/<name>`), so that a `target` that becomes a link after the
/// checks leads nowhere: the handle refuses a link (`O_NOFOLLOW`), and its real path must
/// be `target`. On another system the removal goes through the path: no cleanup runs
/// there, as no check of the processes is possible without `/proc`.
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

/// Removes `path`: a folder with its content, or a link itself. A path that is gone already
/// is no error.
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

/// The free space in KiB of the disk of `path`, from `df -Pk`.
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

/// The holders and the waiters of the output of `dc-lease status`: a line `  SLOT  HOLDER
/// held …`, or `  waiting: HOLDER (…`. An error if no line names a pool (`NAME:`).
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

/// The holders and the waiters of `dc-lease status` ([`parse_holders`]).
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

/// The main checkout of the clone of `dir`: the first entry of `git worktree list`.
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

/// The longest run of the cleanup at the start of a landing.
pub const LANDING_LIMIT: Duration = Duration::from_secs(600);

/// The check of a landing on `host`: one measure, and, under `limit_kib`, [`clean_targets`]
/// with the base `origin/main`. Above the limit, no line and no git command. Each line
/// starts with `host disk: `.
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

/// The check of `tools/land` at the start of a landing, after the turn: one `df` of the
/// checkout `dir`, and, under [`LIMIT_GIB`], [`landing_check`] on the worktrees of `roots`
/// (the first is the repair root). Only `main.rs` gives [`user_roots`]. It ends after
/// [`LANDING_LIMIT`] or at a signal. No error stops the landing.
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
        now: SystemTime::now(),
        stop: &stop,
        holders: &lease_holders,
    };
    landing_check(&host, LIMIT_GIB * KIB_IN_GIB)
}

#[cfg(test)]
#[path = "host_disk_tests.rs"]
mod tests;
