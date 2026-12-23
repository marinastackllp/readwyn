//! The detectors: the checks that make findings (`.claude/skills/repair/SKILL.md`, "The
//! detectors"). Each detector runs in the tree of the daily check, and gives what it found,
//! what it passed, and whether it ran. A detector that cannot run gives a finding of the
//! kind `not-run`: it never reports "no fault".

use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::finding::{Kind, Observation, State, Why, id_of, last_lines, slug};
use crate::parse::{self, Verdict};
use crate::run::{self, Ended};
use crate::store::Pass;

/// The pools of the Linux detectors, through the wrappers. `tools/repair detect` releases
/// the lease of each when the Linux detectors end, and the lease of the macOS VM when the
/// macOS detectors end.
pub const LINUX_POOLS: [&str; 2] = ["readwyn-linux", "readwyn-linux-desktop"];

/// The time limit of one step of the gate, as `tools/land` has.
const STEP_LIMIT: Duration = Duration::from_secs(60 * 60);
/// The time limit of a run of all journeys on Linux, with the build and the leases.
pub const JOURNEYS_LIMIT: Duration = Duration::from_secs(120 * 60);
/// The exit status of `ryn-journeys` for a verdict NOT RUN.
const NOT_RUN_STATUS: i32 = 2;
/// The time limit of a short command: `tools/land check`, `ryn-journeys list`, a probe.
const SHORT_LIMIT: Duration = Duration::from_secs(15 * 60);
/// How many runs alone a failed test of the gate gets.
const RUNS_ALONE: usize = 3;
/// More failed tests than this: `main` is broken, and no test runs alone.
const MOST_RUNS_ALONE: usize = 10;
/// Less free space than this, in GiB, on the host: no build runs.
pub const HOST_FREE_GIB: u64 = 20;
/// The fewest commits of `main` that `tools/land check` reads, and the window of the counts
/// of `land-check`.
const LAND_CHECK_COMMITS: usize = 20;
/// The days of the log of the landings that the detector `landings` reads.
const LANDING_DAYS: i64 = 7;
/// A test that failed in the gates of this many branches is a finding.
const LANDING_BRANCHES: usize = 2;
/// The landings without a macOS check, of the last 20, that make a finding.
const LANDINGS_WITHOUT_MACOS: usize = 3;
/// The landings without a journey (`tools/land`, the step `journey`), of the last 20, that
/// make a finding.
const LANDINGS_WITHOUT_JOURNEY: usize = 3;
/// The newest commits that the detector `co-change` counts.
const CO_CHANGE_WINDOW: usize = 200;
/// With fewer counted commits than this, the detector `co-change` gives no finding.
const CO_CHANGE_FEWEST: usize = 50;
/// A commit that touches this many folders `crates/<name>/` or more is wide.
const CO_CHANGE_CRATES: usize = 5;
/// A share of wide commits over this percent is a finding of `co-change`.
const CO_CHANGE_SHARE_PERCENT: usize = 5;

/// What the detectors of a run need.
pub struct Context {
    /// The tree of the daily check, at `commit`.
    pub tree: PathBuf,
    pub commit: String,
    /// The folder of the logs of the commands.
    pub logs: PathBuf,
    /// The state folder (the inbox and the log of the landings).
    pub state: PathBuf,
    /// How long the macOS detectors wait for the lease of the VM.
    pub mac_wait: Duration,
    /// The line of `dc-lease status` that says that the owner closed the pool
    /// `readwyn-macos` (`crate::macos::pool_closed`), or `None`.
    pub macos_closed: Option<String>,
    /// The program of the leases (`ryn_land::dc_lease_program`).
    pub dc_lease: String,
    /// The time of the run, in UTC.
    pub now: time::OffsetDateTime,
    /// The start of the run of `tools/repair detect`: the macOS parts end before
    /// `crate::macos::RUN_TIME` after it.
    pub started: std::time::Instant,
}

/// One run of one detector: what it found and passed, and its time.
#[derive(Debug, Default)]
pub struct Outcome {
    pub found: Vec<Observation>,
    pub passed: Vec<Pass>,
    /// One line for each detector: `<detector> <system>: ran in N s` or `did not run: why`.
    pub lines: Vec<String>,
    /// The head of `main` that `land-check` read, for [`keep_land_check_head`].
    pub land_check_head: Option<String>,
}

impl Outcome {
    pub(crate) fn ran(&mut self, detector: &str, system: &str, seconds: u64) {
        self.lines
            .push(format!("{detector} {system}: ran in {seconds} s"));
    }

    pub(crate) fn not_run(
        &mut self,
        detector: &str,
        system: &str,
        name: &str,
        command: &str,
        why: &Why,
    ) {
        self.lines
            .push(format!("{detector} {system}: did not run: {}", why.text));
        self.found
            .push(Observation::not_run(detector, system, name, command, why));
    }

    pub fn join(&mut self, other: Outcome) {
        self.found.extend(other.found);
        self.passed.extend(other.passed);
        self.lines.extend(other.lines);
        self.land_check_head = other.land_check_head.or(self.land_check_head.take());
    }
}

/// The name of the finding of the inbox file `file`: `slow-start` for `slow-start.txt`. Each
/// other file name can give the same slug as another file, so its name ends with a hash of
/// the file name. With `text`, the name is of a second fault in a file of the same name.
fn inbox_name(file: &OsStr, text: Option<&str>) -> String {
    let stem = Path::new(file).file_stem().unwrap_or(file);
    let stem = slug(&stem.to_string_lossy());
    if text.is_none() && !stem.is_empty() && file == OsStr::new(&format!("{stem}.txt")) {
        return stem;
    }
    let whole = [file.as_encoded_bytes(), text.unwrap_or_default().as_bytes()].concat();
    let hash = ryn_hash::fnv1a_32(&whole);
    format!("{stem}-{hash:08x}")
        .trim_start_matches('-')
        .to_owned()
}

/// The text of the file `path`. A byte order mark names UTF-16. In UTF-8, a wrong byte is
/// U+FFFD.
fn read_text(path: &Path) -> io::Result<String> {
    let bytes = std::fs::read(path)?;
    let utf16 = |unit: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|pair| unit([pair[0], pair[1]]))
            .collect();
        String::from_utf16_lossy(&units)
    };
    Ok(match bytes.as_slice() {
        [0xff, 0xfe, ..] => utf16(u16::from_le_bytes),
        [0xfe, 0xff, ..] => utf16(u16::from_be_bytes),
        _ => String::from_utf8_lossy(&bytes)
            .trim_start_matches('\u{feff}')
            .to_owned(),
    })
}

