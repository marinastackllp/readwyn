//! The rule that reads the log of a test binary (`docs/build-and-test.md`, "Checks that ran
//! nothing").
//!
//! A log is the output of one test binary, followed by the line `EXIT:<status>` that the
//! runner adds. The rule reads three things:
//!
//! - The exit line: the last line `EXIT:<status>`. Only `EXIT:0` passes.
//! - The result line of libtest: the last line `test result: ok. N passed; …` or
//!   `test result: FAILED. …`. A binary that prints none ran no test harness.
//! - The skip lines ([`is_skip_line`]): a test that did not run its check.
//!
//! [`check_target`] judges a test binary that a check names, for example `window` and
//! `frame_commands` of `tools/readwyn-vm test`: it must pass at least one test.
//! [`check_binary`] judges one binary of a run of many binaries, where a binary without
//! tests is normal (a library without unit tests, or a filter that matches nothing in it).
//! [`check_run`] judges the whole run (`tools/readwyn-windows test`, `tools/readwyn-linux
//! test`): every binary passes, and the run passed at least one test.
//!
//! [`failed_tests`] names the failed tests of a log of nextest or of `cargo test`, for the
//! record of a landing (`tools/land`) and for a finding of `tools/repair`. [`passed_tests`]
//! names the passed tests of a log of `cargo test` in the same form: a run of `tools/repair`
//! confirms the finding of each test that passed. [`ended_binaries`] names the binaries that
//! ran to their end: a run of `tools/repair` also confirms the finding of a test of such a
//! binary that the run did not fail ([`binary_of`]), for a test that is ignored or gone.

use crate::SKIP_PREFIX;

/// The sums of the result line of libtest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    /// `ok`, not `FAILED`.
    pub ok: bool,
    pub passed: u64,
    pub failed: u64,
    pub ignored: u64,
    pub measured: u64,
    /// The tests that a filter left out.
    pub filtered: u64,
}

/// The sums of a result line of libtest: `test result: ok. 12 passed; 0 failed; 1 ignored;
/// 0 measured; 0 filtered out; finished in 0.20s`. `None` for another line.
pub fn summary(line: &str) -> Option<Summary> {
    let rest = line.trim().strip_prefix("test result: ")?;
    let (ok, rest) = if let Some(rest) = rest.strip_prefix("ok.") {
        (true, rest)
    } else {
        (false, rest.strip_prefix("FAILED.")?)
    };
    let mut sums = Summary {
        ok,
        passed: 0,
        failed: 0,
        ignored: 0,
        measured: 0,
        filtered: 0,
    };
    let mut seen = false;
    for part in rest.split(';') {
        let mut words = part.split_whitespace();
        let (Some(number), Some(name)) = (words.next(), words.next()) else {
            continue;
        };
        let Ok(number) = number.parse::<u64>() else {
            continue;
        };
        match name {
            "passed" => {
                sums.passed = number;
                seen = true;
            }
            "failed" => sums.failed = number,
            "ignored" => sums.ignored = number,
            "measured" => sums.measured = number,
            "filtered" => sums.filtered = number,
            _ => {}
        }
    }
    seen.then_some(sums)
}

/// True if `line` is a skip line: it starts with `skipped: `, or it holds `: skipped: `
/// after the name of a test binary (`window: skipped: this test opens windows`).
pub fn is_skip_line(line: &str) -> bool {
    let line = line.trim();
    line.starts_with(SKIP_PREFIX) || line.contains(&format!(": {SKIP_PREFIX}"))
}

/// The status of the last exit line `EXIT:<status>` of a log. `None` if the log has none.
pub fn exit_status(log: &str) -> Option<&str> {
    log.lines()
        .rev()
        .find_map(|l| l.trim().strip_prefix("EXIT:"))
        .map(str::trim)
}

/// Judges the log of one binary of a run of many binaries. It passes if the exit line is
/// `EXIT:0`, the last result line is `ok`, and no line is a skip line. Gives the number of
/// passed tests, which can be 0, or the reason of the failure.
pub fn check_binary(log: &str) -> Result<u64, String> {
    match exit_status(log) {
        Some("0") => {}
        Some(status) => return Err(format!("the binary exited with {status}")),
        None => return Err("the log has no line EXIT:<status>".into()),
    }
    if let Some(line) = log.lines().find(|l| is_skip_line(l)) {
        return Err(format!("a test skipped: {}", line.trim()));
    }
    let Some(sums) = log.lines().rev().find_map(summary) else {
        return Err("the log has no line \"test result:\": no test ran".into());
    };
    if !sums.ok || sums.failed > 0 {
        return Err(format!("{} tests failed", sums.failed));
    }
    Ok(sums.passed)
}

/// Judges the log of a test binary that a check names: [`check_binary`], and at least one
/// test passed.
pub fn check_target(log: &str) -> Result<u64, String> {
    match check_binary(log)? {
        0 => Err("0 tests passed: the binary ran nothing".into()),
        passed => Ok(passed),
    }
}

