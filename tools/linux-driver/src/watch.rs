//! `watch` and `check`: a watcher of the tree of the work container for loop A
//! (`docs/build-and-test.md`, "The loops of a task").
//!
//! `watch [CARGO-ARGS]` starts bacon without its screen (`bacon --headless --job check`) in
//! the tree of the work container. bacon runs `cargo check CARGO-ARGS` each time a file of
//! the tree changes, so the check of a change starts while `sync` sends it. Its output goes
//! to [`LOG`]: the output of cargo, then a status line for each run. `watch stop` ends it.
//! The watcher ends too when the container goes back to its snapshot for another holder.
//!
//! `check` runs `sync`, waits for the run of the watcher that the sync started, and prints
//! that run. If the sync changed no file, it prints the last run. The exit status is 1 if
//! the run failed.

use std::time::{Duration, Instant};

use crate::incus::{Incus, Result};
use crate::{Config, TREE, shell, sync};

/// The output of the watcher in the work container.
pub const LOG: &str = "/work/bacon.log";
/// The process ID of the watcher.
pub const PID: &str = "/work/bacon.pid";

/// How long `check` waits for the watcher to start a run after the sync, when no `cargo`
/// runs. A sync that changed no file starts none.
const START_LIMIT: Duration = Duration::from_secs(4);
/// How long `check` waits for the end of a run.
const RUN_LIMIT: Duration = Duration::from_secs(900);
/// The pause between two looks at the log.
const POLL: Duration = Duration::from_millis(500);

/// The end of a run of bacon, from its status line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunEnd {
    /// True if cargo found an error, or failed.
    pub failed: bool,
}

/// The text without the escape sequences of the terminal (`ESC [ ... letter`).
pub fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            if chars.next() == Some('[') {
                for d in chars.by_ref() {
                    if d.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// The end of a run, if `line` (without colors) is a status line of bacon: " PROJECT  JOB "
/// with the job `check` or `clippy`, then the count of errors or warnings, or the failure
/// of the command ("Command error code: 101").
pub fn run_end(line: &str) -> Option<RunEnd> {
    if !line.starts_with(' ') {
        return None;
    }
    let mut words = line.split_whitespace();
    let _project = words.next()?;
    if !matches!(words.next()?, "check" | "clippy") {
        return None;
    }
    let rest: Vec<&str> = words.collect();
    let failed = rest
        .iter()
        .any(|w| w.starts_with("error") || *w == "Command");
    let known = rest.iter().all(|w| {
        w.parse::<u32>().is_ok()
            || matches!(
                *w,
                "error" | "errors" | "warning" | "warnings" | "Command" | "code:"
            )
    });
    known.then_some(RunEnd { failed })
}

/// The last whole run of `log` (with or without colors): its lines without colors up to its
/// status line, and its end. None if the log has no whole run.
pub fn last_run(log: &str) -> Option<(String, RunEnd)> {
    let text = plain(log);
    let lines: Vec<&str> = text.lines().collect();
    let ends: Vec<(usize, RunEnd)> = lines
        .iter()
        .enumerate()
        .filter_map(|(i, line)| run_end(line).map(|end| (i, end)))
        .collect();
    let &(last, end) = ends.last()?;
    let first = ends
        .len()
        .checked_sub(2)
        .map_or(0, |before| ends[before].0 + 1);
    Some((lines[first..=last].join("\n"), end))
}

/// The script of the work container that ends the watcher, if one runs.
pub fn stop_script() -> String {
    format!("if [[ -f {PID} ]]; then kill $(cat {PID}) 2>/dev/null || true; rm -f {PID}; fi")
}

/// The script of the work container that starts the watcher with the arguments of
/// `cargo check`, after it ends the watcher before it.
pub fn start_script(args: &[String]) -> String {
    let mut command = "bacon --headless --job check".to_owned();
    if !args.is_empty() {
        command.push_str(" -- ");
        command.push_str(&shell::join(args));
    }
    format!(
        "set -euo pipefail\n{stop}\ncd {TREE}\n\
         setsid {command} >{LOG} 2>&1 </dev/null &\necho $! >{PID}\n\
         echo \"the watcher runs: {command}\"",
        stop = stop_script(),
    )
}

/// `watch [stop | CARGO-ARGS]`.
pub fn watch(incus: &Incus, config: &Config, rest: &[String]) -> Result<i32> {
    incus.up(&config.build, Duration::from_secs(300))?;
    if rest.first().map(String::as_str) == Some("stop") {
        return incus.sh(&config.build, None, &stop_script());
    }
    incus.sh(&config.build, None, &start_script(rest))
}

/// `check`: `sync`, then the run of the watcher that the sync started.
pub fn check(incus: &Incus, config: &Config) -> Result<i32> {
    let build = &config.build;
    incus.up(build, Duration::from_secs(300))?;
    let running = format!("[[ -f {PID} ]] && kill -0 $(cat {PID}) 2>/dev/null");
    if !incus.sh_test(build, None, &running) {
        return Err("no watcher runs: start it with `watch [CARGO-ARGS]`".into());
    }
    let size: u64 = incus
        .sh_output(build, None, &format!("stat -c %s {LOG}"))?
        .trim()
        .parse()
        .map_err(|e| format!("the size of {LOG}: {e}"))?;
    sync(incus, config)?;
    let started = Instant::now();
    let new_text = format!("tail -c +{} {LOG}", size + 1);
    let cargo_runs = "pgrep -x cargo >/dev/null";
    loop {
        std::thread::sleep(POLL);
        let text = incus.sh_output(build, None, &new_text)?;
        let busy = incus.sh_test(build, None, cargo_runs);
        if !busy {
            if let Some((run, end)) = last_run(&text) {
                println!("{run}");
                return Ok(i32::from(end.failed));
            }
            if text.is_empty() && started.elapsed() >= START_LIMIT {
                let log = incus.sh_output(build, None, &format!("tail -c 400000 {LOG}"))?;
                let Some((run, end)) = last_run(&log) else {
                    return Err("the watcher has no whole run yet".into());
                };
                println!("the sync changed no file that the watcher sees; the last run:\n{run}");
                return Ok(i32::from(end.failed));
            }
        }
        if started.elapsed() >= RUN_LIMIT {
            return Err(format!(
                "the watcher did not end a run in {} s",
                RUN_LIMIT.as_secs()
            ));
        }
    }
}

#[cfg(test)]
#[path = "watch_tests.rs"]
mod tests;
