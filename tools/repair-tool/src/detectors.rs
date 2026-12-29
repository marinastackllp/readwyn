use std::collections::BTreeSet;
use std::ffi::OsStr;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::cut::Parts;
use crate::finding::{Kind, Observation, State, Why, id_of, last_lines, slug};
use crate::mark::shows_only;
use crate::parse::{self, Verdict};
use crate::run::{self, Ended};
use crate::store::Pass;
use ryn_land::journey;

pub const LINUX_POOLS: [&str; 2] = ["readwyn-linux", "readwyn-linux-desktop"];

const STEP_LIMIT: Duration = Duration::from_secs(60 * 60);
pub const JOURNEYS_LIMIT: Duration = Duration::from_secs(120 * 60);
const NOT_RUN_STATUS: i32 = 2;
const SHORT_LIMIT: Duration = Duration::from_secs(15 * 60);
const RUNS_ALONE: usize = 3;
const MOST_RUNS_ALONE: usize = 10;
pub const HOST_FREE_GIB: u64 = 20;
const LAND_CHECK_COMMITS: usize = 20;
const LANDING_DAYS: i64 = 7;
const LANDING_BRANCHES: usize = 2;
const LANDINGS_WITHOUT_MACOS: usize = 3;
const LANDINGS_WITHOUT_JOURNEY: usize = 3;
const CO_CHANGE_WINDOW: usize = 200;
const CO_CHANGE_FEWEST: usize = 50;
const CO_CHANGE_CRATES: usize = 5;
const CO_CHANGE_SHARE_PERCENT: usize = 5;
const WIDE: &str = "wide: ";
const TEXT_INDENT: &str = "  ";

pub struct Context {
    pub tree: PathBuf,
    pub commit: String,
    pub logs: PathBuf,
    pub state: PathBuf,
    pub mac_wait: Duration,
    pub macos_closed: Option<String>,
    pub dc_lease: String,
    pub now: time::OffsetDateTime,
    pub started: std::time::Instant,
}

#[derive(Debug, Default)]
pub struct Outcome {
    pub found: Vec<Observation>,
    pub passed: Vec<Pass>,
    pub lines: Vec<String>,
    pub land_check_head: Option<String>,
    pub inbox_files: Vec<InboxFile>,
}

#[derive(Debug)]
pub struct InboxFile {
    path: PathBuf,
    finding: String,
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
        self.inbox_files.extend(other.inbox_files);
    }
}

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

fn read_text(path: &Path) -> io::Result<String> {
    let bytes = std::fs::read(path)?;
    let utf16 = |unit: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = bytes[2..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| unit(*pair))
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

pub fn owner(context: &Context) -> Outcome {
    let mut outcome = Outcome::default();
    let inbox = context.state.join("inbox");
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
    files.retain(|p| {
        let hidden = p
            .file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with('.'));
        !hidden && !std::fs::metadata(p).is_ok_and(|m| !m.is_file())
    });
    files.sort();
    let store = crate::store::Store::at(&context.state);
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
        outcome.inbox_files.push(InboxFile {
            finding: seen.id(),
            path: file,
        });
        outcome.found.push(seen);
    }
    outcome.passed.push(Pass::all("owner", "any"));
    outcome.ran("owner", "any", 0);
    outcome
}

pub fn move_recorded_files(store: &crate::store::Store, now: &str, files: &[InboxFile]) {
    let read = store.dir.join("inbox").join("read");
    for file in files {
        let recorded = store.get(&file.finding).ok().flatten();
        let Some(file_name) = file.path.file_name() else {
            continue;
        };
        if recorded.is_none_or(|finding| finding.last_found != now) {
            continue;
        }
        let _ = std::fs::create_dir_all(&read);
        let mut kept = read.join(file_name);
        let mut number = 1;
        while kept.exists() {
            number += 1;
            kept = read.join(format!("{number}-{}", file_name.to_string_lossy()));
        }
        let _ = std::fs::rename(&file.path, kept);
    }
}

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
    let store = crate::store::Store::at(&context.state);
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

pub fn journey_name() -> String {
    format!("journey-{}", journey::JOURNEY)
}

/// A failed step can stop before the test of `name` ran, and a landing of documents only runs no
/// test.
fn check_passed(landing: &parse::Landing, name: &str) -> bool {
    use ryn_land::record;
    if name == journey_name() {
        return landing.journey.starts_with("pass");
    }
    let mut steps = record::QUICK.iter().chain(&record::GATE);
    landing.macos != "skipped" && !steps.any(|s| landing.failed_checks.iter().any(|c| c == s))
}

