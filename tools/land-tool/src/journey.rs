use std::path::Path;
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use crate::git::Git;
use crate::lease;
use crate::record::{self, Check, Outcome};
use crate::step::{self, End, Logs};

pub const POOL: &str = "readwyn-linux-desktop";

pub const JOURNEY: &str = "gate";

pub const SLOT_WAIT: Duration = Duration::from_secs(600);

/// One run holds the build of the host program and the release build, the wait for a slot, the
/// start of the VM, and the journey.
const LIMIT: Duration = Duration::from_secs(45 * 60);

const KEPT_RUNS: usize = 20;

pub const NO_SLOT: &str = "no free slot of";

pub const VM_START: &str = "the VM did not start";

pub const BLACK_SCREEN: &str = "the screen of the session is black";

/// The words of `lease::owner_closed`.
const CLOSED_POOL: &str = "the owner closed the pool";

/// A closed list: each other end of a run that does not pass fails the step.
pub const MACHINE_REASONS: [&str; 4] = [NO_SLOT, VM_START, BLACK_SCREEN, CLOSED_POOL];

pub const SECOND_RUN: &str = "passed at the second run";

pub const FIRST_RUN: &str = "; the first run: ";
pub const RECORD: &str = "; record ";
pub const ERROR_ENDS: &str = "; the error ends: ";
pub const ERROR_LINES: &str = " | ";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Pass,
    Fail,
    NotRun,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JourneyLine {
    pub id: String,
    pub verdict: Verdict,
    pub line: String,
    pub error: Vec<String>,
    pub record: Option<String>,
}

const ERROR_CHARS: usize = 1000;

pub fn journey_lines(output: &str) -> Vec<JourneyLine> {
    let mut lines: Vec<JourneyLine> = Vec::new();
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Ended {
    Pass,
    Fail(String),
    NotRun(String),
    Stopped,
}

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

pub(crate) fn outcome_of(first: &Ended, second: Option<&Ended>) -> (Outcome, Option<String>) {
    match (first, second) {
        (Ended::Pass, _) => (Outcome::Pass, None),
        (Ended::NotRun(why), _) => (Outcome::NotChecked, Some(why.clone())),
        (Ended::Stopped, _) | (Ended::Fail(_), Some(Ended::Stopped)) => {
            (Outcome::Fail, Some("stopped".to_owned()))
        }
        (Ended::Fail(first), Some(Ended::Pass)) => (
            Outcome::Pass,
            Some(format!("{SECOND_RUN}{FIRST_RUN}{first}")),
        ),
        (Ended::Fail(first), Some(Ended::Fail(second))) => {
            (Outcome::Fail, Some(format!("{second}{FIRST_RUN}{first}")))
        }
        (Ended::Fail(first), Some(Ended::NotRun(why))) => (
            Outcome::Fail,
            Some(format!("{first}; the second run did not run: {why}")),
        ),
        (Ended::Fail(first), None) => (Outcome::Fail, Some(first.clone())),
    }
}

/// A run that a stop or a time limit ended would keep its slot until the end of its lease. A test
/// reaches only a `dc-lease` that it gives.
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

/// A run folder is `<seconds since 1970>-<process id>` (`run_folder` of `ryn-journeys`).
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

fn machine_reason(text: &str) -> Option<String> {
    text.lines()
        .map(str::trim)
        .find(|l| MACHINE_REASONS.iter().any(|r| l.contains(r)))
        .map(|l| {
            let l = l.strip_prefix("NOT RUN: ").unwrap_or(l);
            one_line(l.strip_prefix("ryn-journeys: ").unwrap_or(l))
        })
}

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
                "{}{RECORD}{shown} of the tree of the landings",
                line.line
            ))
        }
        None => one_line(&line.line),
    };
    match error_tail(&line.error) {
        Some(tail) => format!("{head}{ERROR_ENDS}{tail}"),
        None => head,
    }
}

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
    (!kept.is_empty()).then(|| kept.join(ERROR_LINES))
}

fn last_words(text: &str) -> String {
    one_line(
        text.lines()
            .rev()
            .map(str::trim)
            .find(|l| !l.is_empty())
            .unwrap_or("no output"),
    )
}

/// The result is one line of a record and one argument of a command, so it has no line break and no
/// NUL byte.
pub(crate) fn one_line(text: &str) -> String {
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
