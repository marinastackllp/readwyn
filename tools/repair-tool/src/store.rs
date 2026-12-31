use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::finding::{Answer, Asked, Attempt, Cause, Decision, Finding, Kind, Observation, State};
use crate::issues::Link;

pub const FOLDERS: [&str; 3] = ["open", "closed", "escalated"];

pub const ATTEMPTS: usize = 2;

pub const STOP: &str = "STOP";

pub const MAIN: &str = "origin/main";

pub const DIR_VARIABLE: &str = "RYN_REPAIR_DIR";

pub fn default_dir() -> Result<PathBuf, String> {
    if let Some(dir) = std::env::var_os(DIR_VARIABLE) {
        return Ok(PathBuf::from(dir));
    }
    let home = std::env::var_os("HOME").ok_or("HOME is not set")?;
    Ok(Path::new(&home).join(".local/state/readwyn-repair"))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pass {
    pub detector: String,
    pub system: String,
    pub names: Names,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Names {
    These(Vec<String>),
    All,
    Except(Vec<String>),
    Binaries(Vec<String>),
    /// Two groups can have a test of one name: only the command of a finding tells its group. The
    /// text is a part of that command.
    OfCommand(Vec<String>, String),
}

impl Pass {
    pub fn these(detector: &str, system: &str, names: Vec<String>) -> Pass {
        Pass {
            detector: detector.to_owned(),
            system: system.to_owned(),
            names: Names::These(names),
        }
    }

    pub fn all(detector: &str, system: &str) -> Pass {
        Pass {
            detector: detector.to_owned(),
            system: system.to_owned(),
            names: Names::All,
        }
    }

    pub fn except(detector: &str, system: &str, names: Vec<String>) -> Pass {
        Pass {
            detector: detector.to_owned(),
            system: system.to_owned(),
            names: Names::Except(names),
        }
    }

    pub fn binaries(detector: &str, system: &str, binaries: Vec<String>) -> Pass {
        Pass {
            detector: detector.to_owned(),
            system: system.to_owned(),
            names: Names::Binaries(binaries),
        }
    }

    pub fn of_command(detector: &str, system: &str, names: Vec<String>, part: String) -> Pass {
        Pass {
            detector: detector.to_owned(),
            system: system.to_owned(),
            names: Names::OfCommand(names, part),
        }
    }

    fn holds(&self, finding: &Finding) -> bool {
        finding.detector == self.detector
            && finding.system == self.system
            && match &self.names {
                Names::All => true,
                Names::These(names) => names.contains(&finding.name),
                Names::Except(names) => !names.contains(&finding.name),
                Names::Binaries(binaries) => {
                    let binary = ryn_test_rules::log::binary_of(&finding.name);
                    binaries.iter().any(|b| b == binary)
                }
                Names::OfCommand(names, part) => {
                    names.contains(&finding.name) && finding.command.contains(part.as_str())
                }
            }
    }

    fn by_name(&self, finding: &Finding) -> bool {
        self.holds(finding) && !matches!(self.names, Names::Binaries(_))
    }
}

#[derive(Debug, Default)]
pub struct Run {
    pub main: String,
    pub now: String,
    pub found: Vec<Observation>,
    pub passed: Vec<Pass>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub new: Vec<String>,
    pub again: Vec<String>,
    pub failed_repairs: Vec<String>,
    pub confirmed: Vec<String>,
    pub named_landings: Vec<String>,
    pub kept: Vec<String>,
    pub kept_changed: Vec<String>,
    pub carried_confirmed: Vec<String>,
}

impl Tally {
    pub fn extend(&mut self, other: Tally) {
        self.new.extend(other.new);
        self.again.extend(other.again);
        self.failed_repairs.extend(other.failed_repairs);
        self.confirmed.extend(other.confirmed);
        self.named_landings.extend(other.named_landings);
        self.kept.extend(other.kept);
        self.kept_changed.extend(other.kept_changed);
        self.carried_confirmed.extend(other.carried_confirmed);
    }
}

const OWNER_DECIDES: [&str; 1] = ["co-change"];

pub struct Store {
    pub dir: PathBuf,
    refused: Mutex<Refused>,
}

/// What a refused `record` wrote: its retry reports `tally`, and does not count `counted` again.
#[derive(Default)]
struct Refused {
    tally: Tally,
    counted: Vec<Counted>,
}

struct Counted {
    main: String,
    now: String,
    seen: Observation,
}

impl Counted {
    fn is(&self, run: &Run, seen: &Observation) -> bool {
        self.main == run.main && self.now == run.now && self.seen == *seen
    }
}

impl Store {
    pub fn open(dir: &Path) -> Result<Store, String> {
        for folder in FOLDERS.iter().chain(&["logs"]) {
            let path = dir.join(folder);
            std::fs::create_dir_all(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        }
        Ok(Store::at(dir))
    }

    pub(crate) fn at(dir: &Path) -> Store {
        Store {
            dir: dir.to_owned(),
            refused: Mutex::default(),
        }
    }

    pub fn lock(&self) -> Result<File, String> {
        let path = self.dir.join("store.lock");
        let file = File::create(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        file.lock()
            .map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(file)
    }

    fn path(&self, folder: &str, id: &str) -> PathBuf {
        self.dir.join(folder).join(format!("{id}.json"))
    }

    pub fn all(&self) -> Result<Vec<Finding>, String> {
        self.all_by(&mut read)
    }

    /// Another process can move a record to another folder during the read.
    fn all_by(&self, read: Read) -> Result<Vec<Finding>, String> {
        loop {
            let paths = self.paths()?;
            let mut all = Vec::new();
            for path in &paths {
                all.extend(read(path)?);
            }
            if self.paths()? == paths {
                return Ok(all);
            }
        }
    }

    fn paths(&self) -> Result<Vec<PathBuf>, String> {
        let mut all = Vec::new();
        for folder in FOLDERS {
            let dir = self.dir.join(folder);
            let mut paths: Vec<PathBuf> = std::fs::read_dir(&dir)
                .map_err(|e| format!("{}: {e}", dir.display()))?
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|e| e == "json"))
                .collect();
            paths.sort();
            all.extend(paths);
        }
        Ok(all)
    }

    pub fn get(&self, id: &str) -> Result<Option<Finding>, String> {
        self.get_by(id, &mut read)
    }

    /// Another process can move the record into a folder that the first round has passed.
    fn get_by(&self, id: &str, read: Read) -> Result<Option<Finding>, String> {
        for folder in FOLDERS.iter().chain(&FOLDERS) {
            if let Some(finding) = read(&self.path(folder, id))? {
                return Ok(Some(finding));
            }
        }
        Ok(None)
    }

    pub fn save(&self, finding: &Finding) -> Result<(), String> {
        let folder = finding.state.folder();
        let path = self.path(folder, &finding.id);
        let text = serde_json::to_string_pretty(finding).map_err(|e| e.to_string())?;
        let new = path.with_extension("json.new");
        std::fs::write(&new, format!("{text}\n")).map_err(|e| format!("{}: {e}", new.display()))?;
        std::fs::rename(&new, &path).map_err(|e| format!("{}: {e}", path.display()))?;
        for other in FOLDERS.iter().filter(|f| **f != folder) {
            let old = self.path(other, &finding.id);
            if old.exists() {
                std::fs::remove_file(&old).map_err(|e| format!("{}: {e}", old.display()))?;
            }
        }
        Ok(())
    }

    /// A save can write the record and then fail at the removal of the record in the old folder.
    fn save_kept(&self, finding: &Finding, tally: Tally) -> (Result<(), String>, bool) {
        let saved = self.save(finding);
        let written =
            saved.is_ok() || self.get(&finding.id).ok().flatten().as_ref() == Some(finding);
        if written {
            self.refused().tally.extend(tally);
        }
        (saved, written)
    }

    fn refused(&self) -> std::sync::MutexGuard<'_, Refused> {
        self.refused.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// The caller can record a run again after an error.
    ///
    /// `contains(landing, main)` is true if the commit `main` holds the commit `landing`. `main`
    /// is the commit of the run or `MAIN`.
    pub fn record(
        &self,
        run: &Run,
        contains: &dyn Fn(&str, &str) -> bool,
    ) -> Result<Tally, String> {
        let mut found: BTreeMap<String, &Observation> = BTreeMap::new();
        for seen in &run.found {
            found.insert(seen.id(), seen);
        }
        for (id, seen) in &found {
            let mut tally = Tally::default();
            let old = self.get(id)?;
            if let Some(old) = &old
                && self.refused().counted.iter().any(|c| c.is(run, seen))
            {
                self.save(old)?;
                continue;
            }
            let finding = match old {
                None => {
                    tally.new.push(id.clone());
                    new_finding(id, seen, run)
                }
                Some(old) => {
                    let before = old.state;
                    let attempt = old.landing_attempt();
                    let finding = found_again(old, seen, run, contains);
                    let list = match (before, finding.state) {
                        (State::Landed, State::Landed) => &mut tally.again,
                        (State::Landed, _) if attempt => &mut tally.failed_repairs,
                        (State::Landed, _) => &mut tally.named_landings,
                        (State::Kept, State::Kept) => &mut tally.kept,
                        (State::Kept, _) => &mut tally.kept_changed,
                        _ => &mut tally.again,
                    };
                    list.push(id.clone());
                    finding
                }
            };
            let (saved, written) = self.save_kept(&finding, tally);
            if written {
                self.refused().counted.push(Counted {
                    main: run.main.clone(),
                    now: run.now.clone(),
                    seen: (*seen).clone(),
                });
            }
            saved?;
        }
        let mut seen = BTreeSet::new();
        for mut finding in self.all()? {
            if found.contains_key(&finding.id) || !run.passed.iter().any(|p| p.holds(&finding)) {
                continue;
            }
            // A stop in a save can leave a finding in two folders: the save of the record that
            // `get` reads removes the other one.
            if !seen.insert(finding.id.clone()) {
                self.save(&self.need(&finding.id)?)?;
                continue;
            }
            if finding.state.folder() == "closed" {
                continue;
            }
            let mut tally = Tally::default();
            if passed(&mut finding, run, contains) {
                tally.confirmed.push(finding.id.clone());
                if let Some(carrier) = finding.carried_by() {
                    tally
                        .carried_confirmed
                        .push(format!("{} (carried by {carrier})", finding.id));
                }
            }
            self.save_kept(&finding, tally).0?;
        }
        let mut refused = self.refused();
        refused
            .counted
            .retain(|c| !run.found.iter().any(|seen| c.is(run, seen)));
        Ok(std::mem::take(&mut refused.tally))
    }

    pub fn need(&self, id: &str) -> Result<Finding, String> {
        self.get(id)?
            .ok_or_else(|| format!("no finding {id} in {}", self.dir.display()))
    }

    pub fn start(&self, id: &str, branch: &str, now: &str) -> Result<Finding, String> {
        let stop = self.dir.join(STOP);
        if stop.exists() {
            return Err(format!(
                "the owner stopped the repairs: {} exists. Start no repair",
                stop.display()
            ));
        }
        let repair = format!("{}{id}", ryn_land::host_disk::REPAIR_PREFIX);
        if branch != repair {
            return Err(format!(
                "the branch of a repair of {id} is {repair}, not {branch}: the cleanup of the \
                 disk of the host removes only the worktrees of that branch"
            ));
        }
        let mut finding = self.need(id)?;
        if OWNER_DECIDES.contains(&finding.detector.as_str()) {
            return Err(format!(
                "{id} is a finding of {}: the owner decides it, and no repair starts. Escalate it \
                 with tools/repair escalate",
                finding.detector
            ));
        }
        if finding.state != State::Open {
            return Err(format!(
                "{id} is {}: only an open finding starts a repair",
                finding.state.word()
            ));
        }
        let attempts = finding.attempts_since_answer();
        if attempts >= ATTEMPTS {
            let after = if finding.answer.is_some() {
                " after the last answer of the owner"
            } else {
                ""
            };
            return Err(format!(
                "{id} had {attempts} attempts{after}: escalate it with what was tried"
            ));
        }
        finding.attempts.push(Attempt {
            started: now.to_owned(),
            branch: branch.to_owned(),
            result: None,
        });
        finding.state = State::InRepair;
        finding
            .notes
            .push(format!("{now}: repair started on {branch}"));
        self.save(&finding)?;
        Ok(finding)
    }

    pub fn landed(
        &self,
        id: &str,
        commit: &str,
        now: &str,
        changes: &dyn Fn(&str) -> Result<Changes, String>,
    ) -> Result<Finding, String> {
        let mut finding = self.in_repair(id)?;
        if finding.detector == "owner" {
            person_found(id, commit, &changes(commit)?)?;
        }
        finding.state = State::Landed;
        finding.landing = Some(commit.to_owned());
        if let Some(attempt) = finding.attempts.last_mut() {
            attempt.result = Some(format!("landed {commit}"));
        }
        finding
            .notes
            .push(format!("{now}: the repair landed as {commit}"));
        self.save(&finding)?;
        Ok(finding)
    }

    pub fn failed(&self, id: &str, why: &str, now: &str) -> Result<Finding, String> {
        let mut finding = self.in_repair(id)?;
        finding.state = State::Open;
        if let Some(attempt) = finding.attempts.last_mut() {
            attempt.result = Some(format!("failed: {why}"));
        }
        finding
            .notes
            .push(format!("{now}: the repair ended without a landing: {why}"));
        self.save(&finding)?;
        Ok(finding)
    }

    pub fn escalate(
        &self,
        id: &str,
        question: &str,
        options: &[String],
        now: &str,
    ) -> Result<Finding, String> {
        let mut finding = self.need(id)?;
        if finding.state == State::InRepair {
            return Err(format!("{id} is in repair: end the repair first"));
        }
        let asked = Asked {
            at: now.to_owned(),
            public: true,
        };
        to_owner(&mut finding, asked, question, options.to_vec());
        finding.notes.push(format!("{now}: escalated: {question}"));
        self.save(&finding)?;
        Ok(finding)
    }

    pub fn answer(
        &self,
        id: &str,
        decision: &Decision,
        text: &str,
        now: &str,
        repo: &dyn Repo,
    ) -> Result<Finding, String> {
        let mut finding = self.need(id)?;
        if finding.state != State::Escalated {
            return Err(format!(
                "{id} is {}: only an escalated finding takes an answer of the owner",
                finding.state.word()
            ));
        }
        if text.trim().is_empty() {
            return Err(format!("the answer to {id} has no text"));
        }
        let mut answer = Answer {
            at: now.to_owned(),
            decision: decision.clone(),
            saw: Vec::new(),
            cause: None,
        };
        let result = match &mut answer.decision {
            Decision::Repair => {
                finding.state = State::Open;
                format!("repair: {id} is open again, with {ATTEMPTS} new attempts")
            }
            Decision::Landed(commit) => {
                *commit = fix_of(&finding, commit, repo)?;
                finding.state = State::Landed;
                finding.landing = Some(commit.clone());
                format!("the fix is {commit} of origin/main: {id} is landed")
            }
            Decision::Keep => {
                finding.state = State::Kept;
                answer.saw = finding.output.clone();
                answer.cause = finding.cause;
                format!("keep: {id} is kept as it is, while a find again shows the same fault")
            }
            Decision::Carried(carrier) => {
                if carrier == id {
                    return Err(format!("{id} cannot carry itself"));
                }
                // No chains: a reminder must name the end.
                let record = self.need(carrier)?;
                if let (State::Escalated, Some(end)) = (record.state, record.carried_by()) {
                    return Err(if end == id {
                        format!("{carrier} is carried by {id}: {id} cannot be carried by it")
                    } else {
                        format!(
                            "{carrier} is carried by {end} itself: answer {id} with carried {end}"
                        )
                    });
                }
                let carried: Vec<String> = self.carried_by(id)?.into_iter().map(|f| f.id).collect();
                if !carried.is_empty() {
                    return Err(format!(
                        "{id} carries {}: answer them first with carried {carrier}",
                        carried.join(", ")
                    ));
                }
                let state = record.state;
                format!(
                    "carried: {carrier} ({}) carries the decision; {id} stays escalated until \
                     it lands",
                    state.word()
                )
            }
        };
        let asked = match finding.question.take() {
            Some(question) => format!(
                " The question was: {question} The options were: {}.",
                if finding.options.is_empty() {
                    "none".to_owned()
                } else {
                    finding.options.join("; ").trim_end_matches('.').to_owned()
                }
            ),
            None => String::new(),
        };
        finding.options.clear();
        finding.notes.push(format!(
            "{now}: the answer of the owner: \"{text}\".{asked} The result: {result}"
        ));
        finding.answer = Some(answer);
        self.save(&finding)?;
        Ok(finding)
    }

    pub fn carried_by(&self, carrier: &str) -> Result<Vec<Finding>, String> {
        Ok(self
            .all()?
            .into_iter()
            .filter(|f| f.state == State::Escalated && f.carried_by() == Some(carrier))
            .collect())
    }

    pub fn reminders(&self, carrier: &Finding) -> Result<Vec<String>, String> {
        let ended = match (carrier.state, &carrier.landing) {
            (State::Landed | State::Confirmed, Some(landing)) => Ended::Landed(landing.clone()),
            (State::Escalated, _) => Ended::Without("escalated", true),
            (State::Kept, _) => Ended::Without("kept", false),
            (State::Confirmed, None) => Ended::Without("confirmed with no landing", false),
            (State::Open, _) if carrier.attempts_since_answer() >= ATTEMPTS => {
                Ended::Without("at the limit of its attempts", true)
            }
            _ => return Ok(Vec::new()),
        };
        let lines = self
            .carried_by(&carrier.id)?
            .into_iter()
            .map(|f| match &ended {
                Ended::Landed(landing) => format!(
                    "carried: {}: run tools/repair answer {} --text \"{} landed as {landing}, \
                 which carries the answer of the owner\" landed {landing}",
                    f.id, f.id, carrier.id
                ),
                Ended::Without(how, true) => format!(
                    "carried: {}: its carrier {} is {how}, with no landing: escalate {} again with \
                 the question of {}",
                    f.id, carrier.id, f.id, carrier.id
                ),
                Ended::Without(how, false) => format!(
                    "carried: {}: its carrier {} is {how}, with no landing: escalate {} again with \
                 its last question; {} carries no decision",
                    f.id, carrier.id, f.id, carrier.id
                ),
            });
        Ok(lines.collect())
    }

    pub fn all_reminders(&self) -> Result<Vec<String>, String> {
        let mut carriers: Vec<String> = self
            .all()?
            .iter()
            .filter(|f| f.state == State::Escalated)
            .filter_map(|f| f.carried_by().map(str::to_owned))
            .collect();
        carriers.sort();
        carriers.dedup();
        let mut lines = Vec::new();
        for carrier in carriers {
            match self.get(&carrier)? {
                Some(carrier) => lines.extend(self.reminders(&carrier)?),
                None => lines.push(format!("carried: the carrier {carrier} has no record")),
            }
        }
        Ok(lines)
    }

    fn in_repair(&self, id: &str) -> Result<Finding, String> {
        let finding = self.need(id)?;
        if finding.state != State::InRepair {
            return Err(format!("{id} is {}, not in repair", finding.state.word()));
        }
        Ok(finding)
    }
}

enum Ended {
    Landed(String),
    /// How it ended, and true if the carried findings go to the owner with the question of the
    /// carrier, else with their own.
    Without(&'static str, bool),
}

fn by_detector(now: &str) -> Asked {
    Asked {
        at: now.to_owned(),
        public: false,
    }
}

fn to_owner(finding: &mut Finding, asked: Asked, question: &str, options: Vec<String>) {
    finding.asked = Some(asked);
    finding.state = State::Escalated;
    finding.question = Some(question.to_owned());
    finding.options = options;
    finding.answer = None;
}

type Read<'a> = &'a mut dyn FnMut(&Path) -> Result<Option<Finding>, String>;

fn read(path: &Path) -> Result<Option<Finding>, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("{}: {error}", path.display())),
    };
    let finding = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(Some(finding))
}