fn landings_found(lines: &[&parse::Landing], command: &str) -> Vec<Observation> {
    let mut found = Vec::new();
    let mut branches_of: std::collections::BTreeMap<&str, Vec<&parse::Landing>> =
        Default::default();
    for landing in lines {
        for test in &landing.failed_tests {
            let of = branches_of.entry(test.as_str()).or_default();
            let text = landing.failure_text(test);
            if !of.iter().any(|l| {
                l.branch == landing.branch
                    && (text.is_empty() || shows_only(&l.failure_text(test), &text))
            }) {
                of.push(landing);
            }
        }
    }
    for (test, landings) in branches_of {
        let branches: BTreeSet<&str> = landings.iter().map(|l| l.branch.as_str()).collect();
        if branches.len() < LANDING_BRANCHES {
            continue;
        }
        let output = landings
            .iter()
            .flat_map(|l| {
                let text = l.failure_text(test);
                std::iter::once(format!(
                    "{} {} {}: failed in the gate",
                    l.time, l.branch, l.tip
                ))
                .chain(text.into_iter().map(|line| format!("{TEXT_INDENT}{line}")))
            })
            .collect();
        found.push(
            Observation::new("landings", Kind::Unstable, "linux", test, command)
                .with_output(output),
        );
    }
    let second = format!("pass: {}", journey::SECOND_RUN);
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

pub fn failure_text(output: &[String]) -> Vec<String> {
    let mut text = Vec::new();
    for line in output {
        if let Some(line) = line.strip_prefix(TEXT_INDENT) {
            text.push(line.to_owned());
        } else if let Some((_, failure)) = line.split_once(journey::FIRST_RUN) {
            let (head, tail) = failure
                .split_once(journey::ERROR_ENDS)
                .unwrap_or((failure, ""));
            // The record is a folder with the time of the run.
            let head = head.split_once(journey::RECORD).map_or(head, |(h, _)| h);
            text.push(head.to_owned());
            text.extend(tail.split(journey::ERROR_LINES).map(str::to_owned));
        }
    }
    text
}

/// The landings before a fix hold its fault, so a detector of a past window counts only the ones
/// after it.
/// If `head` does not hold the landing, the fix never reached the window: the whole window counts.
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

fn holds(tree: &Path, old: &str, new: &str) -> bool {
    crate::detect::git(tree, &["merge-base", "--is-ancestor", old, new]).is_ok()
}

fn after_landing<'a>(tree: &Path, landing: &str, commits: &[&'a str]) -> BTreeSet<&'a str> {
    commits
        .iter()
        .copied()
        .filter(|commit| holds(tree, landing, commit) && !holds(tree, commit, landing))
        .collect()
}

fn no_verdict_line(what: &str, name: &str, landing: &str) -> String {
    format!(
        "{what}: no verdict on {name}: no landing after its landing {} ran its check yet",
        short(landing)
    )
}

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

const LAND_CHECK_HEAD: &str = "land-check.head";

/// Call it only after the record of the findings of that run: the next run does not read them
/// again.
pub fn keep_land_check_head(state: &Path, head: &str) -> std::io::Result<()> {
    std::fs::write(state.join(LAND_CHECK_HEAD), format!("{head}\n"))
}

