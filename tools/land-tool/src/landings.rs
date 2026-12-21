//! The log of the landings: one line for each run of the checks of a landing, in
//! `~/.local/state/readwyn-repair/landings.log`. The detector `landings` of `tools/repair`
//! reads it (`.claude/skills/repair/SKILL.md`): a test that fails in the gates of two
//! branches is a finding, and so is a journey that passed only at its second run.
//!
//! The fields of a line, separated by a tab: the time in UTC, the branch, the checked
//! merge, `pass` or `fail`, the failed checks (`,`), the failed tests (`;`), the macOS
//! check, and the journey (`crate::journey`). The state of a check is `pass`, `fail`,
//! `skipped`, or `not-checked`, with `: <note>` if the check has a note (`pass: passed at
//! the second run; …`, `fail: <the failed step>`, `not-checked: <reason>`). An empty list
//! and a check that did not run are `-`.

use std::io::Write;
use std::path::PathBuf;

use crate::record::{Check, Outcome};
use crate::step::Logs;

/// The file of the log, or `None` without `HOME`.
fn path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(PathBuf::from(home).join(".local/state/readwyn-repair/landings.log"))
}

/// The line of one run of the checks. `tests` reads the log of a failed check.
pub fn line(
    time: &str,
    branch: &str,
    tip: &str,
    checks: &[Check],
    tests: &dyn Fn(&str) -> Vec<String>,
) -> String {
    let failed: Vec<&str> = checks
        .iter()
        .filter(|c| c.outcome == Outcome::Fail)
        .map(|c| c.name.as_str())
        .collect();
    let failed_tests: Vec<String> = failed.iter().flat_map(|name| tests(name)).collect();
    let state = |name: &str| {
        checks
            .iter()
            .find(|c| c.name == name)
            .map_or("-".to_owned(), |c| {
                let word = match c.outcome {
                    Outcome::Pass => "pass",
                    Outcome::Fail => "fail",
                    Outcome::Skipped => "skipped",
                    Outcome::NotChecked => "not-checked",
                };
                match &c.note {
                    Some(note) if c.outcome != Outcome::Skipped => format!("{word}: {note}"),
                    _ => word.to_owned(),
                }
            })
    };
    let macos = state(crate::record::MACOS);
    let journey = state(crate::record::JOURNEY);
    let list = |items: Vec<String>, separator: &str| {
        if items.is_empty() {
            "-".to_owned()
        } else {
            items.join(separator).replace(['\t', '\n'], " ")
        }
    };
    format!(
        "{time}\t{branch}\t{tip}\t{}\t{}\t{}\t{}\t{}",
        if failed.is_empty() { "pass" } else { "fail" },
        list(failed.iter().map(|s| s.to_string()).collect(), ","),
        list(failed_tests, ";"),
        macos.replace(['\t', '\n'], " "),
        journey.replace(['\t', '\n'], " ")
    )
}

/// Appends the line of the checks of `tip` to the log. A failure to write is a warning: the
/// log never stops a landing.
pub fn append(branch: &str, tip: &str, checks: &[Check], logs: &Logs) {
    let Some(path) = path() else { return };
    let time = now();
    let tests = |name: &str| {
        let text = std::fs::read_to_string(logs.path(name)).unwrap_or_default();
        ryn_test_rules::log::failed_tests(&text)
    };
    let text = line(&time, branch, tip, checks, &tests);
    let written = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)
        })
        .and_then(|mut file| writeln!(file, "{text}"));
    if let Err(e) = written {
        println!("warning: the log of the landings {}: {e}", path.display());
    }
}

/// Appends `lines` (the lines of the cleanup of the host disk at a landing), each after the
/// time and a tab. Such a line has two fields, so the detector `landings` skips it. A failure
/// to write is a warning.
pub fn note(lines: &[String]) {
    if lines.is_empty() {
        return;
    }
    let Some(path) = path() else { return };
    let time = now();
    let written = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)
        })
        .and_then(|mut file| {
            lines
                .iter()
                .try_for_each(|l| writeln!(file, "{time}\t{}", l.replace(['\t', '\n'], " ")))
        });
    if let Err(e) = written {
        println!("warning: the log of the landings {}: {e}", path.display());
    }
}

/// The time now in UTC, RFC 3339, in whole seconds.
fn now() -> String {
    time::OffsetDateTime::now_utc()
        .replace_nanosecond(0)
        .ok()
        .and_then(|t| {
            t.format(&time::format_description::well_known::Rfc3339)
                .ok()
        })
        .unwrap_or_default()
}

#[cfg(test)]
#[path = "landings_tests.rs"]
mod tests;
