//! `timeout` ends the whole process group of the command, not only its first process.
//! The deadline of `ryn_api::child::run` comes 60 s later, in case `timeout` itself hangs.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

const TIMED_OUT: i32 = 124;

#[derive(Debug, Clone)]
pub struct Ended {
    pub text: String,
    /// Can be `Some(124)` after the time limit: [`Ended::completed`] tells if the command ran to
    /// its end.
    pub status: Option<i32>,
    pub timed_out: bool,
    pub error: Option<String>,
    pub seconds: u64,
    pub log: PathBuf,
}

impl Ended {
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

    pub fn completed(&self) -> bool {
        self.status.is_some() && !self.timed_out
    }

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

pub fn stop_children() -> Vec<u32> {
    stop_children_settled_of(std::process::id())
}

/// A thread that read `signalled()` just before the signal can start one command after the first
/// round.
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