/// The detector `owner`: each file of `inbox/` becomes a finding, and moves to `inbox/read/`.
/// A file that does not read stays there, with a finding of the kind `not-run`.
/// A file with the name of an earlier one finds its fault again. If that fault is not landed
/// yet and the text is another one, the file is a fault of its own.
/// Its pass confirms each landed finding of `owner` whose landing the checked commit holds.
pub fn owner(context: &Context) -> Outcome {
    let mut outcome = Outcome::default();
    let inbox = context.state.join("inbox");
    let read = inbox.join("read");
    let command = "none: the owner wrote the fault in free text";
    let entries = std::fs::read_dir(&inbox)
        .and_then(|entries| entries.map(|e| Ok(e?.path())).collect::<io::Result<_>>());
    let mut files: Vec<PathBuf> = match entries {
        Ok(files) => files,
        Err(e) if e.kind() == io::ErrorKind::NotFound => Vec::new(),
        Err(e) => {
            let why = Why::machine(format!("{}: {e}", inbox.display()));
            outcome.not_run("owner", "any", "inbox", command, &why);
            return outcome;
        }
    };
    // A file whose kind does not read stays in the list: its read gives the error.
    files.retain(|p| {
        let hidden = p
            .file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with('.'));
        !hidden && !std::fs::metadata(p).is_ok_and(|m| !m.is_file())
    });
    files.sort();
    let store = crate::store::Store {
        dir: context.state.clone(),
    };
    for file in files {
        let Some(file_name) = file.file_name() else {
            continue;
        };
        let mut name = inbox_name(file_name, None);
        let text = match read_text(&file) {
            Ok(text) => text,
            Err(e) => {
                let why = Why::machine(format!("{}: {e}", file.display()));
                outcome.not_run("owner", "any", &name, command, &why);
                continue;
            }
        };
        let output: Vec<String> = text.lines().take(200).map(str::to_owned).collect();
        let earlier = store.get(&id_of("owner", &name, "any", Kind::Fault));
        if earlier.ok().flatten().is_some_and(|f| {
            matches!(f.state, State::Open | State::InRepair | State::Escalated)
                && f.output != output
        }) {
            name = inbox_name(file_name, Some(&text));
        }
        let seen =
            Observation::new("owner", Kind::Fault, "any", &name, command).with_output(output);
        outcome.found.push(seen);
        let _ = std::fs::create_dir_all(&read);
        let mut kept = read.join(file_name);
        let mut number = 1;
        while kept.exists() {
            number += 1;
            kept = read.join(format!("{number}-{}", file_name.to_string_lossy()));
        }
        let _ = std::fs::rename(&file, kept);
    }
    // The pass confirms only a landed or a not-run finding of `owner` (`store::NO_RERUN`).
    outcome.passed.push(Pass::all("owner", "any"));
    outcome.ran("owner", "any", 0);
    outcome
}

/// The detector `landings`: the log of the landings of the last 7 days. A test that failed
/// in the gates of two branches or more is a finding of the kind `unstable`, and so are the
/// landings whose journey passed only at its second run (`ryn_land::journey::SECOND_RUN`):
/// one finding, `journey-gate`, with a line for each. For a finding with a landing that the
/// checked commit holds ([`landing_of`]), it counts only the lines whose checked merge holds
/// the landing and is not the landing ([`after_landing`]). If they do not show the fault, and
/// the check of the finding passed in none of them ([`check_passed`]), it gives no verdict on
/// that finding.
pub fn landings(context: &Context) -> Outcome {
    let mut outcome = Outcome::default();
    let path = context.state.join("landings.log");
    let command = format!("read {}", path.display());
    let text = match read_text(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
        Err(e) => {
            let why = Why::machine(format!("{}: {e}", path.display()));
            outcome.not_run("landings", "linux", "run", &command, &why);
            return outcome;
        }
    };
    let since = context.now - time::Duration::days(LANDING_DAYS);
    let lines: Vec<parse::Landing> = text
        .lines()
        .filter_map(parse::landing_line)
        .filter(|l| {
            time::OffsetDateTime::parse(&l.time, &time::format_description::well_known::Rfc3339)
                .is_ok_and(|t| t >= since)
        })
        .collect();
    let all: Vec<&parse::Landing> = lines.iter().collect();
    let mut found = landings_found(&all, &command);
    let mut no_verdict = Vec::new();
    let store = crate::store::Store {
        dir: context.state.clone(),
    };
    let tips: Vec<&str> = lines.iter().map(|l| l.tip.as_str()).collect();
    for finding in store.all().unwrap_or_default() {
        if finding.detector != "landings" || finding.system != "linux" {
            continue;
        }
        let Some(landing) = landing_of(&context.tree, &finding, &context.commit) else {
            continue;
        };
        found.retain(|seen| seen.name != finding.name);
        let tips = after_landing(&context.tree, landing, &tips);
        let after: Vec<&parse::Landing> = lines
            .iter()
            .filter(|l| tips.contains(l.tip.as_str()))
            .collect();
        let again = landings_found(&after, &command)
            .into_iter()
            .find(|seen| seen.name == finding.name);
        if again.is_none() && !after.iter().any(|l| check_passed(l, &finding.name)) {
            let line = no_verdict_line("landings linux", &finding.name, landing);
            outcome.lines.push(line);
            no_verdict.push(finding.name.clone());
        }
        found.extend(again);
    }
    outcome.found.extend(found);
    outcome
        .passed
        .push(Pass::except("landings", "linux", no_verdict));
    outcome.ran("landings", "any", 0);
    outcome
}

/// The name of the finding of a journey that passed only at its second run.
fn journey_name() -> String {
    format!("journey-{}", ryn_land::journey::JOURNEY)
}

/// True if the check of the finding `name` passed in `landing`: the journey, or each step
/// up to the tests of the gate. A failed step can stop before it ran the test of `name`, and
/// a landing of documents only runs no test.
fn check_passed(landing: &parse::Landing, name: &str) -> bool {
    use ryn_land::record;
    if name == journey_name() {
        return landing.journey.starts_with("pass");
    }
    let mut steps = record::QUICK.iter().chain(&record::GATE);
    landing.macos != "skipped" && !steps.any(|s| landing.failed_checks.iter().any(|c| c == s))
}

/// The findings of the detector `landings` in the lines `lines` of the log of the landings.
fn landings_found(lines: &[&parse::Landing], command: &str) -> Vec<Observation> {
    let mut found = Vec::new();
    let mut branches_of: std::collections::BTreeMap<&str, Vec<&parse::Landing>> =
        Default::default();
    for landing in lines {
        for test in &landing.failed_tests {
            let of = branches_of.entry(test.as_str()).or_default();
            if !of.iter().any(|l| l.branch == landing.branch) {
                of.push(landing);
            }
        }
    }
    for (test, landings) in branches_of {
        if landings.len() < LANDING_BRANCHES {
            continue;
        }
        let output = landings
            .iter()
            .map(|l| format!("{} {} {}: failed in the gate", l.time, l.branch, l.tip))
            .collect();
        found.push(
            Observation::new("landings", Kind::Unstable, "linux", test, command)
                .with_output(output),
        );
    }
    let second = format!("pass: {}", ryn_land::journey::SECOND_RUN);
    let late: Vec<String> = lines
        .iter()
        .filter(|l| l.journey.starts_with(&second))
        .map(|l| format!("{} {} {}: journey {}", l.time, l.branch, l.tip, l.journey))
        .collect();
    if !late.is_empty() {
        let name = journey_name();
        found.push(
            Observation::new("landings", Kind::Unstable, "linux", &name, command).with_output(late),
        );
    }
    found
}

