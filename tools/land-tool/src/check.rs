//! The detector `land-check` of `tools/repair` reads the lines `macOS not checked: COMMIT  SUBJECT
//! TIME: LINE` and `journey not checked: COMMIT  SUBJECT  TIME: LINE`.

use crate::Options;
use crate::git::Git;
use crate::hook::{self, State};
use crate::record::{self, Verdict};

fn landing(git: &Git, commit: &str) -> Result<Verdict, String> {
    let message = git.run(&["log", "-1", "--format=%B", commit])?;
    let mut parse = git.command(&["interpret-trailers", "--parse"]);
    parse
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped());
    let mut child = parse
        .spawn()
        .map_err(|e| format!("git interpret-trailers: {e}"))?;
    if let Some(mut input) = child.stdin.take() {
        use std::io::Write;
        input
            .write_all(message.as_bytes())
            .map_err(|e| format!("git interpret-trailers: {e}"))?;
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("git interpret-trailers: {e}"))?;
    let verdict = record::verdict(&String::from_utf8_lossy(&out.stdout));
    let Verdict::Landed { documents_only, .. } = verdict else {
        return Ok(verdict);
    };
    let parents = git.run(&["rev-list", "--parents", "-n", "1", commit])?;
    let parents: Vec<&str> = parents.split_whitespace().skip(1).collect();
    if parents.len() != 2 {
        return Ok(Verdict::Wrong(format!(
            "a landing commit has two parents, this one {}",
            parents.len()
        )));
    }
    let tree = |c: &str| git.run(&["rev-parse", &format!("{c}^{{tree}}")]);
    if tree(commit)? != tree(parents[1])? {
        return Ok(Verdict::Wrong(
            "its tree is not the tree of the checked branch (the second parent)".to_owned(),
        ));
    }
    if documents_only && !crate::documents::documents_only(git, parents[0], commit)? {
        return Ok(Verdict::Wrong(
            "the record says documents only, but the landing changes code".to_owned(),
        ));
    }
    Ok(verdict)
}

fn not_checked(git: &Git, commit: &str, name: &str) -> Result<String, String> {
    let text = git.run(&[
        "log",
        "-1",
        "--format=%cI%n%(trailers:key=Land-check,valueonly)",
        commit,
    ])?;
    let mut lines = text.lines();
    let time = lines.next().unwrap_or_default();
    let check = lines
        .map(str::trim)
        .find(|l| l.starts_with(&format!("{name} ")))
        .unwrap_or_default();
    Ok(format!("{time}: {check}"))
}

fn first_landing(git: &Git, target: &str) -> Result<Option<String>, String> {
    let grep = format!("--grep=^{}$", record::LANDED_BY);
    Ok(git
        .lines(&["rev-list", "--first-parent", &grep, target])?
        .last()
        .cloned())
}

fn report_hook(git: &Git) {
    match hook::state(git) {
        Ok(State::Current) => {}
        Ok(State::Missing) => {
            println!("warning: the pre-push hook is missing in this clone: run tools/land install")
        }
        Ok(State::Old) => {
            println!("warning: the pre-push hook is old in this clone: run tools/land install")
        }
        Ok(State::Foreign) => println!(
            "warning: the pre-push hook of this clone is not the hook of tools/land: a push to \
             main is not refused"
        ),
        Err(e) => println!("warning: {e}"),
    }
}

pub fn check(range: Option<&str>, options: &Options) -> Result<bool, String> {
    let git = Git::here()?;
    report_hook(&git);
    let target = format!("refs/remotes/{}/{}", options.remote, options.branch);
    if let Err(e) = git.run(&[
        "fetch",
        "-q",
        &options.remote,
        &format!("+refs/heads/{}:{target}", options.branch),
    ]) {
        println!("the fetch failed, so the check reads the refs of this clone: {e}");
    }
    let range = match range {
        Some(range) => range.to_owned(),
        None => match first_landing(&git, &target)? {
            Some(first) => format!("{first}^1..{target}"),
            None => {
                println!("no landing on {}/{} yet", options.remote, options.branch);
                return Ok(true);
            }
        },
    };
    let commits = git.lines(&["rev-list", "--first-parent", &range])?;
    let mut verdicts = Vec::new();
    for commit in &commits {
        verdicts.push(landing(&git, commit)?);
    }
    let first_journey = verdicts.iter().rposition(|v| {
        matches!(
            v,
            Verdict::Landed {
                journey: Some(_),
                ..
            }
        )
    });
    let mut good = true;
    let mut unchecked = Vec::new();
    let mut journey_unchecked = Vec::new();
    let mut of_checkout = Vec::new();
    for (index, (commit, verdict)) in commits.iter().zip(verdicts).enumerate() {
        let subject = git.run(&["log", "-1", "--format=%s", commit])?;
        let short = &commit[..commit.len().min(10)];
        let verdict = match verdict {
            Verdict::Landed { journey: None, .. } if first_journey.is_some_and(|f| index < f) => {
                Verdict::Wrong(format!(
                    "the record has no {} step, and an older landing has one",
                    record::JOURNEY
                ))
            }
            verdict => verdict,
        };
        match verdict {
            Verdict::Landed {
                macos_checked,
                journey,
                documents_only,
                tool_of_checkout,
            } => {
                if tool_of_checkout {
                    of_checkout.push(format!("{short}  {subject}"));
                }
                let mut marks = String::new();
                if documents_only {
                    marks.push_str(" (documents only)");
                } else {
                    if !macos_checked {
                        unchecked.push(format!(
                            "{short}  {subject}  {}",
                            not_checked(&git, commit, record::MACOS)?
                        ));
                        marks.push_str(" (macOS not checked)");
                    }
                    if journey == Some(false) {
                        journey_unchecked.push(format!(
                            "{short}  {subject}  {}",
                            not_checked(&git, commit, record::JOURNEY)?
                        ));
                        marks.push_str(" (journey not checked)");
                    }
                }
                println!("{short} landed{marks}  {subject}");
            }
            Verdict::NoRecord => {
                good = false;
                println!("{short} no record  {subject}");
            }
            Verdict::Wrong(why) => {
                good = false;
                println!("{short} wrong record: {why}  {subject}");
            }
        }
    }
    for line in &unchecked {
        println!("macOS not checked: {line}");
    }
    for line in &journey_unchecked {
        println!("journey not checked: {line}");
    }
    for line in &of_checkout {
        println!("tool of the checkout: {line}");
    }
    let count = commits.len();
    println!(
        "read {count} commit{} of the first-parent line; {}",
        if count == 1 { "" } else { "s" },
        if good {
            "each has a record of a landing"
        } else {
            "not each has a record of a landing"
        }
    );
    Ok(good)
}
