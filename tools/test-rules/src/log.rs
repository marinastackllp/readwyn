use crate::SKIP_PREFIX;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Summary {
    pub ok: bool,
    pub passed: u64,
    pub failed: u64,
    pub ignored: u64,
    pub measured: u64,
    pub filtered: u64,
}

impl Summary {
    fn whole(&self, count: u64) -> bool {
        self.filtered == 0 && self.ran() == count
    }

    fn ran(&self) -> u64 {
        self.passed + self.failed + self.ignored + self.measured
    }
}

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

pub fn is_skip_line(line: &str) -> bool {
    let line = line.trim();
    line.starts_with(SKIP_PREFIX) || line.contains(&format!(": {SKIP_PREFIX}"))
}

pub fn exit_status(log: &str) -> Option<&str> {
    log.lines()
        .rev()
        .find_map(|l| l.trim().strip_prefix("EXIT:"))
        .map(str::trim)
}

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

pub fn check_target(log: &str) -> Result<u64, String> {
    match check_binary(log)? {
        0 => Err("0 tests passed: the binary ran nothing".into()),
        passed => Ok(passed),
    }
}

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

const NEXTEST_FAILED: [&str; 6] = [
    "FAIL",
    "FAIL + LEAK",
    "LEAK-FAIL",
    "XFAIL",
    "TIMEOUT",
    "ABORT",
];

pub fn failed_tests(log: &str) -> Vec<String> {
    let mut binary = String::new();
    let mut found: Vec<String> = Vec::new();
    let mut runs = runs(log).into_iter();
    let mut passed = false;
    for raw in log.lines() {
        if binary_line(raw).is_some() {
            passed = runs
                .next()
                .is_some_and(|(one, lines)| each_test_passed(&one, before_nextest(&lines)));
        }
        let name = match libtest_line(raw, &mut binary) {
            // The child test process of a test that passed can fail.
            Some((test, "FAILED")) if !passed => Some(format!("{binary} {test}").trim().to_owned()),
            Some(_) => None,
            None => nextest_failed(raw),
        };
        if let Some(name) = name
            && !found.contains(&name)
        {
            found.push(name);
        }
    }
    found
}

fn before_nextest<'a, 'b>(lines: &'b [&'a str]) -> &'b [&'a str] {
    let start = lines
        .iter()
        .position(|line| line.trim_start().starts_with("Nextest run ID "));
    &lines[..start.unwrap_or(lines.len())]
}

pub fn passed_tests(log: &str) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    let mut found = Vec::new();
    for (binary, lines) in runs(log) {
        if !passes_count(&binary, &lines) {
            continue;
        }
        for line in lines {
            if let Some((test, "ok")) = result_line(line) {
                let name = format!("{binary} {test}");
                if seen.insert(name.clone()) {
                    found.push(name);
                }
            }
        }
    }
    found
}

/// Cargo names each binary that did not exit with 0. In the others each test passed, so a line of a
/// child test process hides no failure there.
fn passes_count(binary: &str, lines: &[&str]) -> bool {
    let faults: Vec<&&str> = lines
        .iter()
        .filter(|line| line.contains(RERUN) || aborts(line))
        .collect();
    let only_failed = || faults.iter().all(|line| line.contains(RERUN));
    if is_doc(binary) {
        return doctest_results(lines).is_some_and(|results| {
            if results.iter().all(|sums| sums.ok) {
                faults.is_empty()
            } else {
                only_failed()
            }
        });
    }
    let running: Vec<u64> = lines
        .iter()
        .filter_map(|line| running_count(line))
        .collect();
    let results: Vec<Summary> = lines.iter().filter_map(|line| summary(line)).collect();
    match (&running[..], &results[..]) {
        ([count, ..], [.., sums]) if sums.ok && faults.is_empty() => sums.whole(*count),
        ([count], [sums]) if !sums.ok => sums.whole(*count) && only_failed(),
        _ => false,
    }
}

fn each_test_passed(binary: &str, lines: &[&str]) -> bool {
    if is_doc(binary) {
        return binary_ended(binary, lines);
    }
    let last = lines.iter().rev().find_map(|line| summary(line));
    passes_count(binary, lines) && last.is_some_and(|sums| sums.ok)
}

fn is_doc(binary: &str) -> bool {
    binary.ends_with(" doc")
}

