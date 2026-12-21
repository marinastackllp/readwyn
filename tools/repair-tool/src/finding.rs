//! The record of a finding: one fault that a detector found, as one JSON file
//! (`.claude/skills/repair/SKILL.md`, "The record of a finding").

use serde::{Deserialize, Serialize};

/// What a detector found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// A check failed: a test, a journey, a lint, a build, or a check of `main`.
    Fault,
    /// A test failed in the gate and passed alone, or failed in the gates of two branches.
    Unstable,
    /// The detector did not run: no VM, no lease in its time limit, a full disk.
    NotRun,
}

/// Where the cause of a finding of the kind `not-run` is: the class of the finding in the
/// skill (`.claude/skills/repair/SKILL.md`, step 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Cause {
    /// A fault inside the repository: a build that fails, a copy step that leaves a file, a
    /// fault of a tool of `tools/`. The finding is a repair.
    Repository,
    /// Outside the repository: a busy VM, a VM that does not answer, a full disk, no lease, the
    /// time limit of a part, or the owner closed the VM. The finding is no repair.
    Machine,
}

impl Cause {
    /// The word of the record: `repository` or `machine`.
    pub fn word(self) -> &'static str {
        match self {
            Cause::Repository => "repository",
            Cause::Machine => "machine",
        }
    }
}

/// Why a detector did not run: the cause and the text of the record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Why {
    pub cause: Cause,
    pub text: String,
}

impl Why {
    pub fn machine(text: impl Into<String>) -> Why {
        Why {
            cause: Cause::Machine,
            text: text.into(),
        }
    }

    pub fn repository(text: impl Into<String>) -> Why {
        Why {
            cause: Cause::Repository,
            text: text.into(),
        }
    }
}

/// Where a finding is in the repair loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum State {
    #[serde(rename = "open")]
    Open,
    #[serde(rename = "in repair")]
    InRepair,
    #[serde(rename = "landed")]
    Landed,
    #[serde(rename = "confirmed")]
    Confirmed,
    #[serde(rename = "escalated")]
    Escalated,
    /// The owner answered "keep": the finding stays as it is, and a find again keeps it
    /// closed.
    #[serde(rename = "kept")]
    Kept,
}

impl State {
    /// The folder of the state folder that holds a finding in this state.
    pub fn folder(self) -> &'static str {
        match self {
            State::Open | State::InRepair | State::Landed => "open",
            State::Confirmed | State::Kept => "closed",
            State::Escalated => "escalated",
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            State::Open => "open",
            State::InRepair => "in repair",
            State::Landed => "landed",
            State::Confirmed => "confirmed",
            State::Escalated => "escalated",
            State::Kept => "kept",
        }
    }
}

/// The result of an answer of the owner to an escalated finding (`tools/repair answer`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Decision {
    /// The finding is open again, and a repair can start.
    Repair,
    /// The fix is this commit of `origin/main`: the finding is landed.
    Landed(String),
    /// No change: the finding is kept.
    Keep,
    /// Another finding carries the decision (its repair does what the owner decided). A label
    /// only: the finding stays escalated until the orchestrator answers it again.
    Carried(String),
}

impl Decision {
    /// The result as the command takes it: `repair`, `landed COMMIT`, `keep`, or `carried ID`.
    pub fn word(&self) -> String {
        match self {
            Decision::Repair => "repair".to_owned(),
            Decision::Landed(commit) => format!("landed {commit}"),
            Decision::Keep => "keep".to_owned(),
            Decision::Carried(carrier) => format!("carried {carrier}"),
        }
    }

    /// The decision of the words after the id: `repair`, `landed COMMIT`, `keep`, or
    /// `carried ID`.
    pub fn parse(words: &[String]) -> Result<Decision, String> {
        match words {
            [word] if word == "repair" => Ok(Decision::Repair),
            [word] if word == "keep" => Ok(Decision::Keep),
            [word, commit] if word == "landed" => Ok(Decision::Landed(commit.clone())),
            [word, carrier] if word == "carried" => Ok(Decision::Carried(carrier.clone())),
            _ => Err(format!(
                "the result of an answer is repair, landed COMMIT, keep, or carried ID, not \"{}\"",
                words.join(" ")
            )),
        }
    }
}