/// The landing commit of `finding` if it is `landed` or `confirmed` and the commit `head` of
/// the window holds it (in `tree`). A detector that judges a window over the past
/// (`landings`, and the macOS check, the VM, and the journey of `land-check`) counts only
/// what came after it: the landings before it hold the fault that the landing fixed, and a
/// landed repair fails only if its fault comes back after the landing
/// (`.claude/skills/repair/SKILL.md`, "The detectors"). If `head` does not hold the landing
/// (git does not know it, or it is not on `main`), the fix never reached the landings of the
/// window: the detector counts the whole window.
fn landing_of<'a>(
    tree: &Path,
    finding: &'a crate::finding::Finding,
    head: &str,
) -> Option<&'a str> {
    let after_fix = matches!(finding.state, State::Landed | State::Confirmed);
    finding
        .landing
        .as_deref()
        .filter(|landing| after_fix && holds(tree, landing, head))
}

/// True if the commit `new` holds the commit `old` in the repository `tree`.
fn holds(tree: &Path, old: &str, new: &str) -> bool {
    crate::detect::git(tree, &["merge-base", "--is-ancestor", old, new]).is_ok()
}

/// The commits of `commits` that hold the commit `landing` and are not `landing` itself.
/// A commit that git in `tree` does not know is not one of them.
fn after_landing<'a>(tree: &Path, landing: &str, commits: &[&'a str]) -> BTreeSet<&'a str> {
    commits
        .iter()
        .copied()
        .filter(|commit| holds(tree, landing, commit) && !holds(tree, commit, landing))
        .collect()
}

/// The line of a detector `what` that gives no verdict on the name `name`: no landing after
/// the landing commit of its finding ran its check yet.
fn no_verdict_line(what: &str, name: &str, landing: &str) -> String {
    format!(
        "{what}: no verdict on {name}: no landing after its landing {} ran its check yet",
        short(landing)
    )
}

/// The range of the last `LAND_CHECK_COMMITS` landings of `origin/main` in `tree`. A younger
/// repository has fewer: the range then starts after its first commit, which no landing made.
/// The range starts at the oldest commit of `starts` that is older.
fn land_check_range(tree: &Path, starts: &[String]) -> String {
    let newest = format!("--max-count={}", LAND_CHECK_COMMITS + 1);
    let line = crate::detect::git(
        tree,
        &["rev-list", "--first-parent", &newest, "origin/main"],
    )
    .unwrap_or_default();
    let newest = match line.lines().last() {
        Some(first) if line.lines().count() <= LAND_CHECK_COMMITS => first.to_owned(),
        _ => format!("origin/main~{LAND_CHECK_COMMITS}"),
    };
    let start = starts.iter().fold(newest, |start, commit| {
        if holds(tree, commit, &start) {
            commit.clone()
        } else {
            start
        }
    });
    format!("{start}..origin/main")
}

/// The file of the state folder with the head of `main` that the last `land-check` read.
const LAND_CHECK_HEAD: &str = "land-check.head";

/// Keeps the `head` that a run of `land-check` read, in the state folder `state`. Call it
/// only after the record of the findings of that run: the next run does not read them again.
pub fn keep_land_check_head(state: &Path, head: &str) -> std::io::Result<()> {
    std::fs::write(state.join(LAND_CHECK_HEAD), format!("{head}\n"))
}

/// The detector `land-check`: `tools/land check` of the commits of `main` after the last run
/// ([`LAND_CHECK_HEAD`]), of each commit whose finding is landed, and of the last 20 at
/// least. A commit without a good record is a finding, and only a commit that the check read
/// passes. In the last 20, three landings or more without a macOS check are a
/// finding of the kind `not-run`, and so are three without the journey, and three in a row
/// whose macOS VM did not answer. For each of these three findings with a landing that
/// `origin/main` holds ([`landing_of`]), it counts only the landings after the landing
/// ([`window_after`]); with none yet, it gives no verdict on that finding.
pub fn land_check(context: &Context) -> Outcome {
    let mut outcome = Outcome::default();
    let store = crate::store::Store {
        dir: context.state.clone(),
    };
    let last = std::fs::read_to_string(context.state.join(LAND_CHECK_HEAD)).unwrap_or_default();
    let mut starts = vec![last.trim().to_owned()];
    starts.extend(
        store
            .all()
            .unwrap_or_default()
            .iter()
            .filter(|f| f.detector == "land-check" && f.kind == Kind::Fault)
            .filter(|f| f.state == State::Landed)
            .map(|f| format!("{}^1", f.name)),
    );
    // Before the check, which fetches: a commit that comes now is in the next range too.
    let head = crate::detect::git(&context.tree, &["rev-parse", "origin/main"]).ok();
    let range = land_check_range(&context.tree, &starts);
    let words = ["tools/land", "check", range.as_str()];
    let command = words.join(" ");
    let ended = run::run(
        &context.tree,
        &context.logs,
        "land-check",
        &words,
        SHORT_LIMIT,
    );
    let faults = parse::land_check_faults(&ended.text);
    match ended.status {
        Some(0) => {}
        Some(1) if !faults.is_empty() => {}
        _ => {
            let why = format!("{}: {}", ended.why_not_run(SHORT_LIMIT), tail(&ended, 3));
            outcome.not_run("land-check", "any", "run", &command, &Why::machine(why));
            return outcome;
        }
    }
    for (commit, line) in faults {
        outcome.found.push(
            Observation::new("land-check", Kind::Fault, "any", &commit, &command)
                .with_output(vec![line]),
        );
    }
    outcome.land_check_head = head;
    let mut passed = vec!["run".to_owned()];
    passed.extend(landed_commits(&ended.text));
    outcome
        .passed
        .push(Pass::these("land-check", "any", passed));
    let text = newest_landings(&ended.text);
    // The window of the finding `name` of `system`: the output, or its landings after the
    // landing of the finding. None: no verdict.
    let mut window = |system: &str, name: &str| -> Option<(String, String)> {
        let id = crate::finding::id_of("land-check", name, system, Kind::NotRun);
        let finding = store.get(&id).ok().flatten();
        let cut = |f| landing_of(&context.tree, f, "origin/main");
        let Some(landing) = finding.as_ref().and_then(cut) else {
            let what = format!("of the last {LAND_CHECK_COMMITS} landings");
            return Some((text.clone(), what));
        };
        match window_after(&context.tree, &text, landing) {
            Some(text) => Some((text, format!("of the landings after {}", short(landing)))),
            None => {
                let line = no_verdict_line(&format!("land-check {system}"), name, landing);
                outcome.lines.push(line);
                None
            }
        }
    };
    let macos = window("macos", "macos-check");
    let vm = window("macos", "vm-does-not-answer");
    let journey = window("linux", "journey-check");
    if let Some((text, _)) = vm {
        if let Some(vm) = vm_finding(&parse::vm_not_answering(&text), &command) {
            outcome.found.push(vm);
        } else {
            outcome.passed.push(Pass::these(
                "land-check",
                "macos",
                vec!["vm-does-not-answer".into()],
            ));
        }
    }
    // The landings whose macOS check did not run: the log of the landings
    // (`landings.log`) gives the reason of each.
    if let Some((text, what)) = macos {
        let unchecked: Vec<String> = text
            .lines()
            .filter(|l| l.starts_with("macOS not checked: "))
            .map(str::to_owned)
            .collect();
        if unchecked.len() >= LANDINGS_WITHOUT_MACOS {
            let mut output = vec![format!(
                "{} {what} have no macOS check; the reasons are in {}",
                unchecked.len(),
                context.state.join("landings.log").display()
            )];
            output.extend(unchecked);
            outcome.found.push(
                Observation::not_run(
                    "land-check",
                    "macos",
                    "macos-check",
                    &command,
                    &Why::machine("landings without a macOS check"),
                )
                .with_output(output),
            );
        } else {
            outcome.passed.push(Pass::these(
                "land-check",
                "macos",
                vec!["macos-check".into()],
            ));
        }
    }
    // The landings whose journey did not run (`tools/land`, the step `journey`): each run
    // of the detector `journeys-linux` runs the journey `gate` on the head of `main`, and 3
    // landings or more without it are a finding.
    if let Some((text, what)) = journey {
        let journey_unchecked: Vec<String> = text
            .lines()
            .filter(|l| l.starts_with("journey not checked: "))
            .map(str::to_owned)
            .collect();
        if journey_unchecked.len() >= LANDINGS_WITHOUT_JOURNEY {
            let mut output = vec![format!(
                "{} {what} have no journey {}; the reasons are in {}",
                journey_unchecked.len(),
                ryn_land::journey::JOURNEY,
                context.state.join("landings.log").display()
            )];
            output.extend(journey_unchecked);
            outcome.found.push(
                Observation::not_run(
                    "land-check",
                    "linux",
                    "journey-check",
                    &command,
                    &Why::machine("landings without a journey"),
                )
                .with_output(output),
            );
        } else {
            outcome.passed.push(Pass::these(
                "land-check",
                "linux",
                vec!["journey-check".into()],
            ));
        }
    }
    outcome.ran("land-check", "any", ended.seconds);
    outcome
}