fn new_finding(id: &str, seen: &Observation, run: &Run) -> Finding {
    Finding {
        id: id.to_owned(),
        detector: seen.detector.clone(),
        kind: seen.kind,
        system: seen.system.clone(),
        name: seen.name.clone(),
        main: run.main.clone(),
        command: seen.command.clone(),
        output: seen.output.clone(),
        cause: seen.cause,
        alone: seen.alone.clone(),
        found: 1,
        first_found: run.now.clone(),
        last_found: run.now.clone(),
        last_passed: None,
        state: State::Open,
        attempts: Vec::new(),
        landing: None,
        question: None,
        options: Vec::new(),
        answer: None,
        asked: None,
        issue: seen.issue.clone().map(|issue| Link {
            issue,
            closed: false,
        }),
        notes: Vec::new(),
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Changes {
    pub files: Vec<String>,
}

pub fn changes_of(repo: &Path, commit: &str) -> Result<Changes, String> {
    let parent = format!("{commit}^1");
    let files = crate::detect::git(repo, &["diff", "--name-only", &parent, commit])?;
    Ok(Changes {
        files: files.lines().map(str::to_owned).collect(),
    })
}

pub trait Repo {
    fn on_main(&self, commit: &str) -> Result<String, String>;
    /// True if the commit `of` holds `commit`. False also if `of` is no known commit.
    fn holds(&self, of: &str, commit: &str) -> bool;
    fn changes(&self, commit: &str) -> Result<Changes, String>;
}

pub struct Git<'a>(pub &'a Path);

impl Repo for Git<'_> {
    fn on_main(&self, commit: &str) -> Result<String, String> {
        on_main(self.0, commit)
    }

    fn holds(&self, of: &str, commit: &str) -> bool {
        crate::detect::git(self.0, &["merge-base", "--is-ancestor", commit, of]).is_ok()
    }

    fn changes(&self, commit: &str) -> Result<Changes, String> {
        changes_of(self.0, commit)
    }
}

