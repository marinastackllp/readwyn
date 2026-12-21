//! `ryn-test-log`: judges the logs of test binaries with the rule of
//! [`ryn_test_rules::log`]. `tools/readwyn-vm test` and `tools/readwyn-linux test` run it on
//! the log of each binary (`docs/build-and-test.md`, "Checks that ran nothing").

use std::process::ExitCode;

use ryn_test_rules::log;

const USAGE: &str = "\
ryn-test-log target LOG...   each LOG passes: EXIT:0, a result line of libtest that is ok,
                             at least 1 test passed, and no skip line
ryn-test-log run LOG...      the logs of one run of many binaries: each LOG passes with 0
                             or more tests, and the run passed at least 1 test

Each LOG is the output of one test binary, followed by the line EXIT:<status>. The program
prints one line for each LOG and exits with 1 if a LOG does not pass.";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((mode, logs)) = args.split_first() else {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    };
    if logs.is_empty() || !matches!(mode.as_str(), "target" | "run") {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let mut texts = Vec::new();
    for path in logs {
        match std::fs::read_to_string(path) {
            Ok(text) => texts.push((path.as_str(), text)),
            Err(e) => {
                eprintln!("{path}: {e}");
                return ExitCode::FAILURE;
            }
        }
    }
    let mut failed = false;
    if mode == "target" {
        for (path, text) in &texts {
            match log::check_target(text) {
                Ok(passed) => println!("{path}: {passed} tests passed"),
                Err(reason) => {
                    println!("{path}: FAILED: {reason}");
                    failed = true;
                }
            }
        }
    } else {
        match log::check_run(texts.iter().map(|(p, t)| (*p, t.as_str()))) {
            Ok(passed) => println!("{} test binaries: {passed} tests passed", texts.len()),
            Err(reason) => {
                println!("FAILED: {reason}");
                failed = true;
            }
        }
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}
