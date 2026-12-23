use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

pub struct Git {
    pub dir: PathBuf,
}

impl Git {
    pub fn here() -> Result<Git, String> {
        let dir = std::env::current_dir().map_err(|e| format!("the current folder: {e}"))?;
        let top = Git { dir }.run(&["rev-parse", "--show-toplevel"])?;
        Ok(Git {
            dir: PathBuf::from(top),
        })
    }

    pub fn at(dir: &std::path::Path) -> Git {
        Git {
            dir: dir.to_path_buf(),
        }
    }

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

    pub fn patch_id(&self, diff: &[u8]) -> Result<String, String> {
        self.id_of(&["patch-id", "--stable"], diff)
    }

    pub fn hash(&self, text: &[u8]) -> Result<String, String> {
        self.id_of(&["hash-object", "--stdin"], text)
    }

    fn id_of(&self, args: &[&str], text: &[u8]) -> Result<String, String> {
        let name = args.join(" ");
        let mut child = self
            .command(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| format!("git {name}: {e}"))?;
        if let Some(mut input) = child.stdin.take() {
            input
                .write_all(text)
                .map_err(|e| format!("git {name}: {e}"))?;
        }
        let out = child
            .wait_with_output()
            .map_err(|e| format!("git {name}: {e}"))?;
        String::from_utf8_lossy(&out.stdout)
            .split_whitespace()
            .next()
            .map(|id| id.chars().take(12).collect())
            .ok_or_else(|| format!("git {name} gave no id"))
    }

    pub fn ok(&self, args: &[&str]) -> bool {
        self.output(args).is_ok_and(|o| o.status.success())
    }

    pub fn folder(&self, which: &str) -> Result<PathBuf, String> {
        let path = PathBuf::from(self.run(&["rev-parse", which])?);
        Ok(if path.is_absolute() {
            path
        } else {
            self.dir.join(path)
        })
    }

    pub fn lines(&self, args: &[&str]) -> Result<Vec<String>, String> {
        Ok(self
            .run(args)?
            .lines()
            .filter(|l| !l.is_empty())
            .map(str::to_owned)
            .collect())
    }

    pub fn remote_head(&self, remote: &str, branch: &str) -> Result<Option<String>, String> {
        let line = self.run(&["ls-remote", remote, &format!("refs/heads/{branch}")])?;
        Ok(line.split_whitespace().next().map(str::to_owned))
    }
}
