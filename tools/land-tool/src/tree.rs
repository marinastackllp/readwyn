//! The path is fixed for each clone: `dc-lease` names a holder by its checkout, so the work
//! container that the tree held last keeps a warm build for it.

use std::fs::File;
use std::path::PathBuf;

use crate::git::Git;

/// Without `-f`, git refuses a path whose folder a person deleted: it keeps the registration.
pub const ADD: [&str; 5] = ["worktree", "add", "-f", "-q", "--detach"];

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
        crate::signals::lock(&lock, &lock_path, "the tree of the landings")?;
        Ok(Tree {
            git: worktree(git, "landing", at)?,
            _lock: lock,
        })
    }

    /// The release build of the journey gets a work container of its own: in the container of the
    /// landing, the build of the tests took 40 % longer beside it. The lock of `self` covers it.
    pub fn of_the_journey(&self, git: &Git, at: &str) -> Result<Git, String> {
        worktree(git, "journey", at)
    }

    pub fn reset(&self, at: &str) -> Result<(), String> {
        reset(&self.git, at)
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

fn worktree(git: &Git, name: &str, at: &str) -> Result<Git, String> {
    let path = folder(git)?.join(name);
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
        git.run(&[&ADD[..], &[&text, at]].concat())?;
    }
    reset(&tree, at)?;
    Ok(tree)
}

fn reset(tree: &Git, at: &str) -> Result<(), String> {
    let _ = tree.output(&["merge", "--abort"]);
    tree.run(&["checkout", "-q", "-f", "--detach", at])?;
    tree.run(&["clean", "-q", "-f", "-f", "-d", "-x", "-e", "/target/"])?;
    Ok(())
}

fn same(a: &std::path::Path, b: &std::path::Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}