pub fn holds_landing(repo: &Path, landing: &str, main: &str) -> bool {
    let holds = || Git(repo).holds(main, landing);
    // Another clone can land the repair during the run. Without a fetch, nothing shows that it did
    // not land.
    holds()
        || (main == MAIN
            && (crate::detect::git(repo, &["fetch", "-q", "origin", "main"]).is_err() || holds()))
}

/// A date does not show if the last find held the fix: a fix that a fast-forward landed keeps its
/// old date.
fn fix_of(finding: &Finding, commit: &str, repo: &dyn Repo) -> Result<String, String> {
    let id = &finding.id;
    let full = repo.on_main(commit)?;
    let looked_for = !NO_RERUN.contains(&finding.detector.as_str());
    if looked_for && repo.holds(&finding.main, &full) {
        return Err(format!(
            "{commit} cannot be the fix of {id}: the run of its last find on {} held {commit} \
             already, and found the fault",
            finding.main
        ));
    }
    if finding.detector == "owner" && !has_test(&repo.changes(&full)?) {
        return Err(format!(
            "{id} is a fault that a person found: the fix {commit} needs {TEST_NEED}"
        ));
    }
    Ok(full)
}

pub fn on_main(repo: &Path, commit: &str) -> Result<String, String> {
    let full = crate::detect::git(
        repo,
        &["rev-parse", "--verify", &format!("{commit}^{{commit}}")],
    )
    .map_err(|e| format!("no commit {commit} in {}: {e}", repo.display()))?;
    let not_on_main = format!(
        "{commit} is not on origin/main: only a commit that landed counts. Run git fetch origin \
         if it landed now, then run this command again"
    );
    crate::detect::git(repo, &["merge-base", "--is-ancestor", &full, "origin/main"])
        .map_err(|_| not_on_main)?;
    Ok(full)
}

