//! The private repository is not a git submodule: the host of the website clones this repository
//! with its submodules and has no access to it, and each worktree would need its own copy of 250
//! MB.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

pub const VARIABLE: &str = "READWYN_PRIVATE";

pub const COMMIT_FILE: &str = "tools/private-files.commit";

pub const REPOSITORY: &str = "https://github.com/marinastackllp/readwyn-private.git";

pub const FETCH: &str = "tools/private-files fetch";

pub const CLONE: &str = "readwyn-private";

const MARK: &str = "AGENTS.md";

pub fn commit(root: &Path) -> Result<String, String> {
    let path = root.join(COMMIT_FILE);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let commit = text.trim();
    if commit.len() == 40 && commit.bytes().all(|b| b.is_ascii_hexdigit()) {
        Ok(commit.to_ascii_lowercase())
    } else {
        Err(format!(
            "{}: not a commit hash of 40 digits",
            path.display()
        ))
    }
}

pub fn store() -> Result<PathBuf, String> {
    let set = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty());
    store_of(
        set("XDG_DATA_HOME"),
        set("HOME").or_else(|| set("USERPROFILE")),
    )
}

pub fn store_of(data_home: Option<OsString>, home: Option<OsString>) -> Result<PathBuf, String> {
    data_home
        .map(PathBuf::from)
        .or_else(|| home.map(|h| Path::new(&h).join(".local/share")))
        .map(|data| data.join("readwyn-private"))
        .ok_or_else(|| "no home folder (HOME is not set)".to_owned())
}

pub fn folder_of(root: &Path, named: Option<PathBuf>, store: &Path) -> Result<PathBuf, String> {
    match named {
        Some(named) => named_folder(named),
        None => stored_folder(root, store),
    }
}

fn named_folder(named: PathBuf) -> Result<PathBuf, String> {
    if named.join(MARK).is_file() {
        Ok(named)
    } else {
        Err(format!(
            "{VARIABLE} names {}, which does not hold the private files of Readwyn",
            named.display()
        ))
    }
}

fn stored_folder(root: &Path, store: &Path) -> Result<PathBuf, String> {
    let commit = commit(root)?;
    let folder = store.join(&commit);
    if folder.join(MARK).is_file() {
        Ok(folder)
    } else {
        Err(format!(
            "the private files of Readwyn are not on this machine ({} is missing): run \
             `{FETCH}`, which needs access to {REPOSITORY}",
            folder.display()
        ))
    }
}

/// With [`VARIABLE`], the run needs no tree: a test binary in a VM does not have the path of its
/// build.
pub fn folder() -> Result<PathBuf, String> {
    folder_in(crate::tree::root)
}

pub fn tool_folder() -> Result<PathBuf, String> {
    folder_in(|| Ok(crate::tree::tool_root()))
}

fn folder_in(root: impl FnOnce() -> Result<PathBuf, String>) -> Result<PathBuf, String> {
    match std::env::var_os(VARIABLE).filter(|v| !v.is_empty()) {
        Some(named) => named_folder(PathBuf::from(named)),
        None => stored_folder(&root()?, &store()?),
    }
}

pub fn file(relative: &str) -> Option<PathBuf> {
    match folder() {
        Ok(folder) => Some(present(&folder, relative).unwrap_or_else(|e| panic!("{e}"))),
        Err(reason) => {
            crate::skip(&format!("{reason}: the test does not run"));
            None
        }
    }
}

pub fn tool_file(relative: &str) -> PathBuf {
    tool_folder()
        .and_then(|folder| present(&folder, relative))
        .unwrap_or_else(|reason| {
            eprintln!("{reason}");
            std::process::exit(2)
        })
}

fn present(folder: &Path, relative: &str) -> Result<PathBuf, String> {
    let path = folder.join(relative);
    if path.exists() {
        Ok(path)
    } else {
        Err(format!(
            "{} is missing in the private files of Readwyn: {COMMIT_FILE} names a commit \
             without it",
            path.display()
        ))
    }
}

pub const WORK: &str = "/work/readwyn-private";

pub fn work_folder(root: &Path) -> Result<String, String> {
    Ok(format!("{WORK}/{}", commit(root)?))
}

pub fn work_present_script(folder: &str) -> String {
    format!("test -f {folder}/{MARK} || {{ mkdir -p {WORK}; exit 1; }}")
}

