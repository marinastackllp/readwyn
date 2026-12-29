//! Each run has its own hold of the VM, so that another waiter of the pool takes its turn between
//! two runs.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use ryn_land::lease::OWNER_CLOSED;

use crate::guest::Verdict;
use crate::host::{RunOptions, Tally, build_failure, kept_error, label};
use crate::journey::{Journey, Result};

const ANSWER_FILE: &str = "answer.txt";

const STAMP_FILE: &str = "stamp.txt";

pub const REBUILDS: u32 = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    Build,
    Run { round: u32, id: String },
}

impl Part {
    pub fn word(&self) -> String {
        match self {
            Part::Build => "build".to_owned(),
            Part::Run { round, id } => format!("{round}:{id}"),
        }
    }

    pub fn parse(text: &str) -> Result<Part> {
        if text == "build" {
            return Ok(Part::Build);
        }
        let parsed = text.split_once(':').and_then(|(round, id)| {
            let round = round.parse::<u32>().ok().filter(|r| *r > 0)?;
            (!id.is_empty()).then(|| Part::Run {
                round,
                id: id.to_owned(),
            })
        });
        parsed.ok_or_else(|| format!("--part takes build or ROUND:ID, not {text:?}"))
    }

    pub fn runs(&self, id: &str) -> bool {
        matches!(self, Part::Run { id: i, .. } if i == id)
    }

    pub fn covers(&self, round: u32, id: &str) -> bool {
        matches!(self, Part::Run { round: r, id: i } if *r == round && i == id)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Built,
    /// Only after `BUILD_ERROR` in the run folder holds the error.
    BuildFailed,
    Ran(Verdict),
    Stop,
    Stale,
    Closed,
}

impl Answer {
    pub fn word(self) -> &'static str {
        match self {
            Answer::Built => "built",
            Answer::BuildFailed => "build-failed",
            Answer::Ran(verdict) => verdict.word(),
            Answer::Stop => "stop",
            Answer::Stale => "stale",
            Answer::Closed => "closed",
        }
    }

    pub fn parse(text: &str) -> Option<Answer> {
        match text.trim() {
            "built" => Some(Answer::Built),
            "build-failed" => Some(Answer::BuildFailed),
            "stop" => Some(Answer::Stop),
            "stale" => Some(Answer::Stale),
            "closed" => Some(Answer::Closed),
            other => Verdict::of_summary(&format!("{other} ")).map(Answer::Ran),
        }
    }
}

pub fn batch(
    options: &RunOptions,
    journeys: &[(Journey, PathBuf)],
    empty: &[(String, String)],
    run: &Path,
    hold: &mut dyn FnMut(&Part) -> Result<Answer>,
) -> Result<Verdict> {
    let mut tally = Tally::default();
    tally.passed_without_homes(empty);
    batch_to(options, journeys, run, tally, hold, &mut |line| {
        println!("{line}")
    })
}

pub fn batch_to(
    options: &RunOptions,
    journeys: &[(Journey, PathBuf)],
    run: &Path,
    mut tally: Tally,
    hold: &mut dyn FnMut(&Part) -> Result<Answer>,
    out: &mut dyn FnMut(&str),
) -> Result<Verdict> {
    let mut finished = 0;
    let mut built = false;
    let plan: Vec<(u32, &Journey)> = (1..=options.repeat)
        .flat_map(|round| journeys.iter().map(move |(journey, _)| (round, journey)))
        .collect();
    let mut not_run = |tally: &mut Tally, from: usize, to: usize, why: &str| {
        for (round, journey) in &plan[from..to] {
            let label = label(journey, options, *round);
            out(&not_run_line(&label, &journey.id, why));
            tally.count(&label, Verdict::NotRun);
        }
    };
    for (at, (round, journey)) in plan.iter().enumerate() {
        let (round, journey) = (*round, *journey);
        let label = label(journey, options, round);
        let part = Part::Run {
            round,
            id: journey.run_id(),
        };
        let mut builds = 0;
        let answer: std::result::Result<Answer, (String, bool)> = loop {
            if !built {
                match hold(&Part::Build) {
                    Ok(Answer::Built) => built = true,
                    Ok(Answer::BuildFailed) => {
                        let left = &plan[at..];
                        let mut ids: Vec<&str> = Vec::new();
                        for (_, journey) in left {
                            if !ids.contains(&journey.id.as_str()) {
                                ids.push(&journey.id);
                            }
                        }
                        out(&build_failure(&ids, &kept_error(run), run));
                        for (round, journey) in left {
                            tally.count(
                                &crate::host::label(journey, options, *round),
                                Verdict::Fail,
                            );
                        }
                        return Ok(tally.finish(run));
                    }
                    Ok(Answer::Closed) => break Err((OWNER_CLOSED.to_owned(), true)),
                    Ok(answer) if finished == 0 => {
                        not_run(
                            &mut tally,
                            at,
                            plan.len(),
                            &format!("the build answered {}", answer.word()),
                        );
                        return Ok(Verdict::NotRun);
                    }
                    Err(e) if finished == 0 => {
                        not_run(&mut tally, at, plan.len(), &e);
                        return Err(e);
                    }
                    Ok(answer) => {
                        break Err((format!("the build answered {}", answer.word()), true));
                    }
                    Err(e) => break Err((e, true)),
                }
            }
            match hold(&part) {
                Ok(Answer::Closed) => break Err((OWNER_CLOSED.to_owned(), true)),
                Ok(Answer::Stale) if builds < REBUILDS => {
                    builds += 1;
                    built = false;
                }
                Ok(Answer::Stale) => {
                    let why = format!(
                        "another holder replaced the app in the VM {} times",
                        builds + 1
                    );
                    break Err((why, false));
                }
                Ok(Answer::Built) => break Err(("the run answered built".to_owned(), true)),
                Ok(answer) => break Ok(answer),
                Err(e) => break Err((e, true)),
            }
        };
        finished += 1;
        match answer {
            Ok(Answer::Ran(verdict)) => tally.count(&label, verdict),
            Ok(answer) => {
                not_run(
                    &mut tally,
                    at,
                    plan.len(),
                    &format!("the run answered {}", answer.word()),
                );
                break;
            }
            Err((why, true)) => {
                not_run(&mut tally, at, plan.len(), &why);
                break;
            }
            Err((why, false)) => not_run(&mut tally, at, at + 1, &why),
        }
    }
    Ok(tally.finish(run))
}

