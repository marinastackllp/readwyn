//! The path is fixed for each clone: `dc-lease` names a holder by its checkout, so the work
//! container that the tree held last keeps a warm build for it.

use std::fs::File;
use std::path::PathBuf;

use crate::git::Git;

pub struct Tree {
    pub git: Git,
    _lock: File,
}

pub fn folder(git: &Git) -> Result<PathBuf, String> {
    Ok(git.folder("--git-common-dir")?.join("land"))
}

impl Tree {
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
            // Without `-f`, git refuses the path if a person deleted the folder: it keeps the
            // registration of the worktree.
            git.run(&["worktree", "add", "-f", "-q", "--detach", &text, at])?;
        }
        let tree = Tree {
            git: tree,
            _lock: lock,
        };
        tree.reset(at)?;
        Ok(tree)
    }

    pub fn reset(&self, at: &str) -> Result<(), String> {
        let _ = self.git.output(&["merge", "--abort"]);
        self.git.run(&["checkout", "-q", "-f", "--detach", at])?;
        self.git
            .run(&["clean", "-q", "-f", "-f", "-d", "-x", "-e", "/target/"])?;
        Ok(())
    }

    pub fn head(&self) -> Result<String, String> {
        self.git.run(&["rev-parse", "HEAD"])
    }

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
