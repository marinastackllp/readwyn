//! `ryn-land`: the only way to `main`. It takes the turn, merges the remote `main` into the
//! branch of the checkout, runs the checks of the gate, and pushes one landing commit whose
//! message holds the record of the checks. `tools/land` starts it from the root of the
//! checkout. It runs on Linux and macOS only: it uses the signals and the file modes of
//! Unix. Only `daily`, `lease` (the meaning of the answers of `dc-lease`), the constants,
//! and `dc_lease_program` build on each system: the drivers of the build server read
//! `lease`.
#![cfg_attr(not(test), warn(clippy::unwrap_used))]

#[cfg(unix)]
pub mod check;
pub mod daily;
#[cfg(unix)]
pub mod docs_review;
#[cfg(unix)]
pub mod documents;
#[cfg(unix)]
mod git;
#[cfg(unix)]
pub mod hook;
#[cfg(unix)]
pub mod host_disk;
#[cfg(unix)]
pub mod journey;
#[cfg(unix)]
pub mod land;
#[cfg(unix)]
mod landings;
pub mod lease;
#[cfg(unix)]
pub mod macos;
#[cfg(unix)]
pub mod record;
#[cfg(unix)]
pub mod signals;
#[cfg(unix)]
pub mod step;
#[cfg(unix)]
mod tree;
#[cfg(unix)]
pub mod turn;

/// The free space of the macOS VM, in GiB, below which no build runs: the one limit of each
/// build in the VM, also the default of `tools/land macos-space`.
pub const MIN_FREE_GIB: u64 = 30;

/// The variable that marks a push of `tools/land`: the `pre-push` hook lets such a push to
/// `main` pass. `tools/agent-guard` refuses it in a command of an agent.
pub const PUSH_VARIABLE: &str = "RYN_LAND_PUSH";

/// The variables that put a command in place of a check, for the tests of this crate: a
/// record of such a landing says `injected`, and `tools/land check` refuses it.
pub const QUICK_VARIABLE: &str = "RYN_LAND_QUICK";
pub const GATE_VARIABLE: &str = "RYN_LAND_GATE";
pub const MACOS_VARIABLE: &str = "RYN_LAND_MACOS";
pub const JOURNEY_VARIABLE: &str = "RYN_LAND_JOURNEY";

/// The variable that names the commit whose `tools/land` runs, for the record: `tools/land`
/// sets it.
pub const TOOL_VARIABLE: &str = "RYN_LAND_TOOL";

/// The variable that names a lock file in place of the lease of the turn, for the tests.
pub const TURN_FILE_VARIABLE: &str = "RYN_LAND_TURN_FILE";

/// The variable that names the program `dc-lease`, for the tests; else `dc-lease` of the
/// `PATH`.
pub const DC_LEASE_VARIABLE: &str = "RYN_LAND_DC_LEASE";

/// The program of the leases.
pub fn dc_lease_program() -> String {
    std::env::var(DC_LEASE_VARIABLE).unwrap_or_else(|_| "dc-lease".to_owned())
}

/// The options of a landing.
#[cfg(unix)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// Everything except the push.
    pub dry_run: bool,
    /// The remote that holds `main`.
    pub remote: String,
    /// The branch that the landing pushes to.
    pub branch: String,
    /// The roots of the worktrees of the cleanup of the host disk at a landing
    /// (`host_disk::at_landing`), or `None` for the roots of the user in the passwd database.
    /// Only a test gives them (`--worktree-roots`), so that a test of the binary never reaches
    /// the worktrees of the host. No variable sets them.
    pub worktree_roots: Option<Vec<std::path::PathBuf>>,
}

#[cfg(unix)]
impl Default for Options {
    fn default() -> Options {
        Options {
            dry_run: false,
            remote: "origin".to_owned(),
            branch: "main".to_owned(),
            worktree_roots: None,
        }
    }
}

/// A command of `ryn-land`.
#[cfg(unix)]
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Land(Options),
    Check {
        range: Option<String>,
        options: Options,
    },
    /// The macOS check of the head of `main`.
    CheckMacos(Options),
    /// The cleanup of the disk of the macOS VM to `limit_gib` free (`macos::space`).
    MacosSpace {
        limit_gib: u64,
    },
    /// The review of an addition to the documents or to the comments (`docs_review`).
    DocsReview {
        action: docs_review::Action,
        options: Options,
    },
    Install,
    Help,
}