#[derive(Clone, Copy, Debug)]
pub struct Deadline(Option<Instant>);

impl Deadline {
    pub const NONE: Deadline = Deadline(None);

    pub fn after(limit: Duration) -> Deadline {
        Deadline(Instant::now().checked_add(limit))
    }

    pub fn left(self, limit: Duration) -> Duration {
        self.0.map_or(limit, |end| {
            end.saturating_duration_since(Instant::now()).min(limit)
        })
    }
}

pub fn not_run_line(label: &str, id: &str, why: &str) -> String {
    format!("{label}: {}", not_run_summary(id, why))
}

pub fn one_line(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("; ")
}

pub fn not_run_summary(id: &str, why: &str) -> String {
    format!("NOT RUN {id} ({})", one_line(why))
}

pub const SIGNALLED: &str = "a signal stopped the run";

#[cfg(unix)]
pub fn signalled() -> bool {
    ryn_land::signals::signalled()
}

#[cfg(not(unix))]
pub fn signalled() -> bool {
    false
}

#[cfg(unix)]
fn wait_or_signal(command: &mut Command) -> Result<(String, Option<i32>)> {
    let child = command.spawn().map_err(|e| format!("dc-lease: {e}"))?;
    let stop = std::sync::atomic::AtomicBool::new(false);
    let end = ryn_land::step::wait(child, Duration::MAX, &stop);
    let code = match end {
        ryn_land::step::End::Exit(code) => code,
        _ => None,
    };
    Ok((end.describe(), code))
}

#[cfg(not(unix))]
fn wait_or_signal(command: &mut Command) -> Result<(String, Option<i32>)> {
    let status = command.status().map_err(|e| format!("dc-lease: {e}"))?;
    Ok((status.to_string(), status.code()))
}

/// The release runs also after a close of the pool: the checkout can hold the lease of an earlier
/// command.
pub fn hold(pool: &str, repo: &Path, args: &[String], run: &Path, part: &Part) -> Result<Answer> {
    if signalled() {
        return Err(SIGNALLED.to_owned());
    }
    let file = run.join(ANSWER_FILE);
    let _ = std::fs::remove_file(&file);
    let me = std::env::current_exe().map_err(|e| format!("this program: {e}"))?;
    let begin = Instant::now();
    let status = wait_or_signal(
        Command::new("dc-lease")
            .args(["run", pool, "--repo"])
            .arg(repo)
            .arg("--")
            .arg(me)
            .arg("run")
            .args(args)
            .arg("--inside")
            .arg(run)
            .arg("--part")
            .arg(part.word()),
    );
    let mut release = Command::new("dc-lease");
    release
        .args(["release", pool, "--repo"])
        .arg(repo)
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // A stop of `tools/repair` sends SIGTERM to the process group of this run, so the release has
    // its own. The signal can still end it before it changes its group, so a second call follows.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut release, 0);
    let mut released = || release.status().is_ok_and(|s| s.success());
    let released = released() || released();
    eprintln!(
        "{pool} for {}: {:.0} s with the wait for the turn, then the lease {}",
        part.word(),
        begin.elapsed().as_secs_f64(),
        if released { "released" } else { "not released" }
    );
    let (status, code) = status?;
    if signalled() {
        return Err(SIGNALLED.to_owned());
    }
    if ryn_land::lease::closed_after(code, "dc-lease", pool) {
        return Ok(Answer::Closed);
    }
    std::fs::read_to_string(&file)
        .ok()
        .and_then(|text| Answer::parse(&text))
        .ok_or_else(|| {
            format!(
                "dc-lease run {pool}: {status}, and the part {} wrote no answer",
                part.word()
            )
        })
}

pub fn inside(run: &Path, work: impl FnOnce(&Path) -> Result<Answer>) -> Result<Verdict> {
    let answer = work(run).unwrap_or_else(|e| {
        println!("NOT RUN: {e}");
        Answer::Stop
    });
    let path = run.join(ANSWER_FILE);
    std::fs::write(&path, format!("{}\n", answer.word()))
        .map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(match answer {
        Answer::Built => Verdict::Pass,
        Answer::Ran(verdict) => verdict,
        Answer::BuildFailed => Verdict::Fail,
        Answer::Stop | Answer::Stale | Answer::Closed => Verdict::NotRun,
    })
}

pub fn stamp_script(guest_folder: &str) -> String {
    format!(
        "find /Applications/Readwyn.app/Contents/MacOS {guest_folder} -maxdepth 1 -type f -print0 \
         | sort -z | xargs -0 shasum -a 256 | shasum -a 256"
    )
}

pub fn keep_stamp(run: &Path, stamp: &[u8]) -> Result<()> {
    let path = run.join(STAMP_FILE);
    std::fs::write(&path, stamp).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn same_stamp(run: &Path, stamp: &[u8]) -> bool {
    let kept = std::fs::read(run.join(STAMP_FILE)).unwrap_or_default();
    !kept.trim_ascii().is_empty() && kept.trim_ascii() == stamp.trim_ascii()
}

#[cfg(test)]
#[path = "batch_tests.rs"]
mod tests;