/// The commit of a line of `tools/land check`: `COMMIT VERDICT ...`, `macOS not checked:
/// COMMIT ...`, or `journey not checked: COMMIT ...`.
fn commit_of(line: &str) -> Option<&str> {
    let rest = line
        .strip_prefix("macOS not checked: ")
        .or_else(|| line.strip_prefix("journey not checked: "))
        .unwrap_or(line);
    let (commit, _) = rest.split_once(' ')?;
    let hex = !commit.is_empty() && commit.chars().all(|c| c.is_ascii_hexdigit());
    hex.then_some(commit)
}

/// The commits of the lines `COMMIT landed ...` of `text`.
fn landed_commits(text: &str) -> Vec<String> {
    text.lines()
        .filter(|l| {
            l.split_once(' ')
                .is_some_and(|(_, rest)| rest.starts_with("landed"))
        })
        .filter_map(commit_of)
        .map(str::to_owned)
        .collect()
}

/// The lines of `text` whose commit ([`commit_of`]) is one of `commits`.
fn lines_of(text: &str, commits: &BTreeSet<&str>) -> String {
    let lines: Vec<&str> = text
        .lines()
        .filter(|l| commit_of(l).is_some_and(|c| commits.contains(c)))
        .collect();
    lines.join("\n")
}

/// The output of `tools/land check` with only the lines of its last `LAND_CHECK_COMMITS`
/// commits. The output names the newest commit first.
fn newest_landings(text: &str) -> String {
    let mut newest = BTreeSet::new();
    for commit in text.lines().filter_map(commit_of) {
        if newest.len() < LAND_CHECK_COMMITS {
            newest.insert(commit);
        }
    }
    lines_of(text, &newest)
}

/// The output of `tools/land check` with only the lines of the landings after the commit
/// `landing` ([`after_landing`]): each line `COMMIT landed ...`, `macOS not checked: COMMIT
/// ...`, and `journey not checked: COMMIT ...` of such a landing. None if no landing came
/// after it yet. A landing of documents only runs none of these checks: it does not count.
fn window_after(tree: &Path, text: &str, landing: &str) -> Option<String> {
    let checked: Vec<&str> = text
        .lines()
        .filter(|l| {
            !l.split_once(' ')
                .is_some_and(|(_, rest)| rest.starts_with("landed (documents only)"))
        })
        .collect();
    let landed = landed_commits(&checked.join("\n"));
    let landed: Vec<&str> = landed.iter().map(String::as_str).collect();
    let after = after_landing(tree, landing, &landed);
    if after.is_empty() {
        return None;
    }
    Some(lines_of(text, &after))
}

