//! A command of a detector: it runs with a time limit in the tree of the daily check, and
//! its output goes to a log of the state folder.
//!
//! The command runs under `timeout -k 30 SECONDS`: at the limit, `timeout` ends the whole
//! process group of the command (`cargo`, `dc-lease run`, and their children), not only
//! its first process. `ryn_api::child::run` gets a deadline 60 s later, in case `timeout`
//! itself hangs.
//!
//! On a signal (`ryn_land::signals`), [`stop_children`] ends the process group of each
//! running command, and no command starts after it.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

/// The exit status of `timeout` when the command passed its limit.
const TIMED_OUT: i32 = 124;

/// How a command of a detector ended.
#[derive(Debug, Clone)]
pub struct Ended {
    /// The standard output and the standard error, in their order.
    pub text: String,
    /// The exit status, or `None` if the command did not start or did not end.
    pub status: Option<i32>,
    pub timed_out: bool,
    /// Why the command did not start or did not end.
    pub error: Option<String>,
    pub seconds: u64,
    pub log: PathBuf,
}

impl Ended {
    /// A command that did not start, because of `why`. It writes no log.
    pub fn not_started(log: PathBuf, why: &str) -> Ended {
        Ended {
            text: String::new(),
            status: None,
            timed_out: false,
            error: Some(why.to_owned()),
            seconds: 0,
            log,
        }
    }

    pub fn passed(&self) -> bool {
        self.status == Some(0)
    }

    /// True if the command ran to its end: it started, and it did not pass its limit.
    pub fn completed(&self) -> bool {
        self.status.is_some() && !self.timed_out
    }

    /// Why the command did not run to its end.
    pub fn why_not_run(&self, limit: Duration) -> String {
        if self.timed_out {
            format!("it passed its time limit of {} min", limit.as_secs() / 60)
        } else {
            self.error
                .clone()
                .unwrap_or_else(|| format!("exit status {:?}", self.status))
        }
    }
}

/// Runs `words` in `dir` with the limit `limit`, and writes its output to
/// `<logs>/<label>.log`.
pub fn run(dir: &Path, logs: &Path, label: &str, words: &[&str], limit: Duration) -> Ended {
    let mut command = Command::new("timeout");
    command
        .args([
            "-k",
            "30",
            &limit.as_secs().to_string(),
            "sh",
            "-c",
            "exec \"$@\" 2>&1",
            "sh",
        ])
        .args(words)
        .current_dir(dir);
    run_command(&mut command, logs, label, limit)
}

/// Runs `script` with `sh -c script sh ARGS...`, as [`run`] does.
pub fn script(
    dir: &Path,
    logs: &Path,
    label: &str,
    script: &str,
    args: &[&str],
    limit: Duration,
) -> Ended {
    let mut command = Command::new("timeout");
    command
        .args(["-k", "30", &limit.as_secs().to_string(), "sh", "-c"])
        .arg(format!("( {script} ) 2>&1"))
        .arg("sh")
        .args(args)
        .current_dir(dir);
    run_command(&mut command, logs, label, limit)
}

fn run_command(command: &mut Command, logs: &Path, label: &str, limit: Duration) -> Ended {
    let start = Instant::now();
    let log = logs.join(format!("{label}.log"));
    if ryn_land::signals::signalled() {
        return Ended::not_started(log, "a signal stopped the run before this command");
    }
    let result = ryn_api::child::run(command, None, limit + Duration::from_secs(60));
    let seconds = start.elapsed().as_secs();
    let ended = match result {
        Ok(done) => {
            let mut text = String::from_utf8_lossy(&done.stdout).into_owned();
            text.push_str(&String::from_utf8_lossy(&done.stderr));
            let status = done.status.code();
            Ended {
                text,
                status,
                timed_out: status == Some(TIMED_OUT),
                error: None,
                seconds,
                log: log.clone(),
            }
        }
        Err(e) => Ended {
            text: String::new(),
            status: None,
            timed_out: matches!(e, ryn_api::child::ChildError::TimedOut(_)),
            error: Some(e.to_string()),
            seconds,
            log: log.clone(),
        },
    };
    let _ = std::fs::write(&log, &ended.text);
    ended
}

/// Ends each running command of this process ([`stop_children_settled_of`]).
pub fn stop_children() -> Vec<u32> {
    stop_children_settled_of(std::process::id())
}

/// [`stop_children_of`] in rounds, 500 ms apart, until a round after the first finds no
/// child (at most 10 rounds): a thread that read `signalled()` just before the signal can
/// start one command after the first round. After the signal, no command starts.
pub fn stop_children_settled_of(parent: u32) -> Vec<u32> {
    let mut stopped = stop_children_of(parent);
    for _ in 0..10 {
        std::thread::sleep(Duration::from_millis(500));
        let more = stop_children_of(parent);
        if more.is_empty() {
            break;
        }
        stopped.extend(more);
    }
    stopped
}

/// Sends SIGTERM to the process group of each child `timeout` of the process `parent`:
/// `timeout` makes its own process group, so the command (`cargo`, `dc-lease run`) and its
/// children end too, and `timeout -k 30` ends the rest. No other child gets the signal.
/// Returns the ids of the children `timeout`.
pub fn stop_children_of(parent: u32) -> Vec<u32> {
    let output = |words: &[&str]| {
        Command::new(words[0])
            .args(&words[1..])
            .output()
            .map(|out| String::from_utf8_lossy(&out.stdout).into_owned())
            .unwrap_or_default()
    };
    let mut stopped = Vec::new();
    for pid in output(&["pgrep", "-P", &parent.to_string()]).split_whitespace() {
        let Ok(id) = pid.parse::<i32>() else {
            continue;
        };
        if output(&["ps", "-o", "comm=", "-p", pid]).trim() != "timeout" {
            continue;
        }
        // SAFETY: kill(2) of the process group of a child `timeout` that this process has
        // not waited for yet: the group id is the id of that child.
        if unsafe { libc::kill(-id, libc::SIGTERM) } == 0 {
            stopped.push(id.unsigned_abs());
        }
    }
    stopped
}

#[cfg(test)]
#[path = "run_tests.rs"]
mod tests;
