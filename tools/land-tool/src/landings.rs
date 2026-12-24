//! The detector `landings` of `tools/repair` reads the fields of a line, separated by a tab.

use std::io::Write;
use std::path::PathBuf;

use crate::record::{Check, Outcome};
use crate::step::Logs;

fn path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    Some(PathBuf::from(home).join(".local/state/readwyn-repair/landings.log"))
}

pub struct FailedTest {
    pub name: String,
    pub text: Vec<String>,
}

/// Only a landing with a failed test has the last field: a JSON list with the failure text (a list
/// of lines) of each failed test, in the order of the names.
pub fn line(
    time: &str,
    branch: &str,
    tip: &str,
    checks: &[Check],
    tests: &dyn Fn(&str) -> Vec<FailedTest>,
) -> String {
    let failed: Vec<&str> = checks
        .iter()
        .filter(|c| c.outcome == Outcome::Fail)
        .map(|c| c.name.as_str())
        .collect();
    let (failed_tests, texts): (Vec<String>, Vec<Vec<String>>) = failed
        .iter()
        .flat_map(|name| tests(name))
        .map(|t| (t.name, t.text))
        .unzip();
    let texts = if texts.is_empty() {
        String::new()
    } else {
        format!("\t{}", serde_json::json!(texts))
    };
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
        "{time}\t{branch}\t{tip}\t{}\t{}\t{}\t{}\t{}{texts}",
        if failed.is_empty() { "pass" } else { "fail" },
        list(failed.iter().map(|s| s.to_string()).collect(), ","),
        list(failed_tests, ";"),
        macos.replace(['\t', '\n'], " "),
        journey.replace(['\t', '\n'], " ")
    )
}

pub fn failed_tests(log: &str) -> Vec<FailedTest> {
    ryn_test_rules::log::failed_tests(log)
        .into_iter()
        .map(|name| FailedTest {
            text: ryn_test_rules::log::test_output(log, &name)
                .iter()
                .filter(|l| !l.trim().is_empty())
                .map(|l| crate::journey::one_line(l))
                .collect(),
            name,
        })
        .collect()
}

pub fn append(branch: &str, tip: &str, checks: &[Check], logs: &Logs) {
    let Some(path) = path() else { return };
    let time = now();
    let tests = |name: &str| {
        let text = std::fs::read_to_string(logs.path(name)).unwrap_or_default();
        failed_tests(&text)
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

/// A line has two fields, so the detector `landings` skips it.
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
