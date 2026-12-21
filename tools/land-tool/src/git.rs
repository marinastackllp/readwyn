//! The calls of `git` in one checkout.

use std::path::PathBuf;
use std::process::{Command, Output};

/// A checkout: the folder that `git` runs in.
pub struct Git {
    pub dir: PathBuf,
}

impl Git {
    /// The checkout of the current folder, at its top.
    pub fn here() -> Result<Git, String> {
        let dir = std::env::current_dir().map_err(|e| format!("the current folder: {e}"))?;
        let top = Git { dir }.run(&["rev-parse", "--show-toplevel"])?;
        Ok(Git {
            dir: PathBuf::from(top),
        })
    }

    /// The checkout at `dir`.
    pub fn at(dir: &std::path::Path) -> Git {
        Git {
            dir: dir.to_path_buf(),
        }
    }

    /// The paths of `git ARGS` that prints them separated by NUL (`-z`): a path with a
    /// character that git would quote stays as it is.
    pub fn nul_lines(&self, args: &[&str]) -> Result<Vec<String>, String> {
        let out = self.output(args)?;
        if !out.status.success() {
            return Err(format!(
                "git {} failed: {}",
                args.join(" "),
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        Ok(out
            .stdout
            .split(|b| *b == 0)
            .filter(|p| !p.is_empty())
            .map(|p| String::from_utf8_lossy(p).into_owned())
            .collect())
    }

    pub fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new("git");
        command.args(args).current_dir(&self.dir);
        command
    }

    pub fn output(&self, args: &[&str]) -> Result<Output, String> {
        self.command(args)
            .output()
            .map_err(|e| format!("git {}: {e}", args.join(" ")))
    }

    /// The standard output of `git ARGS` without the white space at its ends, or the error
    /// of git.
    pub fn run(&self, args: &[&str]) -> Result<String, String> {
        let out = self.output(args)?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
        } else {
            Err(format!(
                "git {} failed: {}",
                args.join(" "),
                String::from_utf8_lossy(&out.stderr).trim()
            ))
        }
    }

    /// True if `git ARGS` exits with 0.
    pub fn ok(&self, args: &[&str]) -> bool {
        self.output(args).is_ok_and(|o| o.status.success())
    }

    /// A folder of git (`--git-dir` or `--git-common-dir`) as an absolute path.
    pub fn folder(&self, which: &str) -> Result<PathBuf, String> {
        let path = PathBuf::from(self.run(&["rev-parse", which])?);
        Ok(if path.is_absolute() {
            path
        } else {
            self.dir.join(path)
        })
    }

    /// The lines of `git ARGS`.
    pub fn lines(&self, args: &[&str]) -> Result<Vec<String>, String> {
        Ok(self
            .run(args)?
            .lines()
            .filter(|l| !l.is_empty())
            .map(str::to_owned)
            .collect())
    }

    /// The commit of `refs/heads/BRANCH` of REMOTE, as the remote has it now, or `None` if
    /// the remote has no such branch.
    pub fn remote_head(&self, remote: &str, branch: &str) -> Result<Option<String>, String> {
        let line = self.run(&["ls-remote", remote, &format!("refs/heads/{branch}")])?;
        Ok(line.split_whitespace().next().map(str::to_owned))
    }
}