/// Reads the arguments (without the program name).
#[cfg(unix)]
pub fn parse(args: &[String]) -> Result<Command, String> {
    let mut options = Options::default();
    let mut positional = Vec::new();
    let mut macos = false;
    let mut limit = None;
    let mut text = None;
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        let mut value = |name: &str| {
            i += 1;
            args.get(i)
                .cloned()
                .ok_or_else(|| format!("{name} needs a value"))
        };
        match arg {
            "--dry-run" => options.dry_run = true,
            "--macos" => macos = true,
            "--remote" => options.remote = value("--remote")?,
            "--branch" => options.branch = value("--branch")?,
            "--worktree-roots" => {
                let roots: Vec<std::path::PathBuf> = value("--worktree-roots")?
                    .split(':')
                    .map(std::path::PathBuf::from)
                    .collect();
                crate::host_disk::check_roots(&roots)?;
                options.worktree_roots = Some(roots);
            }
            "--text" => text = Some(value("--text")?),
            "--limit" => {
                let number = value("--limit")?;
                limit = Some(
                    number
                        .parse::<u64>()
                        .map_err(|_| format!("--limit takes a number of GiB, not {number:?}"))?,
                );
            }
            "-h" | "--help" | "help" => return Ok(Command::Help),
            _ if arg.starts_with('-') => return Err(format!("unknown option {arg}")),
            _ => positional.push(args[i].clone()),
        }
        i += 1;
    }
    if macos && positional.first().map(String::as_str) != Some("check") {
        return Err("--macos is an option of check".to_owned());
    }
    if limit.is_some() && positional.first().map(String::as_str) != Some("macos-space") {
        return Err("--limit is an option of macos-space".to_owned());
    }
    if text.is_some() && positional.first().map(String::as_str) != Some("docs-review") {
        return Err("--text is an option of docs-review".to_owned());
    }
    match positional.first().map(String::as_str) {
        None => Ok(Command::Land(options)),
        Some("check") if macos && positional.len() == 1 => Ok(Command::CheckMacos(options)),
        Some("check") if positional.len() <= 2 => Ok(Command::Check {
            range: positional.get(1).cloned(),
            options,
        }),
        Some("docs-review") => Ok(Command::DocsReview {
            action: docs_review_action(&positional[1..], text)?,
            options,
        }),
        Some("install") if positional.len() == 1 => Ok(Command::Install),
        Some("macos-space") if positional.len() == 1 => Ok(Command::MacosSpace {
            limit_gib: limit.unwrap_or(MIN_FREE_GIB),
        }),
        Some(other) => Err(format!("unknown command {other}")),
    }
}

/// The action of `docs-review WORDS --text TEXT`.
#[cfg(unix)]
fn docs_review_action(
    words: &[String],
    text: Option<String>,
) -> Result<docs_review::Action, String> {
    use docs_review::{Action, Verdict};
    match words {
        [] if text.is_none() => Ok(Action::Task),
        [word, id] => {
            let verdict = Verdict::from_word(word).ok_or_else(|| {
                format!("docs-review takes approve, reject, or owner, not {word}")
            })?;
            let text = text.unwrap_or_default();
            if verdict != Verdict::Approved && text.trim().is_empty() {
                return Err(format!("docs-review {word} needs --text TEXT"));
            }
            Ok(Action::Record {
                verdict,
                id: id.clone(),
                text,
            })
        }
        _ => Err("docs-review takes no word, or a verdict and the id of the changes".to_owned()),
    }
}

/// The help text.
#[cfg(unix)]
pub fn usage() -> String {
    format!(
        "\
usage: tools/land [--dry-run] [--remote NAME] [--branch NAME]
       tools/land check [RANGE] [--remote NAME] [--branch NAME]
       tools/land check --macos
       tools/land install
       tools/land docs-review [approve ID | reject ID --text TEXT | owner ID --text WORDS]
       tools/land macos-space [--limit GIB]

tools/land          lands the branch of this checkout on main: it waits for its turn,
                    merges origin/main, runs the checks (with the journey gate on Linux),
                    and pushes one landing commit with the record of the checks.
                    --dry-run does everything but the push.
tools/land check    prints, for each commit of the first-parent line of origin/main in
                    RANGE (default: from the first landing), whether it has a record of a
                    landing, and exits with 1 if one has none. It marks a landing
                    \"(documents only)\", \"(macOS not checked)\", or \"(journey not
                    checked)\", and lists the landings whose macOS check or journey did
                    not run.
tools/land check --macos
                    runs the macOS check on the head of origin/main: exit 0 if it passed,
                    1 if it failed, 3 if the macOS VM did not answer.
tools/land install  installs the pre-push hook that refuses a push to main that tools/land
                    did not start, for every worktree of this clone.
tools/land docs-review
                    prints the task text of the reviewer of an addition to docs/, and of the
                    comments of a branch that adds more comment lines than it removes. Such
                    a branch lands only after approve. After {passes} rejections, the text
                    comes out, or owner records the words of the owner that let it in.
--worktree-roots REPAIR_ROOT:ROOT
                    for a test only: the roots of the worktrees of the cleanup of the disk
                    of the host at a landing, in place of the roots of the user.
tools/land macos-space
                    frees the disk of the macOS VM to GIB free (default {MIN_FREE_GIB}), under the
                    lease of this checkout, with the cleanup that runs before each build:
                    the stale journeys trees and temporary files, then the incremental
                    data, then the whole target folder of the builds. It prints what it
                    removed; exit 1 if the disk stays under GIB free or the cleanup
                    refused to run, and 69 if the owner closed the pool.

docs/information/process.md, \"Land on main\", gives the rules.",
        passes = docs_review::PASSES
    )
}

#[cfg(all(test, unix))]
#[path = "lib_tests.rs"]
mod tests;
