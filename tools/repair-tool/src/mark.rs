//! The mark of the output of a finding: the fault without the noise of a run, so that a
//! detector that finds a `kept` finding again can tell the fault that the owner saw from
//! another fault under the same id (`.claude/skills/repair/SKILL.md`, "The answer of the
//! owner").
//!
//! The noise of a run: ANSI codes; the folders of a path before its last `crates/`,
//! `tools/`, or `vendor/` part, else before its last two parts (another tree, home, worktree,
//! or temporary folder, and a path relative to another folder); the progress counter of
//! nextest (`( 3526/10867)`), its time field with its padding, and the number of its try
//! (`TRY 2`, `FLAKY 2/3`); a session id; a commit or an address; a time of day; a number with
//! a unit of time; a thread id; the line and column of a place; and the counts of a summary
//! line. Each other number stays, so a changed value of an assertion gives another mark.
//!
//! The comparison ([`shows_only`]) takes the lines that carry the fault (a panic and its
//! message, an assertion value, a failed test, step, or journey, an error and its place, a
//! stop of the process). A new output shows only the fault that the owner saw if its fault
//! lines are within the fault lines that the owner saw. A detector keeps only the last lines
//! of a log, so a new output that holds fewer of the same lines is the same fault; a new line
//! of a fault, also one that a longer window shows, is another fault.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use regex::Regex;

fn regex(pattern: &str) -> Regex {
    match Regex::new(pattern) {
        Ok(regex) => regex,
        Err(e) => panic!("the pattern {pattern} of ryn_repair::mark: {e}"),
    }
}

static ANSI: LazyLock<Regex> = LazyLock::new(|| regex(r"\x1b\[[0-9;?]*[ -/]*[@-~]"));
static UUID: LazyLock<Regex> = LazyLock::new(|| {
    regex(r"(?i)\b[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}\b")
});
/// The progress counter of nextest: `( 3526/10867)`, the order in which the test ended and
/// the count of all tests.
static COUNTER: LazyLock<Regex> = LazyLock::new(|| regex(r"\(\s*\d+/\d+\)"));
/// The time field of nextest, padded to its width: `[   0.029s]`, `[  10.003s]`.
static NEXTEST_TIME: LazyLock<Regex> = LazyLock::new(|| regex(r"\[\s*\d+(?:\.\d+)?s\]"));
/// The number of a try of nextest: `TRY 2 FAIL`, `FLAKY 2/3`.
static TRY: LazyLock<Regex> = LazyLock::new(|| regex(r"\b(TRY|FLAKY) \d+(?:/\d+)?"));
/// A line of a result of nextest that is a fault: `FAIL`, `SIGSEGV`, `SIGABRT`, `TIMEOUT`,
/// `LEAK`, `LEAK-FAIL`, `FLAKY`, `ABORT`, also after `TRY n`, then ` [`.
static NEXTEST_FAULT: LazyLock<Regex> = LazyLock::new(|| {
    regex(r"^(?:TRY \d+ )?(?:FAIL|SIG[A-Z]+|TIMEOUT|LEAK|LEAK-FAIL|ABORT|FLAKY(?: \d+/\d+)?) \[")
});
/// The parts of a path from which a path keeps its folders: the crate or the tool stays.
const ROOTS: [&str; 3] = ["crates", "tools", "vendor"];
/// A path of two parts or more, absolute (`/…`, `~/…`, `C:\…`) or relative (`crates/…`).
static PATH: LazyLock<Regex> =
    LazyLock::new(|| regex(r"(?:[A-Za-z]:\\|~/|/)?[\w.@+~-]*(?:[/\\][\w.@+~-]+)+"));
static TMP: LazyLock<Regex> = LazyLock::new(|| regex(r"\.tmp[A-Za-z0-9]{6}"));
static TIME: LazyLock<Regex> = LazyLock::new(|| {
    regex(r"\b\d{4}-\d\d-\d\d[T ]\d\d:\d\d(?::\d\d(?:\.\d+)?)?(?:Z|[+-]\d\d:?\d\d)?")
});
static ADDRESS: LazyLock<Regex> = LazyLock::new(|| regex(r"\b0x[0-9a-fA-F]+\b"));
static HEX: LazyLock<Regex> = LazyLock::new(|| regex(r"\b[0-9a-f]{7,40}\b"));
static THREAD: LazyLock<Regex> = LazyLock::new(|| regex(r"(thread '[^']*') \(\d+\)"));
static PLACE: LazyLock<Regex> = LazyLock::new(|| regex(r"(\.[A-Za-z0-9]+):\d+(?::\d+)?"));
static DURATION: LazyLock<Regex> = LazyLock::new(|| {
    regex(r"\b\d+(?:\.\d+)?\s?(?:ns|µs|us|ms|s|sec|secs|seconds?|min|minutes?|h)\b")
});
static DIGITS: LazyLock<Regex> = LazyLock::new(|| regex(r"\d+"));
static SUMMARY: LazyLock<Regex> =
    LazyLock::new(|| regex(r"^(?:test result:|running \d+ tests?|Summary \[)"));

