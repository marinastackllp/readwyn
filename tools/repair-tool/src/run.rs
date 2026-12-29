//! `timeout` ends the whole process group of the command, not only its first process.
//! The deadline of `ryn_api::child::run` comes 60 s later, in case `timeout` itself hangs.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

pub(crate) const TIMED_OUT: i32 = 124;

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

/// `timeout 0` sets no limit.
fn timeout_seconds(limit: Duration) -> String {
    limit.as_secs().max(1).to_string()
}

pub fn run(dir: &Path, logs: &Path, label: &str, words: &[&str], limit: Duration) -> Ended {
    let mut command = Command::new("timeout");
    command
        .args([
            "-k",
            "30",
            &timeout_seconds(limit),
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
        .args(["-k", "30", &timeout_seconds(limit), "sh", "-c"])
        .arg(format!("( {script} ) 2>&1"))
        .arg("sh")
        .args(args)
        .current_dir(dir);
    run_command(&mut command, logs, label, limit)
}

const FOLLOW: Duration = Duration::from_millis(200);

/// The command writes to its log. `seen` gets all of the output so far, each time that it grew.
pub fn follow(
    dir: &Path,
    logs: &Path,
    label: &str,
    words: &[&str],
    limit: Duration,
    seen: &mut dyn FnMut(&str),
) -> Ended {
    let log = logs.join(format!("{label}.log"));
    // Else the first read can give the log of the run before.
    let _ = std::fs::write(&log, "");
    let mut command = Command::new("timeout");
    command
        .args(["-k", "30", &timeout_seconds(limit), "sh", "-c"])
        .arg("log=$1; shift; exec \"$@\" > \"$log\" 2>&1")
        .arg("sh")
        .arg(&log)
        .args(words)
        .current_dir(dir);
    let read = || String::from_utf8_lossy(&std::fs::read(&log).unwrap_or_default()).into_owned();
    let mut ended = std::thread::scope(|scope| {
        let run = scope.spawn(|| wait(&mut command, &log, limit));
        let mut length = 0;
        while !run.is_finished() {
            std::thread::sleep(FOLLOW);
            let text = read();
            if text.len() != length {
                length = text.len();
                seen(&text);
            }
        }
        run.join().unwrap_or_else(|_| {
            Ended::not_started(log.clone(), "the thread of the command panicked")
        })
    });
    ended.text.insert_str(0, &read());
    ended
}

fn run_command(command: &mut Command, logs: &Path, label: &str, limit: Duration) -> Ended {
    let log = logs.join(format!("{label}.log"));
    let ended = wait(command, &log, limit);
    let _ = std::fs::write(&log, &ended.text);
    ended
}

fn wait(command: &mut Command, log: &Path, limit: Duration) -> Ended {
    let start = Instant::now();
    let log = log.to_owned();
    if ryn_land::signals::signalled() {
        return Ended::not_started(log, "a signal stopped the run before this command");
    }
    let result = ryn_api::child::run(command, None, limit + Duration::from_secs(60));
    let seconds = start.elapsed().as_secs();
    match result {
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
                log,
            }
        }
        Err(e) => Ended {
            text: String::new(),
            status: None,
            timed_out: matches!(e, ryn_api::child::ChildError::TimedOut(_)),
            error: Some(e.to_string()),
            seconds,
            log,
        },
    }
}

pub fn stop_children() -> Vec<u32> {
    stop_children_settled_of(std::process::id(), &mut || {
        std::thread::sleep(Duration::from_millis(500));
    })
}

/// A thread that read `signalled()` just before the signal can start one command after the first
/// round.
fn stop_children_settled_of(parent: u32, pause: &mut dyn FnMut()) -> Vec<u32> {
    let mut stopped = stop_children_of(parent);
    for _ in 0..10 {
        pause();
        let more = stop_children_of(parent);
        if more.is_empty() {
            break;
        }
        // A stopped `timeout` can still run at the next round.
        stopped.extend(
            more.into_iter()
                .filter(|id| !stopped.contains(id))
                .collect::<Vec<_>>(),
        );
    }
    stopped
}

fn stop_children_of(parent: u32) -> Vec<u32> {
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
