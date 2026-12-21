//! The private files of Readwyn (`docs/build-and-test.md`, "The private files"): the test
//! books, the files of other people for the tests, and the notes of the e-readers. They are
//! not in this repository. They are in the private repository [`REPOSITORY`], and a file
//! there has the path that it would have in this tree, for example
//! `corpus/comics/no-pages.cbz`.
//!
//! - The file [`COMMIT_FILE`] of the tree names the commit of the private repository that
//!   the tree needs.
//! - [`fetch`] (the command [`FETCH`]) writes the files of that commit to the folder
//!   `<store>/<commit>/` of the machine ([`store`]). Each checkout of the machine reads the
//!   same folder, and a folder of a commit never changes.
//! - [`folder`] gives that folder, or the folder that the variable [`VARIABLE`] names: the
//!   wrappers set it in a work container and in a VM.
//! - A test asks for a file with [`file`], a tool with [`tool_file`]. Without the private
//!   files the test skips ([`crate::skip`]), so a clone without the private repository runs
//!   the other tests, and a run with `RYN_REQUIRE_ALL` (the gate) fails with the cause.
//! - A tool that writes a private file writes to the clone ([`clone_folder`]). The change
//!   reaches a tree with a new commit of the private repository in [`COMMIT_FILE`].
//!
//! The private repository is not a git submodule: the host of the website clones this
//! repository with its submodules and has no access to the private repository, and each
//! worktree would need its own copy of 250 MB.
//!
//! The machines of the project, where no test is skipped:
//!
//! - A Linux work container: `tools/readwyn-linux box sync` sends the files of the commit
//!   to [`work_folder`], if the container does not hold them, and `box cargo` gives each
//!   command that folder in [`VARIABLE`] (`tools/linux-driver/src/main.rs`). If this machine
//!   cannot fetch the private files, the sync fails with the cause.
//! - The Windows VM: `tools/readwyn-windows test` brings the files to the same folder of
//!   the work container and of `C:` of the VM, and sets [`VARIABLE`]
//!   (`tools/windows-driver/src/private.rs`).
//! - The macOS VM: the tests of `tools/repair` send the files to the store of the user of
//!   the VM (`tools/repair-tool/src/macos.rs`). The macOS check of `tools/land` runs clippy
//!   only and reads no private file.
//! - The tart VMs of the Mac: `tools/readwyn-linux test` sends the files to the store of
//!   the user of the guest and sets [`VARIABLE`]. `tools/readwyn-vm` reads them on the host.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The variable that names the folder of the private files. It wins over the store.
pub const VARIABLE: &str = "READWYN_PRIVATE";

/// The file of the tree with the commit of the private repository that the tree needs.
pub const COMMIT_FILE: &str = "tools/private-files.commit";

/// The private repository.
pub const REPOSITORY: &str = "https://github.com/marinastackllp/readwyn-private.git";

/// The command that brings the private files to this machine.
pub const FETCH: &str = "tools/private-files fetch";

/// The folder of the clone of the private repository, beside the main checkout.
pub const CLONE: &str = "readwyn-private";

/// A file of the root of the private repository. A folder with it holds the private files.
const MARK: &str = "AGENTS.md";

/// The commit of the private repository that the tree `root` needs: the 40 hexadecimal
/// digits of [`COMMIT_FILE`].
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

/// The folder of this machine that holds one folder for each fetched commit:
/// `$XDG_DATA_HOME/readwyn-private`, or `~/.local/share/readwyn-private` (on each system).
pub fn store() -> Result<PathBuf, String> {
    let set = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty());
    store_of(
        set("XDG_DATA_HOME"),
        set("HOME").or_else(|| set("USERPROFILE")),
    )
}

/// [`store`] for the values of `XDG_DATA_HOME` and of the home folder.
pub fn store_of(data_home: Option<OsString>, home: Option<OsString>) -> Result<PathBuf, String> {
    data_home
        .map(PathBuf::from)
        .or_else(|| home.map(|h| Path::new(&h).join(".local/share")))
        .map(|data| data.join("readwyn-private"))
        .ok_or_else(|| "no home folder (HOME is not set)".to_owned())
}

/// The folder of the private files for the tree `root`: the folder that `named` (the value
/// of [`VARIABLE`]) gives, or else the folder of the commit of the tree in `store`. The
/// error gives the cause and the remedy.
pub fn folder_of(root: &Path, named: Option<PathBuf>, store: &Path) -> Result<PathBuf, String> {
    match named {
        Some(named) => named_folder(named),
        None => stored_folder(root, store),
    }
}

