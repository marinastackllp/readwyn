//! `ryn-repair`: the detectors and the findings of the repair loop
//! (`.claude/skills/repair/SKILL.md`). `tools/repair` starts it.
#![cfg_attr(not(test), warn(clippy::unwrap_used))]

use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

use ryn_repair::detect::{self, Options};
use ryn_repair::finding::{Decision, Finding};
use ryn_repair::store::{self, Run, Store};
use ryn_repair::{disk, macos, say, task, usage};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match command(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("tools/repair: {e}");
            ExitCode::FAILURE
        }
    }
}

/// The value of the option `name`, and `args` without it.
fn take(args: &mut Vec<String>, name: &str) -> Result<Option<String>, String> {
    let Some(at) = args.iter().position(|a| a == name) else {
        return Ok(None);
    };
    if at + 1 >= args.len() {
        return Err(format!("{name} needs a value"));
    }
    let value = args.remove(at + 1);
    args.remove(at);
    Ok(Some(value))
}

fn command(args: &[String]) -> Result<(), String> {
    let mut args = args.to_vec();
    if args.is_empty()
        || args
            .iter()
            .any(|a| a == "-h" || a == "--help" || a == "help")
    {
        say(&usage());
        return Ok(());
    }
    let verb = args.remove(0);
    let store = Store::open(&store::default_dir()?)?;
    let now = detect::stamp(detect::now());
    match verb.as_str() {
        "detect" => {
            let mut options = Options {
                commit: take(&mut args, "--commit")?,
                ..Options::default()
            };
            if let Some(only) = take(&mut args, "--only")? {
                options.only = Some(detect::only(&only)?);
            }
            if let Some(tree) = take(&mut args, "--tree")? {
                if tree.is_empty() || !tree.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
                    return Err("--tree takes a name of letters, digits, and -".to_owned());
                }
                options.tree = tree;
            }
            if let Some(minutes) = take(&mut args, "--mac-wait")? {
                let minutes: u64 = minutes
                    .parse()
                    .map_err(|_| "--mac-wait takes minutes".to_owned())?;
                options.mac_wait = Duration::from_secs(minutes * 60);
            }
            no_more(&args)?;
            let repo = std::env::current_dir().map_err(|e| e.to_string())?;
            ryn_land::signals::install();
            detect::detect(&repo, &store, &options)?.print();
        }
        "list" => {
            let all = args.iter().any(|a| a == "--all");
            for finding in store.all()? {
                if all || finding.state.folder() != "closed" {
                    say(&row(&store, &finding)?);
                }
            }
        }
        "show" => {
            let [id] = args.as_slice() else {
                return Err(usage());
            };
            let finding = store.need(id)?;
            let text = serde_json::to_string_pretty(&finding).map_err(|e| e.to_string())?;
            say(&text);
        }
        "task" => {
            let [role, id] = args.as_slice() else {
                return Err(usage());
            };
            let finding = store.need(id)?;
            let path = store
                .dir
                .join(finding.state.folder())
                .join(format!("{id}.json"));
            let closed = macos::pool_closed(&ryn_land::dc_lease_program()).is_some();
            say(task::task(role, &finding, &path, closed)?.trim_end_matches('\n'));
        }
        "start" => {
            let branch = take(&mut args, "--branch")?.ok_or("start needs --branch")?;
            let id = one(&args)?;
            let _lock = store.lock()?;
            let finding = store.start(&id, &branch, &now)?;
            say(&row(&store, &finding)?);
        }
        "clean" => {
            let dry_run = args.iter().any(|a| a == "--dry-run");
            args.retain(|a| a != "--dry-run");
            no_more(&args)?;
            let repo = std::env::current_dir().map_err(|e| e.to_string())?;
            clean(&repo, &store, dry_run, &now)?;
        }
        "landed" => {
            let [id, commit] = args.as_slice() else {
                return Err(usage());
            };
            // The landing commit is in the checkout of the call: `tools/land` fetched it.
            let repo = std::env::current_dir().map_err(|e| e.to_string())?;
            let changes = |commit: &str| store::changes_of(&repo, commit);
            let finding = {
                let _lock = store.lock()?;
                store.landed(id, commit, &now, &changes)?
            };
            say(&row(&store, &finding)?);
            remind(&store, &finding)?;
            remove_worktrees_of(&finding);
        }
        "failed" => {
            let why = take(&mut args, "--why")?.ok_or("failed needs --why")?;
            let id = one(&args)?;
            let finding = {
                let _lock = store.lock()?;
                store.failed(&id, &why, &now)?
            };
            say(&row(&store, &finding)?);
            remind(&store, &finding)?;
        }
        "escalate" => {
            let question = take(&mut args, "--question")?.ok_or("escalate needs --question")?;
            let mut options = Vec::new();
            while let Some(option) = take(&mut args, "--option")? {
                options.push(option);
            }
            let id = one(&args)?;
            let finding = {
                let _lock = store.lock()?;
                store.escalate(&id, &question, &options, &now)?
            };
            say(&row(&store, &finding)?);
            remind(&store, &finding)?;
            remove_worktrees_of(&finding);
        }
        "answer" => {
            let text = take(&mut args, "--text")?.ok_or("answer needs --text")?;
            let [id, words @ ..] = args.as_slice() else {
                return Err(usage());
            };
            let decision = Decision::parse(words)?;
            // A fix that another change landed is in the checkout of the call after a fetch.
            let repo = std::env::current_dir().map_err(|e| e.to_string())?;
            let finding = {
                let _lock = store.lock()?;
                store.answer(id, &decision, &text, &now, &store::Git(&repo))?
            };
            say(&row(&store, &finding)?);
            remind(&store, &finding)?;
            remove_worktrees_of(&finding);
        }
        other => return Err(format!("unknown command {other}\n\n{}", usage())),
    }
    Ok(())
}

