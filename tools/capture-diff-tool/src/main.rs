//! `ryn-capture-diff`: compares the captures of the screens with the last approved captures
//! (`docs/platforms/vm-linux.md`, "The comparison with the approved captures"). `tools/capture-diff`
//! starts it from the root of the repository.

use ryn_capture_diff::{DEFAULT_MIN_PIXELS, DEFAULT_THRESHOLD, Options, Verdict};
use std::path::PathBuf;
use std::process::ExitCode;

const APPROVED: &str = "target/approved-captures";
const NEW: &str = "target/linux-box-captures";

fn usage() -> String {
    format!(
        "\
usage: ryn-capture-diff compare [APPROVED NEW] [--out DIFF] [--threshold N] [--min-pixels N]
       ryn-capture-diff approve [NEW APPROVED [SCREEN...]]

compare   compares each PNG of NEW with the PNG of the same name in APPROVED, and prints
          one line for each screen: same, new, size (other dimensions), or changed with
          the count of changed pixels, the changed area, and the path of a diff PNG in
          DIFF (default NEW/diff). A line of a screen that differs ends with the PNG to
          read. Exit status: 0 if every screen is same, 1 if a screen differs, 2 on an
          error.
          --threshold N   a pixel changed only if a channel differs by more than N
                          (0 to 255, default {DEFAULT_THRESHOLD})
          --min-pixels N  a screen changed only if more than N pixels changed
                          (default {DEFAULT_MIN_PIXELS})
approve   copies the named captures (THEME-SCREEN, with or without .png), or every
          capture of NEW, into APPROVED.

Without the folders, APPROVED is {APPROVED} and NEW is {NEW}.
"
    )
}

fn number<T: std::str::FromStr>(flag: &str, value: Option<String>) -> Result<T, String> {
    value
        .as_deref()
        .and_then(|v| v.parse().ok())
        .ok_or_else(|| format!("{flag} needs a number in its range"))
}

fn folders(
    mut words: Vec<String>,
    first: &str,
    second: &str,
) -> Result<(PathBuf, PathBuf, Vec<String>), String> {
    match words.len() {
        0 => Ok((first.into(), second.into(), words)),
        1 => Err("give both folders or none".into()),
        _ => {
            let rest = words.split_off(2);
            Ok((PathBuf::from(&words[0]), PathBuf::from(&words[1]), rest))
        }
    }
}

fn compare(args: Vec<String>) -> Result<bool, String> {
    let mut options = Options::default();
    let mut out = None;
    let mut words = Vec::new();
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" => out = Some(PathBuf::from(args.next().ok_or("--out needs a folder")?)),
            "--threshold" => options.threshold = number("--threshold", args.next())?,
            "--min-pixels" => options.min_pixels = number("--min-pixels", args.next())?,
            flag if flag.starts_with("--") => return Err(format!("unknown option {flag}")),
            _ => words.push(arg),
        }
    }
    let (approved, new, rest) = folders(words, APPROVED, NEW)?;
    if !rest.is_empty() {
        return Err("compare takes two folders".into());
    }
    let out = out.unwrap_or_else(|| new.join("diff"));
    let reports = ryn_capture_diff::compare(&approved, &new, &out, &options)?;
    let mut same = 0;
    for report in &reports {
        println!("{}", ryn_capture_diff::line(report));
        if report.verdict == Verdict::Same {
            same += 1;
        }
    }
    let differ = reports.len() - same;
    println!("{} screens: {same} same, {differ} differ", reports.len());
    Ok(differ == 0)
}

fn approve(args: Vec<String>) -> Result<(), String> {
    let (new, approved, names) = folders(args, NEW, APPROVED)?;
    for name in ryn_capture_diff::approve(&new, &approved, &names)? {
        println!("approved {name}");
    }
    Ok(())
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let command = if args.is_empty() {
        String::new()
    } else {
        args.remove(0)
    };
    let result = match command.as_str() {
        "compare" => compare(args),
        "approve" => approve(args).map(|()| true),
        "-h" | "--help" | "help" => {
            print!("{}", usage());
            return ExitCode::SUCCESS;
        }
        _ => Err(usage()),
    };
    match result {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(error) => {
            eprintln!("ryn-capture-diff: {error}");
            ExitCode::from(2)
        }
    }
}
