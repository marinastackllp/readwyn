//! The journey step of a landing: the journey `gate` (`tools/journeys/journeys/gate.json`)
//! once on Linux, on the merged tree of the landing: `cargo run -q -p ryn-journeys -- run
//! linux gate --slot-wait 600` in the tree of the landings. The runner builds the app in
//! release in the work container of the landing (the holder `landing` of the pool
//! `readwyn-linux`, the same container as the gate), then runs the journey in a slot of the
//! pool `readwyn-linux-desktop` under the lease of the same holder.
//!
//! The step runs beside the gate: it starts after the step `sync`, and the gate does not
//! wait for it. Its outcomes:
//!
//! - The run passes: `journey pass`.
//! - The run fails (the app is wrong, exit status 1, or another status): the step runs the
//!   journey again once. If the second run passes, the record says `journey pass N s
//!   (passed at the second run; the first run: …)`, and the detector `landings` of
//!   `tools/repair` makes a finding of an unstable journey from `landings.log`. If the
//!   second run fails too, the step fails. The note of a failed run names the failed step
//!   of the journey, the record folder (`target/journeys/…` of the tree of the landings),
//!   and the last lines of the error of a failed build (`ERROR_CHARS`).
//! - The journey cannot run for a reason of `MACHINE_REASONS` (no free desktop slot within
//!   `SLOT_WAIT`, the VM or its session does not start, the owner closed a pool), or the
//!   run passes `LIMIT`: `journey not-checked N s (<reason>)`, and the landing goes on.
//!   Each other end is a failure: a failed release build or package (the runner says
//!   FAIL), a NOT RUN for another reason, a runner that does not start. A run that ran and
//!   failed is never "not checked": a first run that failed and a second run that did not
//!   run fail the step.
//!
//! No option turns the step off. `JOURNEY_VARIABLE` puts a command of a test in its place:
//! its record says `injected`, as for the other checks.

use std::path::Path;
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use crate::git::Git;
use crate::lease;
use crate::record::{self, Check, Outcome};
use crate::step::{self, End, Logs};

/// The pool of the Linux desktop VMs.
pub const POOL: &str = "readwyn-linux-desktop";

/// The journey of the step.
pub const JOURNEY: &str = "gate";

/// The longest wait for a desktop slot after the build. The step runs beside nextest, so
/// a wait costs the landing only after the end of the gate.
pub const SLOT_WAIT: Duration = Duration::from_secs(600);

/// The longest time of one run: the build of the host program and the release build, the
/// wait for a slot, the start of the VM, and the journey.
const LIMIT: Duration = Duration::from_secs(45 * 60);

/// The run folders (`target/journeys/<run>/`) that the tree of the landings keeps: the
/// records of the last landings. Each Linux run folder also holds the build of its run
/// (`linux/bin/`, about 100 MB): the step removes it before the next run.
const KEPT_RUNS: usize = 20;

/// The words of the runner for a run that found no free desktop slot within its wait
/// (`ryn-journeys`, `--slot-wait`).
pub const NO_SLOT: &str = "no free slot of";

/// The words of the runner for a desktop VM that did not start, or whose session did not
/// start.
pub const VM_START: &str = "the VM did not start";

/// The words of the runner for a session of the VM that draws nothing (a black screen):
/// its session did not start.
pub const BLACK_SCREEN: &str = "the screen of the session is black";

/// The words of a pool that the owner closed (`lease::owner_closed`).
const CLOSED_POOL: &str = "the owner closed the pool";

/// The closed list of the reasons of a run that did not run and that leave the landing
/// `not-checked`, besides the time limit of the step: no free slot, a VM that did not
/// start, a closed pool. Each other end of a run that does not pass fails the step.
pub const MACHINE_REASONS: [&str; 4] = [NO_SLOT, VM_START, BLACK_SCREEN, CLOSED_POOL];

