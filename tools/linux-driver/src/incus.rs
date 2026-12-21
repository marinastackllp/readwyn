//! The calls of the `incus` client for Linux instances: the shared client of `ryn-incus`
//! (`tools/incus`, the remote, the state, the address) and the bash scripts of this driver.

use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub use ryn_incus::Result;

/// The client of `ryn-incus` with the calls of the Linux instances.
pub struct Incus(ryn_incus::Incus);

impl std::ops::Deref for Incus {
    type Target = ryn_incus::Incus;

    fn deref(&self) -> &ryn_incus::Incus {
        &self.0
    }
}

impl Incus {
    /// The client for the remote `remote`.
    pub fn named(remote: &str) -> Self {
        Self(ryn_incus::Incus::named(remote))
    }

    /// The client for the remote of `READWYN_INCUS_REMOTE`, else for the default remote.
    pub fn new() -> Result<Self> {
        ryn_incus::Incus::new().map(Self)
    }

    /// The command `incus exec REMOTE:INSTANCE -T [USER] -- bash -lc SCRIPT`. With a user,
    /// the shell runs as that user, with its home and its runtime folder.
    pub fn bash(&self, instance: &str, user: Option<&crate::User>, script: &str) -> Command {
        let mut c = Command::new("incus");
        c.args(exec_prefix(&self.name(instance), user));
        c.args(["bash", "-lc", script]);
        c
    }

    /// Runs a script with bash in the instance, with the output on this terminal.
    /// Returns its exit status.
    pub fn sh(&self, instance: &str, user: Option<&crate::User>, script: &str) -> Result<i32> {
        let status = self
            .bash(instance, user, script)
            .stdin(Stdio::null())
            .status()
            .map_err(|e| format!("incus exec: {e}"))?;
        Ok(status.code().unwrap_or(-1))
    }

    /// Runs a script with bash in the instance, and fails on a status other than 0.
    pub fn sh_ok(&self, instance: &str, user: Option<&crate::User>, script: &str) -> Result<()> {
        match self.sh(instance, user, script)? {
            0 => Ok(()),
            code => Err(format!("a script in {instance} ended with {code}")),
        }
    }

    /// The standard output of a script in the instance. Its errors go to this terminal.
    pub fn sh_output(
        &self,
        instance: &str,
        user: Option<&crate::User>,
        script: &str,
    ) -> Result<String> {
        let out = self
            .bash(instance, user, script)
            .stdin(Stdio::null())
            .stderr(Stdio::inherit())
            .output()
            .map_err(|e| format!("incus exec: {e}"))?;
        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).replace('\r', ""))
        } else {
            Err(format!("a script in {instance} ended with {}", out.status))
        }
    }

    /// `sh_output`, tried again up to four times when the API of the server dropped the
    /// connection (`dropped`). With `started_too`, a drop after the script started counts
    /// too; without it, only a connection that never opened is tried again, so that a script
    /// with an effect (a key press) never runs twice.
    pub fn sh_output_retry(
        &self,
        instance: &str,
        user: Option<&crate::User>,
        script: &str,
        started_too: bool,
    ) -> Result<String> {
        let mut last = String::new();
        for attempt in 0..5 {
            if attempt > 0 {
                std::thread::sleep(Duration::from_secs(3 * attempt));
            }
            let out = self
                .bash(instance, user, script)
                .stdin(Stdio::null())
                .output()
                .map_err(|e| format!("incus exec: {e}"))?;
            let err = String::from_utf8_lossy(&out.stderr).into_owned();
            if out.status.success() {
                eprint!("{err}");
                return Ok(String::from_utf8_lossy(&out.stdout).replace('\r', ""));
            }
            match dropped(&err) {
                Some(Lost::NotOpened) => {}
                Some(Lost::Started) if started_too => {}
                _ => {
                    eprint!("{err}");
                    return Err(format!("a script in {instance} ended with {}", out.status));
                }
            }
            last = err;
        }
        eprint!("{last}");
        Err(format!("the server dropped each connection to {instance}"))
    }

    /// True if a script in the instance ends with status 0. Its output goes nowhere.
    pub fn sh_test(&self, instance: &str, user: Option<&crate::User>, script: &str) -> bool {
        self.bash(instance, user, script)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    }

    /// Starts the instance if it is not running, and waits until its agent answers.
    pub fn up(&self, instance: &str, limit: Duration) -> Result<()> {
        match self.state(instance).as_deref() {
            None => return Err(format!("{instance} does not exist; run setup")),
            Some("Running") => {}
            Some(_) => self.run(&["start", &self.name(instance)])?,
        }
        self.wait_agent(instance, limit)
    }

    /// Waits until the agent of the instance answers.
    pub fn wait_agent(&self, instance: &str, limit: Duration) -> Result<()> {
        let start = Instant::now();
        while !self.sh_test(instance, None, "true") {
            if start.elapsed() > limit {
                return Err(format!(
                    "the agent of {instance} did not answer in {} s",
                    limit.as_secs()
                ));
            }
            std::thread::sleep(Duration::from_secs(5));
        }
        Ok(())
    }
}

/// How the API of the server lost the connection of an `incus exec`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lost {
    /// The connection never opened: the script did not run.
    NotOpened,
    /// The connection broke after the start: the script may have run.
    Started,
}

/// The kind of lost connection that the standard error of `incus` shows, or `None` for an
/// error of the script itself.
pub fn dropped(stderr: &str) -> Option<Lost> {
    if stderr.contains("Unable to connect to") {
        return Some(Lost::NotOpened);
    }
    let started = [
        ": EOF",
        "Error: unexpected EOF",
        "connection reset by peer",
        "Operation not found",
        "use of closed network connection",
        "broken pipe",
        "i/o timeout",
        "operation timed out",
    ];
    started
        .iter()
        .any(|s| stderr.contains(s))
        .then_some(Lost::Started)
}

/// The words of `incus exec` before the command: no terminal (`-T`), and for a user its
/// IDs, its home, and its runtime folder (for `systemctl --user`).
pub fn exec_prefix(name: &str, user: Option<&crate::User>) -> Vec<String> {
    let mut words: Vec<String> = vec!["exec".into(), name.into(), "-T".into()];
    if let Some(user) = user {
        let id = user.id.to_string();
        words.extend([
            "--user".into(),
            id.clone(),
            "--group".into(),
            id.clone(),
            "--cwd".into(),
            user.home(),
            "--env".into(),
            format!("HOME={}", user.home()),
            "--env".into(),
            format!("USER={}", user.name),
            "--env".into(),
            format!("XDG_RUNTIME_DIR=/run/user/{id}"),
        ]);
    }
    words.push("--".into());
    words
}

#[cfg(test)]
#[path = "incus_tests.rs"]
mod tests;