/// The detector `co-change`: the share of wide commits. It counts the newest
/// `CO_CHANGE_WINDOW` commits of `context.commit` that are not merges, that touch
/// `crates/`, and that have a parent: the first commit of the repository brings each file
/// at once. A commit is wide if it touches `CO_CHANGE_CRATES` crates or more. A share over
/// `CO_CHANGE_SHARE_PERCENT` is a finding for the owner. With fewer than
/// `CO_CHANGE_FEWEST` counted commits, it gives no finding.
pub fn co_change(context: &Context) -> Outcome {
    let start = std::time::Instant::now();
    let mut outcome = Outcome::default();
    let command = "tools/repair detect --only co-change";
    let commits = match co_change_commits(&context.tree, &context.commit) {
        Ok(commits) => commits,
        Err(why) => {
            outcome.not_run("co-change", "any", "run", command, &why);
            return outcome;
        }
    };
    let seconds = start.elapsed().as_secs();
    let mut ran = |note: String| {
        outcome
            .lines
            .push(format!("co-change any: ran in {seconds} s ({note})"));
    };
    if commits.len() < CO_CHANGE_FEWEST {
        ran(format!("{} of {CO_CHANGE_FEWEST} commits", commits.len()));
        outcome
            .passed
            .push(Pass::these("co-change", "any", vec!["run".into()]));
        return outcome;
    }
    let wide: Vec<&parse::CrateCommit> = commits
        .iter()
        .filter(|c| c.crates.len() >= CO_CHANGE_CRATES)
        .collect();
    let share = format!(
        "{} of {} commits touch {CO_CHANGE_CRATES} crates or more: {:.1} %",
        wide.len(),
        commits.len(),
        wide.len() as f64 * 100.0 / commits.len() as f64
    );
    ran(share.clone());
    if wide.len() * 100 <= CO_CHANGE_SHARE_PERCENT * commits.len() {
        outcome.passed.push(Pass::these(
            "co-change",
            "any",
            vec!["run".into(), "wide-share".into()],
        ));
        return outcome;
    }
    let reverts = reverts(&context.tree, &wide);
    let (newest, oldest) = (&commits[0], &commits[commits.len() - 1]);
    let mut output = vec![
        format!("{share}, more than {CO_CHANGE_SHARE_PERCENT} %"),
        format!(
            "the window: the newest {} commits that touch crates/, from {} ({}) to {} ({})",
            commits.len(),
            short(&oldest.hash),
            time_of(oldest.time),
            short(&newest.hash),
            time_of(newest.time)
        ),
    ];
    for commit in wide {
        let names: Vec<&str> = commit.crates.iter().map(String::as_str).collect();
        let revert = if reverts.contains(&commit.hash) {
            " (a revert)"
        } else {
            ""
        };
        output.push(format!(
            "wide: {} {} crates ({}): {}{revert}",
            short(&commit.hash),
            names.len(),
            names.join(", "),
            commit.subject
        ));
    }
    outcome.found.push(
        Observation::new("co-change", Kind::Fault, "any", "wide-share", command)
            .with_output(output),
    );
    outcome
        .passed
        .push(Pass::these("co-change", "any", vec!["run".into()]));
    outcome
}

/// The commits that `co-change` counts in the history of `commit`, newest first.
fn co_change_commits(tree: &Path, commit: &str) -> Result<Vec<parse::CrateCommit>, Why> {
    let git = |args: &[&str]| crate::detect::git(tree, args).map_err(Why::machine);
    // A shallow clone has only the newest commits: the count would be too small.
    if git(&["rev-parse", "--is-shallow-repository"])? == "true" {
        return Err(Why::repository(
            "the clone is shallow: its history is not complete",
        ));
    }
    // `--full-history`: each commit that touches `crates/`, also on a side of a merge whose
    // tree is the same as its other side.
    // `core.quotePath=false`: a folder with a character that is not ASCII keeps its name.
    let log = git(&[
        "-c",
        "core.quotePath=false",
        "log",
        "--no-merges",
        // Not the first commit of the repository. With a path, git counts the parents of the
        // whole history here, not the parents that touch the path.
        "--min-parents=1",
        "--no-renames",
        "--full-history",
        // Newest first by committer time, but never a commit after its parents: a commit
        // with a clock behind stays near the tip.
        "--date-order",
        "--format=@@%H %ct %s",
        "--name-only",
        commit,
        "--",
        "crates/",
    ])?;
    let mut commits = parse::crate_commits(&log);
    commits.truncate(CO_CHANGE_WINDOW);
    Ok(commits)
}

/// The hashes of the commits of `commits` whose message says "This reverts commit".
fn reverts(tree: &Path, commits: &[&parse::CrateCommit]) -> Vec<String> {
    let mut args = vec![
        "log",
        "--no-walk",
        "--grep=This reverts commit",
        "--format=%H",
    ];
    args.extend(commits.iter().map(|c| c.hash.as_str()));
    crate::detect::git(tree, &args)
        .map(|out| out.lines().map(str::to_owned).collect())
        .unwrap_or_default()
}

/// The first 10 characters of a hash.
fn short(hash: &str) -> &str {
    &hash[..hash.len().min(10)]
}

/// A committer time of git (`%ct`) as RFC 3339.
fn time_of(seconds: i64) -> String {
    time::OffsetDateTime::from_unix_timestamp(seconds)
        .map(crate::detect::stamp)
        .unwrap_or_else(|_| seconds.to_string())
}

/// The cause of a run of `ryn-journeys` that printed no line of a journey: the machine if
/// the run passed its limit, did not start, or ended with the status 2 of NOT RUN (the VM or
/// its lease); else the repository (a build of the guest, a fault of `ryn-journeys`).
fn no_line_cause(ended: &Ended, text: String) -> Why {
    if ended.completed() && ended.status != Some(NOT_RUN_STATUS) {
        Why::repository(text)
    } else {
        Why::machine(text)
    }
}

/// The finding of a macOS VM that does not answer: `LANDINGS_WITHOUT_MACOS` landings or more
/// in a row (`parse::vm_not_answering`) did not reach it. A landing of documents only, which
/// skipped the macOS check, is not in the row and does not end it. A busy VM and a broken VM
/// give the same line at each landing; only the owner can repair the machine.
fn vm_finding(row: &[String], command: &str) -> Option<Observation> {
    if row.len() < LANDINGS_WITHOUT_MACOS {
        return None;
    }
    let why = format!(
        "the macOS VM does not answer: the last {} landings in a row did not reach it",
        row.len()
    );
    let mut output = vec![why.clone()];
    output.extend(row.iter().cloned());
    Some(
        Observation::not_run(
            "land-check",
            "macos",
            "vm-does-not-answer",
            command,
            &Why::machine(why),
        )
        .with_output(output),
    )
}

/// The command of the detector `windows-clippy`: clippy of the workspace for Windows with
/// `-D warnings`. `tools/readwyn-windows clippy ARGS` builds the default arguments of the
/// driver (the workspace without `NOT_FOR_WINDOWS` of `tools/windows-driver/src/xwin.rs`,
/// with `--all-targets`) and then ARGS, because ARGS select no package: the list of the
/// packages has one home. With `--keep-going`, cargo checks each package that does not
/// depend on a failed one, so one run names each failed package.
pub const WINDOWS_CLIPPY: [&str; 6] = [
    "tools/readwyn-windows",
    "clippy",
    "--keep-going",
    "--",
    "-D",
    "warnings",
];

/// The time limit of the detector `windows-clippy`: many times the cold time of its row in
/// `.claude/skills/repair/SKILL.md`, "The detectors", for the wait for a build slot of the
/// server and for a slow day.
const WINDOWS_CLIPPY_LIMIT: Duration = Duration::from_secs(30 * 60);

/// The detector `windows-clippy`: [`WINDOWS_CLIPPY`] in a work container of the pool
/// `readwyn-linux`. Each package that does not compile is a fault
/// `windows-clippy-<package>-windows`, and a failed build that names no member of the
/// workspace is the fault `windows-clippy-workspace-windows` (a dependency that does not
/// build for Windows). A run that does not end, a closed pool, a fault of the machine
/// ([`parse::MACHINE_FAULTS`]), and a driver that does not reach the work container (a run
/// without the line `sync:` of the driver) are `not-run`: a failed host build of the
/// driver (a fault of the driver or of a manifest) is a cause of the repository, each
/// other cause is of the machine.
pub fn windows_clippy(context: &Context, host_full: Option<&str>) -> Outcome {
    windows_clippy_within(context, host_full, WINDOWS_CLIPPY_LIMIT)
}

