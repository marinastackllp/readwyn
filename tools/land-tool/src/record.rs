//! The record of a landing: the trailer block at the end of the message of the landing
//! commit (`git interpret-trailers --parse` reads it). The record is a part of the commit,
//! so it lasts as long as the commit, and needs no other ref:
//!
//! ```text
//! Landed-by: tools/land
//! Land-tool: 0123abcde of origin/main
//! Land-check: fmt pass 2 s
//! Land-check: nextest pass 190 s
//! Land-check: journey pass 260 s
//! Land-check: macos not-checked 4 s (the macOS VM did not answer)
//! ```
//!
//! A landing of documents only records `gate skipped`, `journey skipped`, and `macos
//! skipped`, each with the note `documents only`.

/// The trailer that marks a landing commit.
pub const LANDED_BY: &str = "Landed-by: tools/land";
/// The trailer that names the commit whose `tools/land` ran the landing.
pub const TOOL: &str = "Land-tool: ";
const CHECK: &str = "Land-check: ";

/// The quick checks of a landing, in their order.
pub const QUICK: [&str; 2] = ["fmt", "repo-rules"];
/// The steps of the gate in a Linux work container, in their order.
pub const GATE: [&str; 4] = ["sync", "clippy", "build", "nextest"];
/// The journey of the gate on Linux (`crate::journey`).
pub const JOURNEY: &str = "journey";
/// The check of a build for macOS.
pub const MACOS: &str = "macos";
/// The name of the gate in the record of a landing of documents only.
pub const GATE_SKIPPED: &str = "gate";

/// The result of one check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Pass,
    Fail,
    /// The check did not run, because the branch changes only documents.
    Skipped,
    /// The check could not run: the macOS VM did not answer, or the journey had no VM.
    NotChecked,
}

impl Outcome {
    fn word(self) -> &'static str {
        match self {
            Outcome::Pass => "pass",
            Outcome::Fail => "failed",
            Outcome::Skipped => "skipped",
            Outcome::NotChecked => "not-checked",
        }
    }

    fn from_word(word: &str) -> Option<Outcome> {
        [
            Outcome::Pass,
            Outcome::Fail,
            Outcome::Skipped,
            Outcome::NotChecked,
        ]
        .into_iter()
        .find(|o| o.word() == word)
    }
}

/// One check of a landing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    pub name: String,
    pub outcome: Outcome,
    /// The time of the check in whole seconds, if it ran.
    pub seconds: Option<u64>,
    /// Why it was skipped or not checked, or `injected: COMMAND`.
    pub note: Option<String>,
}

impl Check {
    pub fn line(&self) -> String {
        let mut line = format!("{CHECK}{} {}", self.name, self.outcome.word());
        if let Some(seconds) = self.seconds {
            line.push_str(&format!(" {seconds} s"));
        }
        if let Some(note) = &self.note {
            line.push_str(&format!(" ({})", crate::public::note(note)));
        }
        line
    }

    fn parse(line: &str) -> Option<Check> {
        let rest = line.strip_prefix(CHECK)?;
        let (head, note) = match rest.split_once(" (") {
            Some((head, note)) => (head, Some(note.strip_suffix(')')?.to_owned())),
            None => (rest, None),
        };
        let mut words = head.split_whitespace();
        let name = words.next()?.to_owned();
        let outcome = Outcome::from_word(words.next()?)?;
        let seconds = match (words.next(), words.next()) {
            (Some(n), Some("s")) => Some(n.parse().ok()?),
            (None, None) => None,
            _ => return None,
        };
        Some(Check {
            name,
            outcome,
            seconds,
            note,
        })
    }

    /// True if a command of a test ran in place of the check.
    pub fn injected(&self) -> bool {
        self.note
            .as_deref()
            .is_some_and(|n| n.starts_with("injected"))
    }
}

/// The trailers of a landing with these checks, run by the tool `tool`.
pub fn trailers(tool: &str, checks: &[Check]) -> String {
    [LANDED_BY.to_owned(), format!("{TOOL}{tool}")]
        .into_iter()
        .chain(checks.iter().map(Check::line))
        .collect::<Vec<_>>()
        .join("\n")
}