/// Judges a run of many binaries: each `(label, log)` passes [`check_binary`], and the run
/// passed at least one test. The error names each binary that did not pass and its reason.
pub fn check_run<'a>(logs: impl IntoIterator<Item = (&'a str, &'a str)>) -> Result<u64, String> {
    let mut passed: u64 = 0;
    let mut binaries = 0;
    let mut bad = Vec::new();
    for (label, log) in logs {
        binaries += 1;
        match check_binary(log) {
            Ok(n) => passed = passed.saturating_add(n),
            Err(reason) => bad.push(format!("{label}: {reason}")),
        }
    }
    if !bad.is_empty() {
        return Err(format!(
            "{} of {binaries} test binaries did not pass:\n{}",
            bad.len(),
            bad.join("\n")
        ));
    }
    if binaries == 0 {
        return Err("the run has no test binary".into());
    }
    if passed == 0 {
        return Err(format!("{binaries} test binaries ran, and 0 tests passed"));
    }
    Ok(passed)
}

/// The words of nextest that start the line of a test that did not pass: `FAIL [ 1.2s]
/// (3/10) ryn-core::checks books::adds`. A signal (`SIGSEGV`, `SIGABRT`) ends a test too.
const NEXTEST_FAILED: [&str; 4] = ["FAIL", "TIMEOUT", "ABORT", "LEAK-FAIL"];

/// The failed tests of a log of nextest or of `cargo test`, in their order, each once: `<binary>
/// <test>`.
///
/// - nextest: a line `FAIL [ 1.2s] (3/10) ryn-core::checks books::adds` gives `ryn-core::checks
///   books::adds` (the binary ID of nextest and the name of the test).
/// - `cargo test`: a line `test books::adds ... FAILED` at the start of the line (nextest
///   indents the same line in the output of a test) gives the binary of the last line
///   `Running … (target/debug/deps/ryn_core-0123abcd)` (`ryn_core`) and the name of the test:
///   `ryn_core books::adds`. `Doc-tests ryn_core` gives the binary `ryn_core doc`.
pub fn failed_tests(log: &str) -> Vec<String> {
    let mut binary = String::new();
    let mut found: Vec<String> = Vec::new();
    for raw in log.lines() {
        let name = match libtest_line(raw, &mut binary) {
            Some((test, "FAILED")) => Some(format!("{binary} {test}").trim().to_owned()),
            Some(_) => None,
            None => nextest_failed(raw.trim()),
        };
        if let Some(name) = name
            && !found.contains(&name)
        {
            found.push(name);
        }
    }
    found
}

/// The passed tests of a log of `cargo test` (`test books::adds ... ok`), in their order, each
/// once, in the names of [`failed_tests`]: `<binary> <test>`.
pub fn passed_tests(log: &str) -> Vec<String> {
    let mut binary = String::new();
    let mut seen = std::collections::HashSet::new();
    let mut found = Vec::new();
    for raw in log.lines() {
        if let Some((test, "ok")) = libtest_line(raw, &mut binary) {
            let name = format!("{binary} {test}").trim().to_owned();
            if seen.insert(name.clone()) {
                found.push(name);
            }
        }
    }
    found
}

/// The test binaries of a log of `cargo test` that ran to their end, in their order, each
/// once, in the names of [`failed_tests`] (`ryn_core`, `ryn_core doc`). Each run of the binary
/// in the log must pass [`run_ended`]. If one run of a name does not, the name is not in the
/// list.
pub fn ended_binaries(log: &str) -> Vec<String> {
    let mut runs: Vec<(String, Vec<&str>)> = Vec::new();
    for raw in log.lines() {
        if let Some(binary) = binary_line(raw) {
            runs.push((binary, Vec::new()));
        } else if let Some((_, lines)) = runs.last_mut() {
            lines.push(raw);
        }
    }
    let mut found: Vec<String> = Vec::new();
    for (binary, _) in &runs {
        if !found.contains(binary)
            && runs
                .iter()
                .all(|(other, lines)| other != binary || run_ended(lines))
        {
            found.push(binary.clone());
        }
    }
    found
}