fn is_test(path: &str) -> bool {
    path.ends_with("_tests.rs")
        || path.starts_with("tests/")
        || path.contains("/tests/")
        || path.starts_with("tools/journeys/journeys/")
}

const TEST_NEED: &str = "a test at the lowest level that can find the fault (a file *_tests.rs, \
a file of tests/, or a journey file)";

fn has_test(changes: &Changes) -> bool {
    changes.files.iter().any(|file| is_test(file))
}

pub fn person_found(id: &str, commit: &str, changes: &Changes) -> Result<(), String> {
    if has_test(changes) {
        return Ok(());
    }
    Err(format!(
        "{id} is a fault that a person found: its landing {commit} needs {TEST_NEED}"
    ))
}

/// A landing that `MAIN` does not hold never landed, so its fault counts on each commit.
fn before_landing(finding: &Finding, run: &Run, contains: &dyn Fn(&str, &str) -> bool) -> bool {
    !NO_RERUN.contains(&finding.detector.as_str())
        && finding
            .landing
            .as_deref()
            .is_some_and(|l| !contains(l, &run.main) && contains(l, MAIN))
}

fn found_again(
    mut finding: Finding,
    seen: &Observation,
    run: &Run,
    contains: &dyn Fn(&str, &str) -> bool,
) -> Finding {
    finding.found += 1;
    finding.kind = seen.kind;
    finding.main = run.main.clone();
    finding.command = seen.command.clone();
    if NO_RERUN.contains(&finding.detector.as_str()) && finding.output != seen.output {
        finding.notes.push(format!(
            "{}: another text replaced this one: {}",
            run.now,
            finding.output.join(" | ")
        ));
    }
    let output = std::mem::replace(&mut finding.output, seen.output.clone());
    let cause = std::mem::replace(&mut finding.cause, seen.cause);
    finding.alone = seen.alone.clone();
    finding.last_found = run.now.clone();
    let now = &run.now;
    let main = &run.main;
    match finding.state {
        State::Landed | State::Confirmed if before_landing(&finding, run, contains) => {}
        State::Landed => {
            let landing = finding.landing.clone().unwrap_or_default();
            if finding.landing_attempt() {
                if let Some(attempt) = finding.attempts.last_mut() {
                    attempt.result =
                        Some(format!("landed {landing}; failed: found again on {main}"));
                }
                finding.notes.push(format!(
                    "{now}: found again on {main} after the landing: the attempt failed"
                ));
                finding.state = State::Open;
            } else {
                let question = format!(
                    "The fix {landing} that the owner named did not fix {}: the fault came back \
                     on {main}. What now?",
                    finding.id
                );
                finding.notes.push(format!(
                    "{now}: found again on {main} after the landing {landing} that the owner \
                     named: escalated: {question}"
                ));
                to_owner(
                    &mut finding,
                    by_detector(now),
                    &question,
                    vec![
                        "repair: a repair finds the cause".to_owned(),
                        "landed COMMIT: another commit is the fix".to_owned(),
                        "keep: no change".to_owned(),
                    ],
                );
            }
        }
        State::Confirmed => {
            finding.state = State::Open;
            finding.notes.push(format!(
                "{now}: found again on {main} after it was confirmed"
            ));
        }
        State::Kept => kept_again(&mut finding, now, main),
        State::Escalated => asked_again(&mut finding, output, cause, now, main),
        State::Open | State::InRepair => {}
    }
    finding
}

