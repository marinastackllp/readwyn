use serde::{Deserialize, Serialize};

use crate::issues::Link;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Fault,
    Unstable,
    NotRun,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Cause {
    Repository,
    Machine,
}

impl Cause {
    pub fn word(self) -> &'static str {
        match self {
            Cause::Repository => "repository",
            Cause::Machine => "machine",
        }
    }
}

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
    #[serde(rename = "kept")]
    Kept,
}

impl State {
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

    pub fn ended(self) -> bool {
        matches!(self, State::Landed | State::Confirmed | State::Kept)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Decision {
    Repair,
    Landed(String),
    Keep,
    Carried(String),
}

impl Decision {
    pub fn word(&self) -> String {
        match self {
            Decision::Repair => "repair".to_owned(),
            Decision::Landed(commit) => format!("landed {commit}"),
            Decision::Keep => "keep".to_owned(),
            Decision::Carried(carrier) => format!("carried {carrier}"),
        }
    }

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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    pub at: String,
    pub decision: Decision,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub saw: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause: Option<Cause>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asked {
    pub at: String,
    /// False for a question of a detector: it can hold paths and names of the host.
    pub public: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attempt {
    pub started: String,
    pub branch: String,
    /// `landed <commit>`, or `failed: <why>`. `None` while the repair runs.
    pub result: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finding {
    pub id: String,
    pub detector: String,
    pub kind: Kind,
    pub system: String,
    pub name: String,
    pub main: String,
    pub command: String,
    pub output: Vec<String>,
    pub cause: Option<Cause>,
    #[serde(default)]
    pub alone: Vec<String>,
    pub found: u32,
    pub first_found: String,
    pub last_found: String,
    #[serde(default)]
    pub last_passed: Option<String>,
    pub state: State,
    #[serde(default)]
    pub attempts: Vec<Attempt>,
    #[serde(default)]
    pub landing: Option<String>,
    #[serde(default)]
    pub question: Option<String>,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<Answer>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked: Option<Asked>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub issue: Option<Link>,
    #[serde(default)]
    pub notes: Vec<String>,
}

impl Finding {
    pub fn attempts_since_answer(&self) -> usize {
        let since = self.answer.as_ref().map(|a| a.at.as_str());
        self.attempts
            .iter()
            .filter(|a| since.is_none_or(|at| a.started.as_str() >= at))
            .count()
    }

    pub fn carried_by(&self) -> Option<&str> {
        match &self.answer {
            Some(Answer {
                decision: Decision::Carried(carrier),
                ..
            }) => Some(carrier),
            _ => None,
        }
    }

    pub fn landing_attempt(&self) -> bool {
        let (Some(landing), Some(attempt)) = (&self.landing, self.attempts.last()) else {
            return false;
        };
        attempt.result.as_deref() == Some(&format!("landed {landing}"))
    }

    fn named_landing(&self) -> bool {
        let decision = self.answer.as_ref().map(|a| &a.decision);
        matches!(decision, Some(Decision::Landed(commit)) if self.landing.as_ref() == Some(commit))
    }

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
            .or_else(|| match self.state {
                State::Escalated => self.question.clone(),
                State::Landed => self.landing.clone(),
                State::Confirmed if self.landing_attempt() || self.named_landing() => {
                    self.landing.clone()
                }
                _ => None,
            })
            .unwrap_or_default();
        let issue = self
            .issue
            .as_ref()
            .map_or_else(String::new, |link| format!("\t{}", link.issue));
        format!(
            "{}\t{}\t{}\t{}\tfound {}\tattempts {}\t{end}{issue}",
            self.id,
            self.detector,
            self.system,
            self.state.word(),
            self.found,
            self.attempts.len()
        )
    }
}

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
    pub issue: Option<String>,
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
            issue: None,
        }
    }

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

const ID_LENGTH: usize = 80;

/// The same fault must give the same id in each run.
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
