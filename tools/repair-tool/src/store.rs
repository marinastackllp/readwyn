//! The folder of the findings: `~/.local/state/readwyn-repair/` (`RYN_REPAIR_DIR` gives
//! another). `open/` holds the findings in the states `open`, `in repair`, and `landed`;
//! `closed/` the findings in the states `confirmed` and `kept`; `escalated/` the findings
//! that wait for the owner. Each finding is the file `<id>.json`. `inbox/` takes the faults
//! that the owner writes in free text.

use std::collections::BTreeMap;
use std::fs::File;
use std::path::{Path, PathBuf};

use crate::mark::{mark_line, shows_only};

use crate::finding::{Answer, Attempt, Cause, Decision, Finding, Kind, Observation, State};

/// The folders of the findings.
pub const FOLDERS: [&str; 3] = ["open", "closed", "escalated"];

/// The most attempts of a repair for one finding after the last answer of the owner. After
/// them, the finding is escalated.
pub const ATTEMPTS: usize = 2;

/// The file of the state folder that stops the repairs: `tools/repair start` refuses
/// each finding while it exists. The detectors still run.
pub const STOP: &str = "STOP";

/// The variable that names another state folder, for the tests and the proofs.
pub const DIR_VARIABLE: &str = "RYN_REPAIR_DIR";

/// The state folder: `RYN_REPAIR_DIR`, else `~/.local/state/readwyn-repair`.
pub fn default_dir() -> Result<PathBuf, String> {
    if let Some(dir) = std::env::var_os(DIR_VARIABLE) {
        return Ok(PathBuf::from(dir));
    }
    let home = std::env::var_os("HOME").ok_or("HOME is not set")?;
    Ok(Path::new(&home).join(".local/state/readwyn-repair"))
}

/// The tests that a run of a detector passed: each record of the detector and the system
/// whose name the run names, or every record of the detector and the system.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pass {
    pub detector: String,
    pub system: String,
    pub names: Names,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Names {
    These(Vec<String>),
    /// The run checked every name of the detector: a record that it did not find passed.
    All,
    /// Every name but these: the run checked each name of the detector, and did not pass
    /// these names. A record of one of these names stays as it is.
    Except(Vec<String>),
    /// The test binaries that the run built and ran to their end
    /// (`ryn_test_rules::log::ended_binaries`): a record of a test of one of them
    /// (`ryn_test_rules::log::binary_of`) that the run did not find passed, also if the run
    /// did not name the test, because the test is ignored or gone.
    Binaries(Vec<String>),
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
            }
    }

    /// True if the pass holds `finding` by its name, not only by its test binary.
    fn by_name(&self, finding: &Finding) -> bool {
        self.holds(finding) && !matches!(self.names, Names::Binaries(_))
    }
}

/// What the detectors of one `tools/repair detect` found and passed.
#[derive(Debug, Default)]
pub struct Run {
    /// The checked commit.
    pub main: String,
    /// The time of the run, in UTC.
    pub now: String,
    pub found: Vec<Observation>,
    pub passed: Vec<Pass>,
}

/// The ids that a run changed.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub new: Vec<String>,
    pub again: Vec<String>,
    /// A landed repair whose fault came back: the attempt failed.
    pub failed_repairs: Vec<String>,
    pub confirmed: Vec<String>,
    /// A landing that the owner named in an answer, whose fault came back: no attempt failed.
    pub named_landings: Vec<String>,
    /// A kept finding found again with the fault that the owner saw: it stays kept.
    pub kept: Vec<String>,
    /// A kept finding found again with another fault: it goes back to the owner.
    pub kept_changed: Vec<String>,
    /// A carried finding that a run confirmed, as `ID (carried by X)`: no answer is needed.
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

/// The detectors whose findings are always of the class "escalate"
/// (`.claude/skills/repair/SKILL.md`, "The classes"): no rule decides them, so no repair
/// starts for them.
const OWNER_DECIDES: [&str; 1] = ["co-change"];

pub struct Store {
    pub dir: PathBuf,
}