/// `line` without ANSI codes and without white space at its ends.
fn clean(line: &str) -> String {
    ANSI.replace_all(line, "").trim().to_owned()
}

/// One line of a mark: `line` without the noise of a run (see the module). Empty for an
/// empty line.
pub fn mark_line(line: &str) -> String {
    let line = clean(line);
    let line = COUNTER.replace_all(&line, "(#/#)");
    let line = NEXTEST_TIME.replace_all(&line, "[# s]");
    let line = TRY.replace_all(&line, |found: &regex::Captures| {
        if found[0].contains('/') {
            format!("{} #/#", &found[1])
        } else {
            format!("{} #", &found[1])
        }
    });
    // A path keeps its parts from its last `crates/`, `tools/`, or `vendor/` part (the crate
    // stays), else its last two parts: the tree does not change them. The path goes first: a
    // masked part in it would end it.
    let line = PATH.replace_all(&line, |found: &regex::Captures| {
        let parts: Vec<&str> = found[0]
            .split(['/', '\\'])
            .filter(|p| !p.is_empty())
            .collect();
        let from = parts
            .iter()
            .rposition(|p| ROOTS.contains(p))
            .unwrap_or(parts.len().saturating_sub(2));
        parts[from..].join("/")
    });
    let line = UUID.replace_all(&line, "<id>");
    let line = TMP.replace_all(&line, ".tmp#");
    let line = TIME.replace_all(&line, "<time>");
    let line = ADDRESS.replace_all(&line, "#");
    let line = HEX.replace_all(&line, |found: &regex::Captures| {
        let word = &found[0];
        let commit = word.bytes().any(|b| b.is_ascii_digit())
            && word.bytes().any(|b| b.is_ascii_alphabetic());
        if commit {
            "#".to_owned()
        } else {
            word.to_owned()
        }
    });
    let line = THREAD.replace_all(&line, "$1 (#)");
    let line = PLACE.replace_all(&line, "$1:#");
    let line = DURATION.replace_all(&line, "# s");
    if SUMMARY.is_match(&line) {
        return DIGITS.replace_all(&line, "#").into_owned();
    }
    line.into_owned()
}

/// The mark of an output: each line of [`mark_line`] that is not empty, sorted, and once.
pub fn mark(output: &[String]) -> Vec<String> {
    let lines: BTreeSet<String> = output
        .iter()
        .map(|line| mark_line(line))
        .filter(|line| !line.is_empty())
        .collect();
    lines.into_iter().collect()
}

/// True if `line` (without ANSI codes) carries the fault: a panic, an assertion value, a failed
/// test, step, or journey, an error, the place of an error, a `cargo fmt` diff, or a stop of
/// the process (a stack overflow, an abort, a signal, a test that does not end, a failed
/// build, an exit status of a script).
pub fn carries(line: &str) -> bool {
    STOPS.iter().any(|stop| line.contains(stop))
        || NEXTEST_FAULT.is_match(line)
        || line.contains("panicked at")
        || line.contains("FAIL")
        || line.starts_with("error")
        || line.starts_with("-->")
        || line.starts_with("left:")
        || line.starts_with("right:")
        || line.contains("assertion")
        || line.contains(" gave ")
        || line.contains("expected")
        || (line.starts_with("---- ") && line.ends_with(" ----"))
}

/// The words of a stop of the process and of a `cargo fmt` diff (`carries`).
const STOPS: [&str; 9] = [
    "has overflowed its stack",
    "fatal runtime error",
    "has been running for over",
    "Diff in ",
    "build failed",
    "ended with exit status",
    "signal: ",
    "Aborted",
    "Killed",
];

/// The lines of `output` that carry its fault, with the message line after each panic line,
/// as lines of [`mark_line`].
pub fn fault_lines(output: &[String]) -> BTreeSet<String> {
    let lines: Vec<String> = output.iter().map(|l| clean(l)).collect();
    let mut found = BTreeSet::new();
    for (at, line) in lines.iter().enumerate() {
        if !carries(line) {
            continue;
        }
        found.insert(mark_line(line));
        if line.contains("panicked at")
            && let Some(message) = lines[at + 1..].iter().find(|l| !l.is_empty())
            && !message.starts_with("note:")
        {
            found.insert(mark_line(message));
        }
    }
    found
}

/// True if `new` shows no fault other than the fault of `saw`, the output that the owner
/// kept. If `saw` has fault lines, `new` has fault lines too and each one is in `saw`. If
/// `saw` has none (a text of the owner), `new` has none either, and each line of its mark is
/// in the mark of `saw`. An empty `new` is never the same fault.
pub fn shows_only(saw: &[String], new: &[String]) -> bool {
    let (seen, now) = (fault_lines(saw), fault_lines(new));
    if !seen.is_empty() {
        return !now.is_empty() && now.is_subset(&seen);
    }
    if !now.is_empty() {
        return false;
    }
    let (seen, now) = (mark(saw), mark(new));
    !now.is_empty() && now.iter().all(|line| seen.binary_search(line).is_ok())
}

#[cfg(test)]
#[path = "mark_tests.rs"]
mod tests;