/// [`windows_clippy`] with the time limit `limit`.
pub fn windows_clippy_within(
    context: &Context,
    host_full: Option<&str>,
    limit: Duration,
) -> Outcome {
    let mut outcome = Outcome::default();
    let command = WINDOWS_CLIPPY.join(" ");
    let not_run = |outcome: &mut Outcome, why: Why| {
        outcome.not_run("windows-clippy", "windows", "run", &command, &why);
    };
    if let Some(why) = host_full {
        not_run(&mut outcome, Why::machine(why));
        return outcome;
    }
    let ended = run::run(
        &context.tree,
        &context.logs,
        "windows-clippy",
        &WINDOWS_CLIPPY,
        limit,
    );
    outcome.ran("windows-clippy", "windows", ended.seconds);
    if ended.passed() {
        outcome.passed.push(Pass::all("windows-clippy", "windows"));
        return outcome;
    }
    if ryn_land::lease::closed_after(ended.status, &context.dc_lease, LINUX_POOLS[0]) {
        let why = format!(
            "{} (dc-lease exit status {}): the Windows clippy does not run",
            ryn_land::lease::owner_closed(LINUX_POOLS[0]),
            ryn_land::lease::CLOSED
        );
        not_run(&mut outcome, Why::machine(why));
        return outcome;
    }
    if !ended.completed() {
        not_run(&mut outcome, Why::machine(ended.why_not_run(limit)));
        return outcome;
    }
    let errors = ended.text.lines().any(|l| l.starts_with("error"));
    let reached = ended.text.lines().any(|l| l.starts_with("sync: "));
    if let Some(line) = parse::machine_fault(&ended.text) {
        not_run(
            &mut outcome,
            Why::machine(format!("the machine failed: {line}")),
        );
        return outcome;
    }
    if !reached && errors {
        not_run(
            &mut outcome,
            Why::repository(format!(
                "the host build of the driver ryn-windows failed (a fault of the driver or of \
                 a manifest of the workspace), exit status {:?}",
                ended.status
            )),
        );
        if let Some(found) = outcome.found.last_mut() {
            found.output.extend(diagnostics_or_tail(&ended));
        }
        return outcome;
    }
    if !reached || !errors {
        let why = format!("exit status {:?}: {}", ended.status, tail(&ended, 3));
        not_run(&mut outcome, Why::machine(why));
        return outcome;
    }
    // A package that is not a member of the workspace (a dependency) is no fault of its own.
    let members = match workspace_members(&context.tree) {
        Ok(members) => members,
        Err(e) => {
            not_run(&mut outcome, Why::machine(e));
            return outcome;
        }
    };
    let failed: Vec<&parse::Member> = parse::not_compiled(&ended.text)
        .iter()
        .filter_map(|name| members.iter().find(|m| &m.name == name))
        .collect();
    let fault = |name: &str, output: Vec<String>| {
        Observation::new("windows-clippy", Kind::Fault, "windows", name, &command)
            .with_output(output)
    };
    if failed.is_empty() {
        outcome
            .found
            .push(fault("workspace", diagnostics_or_tail(&ended)));
    }
    for member in failed {
        let output = parse::diagnostics_of(&ended.text, member);
        outcome.found.push(fault(&member.name, output));
    }
    // The run ended: the finding of a run that did not run is confirmed.
    outcome
        .passed
        .push(Pass::these("windows-clippy", "windows", vec!["run".into()]));
    outcome
}

/// The packages of the workspace of `tree` (`cargo metadata --no-deps`).
pub(crate) fn workspace_members(tree: &Path) -> Result<Vec<parse::Member>, String> {
    let mut command = std::process::Command::new("cargo");
    command
        .args([
            "metadata",
            "--no-deps",
            "--offline",
            "--format-version",
            "1",
        ])
        .current_dir(tree);
    let done = ryn_api::child::run(&mut command, None, SHORT_LIMIT)
        .map_err(|e| format!("cargo metadata: {e}"))?;
    if !done.status.success() {
        return Err(format!(
            "cargo metadata: {}",
            String::from_utf8_lossy(&done.stderr).trim()
        ));
    }
    parse::members(&String::from_utf8_lossy(&done.stdout))
}

/// The detector `gate`: the steps of `tools/land` on the commit (`ryn_land::land::QUICK`
/// and `GATE`), then the daily set (`ryn_land::daily::DAILY_STEP`), each to its end. A test
/// that fails in the step `nextest` or `daily` runs alone 3 times: if it passes once, it is
/// unstable. If one of these steps did not run each test, no finding of a test passes.
pub fn gate(context: &Context, host_full: Option<&str>) -> Outcome {
    let mut outcome = Outcome::default();
    let steps = ryn_land::land::QUICK
        .iter()
        .chain(ryn_land::land::GATE.iter())
        .chain(std::iter::once(&ryn_land::daily::DAILY_STEP));
    if let Some(why) = host_full {
        outcome.not_run(
            "gate",
            "linux",
            "run",
            "tools/land --dry-run",
            &Why::machine(why),
        );
        return outcome;
    }
    let mut passed = Vec::new();
    let mut completed = true;
    let mut synced = true;
    let mut seconds = 0;
    for (name, words) in steps {
        // The filter of a step of nextest is one word with spaces.
        let command = words
            .iter()
            .map(|w| ryn_api::command_line::shell_word(w))
            .collect::<Vec<_>>()
            .join(" ");
        let in_box = words.first() == Some(&"tools/readwyn-linux");
        if in_box && !synced {
            // The finding of the step sync names the cause.
            completed = false;
            continue;
        }
        let ended = run::run(
            &context.tree,
            &context.logs,
            &format!("gate-{name}"),
            &require_all(words),
            STEP_LIMIT,
        );
        seconds += ended.seconds;
        if ended.passed() {
            passed.push((*name).to_owned());
            continue;
        }
        if in_box && ryn_land::lease::closed_after(ended.status, &context.dc_lease, LINUX_POOLS[0])
        {
            // The wrapper passes the status of `dc-lease` through: no later step of the
            // work container claims the closed pool again.
            let why = format!(
                "{} (dc-lease exit status {}): no step in the work container runs",
                ryn_land::lease::owner_closed(LINUX_POOLS[0]),
                ryn_land::lease::CLOSED
            );
            outcome.not_run("gate", "linux", name, &command, &Why::machine(why));
            completed = false;
            synced = false;
            continue;
        }
        if !ended.completed() {
            outcome.not_run(
                "gate",
                "linux",
                name,
                &command,
                &Why::machine(ended.why_not_run(STEP_LIMIT)),
            );
            completed = false;
            if *name == "sync" {
                synced = false;
            }
            continue;
        }
        let tests = ryn_test_rules::log::failed_tests(&ended.text);
        // 100 is the exit status of nextest for a run with a failed test.
        let whole = ended.status == Some(100) && parse::nextest_ran_all(&ended.text);
        if TEST_STEPS.contains(name) && !whole {
            completed = false;
        }
        if TEST_STEPS.contains(name) && !tests.is_empty() {
            let (found, closed) = failed_tests(context, &ended, &tests, &command);
            outcome.found.extend(found);
            if closed {
                // A run alone found the pool closed by the owner: no later step of the work
                // container claims it again.
                completed = false;
                synced = false;
            }
            if closed || whole {
                continue;
            }
        }
        let mut output = diagnostics_or_tail(&ended);
        if !tests.is_empty() {
            output.insert(0, format!("failed tests: {}", tests.join("; ")));
        }
        outcome.found.push(
            Observation::new("gate", Kind::Fault, "linux", name, &command).with_output(output),
        );
        if *name == "sync" {
            synced = false;
        }
    }
    passed.push("run".to_owned());
    outcome.passed.push(if completed {
        Pass::all("gate", "linux")
    } else {
        Pass::these("gate", "linux", passed)
    });
    outcome.ran("gate", "linux", seconds);
    outcome
}

