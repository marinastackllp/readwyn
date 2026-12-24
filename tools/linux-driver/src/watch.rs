use std::time::{Duration, Instant};

use crate::incus::{Incus, Result};
use crate::{Config, TREE, shell, sync};

pub const LOG: &str = "/work/bacon.log";
pub const PID: &str = "/work/bacon.pid";

const START_LIMIT: Duration = Duration::from_secs(4);
const RUN_LIMIT: Duration = Duration::from_secs(900);
const POLL: Duration = Duration::from_millis(500);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunEnd {
    pub failed: bool,
}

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

pub fn stop_script() -> String {
    format!("if [[ -f {PID} ]]; then kill $(cat {PID}) 2>/dev/null || true; rm -f {PID}; fi")
}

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

pub fn watch(incus: &Incus, config: &Config, rest: &[String]) -> Result<i32> {
    incus.up(&config.build, Duration::from_secs(300))?;
    if rest.first().map(String::as_str) == Some("stop") {
        return incus.sh(&config.build, None, &stop_script());
    }
    incus.sh(&config.build, None, &start_script(rest))
}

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
    let script = look_script(size);
    let new_run = newest_run(POLL, || {
        let answer = incus.sh_output_retry(build, None, &script, true)?;
        Ok(look_of(&answer))
    })?;
    if let Some((run, end)) = new_run {
        println!("{run}");
        return Ok(i32::from(end.failed));
    }
    let log = incus.sh_output(build, None, &format!("tail -c 400000 {LOG}"))?;
    let Some((run, end)) = last_run(&log) else {
        return Err("the watcher has no whole run yet".into());
    };
    println!("the sync changed no file that the watcher sees; the last run:\n{run}");
    Ok(i32::from(end.failed))
}

#[derive(Debug, PartialEq, Eq)]
struct Look {
    busy: bool,
    text: String,
}

/// `pgrep` comes before the log, so that the log of an idle look holds the end of each run. The
/// state comes last: a connection that the server cut can end with status 0 and a part of the log.
fn look_script(size: u64) -> String {
    format!(
        "pgrep -x cargo >/dev/null && state=busy || state=idle\n\
         tail -c +{} {LOG} && echo && echo $state",
        size + 1
    )
}

fn look_of(answer: &str) -> Option<Look> {
    let (text, state) = answer.strip_suffix('\n')?.rsplit_once('\n')?;
    let busy = match state {
        "busy" => true,
        "idle" => false,
        _ => return None,
    };
    Some(Look {
        busy,
        text: text.to_owned(),
    })
}

fn ends_with_a_run(text: &str) -> bool {
    plain(text)
        .lines()
        .rfind(|line| !line.trim().is_empty())
        .is_some_and(|line| run_end(line).is_some())
}

fn newest_run(
    poll: Duration,
    mut look: impl FnMut() -> Result<Option<Look>>,
) -> Result<Option<(String, RunEnd)>> {
    let started = Instant::now();
    let mut before = None;
    loop {
        std::thread::sleep(poll);
        let now = look()?.filter(|look| !look.busy);
        if let Some(Look { text, .. }) = &now {
            // Between the end of a run and the start of the next one, no cargo runs either.
            if now == before && ends_with_a_run(text) {
                return Ok(last_run(text));
            }
            if text.is_empty() && started.elapsed() >= START_LIMIT {
                return Ok(None);
            }
        }
        before = now;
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