/// True if `lines`, the output of one run of a test binary after its line `Running …`, show
/// that each test of the binary ran, and that the reader of the test lines ([`failed_tests`],
/// [`passed_tests`]) read each of them. A test can start a child process that writes to the
/// same output, and libtest writes each part of a line apart: a part of a child can join a
/// line of the parent, and a child test process prints its own lines `running` and `test
/// result:`. So the run ended only if each condition holds:
///
/// - The run has one line `running N tests`: a child test process prints a second one.
/// - Its last result line has `0 filtered out`.
/// - Each count of that line (passed, failed, ignored, measured) is the number of the test
///   lines with that result (`ok`, `FAILED`, `ignored`, `bench:`), as [`failed_tests`] reads
///   them (`test <name> ... <result>` at the start of the line), and their sum is `N`. A
///   joined or lost line leaves a count that the lines do not explain.
/// - Each test line is whole: its name has no ` ... ` and no `: ` (a test name has none; the
///   result line of a child gives `result: `), and its result is `ok`, `FAILED`, `ignored`,
///   `ignored, <reason>`, or `bench: …`.
pub fn run_ended(lines: &[&str]) -> bool {
    let mut running = Vec::new();
    let (mut ok, mut failed, mut ignored, mut measured) = (0u64, 0u64, 0u64, 0u64);
    let mut whole = true;
    for raw in lines {
        if let Some(count) = running_count(raw) {
            running.push(count);
            continue;
        }
        let Some((name, result)) = raw
            .strip_prefix("test ")
            .and_then(|rest| rest.rsplit_once(" ... "))
        else {
            continue;
        };
        if name.contains(" ... ") || name.contains(": ") {
            whole = false;
        }
        match result.trim_end() {
            "ok" => ok += 1,
            "FAILED" => failed += 1,
            "ignored" => ignored += 1,
            other if other.starts_with("ignored, ") => ignored += 1,
            other if other.starts_with("bench:") => measured += 1,
            _ => whole = false,
        }
    }
    let [count] = running[..] else {
        return false;
    };
    let Some(sums) = lines.iter().rev().find_map(|line| summary(line)) else {
        return false;
    };
    whole
        && sums.filtered == 0
        && (sums.passed, sums.failed, sums.ignored, sums.measured)
            == (ok, failed, ignored, measured)
        && ok + failed + ignored + measured == count
}

/// The `N` of a line `running N tests` (or `running 1 test`) of libtest, else `None`.
fn running_count(line: &str) -> Option<u64> {
    let rest = line.trim().strip_prefix("running ")?;
    let (count, word) = rest.split_once(' ')?;
    if !matches!(word, "test" | "tests") {
        return None;
    }
    count.parse().ok()
}

/// The binary of a test name of [`failed_tests`]: `ryn_core` of `ryn_core books::adds`, and
/// `ryn_core doc` of `ryn_core doc src/lib.rs - f (line 3)`. The name of a test of libtest has
/// no space.
pub fn binary_of(name: &str) -> &str {
    let mut words = name.splitn(3, ' ');
    let first = words.next().unwrap_or(name);
    match (words.next(), words.next()) {
        (Some("doc"), Some(_)) => &name[..first.len() + " doc".len()],
        _ => first,
    }
}

/// The binary that a line `Running …` or `Doc-tests …` of `cargo test` starts, else `None`.
fn binary_line(raw: &str) -> Option<String> {
    let line = raw.trim();
    if let Some(rest) = line.strip_prefix("Running ") {
        return Some(running_binary(rest));
    }
    let rest = line.strip_prefix("Doc-tests ")?;
    Some(format!("{} doc", rest.trim()))
}

/// A line of `cargo test`: a line `Running …` or `Doc-tests …` sets `binary`, and a line
/// `test <name> ... <result>` at the start of the line (nextest indents the same line in the
/// output of a test) gives the name and the result.
fn libtest_line<'a>(raw: &'a str, binary: &mut String) -> Option<(&'a str, &'a str)> {
    if let Some(started) = binary_line(raw) {
        *binary = started;
        return None;
    }
    raw.strip_prefix("test ")?.rsplit_once(" ... ")
}

/// The binary of a line `Running unittests src/lib.rs (target/debug/deps/ryn_api-0123abcd)`:
/// the file name in the parentheses without its hash (`ryn_api`).
fn running_binary(rest: &str) -> String {
    let path = rest
        .rsplit_once('(')
        .map_or(rest, |(_, p)| p.trim_end_matches(')'));
    let file = path.rsplit('/').next().unwrap_or(path);
    match file.rsplit_once('-') {
        Some((stem, hash)) if hash.chars().all(|c| c.is_ascii_hexdigit()) => stem.to_owned(),
        _ => file.to_owned(),
    }
}

/// The test of a line of nextest that names a test that did not pass, else `None`.
fn nextest_failed(line: &str) -> Option<String> {
    let (word, rest) = line.split_once(" [")?;
    let word = word.trim();
    if !NEXTEST_FAILED.contains(&word) && !word.starts_with("SIG") {
        return None;
    }
    let (_, rest) = rest.split_once(']')?;
    let rest = rest.trim_start();
    let rest = match rest.strip_prefix('(') {
        Some(counted) => counted.split_once(')')?.1.trim_start(),
        None => rest,
    };
    (rest.split_whitespace().count() >= 2).then(|| rest.to_owned())
}

#[cfg(test)]
#[path = "log_tests.rs"]
mod tests;