/// What a commit message says about its landing.
#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    /// Every check passed, or was skipped for documents; `macos_checked` is false if the
    /// macOS check could not run, and `documents_only` is true if the gate was skipped.
    /// `journey` is `None` for a record of a landing before the journey step, else false
    /// if the journey could not run.
    Landed {
        macos_checked: bool,
        journey: Option<bool>,
        documents_only: bool,
        /// True if the tool of the checkout ran the landing, not the tool of `origin/main`.
        tool_of_checkout: bool,
    },
    /// The message has no record of a landing.
    NoRecord,
    /// The record has a failed check or a check of a test command: the reason.
    Wrong(String),
}

/// Reads the record in `trailers`: the trailer block of a commit message.
pub fn verdict(trailers: &str) -> Verdict {
    let lines: Vec<&str> = trailers.lines().map(str::trim_end).collect();
    if !lines.contains(&LANDED_BY) {
        return Verdict::NoRecord;
    }
    let mut checks = Vec::new();
    for line in lines.iter().filter(|l| l.starts_with(CHECK)) {
        match Check::parse(line) {
            Some(check) => checks.push(check),
            None => return Verdict::Wrong(format!("a line of the record does not read: {line}")),
        }
    }
    if checks.is_empty() {
        return Verdict::Wrong("the record names no check".to_owned());
    }
    if let Some(check) = checks.iter().find(|c| c.outcome == Outcome::Fail) {
        return Verdict::Wrong(format!("the check {} failed", check.name));
    }
    if let Some(check) = checks.iter().find(|c| c.injected()) {
        return Verdict::Wrong(format!(
            "a command of a test ran in place of the check {} (injected)",
            check.name
        ));
    }
    let not_checked = |name: &str| {
        checks
            .iter()
            .any(|c| c.name == name && c.outcome == Outcome::NotChecked)
    };
    match full_set(&checks) {
        Ok(documents_only) => Verdict::Landed {
            macos_checked: !not_checked(MACOS),
            journey: checks
                .iter()
                .any(|c| c.name == JOURNEY)
                .then(|| !not_checked(JOURNEY)),
            documents_only,
            tool_of_checkout: lines
                .iter()
                .any(|l| l.starts_with(TOOL) && l.contains(" of the checkout")),
        },
        Err(reason) => Verdict::Wrong(reason),
    }
}

/// `set` without the journey: the set of a record of a landing before the journey step.
fn without_journey<'a>(set: &[&'a str]) -> Vec<&'a str> {
    set.iter().copied().filter(|n| *n != JOURNEY).collect()
}

/// Checks that `checks` is the full set of a landing: the quick checks, then the gate, the
/// journey, and the macOS check, each passed (the journey and macOS may be "not checked");
/// or the quick checks, then the gate, the journey, and macOS skipped for documents only.
/// A record of a landing before the journey step has no journey (`check` refuses it after
/// a landing with a journey). Returns true for documents only.
fn full_set(checks: &[Check]) -> Result<bool, String> {
    let names: Vec<&str> = checks.iter().map(|c| c.name.as_str()).collect();
    let code: Vec<&str> = QUICK
        .iter()
        .chain(&GATE)
        .copied()
        .chain([JOURNEY, MACOS])
        .collect();
    let documents: Vec<&str> = QUICK
        .iter()
        .copied()
        .chain([GATE_SKIPPED, JOURNEY, MACOS])
        .collect();
    let documents_only = if names == code || names == without_journey(&code) {
        false
    } else if names == documents || names == without_journey(&documents) {
        true
    } else {
        return Err(format!(
            "the record names the checks {}, not {} or {}",
            names.join(" "),
            code.join(" "),
            documents.join(" ")
        ));
    };
    for check in checks {
        let quick = QUICK.contains(&check.name.as_str());
        let allowed = match check.outcome {
            Outcome::Pass => true,
            Outcome::Skipped => documents_only && !quick,
            Outcome::NotChecked => {
                !documents_only && (check.name == MACOS || check.name == JOURNEY)
            }
            Outcome::Fail => false,
        };
        if !allowed {
            return Err(format!(
                "the check {} says {}, which a landing does not record",
                check.name,
                check.outcome.word()
            ));
        }
    }
    Ok(documents_only)
}