const NOT_COVERED: &str = "with an output that the question does not cover: ";

/// `keep` accepts `output` and `cause`, so they stay those of the question.
fn asked_again(
    finding: &mut Finding,
    asked: Vec<String>,
    cause: Option<Cause>,
    now: &str,
    main: &str,
) {
    let changed = if finding.kind == Kind::NotRun {
        if finding.cause == cause {
            return;
        }
        true
    } else {
        crate::kept::change(finding, &asked).is_some()
    };
    if changed {
        let lines = |text: &str| -> Vec<String> { text.split(" | ").map(str::to_owned).collect() };
        let output = finding.output.join(" | ");
        finding.output = lines(&output);
        let noted = finding
            .notes
            .iter()
            .filter_map(|note| note.split_once(NOT_COVERED))
            .any(|(_, known)| crate::kept::change(finding, &lines(known)).is_none());
        if !noted {
            finding.notes.push(format!(
                "{now}: found again on {main} {NOT_COVERED}{output}"
            ));
        }
    }
    finding.output = asked;
    finding.cause = cause;
}

const CHANGED_LINES: usize = 3;

fn shown(lines: &[String]) -> String {
    if lines.is_empty() {
        return "no other line".to_owned();
    }
    let text: Vec<&str> = lines
        .iter()
        .take(CHANGED_LINES)
        .map(|l| l.trim().trim_end_matches('.'))
        .collect();
    text.join(" | ")
}