/// `tools/repair clean`: the cleanup of the disk of the host (`ryn_repair::disk::clean`),
/// and the record of its finding or its pass on the head of `origin/main`.
fn clean(repo: &Path, store: &Store, dry_run: bool, now: &str) -> Result<(), String> {
    let findings = store.all()?;
    let cleanup = disk::with_host(repo, |host| {
        disk::clean(
            host,
            &findings,
            disk::LIMIT_KIB,
            &disk::du_kib,
            &disk::session_folder(),
            dry_run,
        )
    })?;
    for line in &cleanup.lines {
        say(line);
    }
    if dry_run {
        return Ok(());
    }
    let main = detect::git(repo, &["rev-parse", "--verify", "origin/main^{commit}"])?;
    let run = Run {
        main,
        now: now.to_owned(),
        found: cleanup.found,
        passed: cleanup.passed,
    };
    let tally = {
        let _lock = store.lock()?;
        store.record(&run, &|_, _| false)?
    };
    for id in tally.new.iter().chain(&tally.again) {
        say(&format!("finding: {id}"));
    }
    for id in &tally.confirmed {
        say(&format!("confirmed: {id}"));
    }
    Ok(())
}

/// The removal of the worktrees of `finding` if it ended (`disk::on_end`). A failure leaves
/// them for the next `tools/repair clean`.
fn remove_worktrees_of(finding: &Finding) {
    if disk::made_for(finding).is_none() {
        return;
    }
    let done = std::env::current_dir()
        .map_err(|e| e.to_string())
        .and_then(|repo| disk::with_host(&repo, |host| disk::on_end(host, finding)));
    match done {
        Ok(lines) => lines.iter().for_each(|l| say(l)),
        Err(e) => say(&format!("the worktrees of {} stay: {e}", finding.id)),
    }
}

fn no_more(args: &[String]) -> Result<(), String> {
    match args.first() {
        None => Ok(()),
        Some(extra) => Err(format!("unknown argument {extra}\n\n{}", usage())),
    }
}

fn one(args: &[String]) -> Result<String, String> {
    match args {
        [id] => Ok(id.clone()),
        _ => Err(usage()),
    }
}

/// One line of `finding` (`Finding::row`), with the record of its carrier if it has one.
fn row(store: &Store, finding: &Finding) -> Result<String, String> {
    let carrier = match finding.carried_by() {
        Some(id) => store.get(id)?,
        None => None,
    };
    Ok(finding.row(carrier.as_ref()))
}

/// The reminders of the findings that `finding` carries (`Store::reminders`): one line for
/// each, if `finding` landed or ended with no landing.
fn remind(store: &Store, finding: &Finding) -> Result<(), String> {
    for line in store.reminders(finding)? {
        say(&line);
    }
    Ok(())
}
