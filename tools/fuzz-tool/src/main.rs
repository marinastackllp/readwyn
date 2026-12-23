//! Builds and runs the fuzz targets of the parsers (`fuzz/<crate>/`), and minimizes their
//! artifacts. `docs/information/build-and-test.md`, "Write a test: its file and its name",
//! tells what to do with a minimized input. `tools/fuzz` starts this program.
//!
//! A run reads and grows `fuzz/<crate>/corpus/<target>/` and writes each crash,
//! timeout, or out-of-memory input to `fuzz/<crate>/artifacts/<target>/`. Both
//! folders are ignored. libFuzzer exits with 77 for a crash and 70 for a timeout. A timeout
//! of a run beside other work can be a slow input and not a hang: run the input alone
//! (`tools/fuzz run CRATE TARGET 0 ARTIFACT`) before you call it a hang.
//!
//! `run-all` fails if it finds no target, if a target has no binary, if a target crashes
//! (it exits with a status other than 0, or it writes a new artifact), or if a run cannot
//! start. At the end it prints a count of each result.
//!
//! The program never deletes a file. It overwrites only its own logs and scratch files.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use sha1::{Digest, Sha1};

const USAGE: &str = "\
tools/fuzz build [CRATE...]          build the fuzz targets of each CRATE (default: every
                                     fuzz crate of fuzz/) with nightly cargo-fuzz into
                                     target/fuzz; the log of each crate is
                                     target/fuzz/logs/build-<crate>.log
tools/fuzz run CRATE TARGET [SECS] [LIBFUZZER-ARGS...]
                                     run one target for SECS seconds (default 120) on its
                                     corpus, in the foreground; with SECS 0 and an input
                                     file, run only that input
tools/fuzz run-all [SECS] [JOBS]     run every target for SECS seconds (default 120), JOBS
                                     at one time (default 8), each with one job; the log of
                                     each target is target/fuzz/runs/<target>.log; fails
                                     if there is no target, if a target has no binary, or
                                     if a target crashes or writes a new artifact
tools/fuzz tmin                      minimize each new artifact of
                                     fuzz/<crate>/artifacts/<target>/ into
                                     crates/<crate>/tests/fixtures/fuzz/

Seed a new corpus with real files of corpus/ (of the private files, tools/private-files
path) and of the fixtures of the crate. A minimized input that is a changed copy of a book
goes to the same path of the private repository, not into git.";

const OUT: &str = "target/fuzz";
/// The repository root as a path prefix: `main` enters the root, so it is the current
/// folder. A test gives another root.
const REPO_ROOT: &str = "";
/// The limits of one run of a target.
const RUN_LIMITS: [&str; 2] = ["-rss_limit_mb=2048", "-timeout=10"];
const TMIN_TIME: Duration = Duration::from_secs(300);

fn main() -> ExitCode {
    let repo = ryn_test_rules::tree::tool_root();
    if let Err(e) = std::env::set_current_dir(&repo) {
        eprintln!("cannot enter {}: {e}", repo.display());
        return ExitCode::FAILURE;
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let rest = args.get(1..).unwrap_or(&[]);
    let result = match args.first().map(String::as_str) {
        Some("build") => build(rest),
        Some("run") => run(rest),
        Some("run-all") => run_all(rest),
        Some("tmin") => tmin(),
        Some("-h" | "--help" | "help") => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn fuzz_crates() -> Vec<String> {
    let mut crates: Vec<String> = fs::read_dir("fuzz")
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().join("Cargo.toml").is_file())
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    crates.sort();
    crates
}

fn targets() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for c in fuzz_crates() {
        let dir = PathBuf::from(format!("fuzz/{c}/fuzz_targets"));
        for entry in fs::read_dir(&dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|e| e == "rs")
                && let Some(t) = path.file_stem().and_then(|s| s.to_str())
            {
                out.push((c.clone(), t.to_owned()));
            }
        }
    }
    out.sort();
    out
}