/// From edition 2024, rustdoc runs the doctests of one crate in two runs of libtest: the merged
/// ones, then the others, such as `compile_fail`. `None` if a run has no whole result of its own.
fn doctest_results(lines: &[&str]) -> Option<Vec<Summary>> {
    let mut results = Vec::new();
    let mut open = None;
    for line in lines {
        if let Some(count) = running_count(line) {
            if open.replace(count).is_some() {
                return None;
            }
        } else if let Some(sums) = summary(line) {
            if !sums.whole(open.take()?) {
                return None;
            }
            results.push(sums);
        }
    }
    (open.is_none() && !results.is_empty()).then_some(results)
}

fn runs(log: &str) -> Vec<(String, Vec<&str>)> {
    let mut runs: Vec<(String, Vec<&str>)> = Vec::new();
    for raw in log.lines() {
        if let Some(binary) = binary_line(raw) {
            runs.push((binary, Vec::new()));
        } else if let Some((_, lines)) = runs.last_mut() {
            lines.push(raw);
        }
    }
    runs
}

/// `log` holds both streams of cargo in the order of their writes: the line of cargo about a failed
/// binary follows the lines of that binary.
pub fn crashed_binaries(log: &str) -> Vec<(String, Vec<&str>)> {
    runs(log)
        .into_iter()
        .filter(|(_, lines)| crashed(lines))
        .collect()
}

fn crashed(lines: &[&str]) -> bool {
    let named = |line: &&str| line.contains(RERUN);
    let Some(end) = lines.iter().rposition(named) else {
        return false;
    };
    let (run, cargo) = lines.split_at(end);
    let counts: Vec<u64> = run.iter().filter_map(|line| running_count(line)).collect();
    let tests_failed = run.iter().filter_map(|line| summary(line)).any(|sums| {
        // A child test process runs one test of its binary and filters out the others.
        sums.failed > 0 && sums.filtered == 0 && counts.contains(&sums.ran())
    });
    // Cargo gives the exit status of a binary only if it is not the one of a failed test.
    !tests_failed
        || cargo
            .iter()
            .any(|line| line.contains("process didn't exit successfully"))
}

pub fn ended_binaries(log: &str) -> Vec<String> {
    let runs = runs(log);
    let mut found: Vec<String> = Vec::new();
    for (binary, _) in &runs {
        if !found.contains(binary)
            && runs
                .iter()
                .all(|(other, lines)| other != binary || binary_ended(other, lines))
        {
            found.push(binary.clone());
        }
    }
    found
}

fn binary_ended(binary: &str, lines: &[&str]) -> bool {
    if !is_doc(binary) {
        return run_ended(lines);
    }
    doctest_results(lines).is_some_and(|results| results.iter().all(|sums| sums.ok))
        && !lines
            .iter()
            .any(|line| line.contains(RERUN) || aborts(line))
}

/// Cargo also writes `error: doctest failed, to rerun pass`.
const RERUN: &str = "test failed, to rerun pass";

const ABORT_LINES: [&str; 4] = [
    "error: test failed",
    "process didn't exit successfully",
    "fatal runtime error",
    "has overflowed its stack",
];

/// The lines of the tests are no proof: a test can start a child that writes to the same output,
/// and a part of its line can join, hide, or replace a line of the parent. Only the count of
/// libtest is.
/// A second line `running N tests` is of a child test process.
/// The caller also demands the exit status 0: the lines of cargo and of the tests come through two
/// streams, so their order is not reliable.
pub fn run_ended(lines: &[&str]) -> bool {
    let running: Vec<u64> = lines
        .iter()
        .filter_map(|line| running_count(line))
        .collect();
    let results: Vec<Summary> = lines.iter().filter_map(|line| summary(line)).collect();
    let ([count], [sums]) = (&running[..], &results[..]) else {
        return false;
    };
    sums.ok
        && sums.failed == 0
        && sums.filtered == 0
        && sums.ran() == *count
        && !lines.iter().any(|line| aborts(line))
}

fn aborts(line: &str) -> bool {
    ABORT_LINES.iter().any(|abort| line.contains(abort))
}

fn running_count(line: &str) -> Option<u64> {
    let rest = line.trim().strip_prefix("running ")?;
    let (count, word) = rest.split_once(' ')?;
    if !matches!(word, "test" | "tests") {
        return None;
    }
    count.parse().ok()
}

pub fn binary_of(name: &str) -> &str {
    let mut words = name.splitn(3, ' ');
    let first = words.next().unwrap_or(name);
    match (words.next(), words.next()) {
        (Some("doc"), Some(_)) => &name[..first.len() + " doc".len()],
        _ => first,
    }
}