/// The last answer of the owner to an escalation of a finding. Its text is in `notes`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    /// The time of the record of the answer, in UTC. `tools/repair start` counts only the
    /// attempts that started at this time or later.
    pub at: String,
    pub decision: Decision,
    /// For the answer `keep`: the `output` that the owner saw. A find again with another fault
    /// (`crate::mark::shows_only`) escalates the finding again.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub saw: Vec<String>,
    /// For the answer `keep` of a finding of the kind `not-run`: the `cause` that the owner
    /// saw. A find again with another cause escalates the finding again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause: Option<Cause>,
}

/// One repair of a finding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attempt {
    /// The time of the start, in UTC.
    pub started: String,
    /// The branch of the repair.
    pub branch: String,
    /// What happened: `landed <commit>`, or `failed: <why>`. `None` while the repair runs.
    pub result: Option<String>,
}

/// The record of a finding.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    /// The same id for the same fault: the detector, the name, and the system.
    pub id: String,
    pub detector: String,
    pub kind: Kind,
    /// `linux`, `macos`, `windows`, or `any`.
    pub system: String,
    /// The test, the journey, the step, the commit, or the inbox file.
    pub name: String,
    /// The commit of `main` (or of the branch of `--commit`) of the last find.
    pub main: String,
    /// The command that shows the fault, run in the root of a checkout of `main`.
    pub command: String,
    /// The last lines of the output of the command.
    pub output: Vec<String>,
    /// For a finding of the kind `not-run`: where its cause is.
    pub cause: Option<Cause>,
    /// For an unstable test: the results of the runs alone.
    #[serde(default)]
    pub alone: Vec<String>,
    /// How many detector runs found it.
    pub found: u32,
    pub first_found: String,
    pub last_found: String,
    /// The last run of the detector that did not find it: `<commit> at <time>`.
    #[serde(default)]
    pub last_passed: Option<String>,
    pub state: State,
    #[serde(default)]
    pub attempts: Vec<Attempt>,
    /// The landing commit of the last repair.
    #[serde(default)]
    pub landing: Option<String>,
    /// For an escalated finding: the question to the owner in one sentence, and the options.
    #[serde(default)]
    pub question: Option<String>,
    #[serde(default)]
    pub options: Vec<String>,
    /// The last answer of the owner to an escalation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<Answer>,
    /// What happened to the finding, one line for each event, oldest first.
    #[serde(default)]
    pub notes: Vec<String>,
}

impl Finding {
    /// The attempts that started at the last answer of the owner or later (all attempts
    /// without an answer): `tools/repair start` allows `store::ATTEMPTS` of them.
    pub fn attempts_since_answer(&self) -> usize {
        let since = self.answer.as_ref().map(|a| a.at.as_str());
        self.attempts
            .iter()
            .filter(|a| since.is_none_or(|at| a.started.as_str() >= at))
            .count()
    }

    /// The finding that carries the decision of the owner (the answer `carried`), if any.
    pub fn carried_by(&self) -> Option<&str> {
        match &self.answer {
            Some(Answer {
                decision: Decision::Carried(carrier),
                ..
            }) => Some(carrier),
            _ => None,
        }
    }

    /// True if the last attempt gave the landing: `landed <landing>`. A landing that the owner
    /// named in an answer is no attempt.
    pub fn landing_attempt(&self) -> bool {
        let (Some(landing), Some(attempt)) = (&self.landing, self.attempts.last()) else {
            return false;
        };
        attempt.result.as_deref() == Some(&format!("landed {landing}"))
    }

