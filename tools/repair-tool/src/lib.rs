//! `ryn-repair`: the detectors and the findings of the repair loop
//! (`.claude/skills/repair/SKILL.md`).
//! The detectors find the faults of `main`, each fault becomes one record of a finding, and
//! the repair run starts one repair for each open finding. `tools/repair` starts it.
//!
//! - [`detect`]: the run of the detectors on one commit, in the tree of the daily check.
//! - [`detectors`]: the checks that make findings.
//! - [`disk`]: the cleanup of the disk of the host, and its finding.
//! - [`store`]: the folder of the findings, and the changes of their states.
//! - [`finding`]: the record of a finding.
//! - [`mark`]: the fault of an output without the noise of a run.
//! - [`task`]: the task text of a repair subagent and of a review subagent.
#![cfg_attr(not(test), warn(clippy::unwrap_used))]

pub mod detect;
pub mod detectors;
pub mod disk;
pub mod finding;
pub mod macos;
pub mod mark;
pub mod parse;
pub mod run;
pub mod store;
pub mod task;

/// Writes `text` and a new line to the standard output. A reader that is gone
/// (`tools/repair list | head`) is no error: the rest of the output goes nowhere, and a run
/// of the detectors goes on.
pub fn say(text: &str) {
    use std::io::Write;
    let written = writeln!(std::io::stdout().lock(), "{text}");
    if let Err(e) = written
        && e.kind() != std::io::ErrorKind::BrokenPipe
    {
        eprintln!("tools/repair: the standard output: {e}");
    }
}

/// The usage text of `tools/repair`, with the limit of the free space of the host from
/// `ryn_land::host_disk::LIMIT_GIB`.
pub fn usage() -> String {
    USAGE.replace("{limit}", &ryn_land::host_disk::LIMIT_GIB.to_string())
}

const USAGE: &str = "\
usage: tools/repair detect [--commit REF] [--only DETECTOR,...] [--mac-wait MINUTES]
                           [--tree NAME]
       tools/repair clean [--dry-run]
       tools/repair list [--all]
       tools/repair show ID
       tools/repair task repair|review ID
       tools/repair start ID --branch BRANCH
       tools/repair landed ID COMMIT
       tools/repair failed ID --why TEXT
       tools/repair escalate ID --question TEXT [--option TEXT]...
       tools/repair answer ID --text TEXT repair|keep|landed COMMIT|carried ID

tools/repair detect   runs the detectors on origin/main (or REF) in the tree of the daily
                      check, and records each finding in ~/.local/state/readwyn-repair/.
                      The detectors: owner, landings, land-check, gate, windows-clippy,
                      journeys-linux, macos (the journeys, clippy, and the tests on
                      macOS). --mac-wait: the wait for the lease of the macOS VM
                      (default 60). --tree: another tree than daily-check, for a check
                      beside it.
tools/repair clean    removes the worktrees of the repairs that ended and, under {limit} GiB
                      free, the cargo output of the landed idle worktrees; still under the
                      limit, it records a finding for the owner. --dry-run: names each path that
                      would go, and removes nothing.
tools/repair list     prints the open and escalated findings (--all: also the closed).
tools/repair show     prints the record of a finding.
tools/repair task     prints the task text of the repair or the review subagent.
tools/repair start, landed, failed, escalate
                      change the state of a finding. landed and escalate also remove the
                      worktrees of the repair and of its review.
tools/repair answer   records the answer of the owner to an escalated finding: TEXT word for
                      word in its notes, and the result. repair: open again, with new
                      attempts. keep: closed while a detector finds the same fault again.
                      landed COMMIT: the fix is COMMIT of origin/main. carried ID: the
                      finding stays escalated until the finding ID lands; landed,
                      escalate, answer, failed, and detect then print what to run.

.claude/skills/repair/SKILL.md gives the repair run.";
