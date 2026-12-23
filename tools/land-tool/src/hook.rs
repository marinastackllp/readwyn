//! The `pre-push` hook that refuses a push to `main` that `tools/land` did not start, and a
//! push of a branch with the history of another repository. It lives in the common git folder of the clone, so it holds in every worktree, also in a
//! worktree of a branch older than this tool. Each landing installs it if it is missing or
//! old, and `tools/land check` reports its state.

use std::io::ErrorKind;
use std::path::PathBuf;

use crate::git::Git;

/// The text of the hook. It is a shell script, because a worktree of an older branch has no
/// `tools/land` to start.
pub const HOOK: &str = include_str!("pre-push");

/// The line that marks the hook of `tools/land`: `install` replaces only such a hook.
pub const MARK: &str = "# The pre-push hook of tools/land";

/// The state of the hook of a clone.
#[derive(Debug, PartialEq, Eq)]
pub enum State {
    Current,
    Missing,
    /// A hook of `tools/land` of another version.
    Old,
    /// A hook that `tools/land` did not write.
    Foreign,
}

/// The path of the hook of the clone of `git`. Fails if `core.hooksPath` is set: git then
/// does not read the hooks of the git folder.
pub fn path(git: &Git) -> Result<PathBuf, String> {
    if let Ok(path) = git.run(&["config", "--get", "core.hooksPath"])
        && !path.is_empty()
    {
        return Err(format!(
            "core.hooksPath is {path}: git does not read the hooks of the git folder, so the \
             pre-push hook of tools/land cannot hold. Run `git config --unset core.hooksPath`, \
             then run tools/land again."
        ));
    }
    Ok(git
        .folder("--git-common-dir")?
        .join("hooks")
        .join("pre-push"))
}

/// The state of the hook of the clone of `git`.
pub fn state(git: &Git) -> Result<State, String> {
    let path = path(git)?;
    Ok(match std::fs::read_to_string(&path) {
        Ok(text) if text == HOOK => State::Current,
        Ok(text) if text.contains(MARK) => State::Old,
        Ok(_) => State::Foreign,
        Err(e) if e.kind() == ErrorKind::NotFound => State::Missing,
        Err(e) if e.kind() == ErrorKind::InvalidData => State::Foreign,
        Err(e) => return Err(format!("{}: {e}", path.display())),
    })
}

/// Installs the current hook in the clone of `git` if it is missing or old, and returns
/// the path and true if it wrote it. Refuses a hook of another origin.
pub fn ensure(git: &Git) -> Result<(PathBuf, bool), String> {
    let path = path(git)?;
    match state(git)? {
        State::Current => return Ok((path, false)),
        State::Foreign => {
            return Err(format!(
                "{} is another pre-push hook: tools/land does not replace it. Join the two \
                 hooks by hand.",
                path.display()
            ));
        }
        State::Missing | State::Old => {}
    }
    let hooks = path.parent().ok_or("the hook has no folder")?;
    std::fs::create_dir_all(hooks).map_err(|e| format!("{}: {e}", hooks.display()))?;
    let new = path.with_extension("new");
    std::fs::write(&new, HOOK).map_err(|e| format!("{}: {e}", new.display()))?;
    let mut permissions = std::fs::metadata(&new)
        .map_err(|e| format!("{}: {e}", new.display()))?
        .permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut permissions, 0o755);
    std::fs::set_permissions(&new, permissions).map_err(|e| format!("{}: {e}", new.display()))?;
    std::fs::rename(&new, &path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok((path, true))
}

/// `tools/land install`: installs the hook for every worktree of the clone of the current
/// folder, and returns its path.
pub fn install() -> Result<PathBuf, String> {
    ensure(&Git::here()?).map(|(path, _)| path)
}