    /// One line of the finding for `tools/repair list`: the id, the detector, the system, the
    /// state, the count, and the end. The end is the answer of the owner for a kept, open,
    /// in-repair, or carried finding, else the landing commit or the question. `carrier` is
    /// the record of the carrier of a carried finding (`None`: it has no record).
    pub fn row(&self, carrier: Option<&Finding>) -> String {
        let answered = match (&self.answer, self.carried_by(), self.state) {
            (Some(answer), Some(carrier_id), State::Escalated) => Some(format!(
                "answered by the owner at {}: carried by {carrier_id} ({})",
                answer.at,
                carrier.map_or("no record", |c| c.state.word())
            )),
            (Some(answer), _, State::Kept | State::Open | State::InRepair) => Some(format!(
                "answered by the owner at {}: {}",
                answer.at,
                answer.decision.word()
            )),
            _ => None,
        };
        let end = answered
            .or_else(|| self.landing.clone())
            .or_else(|| self.question.clone())
            .unwrap_or_default();
        format!(
            "{}\t{}\t{}\t{}\tfound {}\tattempts {}\t{end}",
            self.id,
            self.detector,
            self.system,
            self.state.word(),
            self.found,
            self.attempts.len()
        )
    }
}

/// One fault that a run of a detector found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Observation {
    pub detector: String,
    pub kind: Kind,
    pub system: String,
    pub name: String,
    pub command: String,
    pub output: Vec<String>,
    pub alone: Vec<String>,
    pub cause: Option<Cause>,
}

impl Observation {
    pub fn new(detector: &str, kind: Kind, system: &str, name: &str, command: &str) -> Self {
        Observation {
            detector: detector.to_owned(),
            kind,
            system: system.to_owned(),
            name: name.to_owned(),
            command: command.to_owned(),
            output: Vec::new(),
            alone: Vec::new(),
            cause: None,
        }
    }

    /// The finding of a detector that did not run, with the reason and its cause.
    pub fn not_run(detector: &str, system: &str, name: &str, command: &str, why: &Why) -> Self {
        let mut seen = Observation::new(detector, Kind::NotRun, system, name, command);
        seen.output = vec![format!("the detector did not run: {}", why.text)];
        seen.cause = Some(why.cause);
        seen
    }

    pub fn with_output(mut self, output: Vec<String>) -> Self {
        self.output = output;
        self
    }

    pub fn id(&self) -> String {
        id_of(&self.detector, &self.name, &self.system, self.kind)
    }
}

/// The most characters of an id before its hash.
const ID_LENGTH: usize = 80;

/// The id of a finding: `<detector>-<name>-<system>` in lowercase words joined with `-`,
/// and `-not-run` for a detector that did not run. An id longer than 80 characters keeps its
/// first 80 and gets the FNV-1a hash of the whole id (8 hexadecimal digits). No part comes
/// from a time, so the same fault gives the same id.
pub fn id_of(detector: &str, name: &str, system: &str, kind: Kind) -> String {
    let suffix = if kind == Kind::NotRun { "-not-run" } else { "" };
    let whole = slug(&format!("{detector}-{name}-{system}{suffix}"));
    if whole.len() <= ID_LENGTH {
        return whole;
    }
    let hash = ryn_hash::fnv1a_32(whole.as_bytes());
    let head = whole[..ID_LENGTH].trim_end_matches('-');
    format!("{head}-{hash:08x}")
}

/// `text` in lowercase ASCII letters and digits, each other run of characters one `-`.
pub fn slug(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_end_matches('-').to_owned()
}

/// The last `count` lines of `text`, without empty lines at the end.
pub fn last_lines(text: &str, count: usize) -> Vec<String> {
    let lines: Vec<&str> = text.trim_end().lines().collect();
    lines[lines.len().saturating_sub(count)..]
        .iter()
        .map(|l| l.to_string())
        .collect()
}

#[cfg(test)]
#[path = "finding_tests.rs"]
mod tests;