/// For `not-run`, only the `cause` counts: the owner kept a check that does not run, not one text.
fn kept_again(finding: &mut Finding, now: &str, main: &str) {
    let Some(answer) = &finding.answer else {
        return;
    };
    let (changed, keep) = if finding.kind == Kind::NotRun {
        if finding.cause == answer.cause {
            return;
        }
        let word = |cause: Option<Cause>| cause.map_or("none", Cause::word);
        let changed = format!(
            "The cause of {} changed since the owner kept it ({}): before: {}; now: {}",
            finding.id,
            answer.at,
            word(answer.cause),
            word(finding.cause)
        );
        (changed, "Keep it with the new cause too, or repair it?")
    } else {
        let Some(change) = crate::kept::change(finding, &answer.saw) else {
            return;
        };
        let changed = format!(
            "The fault under {} changed since the owner kept it ({}): before: {}; now: {}",
            finding.id,
            answer.at,
            shown(&change.before),
            shown(&change.now)
        );
        (changed, "Keep the new fault too, or repair it?")
    };
    let question = format!("{changed}. {keep}");
    let saw = if answer.saw.is_empty() {
        "no line".to_owned()
    } else {
        answer.saw.join(" | ")
    };
    finding.notes.push(format!(
        "{now}: found again on {main}, escalated: {question} The output that the owner kept: {saw}"
    ));
    to_owner(
        finding,
        by_detector(now),
        &question,
        vec![
            "keep: the new fault is right as it is too".to_owned(),
            "repair: a rule decides the new fault".to_owned(),
        ],
    );
}

