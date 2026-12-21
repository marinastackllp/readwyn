//! A macOS run in holds of the VM: one hold for the build and the install, then one hold for
//! each run of one journey (one journey, one repeat). The batch releases the lease of the
//! pool `readwyn-macos` after each hold, so that another waiter takes its turn between two
//! runs. A hold of one run lasts at most 20 minutes: the start of the VM and the limit of one
//! run of the guest. Only the build can take longer.
//!
//! The first call runs itself again under `dc-lease run` with `--inside RUN --part PART`
//! for each hold. The step under the lease writes its answer into `RUN/answer.txt`: `built`,
//! the verdict of the run, `stop` (the machine is wrong: the batch ends), or `stale` (the
//! app in the VM is not the build of this batch, because another holder installed its own
//! between two holds). After `stale`, the batch builds again, at most [`REBUILDS`] times for
//! one run. The finished runs keep their results when a later hold waits or fails.
//!
//! If the owner closed the pool when `dc-lease` ended a hold (`ryn_land::lease::closed_after`,
//! also after a close with `--now` during a run), the hold answers `closed`: that run and each later
//! run are NOT RUN with `ryn_land::lease::OWNER_CLOSED`, and the batch claims no more.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use ryn_land::lease::OWNER_CLOSED;

use crate::guest::Verdict;
use crate::host::{RunOptions, Tally, label};
use crate::journey::{Journey, Result};

/// The file of the answer of one hold.
const ANSWER_FILE: &str = "answer.txt";

/// The file of the stamp of the install of this batch.
const STAMP_FILE: &str = "stamp.txt";

/// How many times one run builds again after it found the app of another holder.
pub const REBUILDS: u32 = 2;

/// The part of a batch that one hold runs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    /// Send the tree, build, and install the app and the guest.
    Build,
    /// One run of one journey: the round (from 1) and the id of the journey.
    Run { round: u32, id: String },
}

impl Part {
    /// The word of `--part`: `build`, or `ROUND:ID`.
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

    /// True if this part is the run of `id` in `round`.
    pub fn covers(&self, round: u32, id: &str) -> bool {
        matches!(self, Part::Run { round: r, id: i } if *r == round && i == id)
    }
}

/// The answer of one hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Built,
    Ran(Verdict),
    /// The machine is wrong (an error, or a guest that wrote no outcome): the batch ends.
    Stop,
    /// The app in the VM is not the build of this batch.
    Stale,
    /// `dc-lease` ended the hold because the owner closed the pool.
    /// No step under the lease writes it: [`hold`] gives it.
    Closed,
}

impl Answer {
    pub fn word(self) -> &'static str {
        match self {
            Answer::Built => "built",
            Answer::Ran(verdict) => verdict.word(),
            Answer::Stop => "stop",
            Answer::Stale => "stale",
            Answer::Closed => "closed",
        }
    }

    pub fn parse(text: &str) -> Option<Answer> {
        match text.trim() {
            "built" => Some(Answer::Built),
            "stop" => Some(Answer::Stop),
            "stale" => Some(Answer::Stale),
            "closed" => Some(Answer::Closed),
            other => Verdict::of_summary(&format!("{other} ")).map(Answer::Ran),
        }
    }
}

/// The batch of `options`: `hold` runs one part under the lease and gives its answer. The
/// summary line counts each run, as one hold for all runs did. After the answer `closed`,
/// each run left is NOT RUN with the note of the owner, and no hold claims the VM again.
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