/// The folder `named` of [`VARIABLE`], if it holds the private files. A wrong value is a
/// fault of the run: the store does not hide it.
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

/// The folder of the commit of the tree `root` in `store`, if a fetch wrote it.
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

/// The folder of the private files for the tree of the run ([`crate::tree::root`]), or the
/// cause of its absence. With [`VARIABLE`], the run needs no tree: a test binary that runs
/// in a VM without the path of its build finds the files.
pub fn folder() -> Result<PathBuf, String> {
    match std::env::var_os(VARIABLE).filter(|v| !v.is_empty()) {
        Some(named) => named_folder(PathBuf::from(named)),
        None => stored_folder(&crate::tree::root()?, &store()?),
    }
}

/// The private file `relative` for a test, for example `corpus/comics/no-pages.cbz`, or
/// `None` after a skip ([`crate::skip`]) if the private files are absent. The caller returns.
/// `relative` can name a folder.
///
/// Panics if the private files are present and `relative` is not among them: the commit of
/// [`COMMIT_FILE`] is then the wrong commit.
pub fn file(relative: &str) -> Option<PathBuf> {
    match folder() {
        Ok(folder) => Some(present(&folder, relative).unwrap_or_else(|e| panic!("{e}"))),
        Err(reason) => {
            crate::skip(&format!("{reason}: the test does not run"));
            None
        }
    }
}

/// [`file`] for a tool of `tools/`. Without the file, the tool exits with the cause.
pub fn tool_file(relative: &str) -> PathBuf {
    folder()
        .and_then(|folder| present(&folder, relative))
        .unwrap_or_else(|reason| {
            eprintln!("{reason}");
            std::process::exit(2)
        })
}

/// The path of `relative` in `folder`, if it exists.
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

/// The private files in a Linux work container: one folder for each commit of the private
/// repository, beside the tree (`/work/readwyn`). A work container keeps the folders, so
/// each checkout sends the files of a commit once. The Windows VM has the same path on `C:`.
pub const WORK: &str = "/work/readwyn-private";

/// The folder of the private files of the tree `root` in a work container: the folder of
/// the commit of [`COMMIT_FILE`] in [`WORK`].
pub fn work_folder(root: &Path) -> Result<String, String> {
    Ok(format!("{WORK}/{}", commit(root)?))
}

/// The bash script that passes if a work container holds the private files of `folder`. If
/// it does not, the script makes [`WORK`] for the copy and fails.
pub fn work_present_script(folder: &str) -> String {
    format!("test -f {folder}/{MARK} || {{ mkdir -p {WORK}; exit 1; }}")
}

/// The bash script after the copy of the private files to `folder.partial`: every user can
/// read them (some tests run as the user `nobody`), and the folder gets its name only when
/// it is whole.
pub fn work_done_script(folder: &str) -> String {
    format!("chmod -R a+rX {folder}.partial && rm -rf {folder} && mv -T {folder}.partial {folder}")
}

/// The clone of the private repository for the tree `root`: the folder [`CLONE`] beside the
/// main checkout, which is the checkout that holds the common git folder of `root`.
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

/// Brings the private files that the tree `root` needs to this machine, and gives their
/// folder: the work of the command [`FETCH`]. If the folder of the commit exists, nothing
/// runs. Else the clone of [`clone_folder`] is made or fetched, and the files of the commit
/// go to the store.
pub fn fetch(root: &Path) -> Result<PathBuf, String> {
    fetch_from(REPOSITORY, &clone_folder(root)?, &commit(root)?, &store()?)
}

/// [`fetch`] for the repository at `repository`, the clone `clone`, and the store `store`.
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
    if !clone.join(".git").exists() {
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
    // The files go to a folder of this process first: a folder of a commit is whole or
    // absent, also when two fetches run at one time.
    std::fs::create_dir_all(store).map_err(|e| format!("{}: {e}", store.display()))?;
    let partial = store.join(format!("{commit}.partial-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&partial);
    std::fs::create_dir(&partial).map_err(|e| format!("{}: {e}", partial.display()))?;
    let written = archive(clone, commit, &partial).and_then(|()| {
        match std::fs::rename(&partial, &folder) {
            // Another fetch was first: its folder is the same.
            Err(_) if folder.join(MARK).is_file() => Ok(()),
            done => done.map_err(|e| format!("{}: {e}", folder.display())),
        }
    });
    let _ = std::fs::remove_dir_all(&partial);
    written.map(|()| folder)
}

/// Writes the files of `commit` of `clone` into `to`, with `git archive` and `tar`.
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

/// Runs `command`; an end other than 0 is an error with the status.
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