impl Store {
    /// The store in `dir`, with its folders.
    pub fn open(dir: &Path) -> Result<Store, String> {
        for folder in FOLDERS.iter().chain(&["inbox", "logs"]) {
            let path = dir.join(folder);
            std::fs::create_dir_all(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        }
        Ok(Store {
            dir: dir.to_owned(),
        })
    }

    /// The lock of the store: one writer at a time. It ends with the file.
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

    /// Every finding, in the order of the folders and the ids.
    pub fn all(&self) -> Result<Vec<Finding>, String> {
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
            for path in paths {
                all.push(read(&path)?);
            }
        }
        Ok(all)
    }

    pub fn get(&self, id: &str) -> Result<Option<Finding>, String> {
        for folder in FOLDERS {
            let path = self.path(folder, id);
            if path.exists() {
                return read(&path).map(Some);
            }
        }
        Ok(None)
    }

    /// Writes `finding` into the folder of its state, and removes it from the other folders.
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

    /// Records a run of the detectors. `contains(landing, main)` is true if the commit
    /// `main` holds the commit `landing`.
    pub fn record(
        &self,
        run: &Run,
        contains: &dyn Fn(&str, &str) -> bool,
    ) -> Result<Tally, String> {
        let mut tally = Tally::default();
        let mut found: BTreeMap<String, &Observation> = BTreeMap::new();
        for seen in &run.found {
            found.insert(seen.id(), seen);
        }
        for (id, seen) in &found {
            let finding = match self.get(id)? {
                None => {
                    tally.new.push(id.clone());
                    new_finding(id, seen, run)
                }
                Some(old) => {
                    let before = old.state;
                    let attempt = old.landing_attempt();
                    let finding = found_again(old, seen, run);
                    let list = match (before, finding.state) {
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
            self.save(&finding)?;
        }
        for mut finding in self.all()? {
            if found.contains_key(&finding.id)
                || finding.state.folder() == "closed"
                || !run.passed.iter().any(|p| p.holds(&finding))
            {
                continue;
            }
            if passed(&mut finding, run, contains) {
                tally.confirmed.push(finding.id.clone());
                if let Some(carrier) = finding.carried_by() {
                    tally
                        .carried_confirmed
                        .push(format!("{} (carried by {carrier})", finding.id));
                }
            }
            self.save(&finding)?;
        }
        Ok(tally)
    }

    /// Loads the finding `id`, or names the error.
    pub fn need(&self, id: &str) -> Result<Finding, String> {
        self.get(id)?
            .ok_or_else(|| format!("no finding {id} in {}", self.dir.display()))
    }

    /// The start of a repair of `id` on `branch`: the state `in repair`. Refuses a second
    /// repair of one finding, a third attempt after the last answer of the owner, a finding of
    /// a detector of `OWNER_DECIDES`, and each repair while the file `STOP` exists.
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

    /// The landing of the repair of `id`: the state `landed`. A finding of `owner` lands
    /// only with the test and the note of [`person_found`]: `changes` gives the changes of
    /// the landing commit.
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

    /// A repair of `id` that ended without a landing: the state `open` again.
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

    /// Moves `id` to `escalated/` with the question to the owner and its options.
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
        to_owner(&mut finding, question, options.to_vec());
        finding.notes.push(format!("{now}: escalated: {question}"));
        self.save(&finding)?;
        Ok(finding)
    }

    /// Records the answer of the owner to the escalated finding `id`: `text` word for word in
    /// `notes` with the question and the options, which leave their fields, and the result of
    /// `decision`. `carried` changes no state: the finding stays escalated. `repo` checks
    /// the commit of `landed COMMIT`: it is on `origin/main`, the run of the last find did not
    /// hold it, and for a finding of `owner` it changes a test (the first half of
    /// [`person_found`]; the note line is not demanded, because the commit cannot change).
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
                // No chains: a carrier is never carried, so a reminder names the end.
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

    /// The escalated findings whose answer of the owner is `carried carrier`.
    pub fn carried_by(&self, carrier: &str) -> Result<Vec<Finding>, String> {
        Ok(self
            .all()?
            .into_iter()
            .filter(|f| f.state == State::Escalated && f.carried_by() == Some(carrier))
            .collect())
    }

    /// One line for each finding that `carrier` carries, if the orchestrator must act now:
    /// the command of the answer if `carrier` landed, or a new question to the owner if it
    /// ended without a landing (escalated, kept, or at the limit of its attempts). No line
    /// while `carrier` is open or in repair. The tool changes no record here.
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

    /// The reminders of each carrier of an escalated finding: the lines of [`Store::reminders`]
    /// for `tools/repair detect`.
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

/// How a carrier ended, for [`Store::reminders`].
enum Ended {
    Landed(String),
    /// How it ended, and true if the carried findings go to the owner with the question of
    /// the carrier (else with their own last question).
    Without(&'static str, bool),
}

/// Sends `finding` to the owner with `question` and `options`. Its last answer ends: the
/// question is new.
fn to_owner(finding: &mut Finding, question: &str, options: Vec<String>) {
    finding.state = State::Escalated;
    finding.question = Some(question.to_owned());
    finding.options = options;
    finding.answer = None;
}

fn read(path: &Path) -> Result<Finding, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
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
        notes: Vec::new(),
    }
}

/// The home of the note of each fault that a person found (`docs/process.md`, "A fault that a
/// person finds").
pub const FAULT_NOTES: &str = "docs/build-and-test.md";

/// The changes of a landing commit against its first parent.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Changes {
    /// Each changed file, relative to the root of the repository.
    pub files: Vec<String>,
    /// Each line that the commit adds to [`FAULT_NOTES`].
    pub note_lines: Vec<String>,
}

/// The changes of `commit` in the repository `repo`.
pub fn changes_of(repo: &Path, commit: &str) -> Result<Changes, String> {
    let parent = format!("{commit}^1");
    let files = crate::detect::git(repo, &["diff", "--name-only", &parent, commit])?;
    let notes = crate::detect::git(repo, &["diff", "-U0", &parent, commit, "--", FAULT_NOTES])?;
    Ok(Changes {
        files: files.lines().map(str::to_owned).collect(),
        note_lines: notes
            .lines()
            .filter(|line| !line.starts_with("+++"))
            .filter_map(|line| line.strip_prefix('+'))
            .map(str::to_owned)
            .collect(),
    })
}

/// The git facts that `tools/repair answer` checks, in the checkout of the call.
pub trait Repo {
    /// The full commit of `commit`, if `origin/main` holds it.
    fn on_main(&self, commit: &str) -> Result<String, String>;
    /// True if the commit `of` holds `commit`. False if `of` is no known commit.
    fn holds(&self, of: &str, commit: &str) -> bool;
    /// The changes of `commit` against its first parent.
    fn changes(&self, commit: &str) -> Result<Changes, String>;
}

/// The [`Repo`] of a git checkout.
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

/// The full commit of the fix `commit` that the owner names for `finding`, or why it cannot be
/// the fix: it is not on `origin/main`; the run of the last find already held it (so a date
/// is no help: a fix that a fast-forward landed keeps its old date); or `finding` is of
/// `owner` and the commit changes no test.
fn fix_of(finding: &Finding, commit: &str, repo: &dyn Repo) -> Result<String, String> {
    let id = &finding.id;
    let full = repo.on_main(commit)?;
    if repo.holds(&finding.main, &full) {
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

/// The full commit of `commit` in the repository `repo`, if `origin/main` holds it: the check
/// of the answer `landed COMMIT`.
pub fn on_main(repo: &Path, commit: &str) -> Result<String, String> {
    let full = crate::detect::git(
        repo,
        &["rev-parse", "--verify", &format!("{commit}^{{commit}}")],
    )
    .map_err(|e| format!("no commit {commit} in {}: {e}", repo.display()))?;
    let not_on_main = format!(
        "{commit} is not on origin/main: an answer names only a fix that landed. Run git fetch \
         origin if it landed now"
    );
    crate::detect::git(repo, &["merge-base", "--is-ancestor", &full, "origin/main"])
        .map_err(|_| not_on_main)?;
    Ok(full)
}

/// True for a file of tests: a file `*_tests.rs`, a file of a folder `tests/`, or a journey
/// file.
fn is_test(path: &str) -> bool {
    path.ends_with("_tests.rs")
        || path.starts_with("tests/")
        || path.contains("/tests/")
        || path.starts_with("tools/journeys/journeys/")
}

/// What a fix of a fault that a person found changes: the first half of [`person_found`].
const TEST_NEED: &str = "a test at the lowest level that can find the fault (a file *_tests.rs, \
a file of tests/, or a journey file)";

/// True if `changes` change a file of tests.
fn has_test(changes: &Changes) -> bool {
    changes.files.iter().any(|file| is_test(file))
}

/// The rule of a fault that a person finds (`docs/process.md`): the landing `commit` of the
/// repair of the finding `id` changes a test, and adds a line that names `id` to
/// [`FAULT_NOTES`].
pub fn person_found(id: &str, commit: &str, changes: &Changes) -> Result<(), String> {
    let mut missing = Vec::new();
    if !has_test(changes) {
        missing.push(TEST_NEED.to_owned());
    }
    if !changes.note_lines.iter().any(|line| line.contains(id)) {
        missing.push(format!(
            "a line in {FAULT_NOTES}, \"Faults that a person found\", that names {id}: the \
             fault, the test, and why no test found it before"
        ));
    }
    if missing.is_empty() {
        return Ok(());
    }
    Err(format!(
        "{id} is a fault that a person found: its landing {commit} needs {}",
        missing.join(", and ")
    ))
}

/// A finding that a run found again. A landed repair failed; a confirmed finding opens
/// again; an escalated finding stays with the owner; a kept finding stays kept while the
/// [`mark`] of its fault is the mark of the fault that the owner saw, else it goes back to the
/// owner.
fn found_again(mut finding: Finding, seen: &Observation, run: &Run) -> Finding {
    finding.found += 1;
    finding.kind = seen.kind;
    finding.main = run.main.clone();
    finding.command = seen.command.clone();
    finding.output = seen.output.clone();
    finding.cause = seen.cause;
    finding.alone = seen.alone.clone();
    finding.last_found = run.now.clone();
    let now = &run.now;
    let main = &run.main;
    match finding.state {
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
        State::Open | State::InRepair | State::Escalated => {}
    }
    finding
}

/// The most lines of each side of a changed fault in the question to the owner.
const CHANGED_LINES: usize = 3;

/// A kept finding found again. A finding of the kind `not-run` stays kept while its `cause`
/// is the cause that the owner saw (the owner kept a check that does not run, not one text).
/// A finding of the kind `fault` stays kept while its output shows only the fault that the
/// owner saw ([`shows_only`]; the `command` does not count: it is the way to show the fault).
/// Else it goes back to `escalated/` with the changed lines in the question, and the whole
/// output that the owner kept in the note.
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
        if shows_only(&answer.saw, &finding.output) {
            return;
        }
        let only = |lines: &[String], other: &[String]| {
            let other = crate::mark::mark(other);
            let text: Vec<String> = lines
                .iter()
                .filter(|l| !mark_line(l).is_empty() && !other.contains(&mark_line(l)))
                .take(CHANGED_LINES)
                .map(|l| l.trim().trim_end_matches('.').to_owned())
                .collect();
            if text.is_empty() {
                "no other line".to_owned()
            } else {
                text.join(" | ")
            }
        };
        let changed = format!(
            "The fault under {} changed since the owner kept it ({}): before: {}; now: {}",
            finding.id,
            answer.at,
            only(&answer.saw, &finding.output),
            only(&finding.output, &answer.saw)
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
        &question,
        vec![
            "keep: the new fault is right as it is too".to_owned(),
            "repair: a rule decides the new fault".to_owned(),
        ],
    );
}

/// The detectors that cannot run a finding again: `owner`, whose free text no detector runs
/// again, and whose inbox file is used up. A pass of such a detector confirms only a landed
/// finding whose landing the checked commit holds, and changes no other finding: the test
/// that [`person_found`] demands is the check of the fix, and each landing runs it.
const NO_RERUN: [&str; 1] = ["owner"];

/// A finding whose detector ran and did not find it. Returns true if it is confirmed now:
/// a landed repair whose landing `main` holds, a detector that runs again, or a fault that
/// passed with no repair. An unstable test is confirmed only after a repair.
fn passed(finding: &mut Finding, run: &Run, contains: &dyn Fn(&str, &str) -> bool) -> bool {
    if NO_RERUN.contains(&finding.detector.as_str()) && finding.state != State::Landed {
        return false;
    }
    let now = &run.now;
    let main = &run.main;
    // A commit that does not hold the landing says nothing of a landed finding.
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
    // Only the pass of its test binary holds the finding: the run did not name the test.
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
