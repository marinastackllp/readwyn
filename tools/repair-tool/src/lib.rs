//! `ryn-repair`: the detectors and the findings of the repair loop
//! (`.claude/skills/repair/SKILL.md`).
#![cfg_attr(not(test), warn(clippy::unwrap_used))]

pub mod cut;
pub mod detect;
pub mod detectors;
pub mod disk;
pub mod finding;
pub mod issues;
pub mod kept;
pub mod macos;
pub mod mark;
mod objects;
pub mod parse;
pub mod run;
pub mod store;
pub mod task;

/// A reader that is gone (`tools/repair list | head`) must not end a run.
pub fn say(text: &str) {
    use std::io::Write;
    let written = writeln!(std::io::stdout().lock(), "{text}");
    if let Err(e) = written
        && e.kind() != std::io::ErrorKind::BrokenPipe
    {
        eprintln!("tools/repair: the standard output: {e}");
    }
}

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
       tools/repair link ID marinastackllp/readwyn#NUMBER

tools/repair detect   runs the detectors on origin/main (or REF) in the tree of the daily
                      check, and records each finding in ~/.local/state/readwyn-repair/.
                      The detectors: owner, landings, land-check, gate, windows-clippy,
                      journeys-linux, macos (the journeys, clippy, and the tests on
                      macOS). --mac-wait: the wait for the lease of the macOS VM
                      (default 60). --tree: another tree than daily-check, for a check
                      beside it. It saves each macOS result when its part (a journey,
                      clippy, or a group of the tests) ends. owner reads the issues: a new
                      one with the label repair becomes a finding, a closed one ends its
                      finding, and a comment of the owner goes into the notes. A line
                      answer: names a comment that answers an escalated finding.
tools/repair clean    removes the worktrees of the repairs that ended and, under {limit} GiB
                      free, the cargo output of the landed idle worktrees; still under the
                      limit, it records a finding for the owner. --dry-run: names each path that
                      would go, and removes nothing.
tools/repair list     prints the open and escalated findings (--all: also the closed),
                      and each part that a detect left without a record.
tools/repair show     prints the record of a finding.
tools/repair task     prints the task text of the repair or the review subagent.
tools/repair start, landed, failed, escalate
                      change the state of a finding. landed and escalate also remove the
                      worktrees of the repair and of its review. Each of them, answer, and
                      detect also change the issue of the finding: its label, the question
                      of an escalate (public text), and its end.
tools/repair link     gives the finding an issue that exists.
tools/repair answer   records the answer of the owner to an escalated finding: TEXT word for
                      word in its notes, and the result. repair: open again, with new
                      attempts. keep: closed while a detector finds the same fault again
                      (host-disk: no clearly smaller free space; co-change: no new wide
                      commit; landings: the same failure text).
                      landed COMMIT: the fix is COMMIT of origin/main. carried ID: the
                      finding stays escalated until the finding ID lands; landed,
                      escalate, answer, failed, and detect then print what to run.

.claude/skills/repair/SKILL.md gives the repair run.";
