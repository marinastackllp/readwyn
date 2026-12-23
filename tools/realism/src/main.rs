//! Scores screenshots of the 3D library for realism with a vision model.
//!
//! The vision model is the `claude` CLI on this Mac (`claude -p` with only the Read tool).
//! `REALISM_MODEL` chooses the model (default: the pinned judge, [`ryn_realism::MODEL`]), and
//! `REALISM_RUNS` chooses the number of runs (default 3).
//! `docs/information/3d-library.md`, "Realism scores", names the baseline of the app.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "\
Scores screenshots of the 3D library for realism with a vision model.

    ryn-realism fetch
        Downloads the reference photographs of tools/realism/references.json into
        .design-cache/realism/refs/.
    ryn-realism score OUT.json SHOT.png [SHOT.png ...]
        Scores each screenshot against tools/realism/rubric.md and the reference photographs.
        Writes OUT.json: {\"<shot name>\": {\"light\": 8, ..., \"notes\": \"...\"}}. Each part is
        the median of REALISM_RUNS runs.
    ryn-realism check SCORES.json BASELINE.json
        Fails if a part of a screenshot scores more than 1 below its baseline score (the noise
        of the model for one screenshot). Prints how many parts reach the target of 8.

The vision model is the `claude` CLI on this Mac (`claude -p` with only the Read tool). Set
REALISM_MODEL to choose the model (default: the pinned judge, claude-opus-5-6) and REALISM_RUNS
to choose the number of runs (default 3).
docs/information/3d-library.md, \"Realism scores\", names the baseline of the app.";

fn check(scores: &Path, baseline: &Path) -> ryn_realism::Result<ExitCode> {
    let scores = match ryn_realism::read_json(scores)? {
        serde_json::Value::Object(map) => map,
        _ => return Err(format!("{} is not an object", scores.display())),
    };
    let baseline = if baseline.exists() {
        match ryn_realism::read_json(baseline)? {
            serde_json::Value::Object(map) => map,
            _ => return Err(format!("{} is not an object", baseline.display())),
        }
    } else {
        serde_json::Map::new()
    };
    let report = ryn_realism::check(&scores, &baseline)?;
    for failure in &report.failures {
        println!("FAIL {failure}");
    }
    println!("{}", report.summary(scores.len()));
    Ok(if report.failures.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("fetch") => ryn_realism::fetch().map(|()| ExitCode::SUCCESS),
        Some("score") if args.len() >= 3 => {
            ryn_realism::runs(std::env::var("REALISM_RUNS").ok().as_deref()).and_then(|runs| {
                let shots: Vec<PathBuf> = args[2..].iter().map(PathBuf::from).collect();
                ryn_realism::score(Path::new(&args[1]), &shots, runs).map(|()| ExitCode::SUCCESS)
            })
        }
        Some("check") if args.len() == 3 => check(Path::new(&args[1]), Path::new(&args[2])),
        _ => Err(USAGE.to_string()),
    };
    result.unwrap_or_else(|e| {
        eprintln!("{e}");
        ExitCode::FAILURE
    })
}