fn binary_line(raw: &str) -> Option<String> {
    let line = raw.trim();
    if let Some(rest) = line.strip_prefix("Running ") {
        return Some(running_binary(rest));
    }
    let rest = line.strip_prefix("Doc-tests ")?;
    Some(format!("{} doc", rest.trim()))
}

/// No trim: nextest indents the same line in the output of a test.
fn libtest_line<'a>(raw: &'a str, binary: &mut String) -> Option<(&'a str, &'a str)> {
    if let Some(started) = binary_line(raw) {
        *binary = started;
        return None;
    }
    result_line(raw)
}

/// A part of a line of a child test process can stand before the line of the parent. `test (` and
/// `test -` are in a name: `src/a.rs - test (line 3)`, `a::the_test - should panic`.
fn result_line(raw: &str) -> Option<(&str, &str)> {
    let (joined, result) = raw.strip_prefix("test ")?.rsplit_once(" ... ")?;
    let name = joined
        .rmatch_indices("test ")
        .map(|(at, start)| &joined[at + start.len()..])
        .find(|name| !name.starts_with(['(', '-']))
        .unwrap_or(joined);
    Some((name, result))
}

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

pub fn nextest_failed(line: &str) -> Option<String> {
    let (word, rest) = line.trim().split_once(" [")?;
    let word = word.trim();
    if !NEXTEST_FAILED.contains(&word)
        && !word.starts_with("SIG")
        && !word.starts_with("ABORT SIG ")
    {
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

pub fn test_output(log: &str, test: &str) -> Vec<String> {
    let lines: Vec<&str> = log.lines().collect();
    if let Some(start) = lines
        .iter()
        .position(|l| is_result_line(l) && l.trim_end().ends_with(test))
    {
        block(&lines[start..], |line| {
            is_result_line(line) || line.trim_start().starts_with('─')
        })
    } else {
        cargo_test_output(&lines, test)
    }
}

/// `cargo test` prints the blocks of a binary after the results of its tests.
fn cargo_test_output(lines: &[&str], test: &str) -> Vec<String> {
    let mut binary = String::new();
    let failed = lines.iter().enumerate().find_map(|(at, line)| {
        let (name, result) = libtest_line(line, &mut binary)?;
        (result == "FAILED" && format!("{binary} {name}").trim() == test).then_some((at, name))
    });
    let Some((at, name)) = failed else {
        return Vec::new();
    };
    let name = TEST_MODES
        .iter()
        .find_map(|mode| name.strip_suffix(mode))
        .unwrap_or(name);
    lines[at..]
        .iter()
        .position(|line| failed_block(line) == Some(name))
        .map(|start| failed_test_block(&lines[at + start..]))
        .unwrap_or_default()
}

/// libtest prints them in the line of the result, and not in the header of the block.
const TEST_MODES: [&str; 3] = [" - should panic", " - compile fail", " - compile"];

pub fn failed_block(line: &str) -> Option<&str> {
    line.strip_prefix("---- ")?.strip_suffix(" stdout ----")
}

fn failed_test_block(lines: &[&str]) -> Vec<String> {
    block(lines, |line| {
        failed_block(line).is_some() || line.starts_with("failures:")
    })
}

pub fn failed_test_blocks(log: &str) -> Vec<String> {
    let lines: Vec<&str> = log.lines().collect();
    (0..lines.len())
        .filter(|at| failed_block(lines[*at]).is_some())
        .flat_map(|at| failed_test_block(&lines[at..]))
        .collect()
}

const MOST_BLOCK_LINES: usize = 60;

fn block(lines: &[&str], ends: impl Fn(&str) -> bool) -> Vec<String> {
    let Some((header, rest)) = lines.split_first() else {
        return Vec::new();
    };
    let mut out: Vec<String> = std::iter::once(header.trim())
        .chain(rest.iter().copied().take_while(|line| !ends(line)))
        .take(MOST_BLOCK_LINES)
        .map(str::to_owned)
        .collect();
    while out.last().is_some_and(|l| l.trim().is_empty()) {
        out.pop();
    }
    out
}

pub fn is_result_line(line: &str) -> bool {
    nextest_failed(line).is_some()
        || line.trim_start().split_once(" [").is_some_and(|(word, _)| {
            word == "Summary"
                || (!word.is_empty() && word.chars().all(|c| c.is_ascii_uppercase() || c == '-'))
        })
}

#[cfg(test)]
#[path = "log_tests.rs"]
mod tests;