/// Some tests run as the user `nobody`, so every user must read the files.
pub fn work_done_script(folder: &str) -> String {
    format!("chmod -R a+rX {folder}.partial && rm -rf {folder} && mv -T {folder}.partial {folder}")
}

pub fn clone_folder(root: &Path) -> Result<PathBuf, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .output()
        .map_err(|e| format!("git: {e}"))?;
    if !out.status.success() {
        return Err(format!("{}: not a git checkout", root.display()));
    }
    let common = PathBuf::from(String::from_utf8_lossy(&out.stdout).trim());
    common
        .parent()
        .and_then(Path::parent)
        .map(|beside| beside.join(CLONE))
        .ok_or_else(|| format!("{}: no folder beside the checkout", common.display()))
}

fn is_clone(folder: &Path) -> bool {
    folder.join(".git").exists()
}

/// A tool calls this before it writes into the clone: a plain folder in its place stops each later
/// `git clone`.
pub fn need_clone(clone: &Path) -> Result<(), String> {
    if is_clone(clone) {
        return Ok(());
    }
    let clone = clone.display();
    Err(format!(
        "{clone} is not a clone of the private files of Readwyn: if that folder exists, move it \
         away, then run `git clone {REPOSITORY} {clone}`"
    ))
}

pub fn fetch(root: &Path) -> Result<PathBuf, String> {
    fetch_from(REPOSITORY, &clone_folder(root)?, &commit(root)?, &store()?)
}

pub fn fetch_from(
    repository: &str,
    clone: &Path,
    commit: &str,
    store: &Path,
) -> Result<PathBuf, String> {
    let folder = store.join(commit);
    if folder.join(MARK).is_file() {
        return Ok(folder);
    }
    let has_commit = || {
        git(clone)
            .args(["cat-file", "-e", &format!("{commit}^{{commit}}")])
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    };
    if !is_clone(clone) {
        let mut command = Command::new("git");
        command
            .args(["clone", "--quiet", repository])
            .arg(clone)
            .env("GIT_TERMINAL_PROMPT", "0");
        run(&mut command).map_err(|e| {
            format!("the clone of {repository} failed ({e}): the private files need access to it")
        })?;
    } else if !has_commit() {
        let mut command = git(clone);
        command.args(["fetch", "--quiet", "origin"]);
        run(&mut command).map_err(|e| format!("the fetch of {} failed ({e})", clone.display()))?;
    }
    if !has_commit() {
        return Err(format!(
            "{} has no commit {commit}: {COMMIT_FILE} names a commit that is not in {repository}",
            clone.display()
        ));
    }
    std::fs::create_dir_all(store).map_err(|e| format!("{}: {e}", store.display()))?;
    let partial = store.join(format!("{commit}.partial-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&partial);
    std::fs::create_dir(&partial).map_err(|e| format!("{}: {e}", partial.display()))?;
    let written =
        archive(clone, commit, &partial).and_then(|()| match std::fs::rename(&partial, &folder) {
            Err(_) if folder.join(MARK).is_file() => Ok(()),
            done => done.map_err(|e| format!("{}: {e}", folder.display())),
        });
    let _ = std::fs::remove_dir_all(&partial);
    written.map(|()| folder)
}

fn archive(clone: &Path, commit: &str, to: &Path) -> Result<(), String> {
    let mut git = git(clone)
        .args(["archive", "--format=tar", commit])
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("git archive: {e}"))?;
    let files = git.stdout.take().ok_or("git archive: no output")?;
    let tar = Command::new("tar")
        .arg("-xf")
        .arg("-")
        .arg("-C")
        .arg(to)
        .stdin(Stdio::from(files))
        .status()
        .map_err(|e| format!("tar: {e}"));
    let git = git.wait().map_err(|e| format!("git archive: {e}"))?;
    if !git.success() {
        return Err(format!("git archive of {commit}: {git}"));
    }
    match tar? {
        status if status.success() => Ok(()),
        status => Err(format!("tar: {status}")),
    }
}

fn git(clone: &Path) -> Command {
    let mut command = Command::new("git");
    command.arg("-C").arg(clone).env("GIT_TERMINAL_PROMPT", "0");
    command
}

fn run(command: &mut Command) -> Result<(), String> {
    match command.status() {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(status.to_string()),
        Err(e) => Err(e.to_string()),
    }
}

#[cfg(test)]
#[path = "private_tests.rs"]
mod tests;