/// The setting of [`ryn_test_rules::REQUIRE_ALL`] in each step of the gate.
const REQUIRE_ALL: &str = "RYN_REQUIRE_ALL=1";

/// The words of a step of the gate with `RYN_REQUIRE_ALL=1`, as `tools/land` runs it: a test
/// that skips fails.
fn require_all<'a>(words: &[&'a str]) -> Vec<&'a str> {
    let mut all = vec!["env", REQUIRE_ALL];
    all.extend_from_slice(words);
    all
}

/// The steps of the detector `gate` that run tests with nextest: a failed test of one of
/// them runs alone.
const TEST_STEPS: [&str; 2] = ["nextest", "daily"];

/// The findings of the tests that failed in a step of [`TEST_STEPS`], whose command is
/// `gate_command`, and true if a run alone found the pool of the work container closed by
/// the owner.
fn failed_tests(
    context: &Context,
    gate: &Ended,
    tests: &[String],
    gate_command: &str,
) -> (Vec<Observation>, bool) {
    let mut found = Vec::new();
    // True after a run alone found the pool of the work container closed by the owner: no
    // later run alone claims it again.
    let mut closed = false;
    for (n, test) in tests.iter().enumerate() {
        let output = parse::test_output(&gate.text, test);
        let Some((binary, name)) = test.split_once(' ') else {
            continue;
        };
        let filter = format!("binary_id({binary}) & test(={name})");
        let words = [
            "tools/readwyn-linux",
            "box",
            "cargo",
            "nextest",
            "run",
            "--profile",
            "container",
            "--workspace",
            "-E",
            filter.as_str(),
        ];
        let alone_command = format!("{} '{filter}'", words[..9].join(" "));
        let mut seen = Observation::new("gate", Kind::Fault, "linux", test, &alone_command)
            .with_output(output);
        if n < MOST_RUNS_ALONE && tests.len() <= MOST_RUNS_ALONE {
            let mut any_pass = false;
            for round in 1..=RUNS_ALONE {
                if closed {
                    break;
                }
                let label = format!("gate-alone-{}-{round}", slug(name));
                let ended = run::run(
                    &context.tree,
                    &context.logs,
                    &label,
                    &require_all(&words),
                    STEP_LIMIT,
                );
                closed =
                    ryn_land::lease::closed_after(ended.status, &context.dc_lease, LINUX_POOLS[0]);
                let result = if closed {
                    format!("not run: {}", ryn_land::lease::owner_closed(LINUX_POOLS[0]))
                } else if ended.passed() {
                    any_pass = true;
                    "pass".to_owned()
                } else if ended.completed() {
                    format!("fail (exit status {:?})", ended.status)
                } else {
                    format!("did not run: {}", ended.why_not_run(STEP_LIMIT))
                };
                seen.alone.push(format!(
                    "run {round} alone: {result} in {} s; log {}",
                    ended.seconds,
                    ended.log.display()
                ));
            }
            if closed && !any_pass {
                // The runs alone cannot tell a fault from an unstable test.
                let why = Why::machine(format!(
                    "{} (dc-lease exit status {}): no run alone of the test after it",
                    ryn_land::lease::owner_closed(LINUX_POOLS[0]),
                    ryn_land::lease::CLOSED
                ));
                let mut not_run = Observation::not_run("gate", "linux", test, &alone_command, &why);
                not_run.output.extend(seen.output);
                not_run.alone = seen.alone;
                seen = not_run;
            } else if any_pass {
                seen.kind = Kind::Unstable;
                seen.command = gate_command.to_owned();
                seen.output.insert(
                    0,
                    "it failed in the gate (the command), and passed alone (see `alone`)".into(),
                );
            }
        } else {
            seen.alone.push(format!(
                "no run alone: {} tests failed, more than {MOST_RUNS_ALONE}",
                tests.len()
            ));
        }
        found.push(seen);
    }
    (found, closed)
}

/// The command of the detector `journeys` on `system`: `ryn-journeys run SYSTEM` with no
/// journey named, so each journey of the list runs, also `gate`, the journey of each
/// landing. A landing whose journey did not run (`journey not-checked`) so gets its journey
/// on the head of `main` in the next run of the detector `journeys-linux`.
pub(crate) fn journeys_words(system: &str) -> [&str; 8] {
    [
        "cargo",
        "run",
        "-q",
        "-p",
        "ryn-journeys",
        "--",
        "run",
        system,
    ]
}

/// The detector `journeys` on `system` (`linux` or `macos`): each journey of `ryn-journeys
/// list`, once, within `limit` of the number of journeys of the list.
/// The runs of the journeys `ids` on `system`: one for each journey, and `old-data` once
/// for each saved home of `system` in the tree.
pub fn run_count(ids: &[String], tree: &Path, system: &str) -> usize {
    if !ids.iter().any(|id| id == "old-data") {
        return ids.len();
    }
    let homes = std::fs::read_dir(tree.join("tools/journeys/homes").join(system))
        .map(|entries| entries.flatten().filter(|e| e.path().is_dir()).count())
        .unwrap_or(0);
    // An empty list is one line of `old-data`, with no run.
    ids.len() - 1 + homes.max(1)
}

