//! The mask covers only the noise of a run. Each other number stays, so a changed value of an
//! assertion is another fault.
//! A detector keeps only the last lines of a log: an output with fewer of the same lines is the
//! same fault.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use regex::Regex;
use ryn_test_rules::log;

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
static COUNTER: LazyLock<Regex> = LazyLock::new(|| regex(r"\(\s*\d+/\d+\)"));
static NEXTEST_TIME: LazyLock<Regex> = LazyLock::new(|| regex(r"\[\s*\d+(?:\.\d+)?s\]"));
static TRY: LazyLock<Regex> = LazyLock::new(|| regex(r"\b(TRY|FLAKY) \d+(?:/\d+)?"));
static NEXTEST_FAULT: LazyLock<Regex> = LazyLock::new(|| {
    regex(
        r"^(?:TRY \d+ )?(?:FAIL|SIG[A-Z]+|TIMEOUT|LEAK|LEAK-FAIL|ABORT(?: SIG \d+)?|FLAKY(?: \d+/\d+)?) \[",
    )
});
const ROOTS: [&str; 3] = ["crates", "tools", "vendor"];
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

fn clean(line: &str) -> String {
    ANSI.replace_all(line, "").trim().to_owned()
}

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
    // The path goes first: a masked part in it would end it.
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

pub fn mark(output: &[String]) -> Vec<String> {
    let lines: BTreeSet<String> = output
        .iter()
        .map(|line| mark_line(line))
        .filter(|line| !line.is_empty())
        .collect();
    lines.into_iter().collect()
}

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

/// An empty line does not end a message: a list of faults can hold one.
fn ends_message(line: &str) -> bool {
    let line = clean(line);
    line.contains("panicked at")
        || line.starts_with("note:")
        || line == "stack backtrace:"
        || line == "failures:"
        || log::failed_block(&line).is_some()
        || (line.starts_with("test ") && line.contains(" ... "))
        || SUMMARY.is_match(&line)
        || log::is_result_line(&line)
}

pub fn fault_lines(output: &[String]) -> BTreeSet<String> {
    let lines: Vec<String> = output.iter().map(|l| clean(l)).collect();
    let mut found = BTreeSet::new();
    for (at, line) in lines.iter().enumerate() {
        if !carries(line) {
            continue;
        }
        found.insert(mark_line(line));
        if line.contains("panicked at") {
            found.extend(
                output[at + 1..]
                    .iter()
                    .take_while(|line| !ends_message(line))
                    .map(|line| mark_line(line))
                    .filter(|line| !line.is_empty()),
            );
        }
    }
    found
}

pub fn shows_only(saw: &[String], new: &[String]) -> bool {
    let (seen, now) = (fault_lines(saw), fault_lines(new));
    if !seen.is_empty() {
        return !now.is_empty() && now.is_subset(&seen);
    }
    if !now.is_empty() {
        return false;
    }
    each_line_seen(saw, new)
}

pub fn each_line_seen(saw: &[String], new: &[String]) -> bool {
    let (seen, now) = (mark(saw), mark(new));
    !now.is_empty() && now.iter().all(|line| seen.binary_search(line).is_ok())
}

#[cfg(test)]
#[path = "mark_tests.rs"]
mod tests;
