//! The tree of a landing: a detached `git worktree` of the clone at
//! `<git common folder>/land/landing`. The merge and every check run there, at the commit
//! that the landing pushes, so an edit in a checkout of a person cannot reach a check.
//!
//! The path is fixed for each clone, so the tree is also a fixed holder of the leases
//! (`dc-lease` names a holder by its checkout), and the work container that it held last
//! keeps a warm build for it. Only a landing that holds the turn uses the tree.

use std::fs::File;
use std::path::PathBuf;

use crate::git::Git;

/// The tree of the landings of a clone, locked for this process.
pub struct Tree {
    pub git: Git,
    _lock: File,
}

/// The folder of the files of `tools/land` in the clone of `git`:
/// `<git common folder>/land`.
pub fn folder(git: &Git) -> Result<PathBuf, String> {
    Ok(git.folder("--git-common-dir")?.join("land"))
}

impl Tree {
    /// The tree of the clone of `git`, made if it is missing, at the commit `at`.
    pub fn open(git: &Git, at: &str) -> Result<Tree, String> {
        let land = folder(git)?;
        std::fs::create_dir_all(&land).map_err(|e| format!("{}: {e}", land.display()))?;
        let lock_path = land.join("landing.lock");
        let lock = File::create(&lock_path).map_err(|e| format!("{}: {e}", lock_path.display()))?;
        if lock.try_lock().is_err() {
            println!(
                "waiting for the tree of the landings ({})",
                lock_path.display()
            );
            lock.lock()
                .map_err(|e| format!("{}: {e}", lock_path.display()))?;
        }
        let path = land.join("landing");
        let tree = Git::at(&path);
        let ours = path.is_dir()
            && tree
                .folder("--git-common-dir")
                .is_ok_and(|c| same(&c, &git.folder("--git-common-dir").unwrap_or_default()));
        if !ours {
            if path.exists() {
                return Err(format!(
                    "{} is no worktree of this clone: remove it, and run tools/land again",
                    path.display()
                ));
            }
            let text = path.to_string_lossy().into_owned();
            git.run(&["worktree", "add", "-q", "--detach", &text, at])?;
        }
        let tree = Tree {
            git: tree,
            _lock: lock,
        };
        tree.reset(at)?;
        Ok(tree)
    }

    /// Puts the tree at the commit `at`, without a change, an untracked file, or an ignored
    /// file. Only the build folder `target/` stays, so the build stays warm.
    pub fn reset(&self, at: &str) -> Result<(), String> {
        let _ = self.git.output(&["merge", "--abort"]);
        self.git.run(&["checkout", "-q", "-f", "--detach", at])?;
        self.git
            .run(&["clean", "-q", "-f", "-f", "-d", "-x", "-e", "/target/"])?;
        Ok(())
    }

    /// The commit of the tree.
    pub fn head(&self) -> Result<String, String> {
        self.git.run(&["rev-parse", "HEAD"])
    }

    /// The paths that changed in the tree, or that are untracked (ignored files do not
    /// count).
    pub fn changes(&self) -> Result<Vec<String>, String> {
        Ok(self
            .git
            .nul_lines(&[
                "status",
                "--porcelain",
                "-z",
                "--no-renames",
                "--untracked-files=all",
            ])?
            .into_iter()
            .filter_map(|entry| entry.get(3..).map(str::to_owned))
            .collect())
    }
}

fn same(a: &std::path::Path, b: &std::path::Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}