/// The start of the note of a step whose first run failed and whose second run passed: the
/// detector `landings` of `tools/repair` reads it in `landings.log`.
pub const SECOND_RUN: &str = "passed at the second run";

/// The result of one run of a journey.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Pass,
    Fail,
    NotRun,
}

/// One line of `ryn-journeys run`: `<label>: <verdict> <id> …`, the lines of its error,
/// and the folder of its record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JourneyLine {
    pub id: String,
    pub verdict: Verdict,
    pub line: String,
    /// The lines with two spaces before them right under the line: the rest of the error
    /// of a failed build (`ryn-journeys`, `build_failure`).
    pub error: Vec<String>,
    pub record: Option<String>,
}

/// The most characters of the lines of the error in the note of a failed run: its last
/// lines name the cause, and the landing record keeps them after the logs of the step
/// and the run folder are gone.
const ERROR_CHARS: usize = 1000;

/// The lines of the runs of the journeys in the output of `ryn-journeys run`
/// (`docs/journeys.md`, "How to run a journey"): the one reader of that output
/// (`tools/repair` uses it too).
pub fn journey_lines(output: &str) -> Vec<JourneyLine> {
    let mut lines: Vec<JourneyLine> = Vec::new();
    // The last line was a verdict line or a line under it.
    let mut open = false;
    for line in output.lines() {
        if let (true, Some(under), Some(last)) = (open, line.strip_prefix("  "), lines.last_mut()) {
            last.error.push(under.to_owned());
            continue;
        }
        if open {
            close_block(lines.last_mut());
            open = false;
        }
        if let Some(record) = line.trim_start().strip_prefix("record: ") {
            if let Some(last) = lines.last_mut() {
                last.record = Some(record.trim().to_owned());
            }
            continue;
        }
        let Some((label, rest)) = line.split_once(": ") else {
            continue;
        };
        if label.is_empty() || label.contains(char::is_whitespace) {
            continue;
        }
        let verdict = [
            ("PASS ", Verdict::Pass),
            ("FAIL ", Verdict::Fail),
            ("NOT RUN ", Verdict::NotRun),
        ]
        .into_iter()
        .find_map(|(word, v)| rest.strip_prefix(word).map(|after| (v, after)));
        let Some((verdict, after)) = verdict else {
            continue;
        };
        let Some(id) = after.split_whitespace().next() else {
            continue;
        };
        lines.push(JourneyLine {
            id: id.to_owned(),
            verdict,
            line: line.trim().to_owned(),
            error: Vec::new(),
            record: None,
        });
        open = true;
    }
    if open {
        close_block(lines.last_mut());
    }
    lines
}

/// Ends the block of lines under a verdict line: its last line is the record line, if it is
/// `record: <folder>`. The runner writes the record line last, so a line of the error that
/// starts with `record: ` stays a line of the error.
fn close_block(line: Option<&mut JourneyLine>) {
    let Some(line) = line else { return };
    let record = line
        .error
        .last()
        .and_then(|last| last.trim_start().strip_prefix("record: "))
        .map(|record| record.trim().to_owned());
    if let Some(record) = record {
        line.error.pop();
        line.record = Some(record);
    }
}

/// How one run of the journey ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Ended {
    Pass,
    /// The run failed: the line of the failure and its record.
    Fail(String),
    /// The journey could not run: the reason.
    NotRun(String),
    /// A stop of the landing ended the run.
    Stopped,
}

/// The command of one run: the runner of the tree, or the injected command of a test.
fn command(injected: Option<&str>) -> Command {
    match injected {
        Some(text) => step::shell(text),
        None => {
            let mut command = Command::new("cargo");
            command.args(["run", "-q", "-p", "ryn-journeys", "--", "run", "linux"]);
            command
                .arg(JOURNEY)
                .arg("--slot-wait")
                .arg(SLOT_WAIT.as_secs().to_string());
            command
        }
    }
}