/// The folder of the fuzz binaries: `target/fuzz/<host triple>/release`.
fn bin_dir() -> Result<PathBuf, String> {
    let out = Command::new("rustup")
        .args(["run", "nightly", "rustc", "-vV"])
        .output()
        .map_err(|e| format!("rustup run nightly rustc: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout);
    let host = text
        .lines()
        .find_map(|l| l.strip_prefix("host: "))
        .ok_or("rustc -vV names no host")?;
    Ok(PathBuf::from(format!("{OUT}/{host}/release")))
}

fn build(crates: &[String]) -> Result<(), String> {
    let crates = if crates.is_empty() {
        fuzz_crates()
    } else {
        crates.to_vec()
    };
    let logs = PathBuf::from(format!("{OUT}/logs"));
    fs::create_dir_all(&logs).map_err(|e| e.to_string())?;
    // sevenz-rust2 also builds a cdylib. The cdylib does not link with the libFuzzer
    // instrumentation (undefined _sancov symbols), and nothing loads it: let the linker
    // leave those symbols open. -s none: no address sanitizer (the parsers are safe Rust;
    // debug assertions and overflow checks stay on).
    let flags = if cfg!(target_os = "macos") {
        "-Clink-arg=-Wl,-undefined,dynamic_lookup"
    } else {
        ""
    };
    let mut failed = false;
    for c in &crates {
        if !Path::new(&format!("fuzz/{c}/Cargo.toml")).is_file() {
            eprintln!("{c}: no fuzz/{c}/Cargo.toml");
            failed = true;
            continue;
        }
        let log_path = logs.join(format!("build-{c}.log"));
        let log = fs::File::create(&log_path).map_err(|e| e.to_string())?;
        let start = Instant::now();
        let status = Command::new("cargo")
            .args(["+nightly", "fuzz", "build", "-s", "none", "--fuzz-dir"])
            .arg(format!("fuzz/{c}"))
            .args(["--target-dir", OUT])
            .env("RUSTFLAGS", flags)
            .stdout(log.try_clone().map_err(|e| e.to_string())?)
            .stderr(log)
            .status()
            .map_err(|e| format!("cargo fuzz build: {e}"))?;
        println!(
            "{c} exit={} {}s log={}",
            status.code().unwrap_or(-1),
            start.elapsed().as_secs(),
            log_path.display()
        );
        if !status.success() {
            let text = fs::read_to_string(&log_path).unwrap_or_default();
            for line in text.lines().filter(|l| l.starts_with("error")).take(20) {
                eprintln!("{line}");
            }
            failed = true;
        }
    }
    if failed {
        Err("a fuzz crate did not build".into())
    } else {
        Ok(())
    }
}

/// The folder `fuzz/<c>/<kind>/<t>` under `root`, the repository root.
fn run_folder(root: &Path, kind: &str, c: &str, t: &str) -> PathBuf {
    root.join(format!("fuzz/{c}/{kind}/{t}"))
}

fn run_args(root: &Path, c: &str, t: &str) -> Vec<String> {
    let mut args: Vec<String> = RUN_LIMITS.iter().map(|a| a.to_string()).collect();
    let artifacts = run_folder(root, "artifacts", c, t);
    args.push(format!("-artifact_prefix={}/", artifacts.display()));
    args
}

fn make_run_folders(root: &Path, c: &str, t: &str) -> Result<(), String> {
    for kind in ["corpus", "artifacts"] {
        let dir = run_folder(root, kind, c, t);
        fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    Ok(())
}

fn run(args: &[String]) -> Result<(), String> {
    let [c, t, rest @ ..] = args else {
        return Err(USAGE.into());
    };
    let (secs, extra) = match rest.split_first() {
        Some((secs, extra)) => (secs.as_str(), extra),
        None => ("120", rest),
    };
    if !Path::new(&format!("fuzz/{c}/fuzz_targets/{t}.rs")).is_file() {
        return Err(format!("no target fuzz/{c}/fuzz_targets/{t}.rs"));
    }
    let bin = bin_dir()?.join(t);
    if !bin.is_file() {
        return Err(format!(
            "no binary {}: run tools/fuzz build {c}",
            bin.display()
        ));
    }
    let root = Path::new(REPO_ROOT);
    make_run_folders(root, c, t)?;
    let mut command = Command::new(&bin);
    // With SECS 0 and an input file, the binary only runs that input.
    if !extra.first().is_some_and(|a| Path::new(a).is_file()) {
        command.arg(run_folder(root, "corpus", c, t));
    }
    command.args(run_args(root, c, t));
    if secs != "0" {
        command.arg(format!("-max_total_time={secs}"));
    }
    let status = command
        .args(extra)
        .status()
        .map_err(|e| format!("{}: {e}", bin.display()))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{t} exit={}", status.code().unwrap_or(-1)))
    }
}

fn count_files(dir: &Path) -> usize {
    fs::read_dir(dir).map(|d| d.count()).unwrap_or(0)
}

/// The result of the run of one target by `run-all`.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Outcome {
    /// The run exited with 0 and wrote no new artifact.
    Clean,
    /// The run exited with another status (libFuzzer: 77 for a crash, 70 for a timeout,
    /// another code for out of memory; -1 for a signal), or it wrote new artifacts.
    Crash { code: i32, new_artifacts: usize },
    /// The target has no binary in the folder of the fuzz binaries.
    NoBinary,
    /// The run could not start: a folder, the log, or the binary failed.
    Error(String),
}

impl Outcome {
    /// The outcome of a run that ended with the exit `code` and wrote `new_artifacts`.
    fn of_run(code: i32, new_artifacts: usize) -> Self {
        if code == 0 && new_artifacts == 0 {
            Self::Clean
        } else {
            Self::Crash {
                code,
                new_artifacts,
            }
        }
    }

    /// The line that `run-all` prints for target `t` of crate `c`.
    fn line(&self, c: &str, t: &str) -> String {
        match self {
            Self::Clean => format!("{c} {t} exit=0 new-artifacts=0"),
            Self::Crash {
                code,
                new_artifacts,
            } => format!("{c} {t} exit={code} new-artifacts={new_artifacts}"),
            Self::NoBinary => format!("{c} {t} NOBINARY (run tools/fuzz build {c})"),
            Self::Error(e) => format!("{c} {t} {e}"),
        }
    }
}

/// The count of each result of a run of `run-all`. It is an error if there is no outcome,
/// or if an outcome is not clean.
fn tally(outcomes: &[Outcome]) -> Result<String, String> {
    if outcomes.is_empty() {
        return Err("run-all: no fuzz target in fuzz/<crate>/fuzz_targets/".into());
    }
    let (mut clean, mut crashed, mut no_binary, mut errors) = (0, 0, 0, 0);
    for outcome in outcomes {
        match outcome {
            Outcome::Clean => clean += 1,
            Outcome::Crash { .. } => crashed += 1,
            Outcome::NoBinary => no_binary += 1,
            Outcome::Error(_) => errors += 1,
        }
    }
    let n = outcomes.len();
    let noun = if n == 1 { "target" } else { "targets" };
    let summary = format!(
        "run-all: {n} {noun}: {clean} clean, {crashed} crashed, {no_binary} without a binary, \
         {errors} errors"
    );
    if clean == n {
        Ok(summary)
    } else {
        Err(summary)
    }
}

fn run_all(args: &[String]) -> Result<(), String> {
    let secs = args.first().map(String::as_str).unwrap_or("120");
    let jobs: usize = args
        .get(1)
        .map(|j| j.parse().map_err(|_| format!("JOBS is not a number: {j}")))
        .transpose()?
        .unwrap_or(8);
    let targets = targets();
    if targets.is_empty() {
        return tally(&[]).map(drop);
    }
    let bin = bin_dir()?;
    let runs = PathBuf::from(format!("{OUT}/runs"));
    fs::create_dir_all(&runs).map_err(|e| format!("{}: {e}", runs.display()))?;
    let summary = run_targets(Path::new(REPO_ROOT), &bin, &runs, secs, jobs, targets)?;
    println!("{summary}");
    Ok(())
}

/// Runs each of `targets` for `secs` seconds, `jobs` at one time, with the binaries of
/// `bin`, the logs in `runs`, and the corpus and artifacts under `root`. Prints the line of
/// each target and gives the tally of the outcomes.
fn run_targets(
    root: &Path,
    bin: &Path,
    runs: &Path,
    secs: &str,
    jobs: usize,
    targets: Vec<(String, String)>,
) -> Result<String, String> {
    let queue = Mutex::new(targets);
    let outcomes = Mutex::new(Vec::new());
    // A thread that panics while it holds a lock leaves the data whole: take it.
    let next = || queue.lock().unwrap_or_else(|e| e.into_inner()).pop();
    std::thread::scope(|scope| {
        for _ in 0..jobs.max(1) {
            scope.spawn(|| {
                while let Some((c, t)) = next() {
                    let outcome = run_one(root, bin, runs, secs, &c, &t);
                    println!("{}", outcome.line(&c, &t));
                    outcomes
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .push(outcome);
                }
            });
        }
    });
    tally(&outcomes.into_inner().unwrap_or_else(|e| e.into_inner()))
}

/// Runs target `t` of crate `c` once, with the corpus and the artifacts under `root`.
fn run_one(root: &Path, bin: &Path, runs: &Path, secs: &str, c: &str, t: &str) -> Outcome {
    if let Err(e) = make_run_folders(root, c, t) {
        return Outcome::Error(format!("cannot make its folders: {e}"));
    }
    let binary = bin.join(t);
    if !binary.is_file() {
        return Outcome::NoBinary;
    }
    let artifacts = run_folder(root, "artifacts", c, t);
    let before = count_files(&artifacts);
    let log_path = runs.join(format!("{t}.log"));
    let log = match fs::File::create(&log_path).and_then(|l| Ok((l.try_clone()?, l))) {
        Ok(log) => log,
        Err(e) => {
            return Outcome::Error(format!("cannot write its log {}: {e}", log_path.display()));
        }
    };
    let status = Command::new(&binary)
        .arg(run_folder(root, "corpus", c, t))
        .arg(format!("-max_total_time={secs}"))
        .args(run_args(root, c, t))
        .arg("-print_final_stats=1")
        .stdin(Stdio::null())
        .stdout(log.0)
        .stderr(log.1)
        .status();
    let code = match status {
        Ok(s) => s.code().unwrap_or(-1),
        Err(e) => return Outcome::Error(format!("{}: {e}", binary.display())),
    };
    let new = count_files(&artifacts).saturating_sub(before);
    Outcome::of_run(code, new)
}

fn tmin() -> Result<(), String> {
    let bin = bin_dir()?;
    let scratch = PathBuf::from(format!("{OUT}/tmin"));
    fs::create_dir_all(&scratch).map_err(|e| e.to_string())?;
    for c in fuzz_crates() {
        let root = PathBuf::from(format!("fuzz/{c}/artifacts"));
        let mut artifacts: Vec<PathBuf> = fs::read_dir(&root)
            .into_iter()
            .flatten()
            .flatten()
            .flat_map(|t| fs::read_dir(t.path()).into_iter().flatten().flatten())
            .map(|a| a.path())
            .filter(|a| a.is_file())
            .collect();
        artifacts.sort();
        for artifact in artifacts {
            println!("{}", minimize(&bin, &scratch, &c, &artifact)?);
        }
    }
    Ok(())
}

fn minimize(bin: &Path, scratch: &Path, c: &str, artifact: &Path) -> Result<String, String> {
    let t = artifact
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    let name = artifact
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    let kind = name.split('-').next().unwrap_or("crash");
    let bytes = fs::read(artifact).map_err(|e| format!("{}: {e}", artifact.display()))?;
    // The name holds the SHA-1 prefix of the artifact, so a known artifact is not done again.
    let hash = hex::encode(Sha1::digest(&bytes));
    let fixtures = PathBuf::from(format!("crates/{c}/tests/fixtures/fuzz"));
    let dest = fixtures.join(format!("{t}-{kind}-{}", &hash[..12]));
    // A minimized input that is a changed copy of a book is a private file, at the same path.
    let private = ryn_test_rules::private::folder().is_ok_and(|f| f.join(&dest).is_file());
    if dest.is_file() || private {
        return Ok(format!("{c} {t} {kind} {} (known)", dest.display()));
    }
    let binary = bin.join(t);
    if !binary.is_file() {
        return Ok(format!(
            "{c} {t} {kind} NOBINARY (run tools/fuzz build {c})"
        ));
    }
    fs::create_dir_all(&fixtures).map_err(|e| e.to_string())?;
    let min = scratch.join(format!("min-{t}"));
    fs::write(&min, b"").map_err(|e| e.to_string())?;
    let log = fs::File::create(scratch.join(format!("tmin-{t}.log"))).map_err(|e| e.to_string())?;
    let log_err = log.try_clone().map_err(|e| e.to_string())?;
    let mut child = Command::new(&binary)
        .arg(artifact)
        .args(["-minimize_crash=1", "-runs=3000"])
        .args(RUN_LIMITS)
        .arg(format!("-exact_artifact_path={}", min.display()))
        .stdin(Stdio::null())
        .stdout(log)
        .stderr(log_err)
        .spawn()
        .map_err(|e| format!("{}: {e}", binary.display()))?;
    let start = Instant::now();
    while child.try_wait().map_err(|e| e.to_string())?.is_none() {
        if start.elapsed() > TMIN_TIME {
            let _ = child.kill();
            let _ = child.wait();
            break;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    // An input that does not minimize (often a timeout) goes in as it is.
    let minimized = fs::read(&min).unwrap_or_default();
    let keep = if minimized.is_empty() {
        &bytes
    } else {
        &minimized
    };
    fs::write(&dest, keep).map_err(|e| format!("{}: {e}", dest.display()))?;
    Ok(format!("{c} {t} {kind} {} {}B", dest.display(), keep.len()))
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