pub fn journeys(
    context: &Context,
    system: &str,
    host_full: Option<&str>,
    limit: &dyn Fn(usize) -> Duration,
) -> Outcome {
    let mut outcome = Outcome::default();
    let command = format!("cargo run -p ryn-journeys -- run {system}");
    if let Some(why) = host_full {
        outcome.not_run("journeys", system, "run", &command, &Why::machine(why));
        return outcome;
    }
    let list_words = ["cargo", "run", "-q", "-p", "ryn-journeys", "--", "list"];
    let list = run::run(
        &context.tree,
        &context.logs,
        &format!("journeys-list-{system}"),
        &list_words,
        SHORT_LIMIT,
    );
    if !list.completed() {
        let why = format!("ryn-journeys list: {}", list.why_not_run(SHORT_LIMIT));
        outcome.not_run("journeys", system, "run", &command, &Why::machine(why));
        return outcome;
    }
    if !list.passed() {
        // A journey file that does not read is a fault of the repository.
        outcome.found.push(
            Observation::new(
                "journeys",
                Kind::Fault,
                "any",
                "list",
                &list_words.join(" "),
            )
            .with_output(last_lines(&list.text, 40)),
        );
    }
    if list.passed() {
        outcome
            .passed
            .push(Pass::these("journeys", "any", vec!["list".into()]));
    }
    let ids = parse::journey_ids(&list.text);
    let limit = limit(run_count(&ids, &context.tree, system));
    let words = journeys_words(system);
    let ended = run::run(
        &context.tree,
        &context.logs,
        &format!("journeys-{system}"),
        &words,
        limit,
    );
    let list = list_of(list.passed(), &ids, &context.tree);
    journeys_ran(outcome, system, &command, list, &ended, limit)
}

/// The journey IDs of `ryn-journeys list`.
enum List<'a> {
    /// The list passed, and its IDs are the journey files of the tree: it holds each
    /// journey.
    Whole(&'a [String]),
    /// Not a whole list: the list failed (it stopped at a journey that does not read, and
    /// `run` can still run the journeys after it), the reader of its text missed a journey
    /// or took another line for one, or the folder of the journey files did not read.
    Cut(&'a [String]),
}

/// The list of the IDs `ids` that `ryn-journeys list` printed: whole only if the list
/// `passed` and `ids` are the names of the journey files of `tree`
/// (`tools/journeys/journeys/<id>.json`). The text of `list` alone does not prove that
/// `parse::journey_ids` read each journey: an `about` with a line break, or a new form of
/// the text, hides a journey from it.
fn list_of<'a>(passed: bool, ids: &'a [String], tree: &Path) -> List<'a> {
    let read: BTreeSet<&str> = ids.iter().map(String::as_str).collect();
    let whole = passed
        && journey_files(tree)
            .is_some_and(|files| files.iter().map(String::as_str).eq(read.iter().copied()));
    if whole {
        List::Whole(ids)
    } else {
        List::Cut(ids)
    }
}

/// The names of the journey files of `tree` (`tools/journeys/journeys/<id>.json`), or
/// `None` if the folder does not read.
fn journey_files(tree: &Path) -> Option<BTreeSet<String>> {
    let entries = std::fs::read_dir(tree.join("tools/journeys/journeys")).ok()?;
    let mut names = BTreeSet::new();
    for entry in entries {
        let path = entry.ok()?.path();
        if path.extension().is_some_and(|e| e == "json")
            && let Some(stem) = path.file_stem().and_then(|s| s.to_str())
        {
            names.insert(stem.to_owned());
        }
    }
    Some(names)
}

/// The outcome of the run `ended` of the journeys of `list` on `system`, added to
/// `outcome`. A journey passes only if it printed `PASS` in this run (`Pass::these`): a
/// journey that failed, printed `NOT RUN`, or printed no line (a run stopped at its limit)
/// keeps each of its findings. Only with a whole list (`list_of`: the IDs are the journey
/// files of the tree), a finding of a name that is no journey of the list and no line of the
/// run passes too (`Pass::except`), for example a message of the compiler that an older
/// reader of the list took for a journey. Any other list can miss a journey, so it gives no
/// `Pass::except`.
fn journeys_ran(
    mut outcome: Outcome,
    system: &str,
    command: &str,
    list: List,
    ended: &Ended,
    limit: Duration,
) -> Outcome {
    let (List::Whole(ids) | List::Cut(ids)) = list;
    let lines = parse::journey_lines(&ended.text);
    if lines.is_empty() {
        let text = format!("{}: {}", ended.why_not_run(limit), tail(ended, 5));
        outcome.not_run(
            "journeys",
            system,
            "run",
            command,
            &no_line_cause(ended, text),
        );
        return outcome;
    }
    let mut passed = vec!["run".to_owned()];
    for line in &lines {
        let one = format!("cargo run -p ryn-journeys -- run {system} {}", line.id);
        match line.verdict {
            Verdict::Pass => passed.push(line.id.clone()),
            Verdict::Fail => {
                let mut output = vec![line.line.clone()];
                if let Some(record) = &line.record {
                    output.push(format!("record: {record}"));
                    let steps = std::fs::read_to_string(Path::new(record).join("steps.md"));
                    output.extend(last_lines(&steps.unwrap_or_default(), 30));
                }
                outcome.found.push(
                    Observation::new("journeys", Kind::Fault, system, &line.id, &one)
                        .with_output(output),
                );
            }
            Verdict::NotRun => {
                // `ryn-journeys` says NOT RUN when the machine does not fit the journey.
                let why = Why::machine(line.line.clone());
                let mut seen = Observation::not_run("journeys", system, &line.id, &one, &why);
                if let Some(record) = &line.record {
                    seen.output.push(format!("record: {record}"));
                }
                outcome.found.push(seen);
            }
        }
    }
    let why = if ended.timed_out {
        Why::machine(format!(
            "the run of the journeys {}",
            ended.why_not_run(limit)
        ))
    } else if ended.status == Some(NOT_RUN_STATUS) {
        Why::machine("the run said NOT RUN and printed no line for this journey")
    } else {
        Why::repository("the run printed no line for this journey")
    };
    for id in ids.iter().filter(|id| !lines.iter().any(|l| &l.id == *id)) {
        outcome
            .found
            .push(Observation::not_run("journeys", system, id, command, &why));
    }
    if matches!(list, List::Whole(_)) {
        let mut checked: Vec<String> = ids.to_vec();
        checked.extend(lines.iter().map(|l| l.id.clone()));
        checked.extend(passed.iter().cloned());
        outcome
            .passed
            .push(Pass::except("journeys", system, checked));
    }
    outcome.passed.push(Pass::these("journeys", system, passed));
    outcome.ran("journeys", system, ended.seconds);
    outcome
}

/// The messages of the compiler in the output, else its last 40 lines.
pub(crate) fn diagnostics_or_tail(ended: &Ended) -> Vec<String> {
    let found = parse::diagnostics(&ended.text);
    if found.is_empty() {
        last_lines(&ended.text, 40)
    } else {
        found
    }
}

/// The last `count` lines of the output, in one line.
pub(crate) fn tail(ended: &Ended, count: usize) -> String {
    last_lines(&ended.text, count).join(" / ")
}

#[cfg(test)]
#[path = "detectors_tests.rs"]
pub(crate) mod tests;