/// The step: one run, and a second run after a failure. `tree` is the tree of the
/// landings: the runner builds and holds the leases as that tree.
pub(crate) fn check(tree: &Git, logs: &Logs, stop: &AtomicBool) -> Check {
    let injected = std::env::var(crate::JOURNEY_VARIABLE).ok();
    let start = Instant::now();
    println!("  journey ...");
    let first = run_once(tree, logs, "journey", injected.as_deref(), stop);
    let second = match &first {
        Ended::Fail(why) => {
            println!("  journey failed at the first run: {why}; it runs again");
            Some(run_once(tree, logs, "journey-2", injected.as_deref(), stop))
        }
        _ => None,
    };
    release(tree, injected.is_some());
    let (outcome, note) = outcome_of(&first, second.as_ref());
    let note = match (&injected, note) {
        (Some(text), Some(note)) => Some(format!("injected: {text}; {note}")),
        (Some(text), None) => Some(format!("injected: {text}")),
        (None, note) => note,
    };
    let check = Check {
        name: record::JOURNEY.to_owned(),
        outcome,
        seconds: Some(step::seconds(start)),
        note,
    };
    let seconds = check.seconds.unwrap_or(0);
    let note = check.note.as_deref().unwrap_or_default();
    match outcome {
        Outcome::Pass if second.is_some() => println!("  journey pass ({seconds} s): {note}"),
        Outcome::Pass => println!("  journey pass ({seconds} s)"),
        Outcome::NotChecked => println!("  journey not checked: {note}"),
        _ => println!(
            "  journey failed after {seconds} s: {note}. Its logs are {} and {}.",
            logs.path("journey").display(),
            logs.path("journey-2").display()
        ),
    }
    check
}

/// The outcome of the step and its note, from its first run and its second run (only after
/// a failed first run).
pub(crate) fn outcome_of(first: &Ended, second: Option<&Ended>) -> (Outcome, Option<String>) {
    match (first, second) {
        (Ended::Pass, _) => (Outcome::Pass, None),
        (Ended::NotRun(why), _) => (Outcome::NotChecked, Some(why.clone())),
        (Ended::Stopped, _) | (Ended::Fail(_), Some(Ended::Stopped)) => {
            (Outcome::Fail, Some("stopped".to_owned()))
        }
        (Ended::Fail(first), Some(Ended::Pass)) => (
            Outcome::Pass,
            Some(format!("{SECOND_RUN}; the first run: {first}")),
        ),
        (Ended::Fail(first), Some(Ended::Fail(second))) => (
            Outcome::Fail,
            Some(format!("{second}; the first run: {first}")),
        ),
        (Ended::Fail(first), Some(Ended::NotRun(why))) => (
            Outcome::Fail,
            Some(format!("{first}; the second run did not run: {why}")),
        ),
        (Ended::Fail(first), None) => (Outcome::Fail, Some(first.clone())),
    }
}

/// Releases the slot of `POOL` that the runs held for the tree of the landings: a run that
/// a stop or a time limit ended keeps no slot until the end of its lease. A failed release
/// is a line of the output, no failure of the step. An injected command of a test reaches
/// only a `dc-lease` that the test gives (`DC_LEASE_VARIABLE`).
fn release(tree: &Git, injected: bool) {
    if injected && std::env::var(crate::DC_LEASE_VARIABLE).is_err() {
        return;
    }
    let mut command = Command::new(crate::dc_lease_program());
    command
        .args(["release", POOL, "--repo"])
        .arg(&tree.dir)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    match command.status() {
        Ok(status) if status.success() => {}
        Ok(status) => println!("  journey: dc-lease release {POOL}: {status}"),
        Err(e) => println!("  journey: dc-lease release {POOL}: {e}"),
    }
}