/// [`batch`] with each line of a run (`not_run_line`) given to `out`.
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
    // Each run of the batch in its order: the round and the journey.
    let plan: Vec<(u32, &Journey)> = (1..=options.repeat)
        .flat_map(|round| journeys.iter().map(move |(journey, _)| (round, journey)))
        .collect();
    // A NOT RUN line for each run of `plan[from..to]`: a run that did not run has a line
    // with its reason, so that no reader takes a missing line for a fault of the journey.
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
        // The answer of the run, or why it did not run and whether the batch ends.
        let answer: std::result::Result<Answer, (String, bool)> = loop {
            if !built {
                match hold(&Part::Build) {
                    Ok(Answer::Built) => built = true,
                    Ok(Answer::Closed) => break Err((OWNER_CLOSED.to_owned(), true)),
                    // No run finished: the batch ends as one hold for all runs did.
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
            // `stop`: the step under the lease printed why.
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

/// The end of a hold of the VM: each call under it gets the time that is left, at most its
/// own limit, so that no call ends after the deadline.
#[derive(Clone, Copy, Debug)]
pub struct Deadline(Option<Instant>);

impl Deadline {
    /// No deadline: each call keeps its own limit (the build).
    pub const NONE: Deadline = Deadline(None);

    /// The deadline `limit` from now.
    pub fn after(limit: Duration) -> Deadline {
        Deadline(Instant::now().checked_add(limit))
    }

    /// The limit of a call whose own limit is `limit`.
    pub fn left(self, limit: Duration) -> Duration {
        self.0.map_or(limit, |end| {
            end.saturating_duration_since(Instant::now()).min(limit)
        })
    }
}

/// The line of a run that did not run: `<label>: NOT RUN <id> (<why>)`, the form that
/// `tools/repair-tool` reads (`journey_lines` of its `parse.rs`).
pub fn not_run_line(label: &str, id: &str, why: &str) -> String {
    format!("{label}: {}", not_run_summary(id, why))
}

/// `not_run_line` without the label, for `Tally::add`, which adds the label: `NOT RUN <id>
/// (<why>)`, with each line of `why` on one line.
pub fn not_run_summary(id: &str, why: &str) -> String {
    let why: Vec<&str> = why
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    format!("NOT RUN {id} ({})", why.join("; "))
}

/// Why a hold stopped on SIGINT, SIGTERM, or SIGHUP (`ryn_land::signals`, which the host
/// role of a macOS run installs): the hold releases its lease, and the batch ends.
const SIGNALLED: &str = "a signal stopped the run";

/// True after a signal stopped the run.
#[cfg(unix)]
fn signalled() -> bool {
    ryn_land::signals::signalled()
}

#[cfg(not(unix))]
fn signalled() -> bool {
    false
}

/// Runs `command` to its end, or ends it on a signal (`ryn_land::step::wait`: SIGTERM, and
/// SIGKILL after 10 s). Gives how it ended, and its exit status if it exited.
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

/// One hold: `dc-lease run POOL --repo REPO -- ME run ARGS --inside RUN --part PART`, then
/// `dc-lease release POOL --repo REPO`, so that the next waiter of the pool takes its turn.
/// A close of the pool (`ryn_land::lease::closed_after`) gives the answer `closed`; the
/// release still runs, because the checkout can hold the lease of an earlier command.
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
    // A stop of `tools/repair` sends SIGTERM to the process group of this run in rounds
    // (`stop_children_settled_of` of `tools/repair-tool/src/run.rs`). In a group of its own,
    // the release ends, and the next waiter gets the VM at once, not after the idle time.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut release, 0);
    let released = release.status().is_ok_and(|s| s.success());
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

/// The step under the lease: runs `work`, and writes its answer for [`hold`].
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
        Answer::Stop | Answer::Stale | Answer::Closed => Verdict::NotRun,
    })
}

/// The script that gives the stamp of the install in the macOS VM: one hash of the files of
/// the app and of the folder of the guest. Another install gives another stamp.
pub fn stamp_script(guest_folder: &str) -> String {
    format!(
        "find /Applications/Readwyn.app/Contents/MacOS {guest_folder} -maxdepth 1 -type f -print0 \
         | sort -z | xargs -0 shasum -a 256 | shasum -a 256"
    )
}

/// Keeps the stamp of the install of this batch: the output of [`stamp_script`].
pub fn keep_stamp(run: &Path, stamp: &[u8]) -> Result<()> {
    let path = run.join(STAMP_FILE);
    std::fs::write(&path, stamp).map_err(|e| format!("{}: {e}", path.display()))
}

/// True if `stamp` is the stamp of the install of this batch.
pub fn same_stamp(run: &Path, stamp: &[u8]) -> bool {
    let kept = std::fs::read(run.join(STAMP_FILE)).unwrap_or_default();
    !kept.trim_ascii().is_empty() && kept.trim_ascii() == stamp.trim_ascii()
}

#[cfg(test)]
#[path = "batch_tests.rs"]
mod tests;