/// No detector runs the free text of `owner` again, so its pass confirms only a landed or a
/// `not-run` finding.
const NO_RERUN: [&str; 1] = ["owner"];

fn passed(finding: &mut Finding, run: &Run, contains: &dyn Fn(&str, &str) -> bool) -> bool {
    if NO_RERUN.contains(&finding.detector.as_str())
        && finding.state != State::Landed
        && finding.kind != Kind::NotRun
    {
        return false;
    }
    let now = &run.now;
    let main = &run.main;
    if finding.state == State::Landed
        && finding.kind != Kind::NotRun
        && !finding
            .landing
            .as_deref()
            .is_some_and(|l| contains(l, main))
    {
        return false;
    }
    finding.last_passed = Some(format!("{main} at {now}"));
    let unnamed = if run.passed.iter().any(|p| p.by_name(finding)) {
        ""
    } else {
        "; its test binary ran to its end and did not pass or fail the test: the test is \
         ignored or gone"
    };
    let why = match (finding.state, finding.kind) {
        (State::InRepair, _) => None,
        (_, Kind::NotRun) => Some(format!("{now}: the detector ran on {main}")),
        (State::Landed, _) => finding
            .landing
            .as_deref()
            .filter(|landing| contains(landing, main))
            .map(|landing| {
                format!("{now}: passed on {main}, which holds the landing {landing}{unnamed}")
            }),
        (State::Open, Kind::Fault) if finding.attempts.is_empty() => {
            Some(format!("{now}: passed on {main} without a repair{unnamed}"))
        }
        _ => None,
    };
    match why {
        Some(why) => {
            finding.notes.push(why);
            finding.state = State::Confirmed;
            true
        }
        None => false,
    }
}

#[cfg(test)]
#[path = "store_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "store_answer_tests.rs"]
mod answer_tests;