/// One run with its log `name` in the tree of the landings.
fn run_once(
    tree: &Git,
    logs: &Logs,
    name: &str,
    injected: Option<&str>,
    stop: &AtomicBool,
) -> Ended {
    prune(&tree.dir.join("target/journeys"));
    let (log, file) = match logs.create(name) {
        Ok(created) => created,
        Err(e) => return Ended::Fail(format!("the log of the journey: {e}")),
    };
    let start = Instant::now();
    let end = step::run_group(command(injected).current_dir(&tree.dir), &file, LIMIT, stop);
    let text = std::fs::read_to_string(&log).unwrap_or_default();
    let run = run_of(end, &text, &tree.dir, &|| {
        lease::status_line(&crate::dc_lease_program(), POOL)
    });
    println!("  journey run {name}: {} s", step::seconds(start));
    run
}

/// Removes the build (`linux/bin/`) of each run folder in `runs`, and each run folder but
/// the `KEPT_RUNS` newest. A run folder is `<seconds since 1970>-<process id>`
/// (`ryn-journeys`, `run_folder`); another name stays. A failure to remove is no failure of
/// the step.
pub(crate) fn prune(runs: &Path) {
    let Ok(entries) = std::fs::read_dir(runs) else {
        return;
    };
    let mut folders: Vec<(u64, std::path::PathBuf)> = entries
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let (seconds, pid) = name.split_once('-')?;
            pid.parse::<u32>().ok()?;
            Some((seconds.parse::<u64>().ok()?, entry.path()))
        })
        .filter(|(_, path)| path.is_dir())
        .collect();
    folders.sort();
    let old = folders.len().saturating_sub(KEPT_RUNS);
    for (index, (_, folder)) in folders.iter().enumerate() {
        if index < old {
            let _ = std::fs::remove_dir_all(folder);
        } else {
            let _ = std::fs::remove_dir_all(folder.join("linux/bin"));
        }
    }
}

/// How a run ended, from the end of its command, its output `text`, and the status of the
/// desktop pool (`status`, asked only when the runner says NOT RUN or 69). `tree` is the
/// tree of the landings: a record folder in it is named from its root.
pub(crate) fn run_of(
    end: End,
    text: &str,
    tree: &Path,
    status: &dyn Fn() -> Result<Option<String>, String>,
) -> Ended {
    let minutes = LIMIT.as_secs() / 60;
    match end {
        _ if end.passed() => Ended::Pass,
        End::Stopped => Ended::Stopped,
        End::TimedOut => Ended::NotRun(format!("the run passed its time limit of {minutes} min")),
        End::NoStart => Ended::Fail("the runner did not start".to_owned()),
        End::Exit(Some(code)) if code == 2 || code == lease::CLOSED => match status() {
            Ok(Some(line)) => Ended::NotRun(closed_note(&line)),
            // A 69 that the status cannot explain stays a close: no claim again
            // (`lease::closed_after`).
            Err(_) if code == lease::CLOSED => Ended::NotRun(lease::owner_closed(POOL)),
            _ if code == lease::CLOSED => Ended::Fail(format!(
                "the runner ended with the exit status 69, and {POOL} is open: {}",
                last_words(text)
            )),
            _ => match machine_reason(text) {
                Some(reason) => Ended::NotRun(reason),
                None => Ended::Fail(format!(
                    "the runner says NOT RUN for a reason that is no reason of the machine \
                     of the step: {}",
                    not_run_reason(text)
                )),
            },
        },
        End::Exit(Some(1)) => Ended::Fail(failure(text, tree)),
        _ => Ended::Fail(format!("{}: {}", end.describe(), last_words(text))),
    }
}

/// The note of a closed desktop pool, with the reason of the owner from the close line of
/// `dc-lease status` (`closed since DATE UTC (N min) by USER@MACHINE: REASON`). The note
/// names no user and no machine.
fn closed_note(line: &str) -> String {
    let reason = line
        .split_once(" by ")
        .and_then(|(_, rest)| rest.split_once(": "))
        .map(|(_, reason)| reason.trim())
        .filter(|reason| !reason.is_empty());
    match reason {
        Some(reason) => format!("{}: {reason}", lease::owner_closed(POOL)),
        None => lease::owner_closed(POOL),
    }
}