pub fn land_check(context: &Context) -> Outcome {
    let mut outcome = Outcome::default();
    let store = crate::store::Store::at(&context.state);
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

fn commit_of(line: &str) -> Option<&str> {
    let rest = line
        .strip_prefix("macOS not checked: ")
        .or_else(|| line.strip_prefix("journey not checked: "))
        .unwrap_or(line);
    let (commit, _) = rest.split_once(' ')?;
    let hex = !commit.is_empty() && commit.chars().all(|c| c.is_ascii_hexdigit());
    hex.then_some(commit)
}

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

fn lines_of(text: &str, commits: &BTreeSet<&str>) -> String {
    let lines: Vec<&str> = text
        .lines()
        .filter(|l| commit_of(l).is_some_and(|c| commits.contains(c)))
        .collect();
    lines.join("\n")
}

fn newest_landings(text: &str) -> String {
    let mut newest = BTreeSet::new();
    for commit in text.lines().filter_map(commit_of) {
        if newest.len() < LAND_CHECK_COMMITS {
            newest.insert(commit);
        }
    }
    lines_of(text, &newest)
}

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
            "{WIDE}{} {} crates ({}): {}{revert}",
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

pub fn wide_commits(output: &[String]) -> Vec<(&str, &String)> {
    output
        .iter()
        .filter_map(|line| Some((line.strip_prefix(WIDE)?.split_whitespace().next()?, line)))
        .collect()
}

fn co_change_commits(tree: &Path, commit: &str) -> Result<Vec<parse::CrateCommit>, Why> {
    let git = |args: &[&str]| crate::detect::git(tree, args).map_err(Why::machine);
    if git(&["rev-parse", "--is-shallow-repository"])? == "true" {
        return Err(Why::repository(
            "the clone is shallow: its history is not complete",
        ));
    }
    // `--full-history`: with a path, git leaves out a side of a merge that has the same tree as the
    // other side.
    // `core.quotePath=false`: a folder name that is not ASCII stays as it is.
    let log = git(&[
        "-c",
        "core.quotePath=false",
        "log",
        "--no-merges",
        // Leaves out the first commit of the repository, which brings each file at once. Also with
        // a path, git counts all parents here.
        "--min-parents=1",
        "--no-renames",
        "--full-history",
        // A commit with a clock behind stays near the tip.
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

fn short(hash: &str) -> &str {
    &hash[..hash.len().min(10)]
}

fn time_of(seconds: i64) -> String {
    time::OffsetDateTime::from_unix_timestamp(seconds)
        .map(crate::detect::stamp)
        .unwrap_or_else(|_| seconds.to_string())
}

fn no_line_cause(ended: &Ended, text: String) -> Why {
    if ended.completed() && ended.status != Some(NOT_RUN_STATUS) {
        Why::repository(text)
    } else {
        Why::machine(text)
    }
}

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

/// The arguments name no package, so the driver adds its default ones: their list has one home,
/// `tools/windows-driver/src/xwin.rs`.
pub const WINDOWS_CLIPPY: [&str; 6] = [
    "tools/readwyn-windows",
    "clippy",
    "--keep-going",
    "--",
    "-D",
    "warnings",
];

const WINDOWS_CLIPPY_LIMIT: Duration = Duration::from_secs(30 * 60);

pub fn windows_clippy(context: &Context, host_full: Option<&str>) -> Outcome {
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
        WINDOWS_CLIPPY_LIMIT,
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
        not_run(
            &mut outcome,
            Why::machine(ended.why_not_run(WINDOWS_CLIPPY_LIMIT)),
        );
        return outcome;
    }
    let errors = ended.text.lines().any(|l| l.starts_with("error"));
    let reached = ended.text.lines().any(|l| l.starts_with("sync: "));
    if let Some(why) = machine_failed(&ended) {
        not_run(&mut outcome, why);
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
    outcome
        .passed
        .push(Pass::these("windows-clippy", "windows", vec!["run".into()]));
    outcome
}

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

type Step = (&'static str, &'static [&'static str]);

pub fn gate(context: &Context, host_full: Option<&str>) -> Outcome {
    let steps = [
        &ryn_land::land::QUICK[..],
        &ryn_land::land::GATE,
        &[ryn_land::daily::DAILY_STEP],
    ]
    .concat();
    gate_of(context, host_full, &steps)
}

fn gate_of(context: &Context, host_full: Option<&str>, steps: &[Step]) -> Outcome {
    let mut outcome = Outcome::default();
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
        let command = words
            .iter()
            .map(|w| ryn_api::command_line::shell_word(w))
            .collect::<Vec<_>>()
            .join(" ");
        let in_box = words.first() == Some(&"tools/readwyn-linux");
        if in_box && !synced {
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

const REQUIRE_ALL: &str = "RYN_REQUIRE_ALL=1";

fn require_all<'a>(words: &[&'a str]) -> Vec<&'a str> {
    let mut all = vec!["env", REQUIRE_ALL];
    all.extend_from_slice(words);
    all
}

const TEST_STEPS: [&str; 2] = ["nextest", "daily"];

fn failed_tests(
    context: &Context,
    gate: &Ended,
    tests: &[String],
    gate_command: &str,
) -> (Vec<Observation>, bool) {
    let mut found = Vec::new();
    let mut closed = false;
    for (n, test) in tests.iter().enumerate() {
        let output = ryn_test_rules::log::test_output(&gate.text, test);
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

/// `old-data` runs one time for each saved home.
fn runs_of(id: &str, tree: &Path, system: &str) -> usize {
    if id != "old-data" {
        return 1;
    }
    std::fs::read_dir(tree.join("tools/journeys/homes").join(system))
        .map(|entries| entries.flatten().filter(|e| e.path().is_dir()).count())
        .unwrap_or(0)
        .max(1)
}

pub fn run_count(ids: &[String], tree: &Path, system: &str) -> usize {
    ids.iter().map(|id| runs_of(id, tree, system)).sum()
}

/// A part of a run has the name of the finding that it gives if it does not run.
pub fn part(detector: &str, system: &str, name: &str) -> String {
    format!("{detector} {system} {name}")
}

pub fn journeys(
    context: &Context,
    system: &str,
    host_full: Option<&str>,
    limit: &dyn Fn(usize) -> Duration,
    parts: &dyn Parts,
) {
    let mut outcome = Outcome::default();
    let command = format!("cargo run -p ryn-journeys -- run {system}");
    let run_part = part("journeys", system, "run");
    if let Some(why) = host_full {
        outcome.not_run("journeys", system, "run", &command, &Why::machine(why));
        return parts.end(&[run_part], outcome);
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
        return parts.end(&[run_part], outcome);
    }
    if list.passed() {
        outcome
            .passed
            .push(Pass::these("journeys", "any", vec!["list".into()]));
    } else {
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
    parts.end(&[], outcome);
    let ids = parse::journey_ids(&list.text);
    let mut names: Vec<String> = ids.iter().map(|id| part("journeys", system, id)).collect();
    if !names.is_empty() {
        parts.split(&run_part, names.clone());
    }
    let limit = limit(run_count(&ids, &context.tree, system));
    let words = journeys_words(system);
    let mut saved = BTreeSet::new();
    let ended = run::follow(
        &context.tree,
        &context.logs,
        &format!("journeys-{system}"),
        &words,
        limit,
        &mut |text| save_ended_journeys(text, system, &context.tree, &mut saved, parts),
    );
    let list = list_of(list.passed(), &ids, &context.tree);
    let rest = journeys_ran(system, &command, list, &ended, limit, &saved);
    names.push(run_part);
    parts.end(&names, rest);
}

/// The lines of the journeys that ended. The last line of `text` that is not indented can be cut,
/// or more lines of its journey can follow it.
fn ended_lines(text: &str) -> Vec<parse::JourneyLine> {
    let mut start = 0;
    let mut last = 0;
    for line in text.split_inclusive('\n') {
        if line.ends_with('\n') && !line.starts_with("  ") {
            last = start;
        }
        start += line.len();
    }
    parse::journey_lines(&text[..last])
}

fn save_ended_journeys(
    text: &str,
    system: &str,
    tree: &Path,
    saved: &mut BTreeSet<String>,
    parts: &dyn Parts,
) {
    let lines = ended_lines(text);
    for line in &lines {
        let own: Vec<&parse::JourneyLine> = lines.iter().filter(|l| l.id == line.id).collect();
        if own.len() < runs_of(&line.id, tree, system) || !saved.insert(line.id.clone()) {
            continue;
        }
        let name = part("journeys", system, &line.id);
        parts.end(&[name], lines_outcome(system, &own));
    }
}

enum List<'a> {
    Whole(&'a [String]),
    Cut(&'a [String]),
}

/// A list that passed is no proof: an `about` with a line break hides a journey from
/// `parse::journey_ids`.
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

fn lines_outcome(system: &str, lines: &[&parse::JourneyLine]) -> Outcome {
    let mut outcome = Outcome::default();
    let mut passed = vec!["run".to_owned()];
    for line in lines {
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
                let why = Why::machine(line.line.clone());
                let mut seen = Observation::not_run("journeys", system, &line.id, &one, &why);
                if let Some(record) = &line.record {
                    seen.output.push(format!("record: {record}"));
                }
                outcome.found.push(seen);
            }
        }
    }
    outcome.passed.push(Pass::these("journeys", system, passed));
    outcome
}

fn journeys_ran(
    system: &str,
    command: &str,
    list: List,
    ended: &Ended,
    limit: Duration,
    saved: &BTreeSet<String>,
) -> Outcome {
    let (List::Whole(ids) | List::Cut(ids)) = list;
    let lines = parse::journey_lines(&ended.text);
    if lines.is_empty() {
        let mut outcome = Outcome::default();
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
    let left: Vec<&parse::JourneyLine> = lines.iter().filter(|l| !saved.contains(&l.id)).collect();
    let mut outcome = lines_outcome(system, &left);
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
        checked.push("run".to_owned());
        outcome
            .passed
            .push(Pass::except("journeys", system, checked));
    }
    outcome.ran("journeys", system, ended.seconds);
    outcome
}

pub(crate) fn diagnostics_or_tail(ended: &Ended) -> Vec<String> {
    let found = parse::diagnostics(&ended.text);
    if found.is_empty() {
        last_lines(&ended.text, 40)
    } else {
        found
    }
}

pub(crate) fn machine_failed(ended: &Ended) -> Option<Why> {
    parse::machine_fault(&ended.text)
        .map(|line| Why::machine(format!("the machine failed: {line}")))
}

pub(crate) fn tail(ended: &Ended, count: usize) -> String {
    last_lines(&ended.text, count).join(" / ")
}

#[cfg(test)]
#[path = "detectors_tests.rs"]
pub(crate) mod tests;