/// The first line of `text` that names a reason of [`MACHINE_REASONS`], without the word
/// of the runner before it (`NOT RUN: `, `ryn-journeys: `).
fn machine_reason(text: &str) -> Option<String> {
    text.lines()
        .map(str::trim)
        .find(|l| MACHINE_REASONS.iter().any(|r| l.contains(r)))
        .map(|l| {
            let l = l.strip_prefix("NOT RUN: ").unwrap_or(l);
            one_line(l.strip_prefix("ryn-journeys: ").unwrap_or(l))
        })
}

/// The reason of a run that did not run: its NOT RUN line, else the error of the runner
/// (`ryn-journeys: …`), else its last line.
fn not_run_reason(text: &str) -> String {
    if let Some(line) = journey_lines(text)
        .into_iter()
        .find(|l| l.verdict == Verdict::NotRun)
    {
        return one_line(&line.line);
    }
    match text
        .lines()
        .rev()
        .find_map(|l| l.trim().strip_prefix("ryn-journeys: "))
    {
        Some(error) => one_line(error),
        None => last_words(text),
    }
}

/// The line of a failed run: its FAIL line (the step and the reason), its record folder from
/// the root of `tree`, and the last lines of its error ([`error_tail`]).
fn failure(text: &str, tree: &Path) -> String {
    let lines = journey_lines(text);
    let Some(line) = lines.iter().find(|l| l.verdict == Verdict::Fail) else {
        return format!(
            "the runner failed without a FAIL line: {}",
            last_words(text)
        );
    };
    let head = match &line.record {
        Some(record) => {
            let real = tree.canonicalize().unwrap_or_else(|_| tree.to_path_buf());
            let path = Path::new(record);
            let shown = path
                .strip_prefix(tree)
                .or_else(|_| path.strip_prefix(&real))
                .map_or_else(|_| record.clone(), |p| p.display().to_string());
            one_line(&format!(
                "{}; record {shown} of the tree of the landings",
                line.line
            ))
        }
        None => one_line(&line.line),
    };
    match error_tail(&line.error) {
        Some(tail) => format!("{head}; the error ends: {tail}"),
        None => head,
    }
}

/// The last lines of `error` in at most [`ERROR_CHARS`] characters, each one trimmed, with
/// ` | ` between them. At least the last line, as [`one_line`] gives it.
fn error_tail(error: &[String]) -> Option<String> {
    let mut kept: Vec<String> = Vec::new();
    let mut chars = 0;
    for line in error.iter().rev().map(|l| one_line(l.trim())) {
        if line.is_empty() {
            continue;
        }
        chars += line.chars().count() + 3;
        if chars > ERROR_CHARS && !kept.is_empty() {
            break;
        }
        kept.push(line);
    }
    kept.reverse();
    (!kept.is_empty()).then(|| kept.join(" | "))
}

/// The last line of `text` that is not empty, as one line.
fn last_words(text: &str) -> String {
    one_line(
        text.lines()
            .rev()
            .map(str::trim)
            .find(|l| !l.is_empty())
            .unwrap_or("no output"),
    )
}

/// `text` as one line of a record and one argument of a command: a space in place of each
/// control character (a tab, a line break, a NUL byte) and of each line or paragraph
/// separator, and at most 400 characters.
fn one_line(text: &str) -> String {
    let flat: String = text
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}') {
                ' '
            } else {
                c
            }
        })
        .collect();
    if flat.chars().count() <= 400 {
        flat
    } else {
        let cut: String = flat.chars().take(400).collect();
        format!("{cut}…")
    }
}

#[cfg(test)]
#[path = "journey_tests.rs"]
mod tests;
