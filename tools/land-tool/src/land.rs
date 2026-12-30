use std::fs::File;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::docs_review;
use crate::documents;
use crate::git::Git;
use crate::lease::OWNER_CLOSED;
use crate::record::{self, Check, Outcome};
use crate::step::{self, Logs};
use crate::tree::Tree;
use crate::turn::Turn;
use crate::{
    GATE_VARIABLE, MACOS_VARIABLE, Options, PUSH_VARIABLE, QUICK_VARIABLE, TOOL_VARIABLE, hook,
    signals,
};

const ATTEMPTS: usize = 3;

const STEP_LIMIT: Duration = Duration::from_secs(60 * 60);

pub const QUICK: [(&str, &[&str]); 2] = [
    (record::QUICK[0], &["cargo", "fmt", "--all", "--check"]),
    (
        record::QUICK[1],
        &["cargo", "test", "-q", "-p", "ryn-repo-rules"],
    ),
];

pub const GATE: [(&str, &[&str]); 4] = [
    (record::GATE[0], &["tools/readwyn-linux", "box", "sync"]),
    (
        record::GATE[1],
        &[
            "tools/readwyn-linux",
            "box",
            "cargo",
            "clippy",
            "--workspace",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
    ),
    (
        record::GATE[2],
        &[
            "tools/readwyn-linux",
            "box",
            "cargo",
            "build",
            "-p",
            "ryn-app",
            "--bin",
            "readwyn",
        ],
    ),
    // `--workspace` leaves out the crates of vendor/. Each crate of vendor/ with tests of Readwyn has
    // its name here.
    (
        record::GATE[3],
        &[
            "tools/readwyn-linux",
            "box",
            "cargo",
            "nextest",
            "run",
            "--profile",
            "container",
            "--package=*",
            "--package=gpui",
            "--package=taffy",
            "--package=accesskit_atspi_common",
            "--package=misaki-rs",
            "-E",
            crate::daily::NOT_DAILY,
        ],
    ),
];

/// `docs/information/build-and-test.md`, "The CPU limit of a test".
const TEST_CPU_LIMIT_MS: &str = "2000";

struct Plan {
    name: &'static str,
    command: Command,
    injected: Option<String>,
}

fn plans(variable: &str, name: &'static str, list: &[(&'static str, &[&str])]) -> Vec<Plan> {
    let mut plans: Vec<Plan> = if let Ok(text) = std::env::var(variable) {
        vec![Plan {
            name,
            command: step::shell(&text),
            injected: Some(text),
        }]
    } else {
        list.iter()
            .map(|(name, words)| {
                let mut command = Command::new(words[0]);
                command.args(&words[1..]);
                Plan {
                    name,
                    command,
                    injected: None,
                }
            })
            .collect()
    };
    for plan in &mut plans {
        plan.command
            .env(ryn_test_rules::REQUIRE_ALL, "1")
            .env(ryn_test_rules::TEST_CPU_LIMIT, TEST_CPU_LIMIT_MS)
            // The landings build one after the other in one tree: there, the incremental state of
            // rustc saves more time than the shared cache.
            .env(ryn_test_rules::INCREMENTAL, "1");
    }
    plans
}

fn run_steps(tree: &Git, logs: &Logs, plans: Vec<Plan>, stop: &AtomicBool) -> Vec<Check> {
    let mut checks = Vec::new();
    for mut plan in plans {
        let start = Instant::now();
        println!("  {} ...", plan.name);
        let (log, file) = match logs.create(plan.name) {
            Ok(created) => created,
            Err(e) => {
                println!("  {} failed: {e}", plan.name);
                checks.push(failed(plan.name, 0, None));
                break;
            }
        };
        let end = step::run(
            plan.command.current_dir(&tree.dir),
            &file,
            None,
            STEP_LIMIT,
            stop,
        );
        let seconds = step::seconds(start);
        let text = std::fs::read_to_string(&log).unwrap_or_default();
        let note = match &plan.injected {
            Some(command) => Some(format!("injected: {command}")),
            None => crate::times::note(&text),
        };
        if end.passed() {
            let times = note.as_ref().map(|n| format!(": {n}")).unwrap_or_default();
            println!("  {} pass ({seconds} s){times}", plan.name);
            checks.push(Check {
                name: plan.name.to_owned(),
                outcome: Outcome::Pass,
                seconds: Some(seconds),
                note,
            });
        } else {
            report_failure(plan.name, seconds, &end.describe(), &log);
            checks.push(failed(plan.name, seconds, note));
            break;
        }
    }
    checks
}

fn failed(name: &str, seconds: u64, note: Option<String>) -> Check {
    Check {
        name: name.to_owned(),
        outcome: Outcome::Fail,
        seconds: Some(seconds),
        note,
    }
}

fn report_failure(name: &str, seconds: u64, why: &str, log: &std::path::Path) {
    println!(
        "  {name} failed after {seconds} s ({why}); its log is {}.\n{}\n",
        log.display(),
        step::report_of(log)
    );
}

fn skipped(name: &str) -> Check {
    Check {
        name: name.to_owned(),
        outcome: Outcome::Skipped,
        seconds: None,
        note: Some("documents only".to_owned()),
    }
}

fn macos(tree: &Git, tip: &str, logs: &Logs, stop: &AtomicBool, closed: &AtomicBool) -> Check {
    if std::env::var(MACOS_VARIABLE).is_ok() {
        return run_steps(tree, logs, plans(MACOS_VARIABLE, "macos", &[]), stop)
            .pop()
            .unwrap_or_else(|| failed("macos", 0, None));
    }
    let result = if closed.load(Ordering::Relaxed) {
        Ok(Check {
            name: "macos".to_owned(),
            outcome: Outcome::NotChecked,
            seconds: Some(0),
            note: Some(OWNER_CLOSED.to_owned()),
        })
    } else {
        println!("  macos ...");
        crate::macos::check(tree, tip, logs, stop)
    };
    match result {
        Ok(check) => {
            if check.note.as_deref() == Some(OWNER_CLOSED) {
                closed.store(true, Ordering::Relaxed);
            }
            match check.outcome {
                Outcome::Pass => println!("  macos pass ({} s)", check.seconds.unwrap_or(0)),
                Outcome::NotChecked => println!(
                    "  macOS not checked: {}",
                    check.note.as_deref().unwrap_or_default()
                ),
                _ => report_failure(
                    "macos",
                    check.seconds.unwrap_or(0),
                    check.note.as_deref().unwrap_or("the build failed"),
                    &crate::macos::log_of_last_step(logs),
                ),
            }
            check
        }
        Err(e) => {
            println!("  macos failed: {e}");
            failed("macos", 0, None)
        }
    }
}

fn journey(git: &Git, tree: &Tree, tip: &str, logs: &Logs, stop: &AtomicBool) -> Check {
    match tree.of_the_journey(git, tip) {
        Ok(own) => crate::journey::check(&own, logs, stop),
        Err(e) => {
            println!("  journey failed: {e}");
            failed(record::JOURNEY, 0, None)
        }
    }
}

fn checks(
    git: &Git,
    landing: &Tree,
    logs: &Logs,
    tip: &str,
    documents_only: bool,
    closed: &AtomicBool,
    stop: &AtomicBool,
) -> Vec<Check> {
    let tree = &landing.git;
    let mut checks = run_steps(tree, logs, plans(QUICK_VARIABLE, "quick", &QUICK), stop);
    if checks.iter().any(|c| c.outcome == Outcome::Fail) {
        return checks;
    }
    if documents_only {
        println!("  the branch changes only documents: no gate, no journey, no macOS check");
        checks.push(skipped(record::GATE_SKIPPED));
        checks.push(skipped(record::JOURNEY));
        checks.push(skipped(record::MACOS));
        return checks;
    }
    std::thread::scope(|scope| {
        let mac = scope.spawn(|| macos(tree, tip, logs, stop, closed));
        let mut first = plans(GATE_VARIABLE, "gate", &GATE);
        let rest = first.split_off(1);
        let mut gate = run_steps(tree, logs, first, stop);
        let journey = (!gate.iter().any(|c| c.outcome == Outcome::Fail))
            .then(|| scope.spawn(|| journey(git, landing, tip, logs, stop)));
        if journey.is_some() {
            gate.extend(run_steps(tree, logs, rest, stop));
        }
        if gate.iter().any(|c| c.outcome == Outcome::Fail) {
            stop.store(true, Ordering::Relaxed);
        }
        checks.extend(gate);
        if let Some(journey) = journey {
            let check = journey
                .join()
                .unwrap_or_else(|_| failed(record::JOURNEY, 0, None));
            if check.outcome == Outcome::Fail {
                stop.store(true, Ordering::Relaxed);
            }
            checks.push(check);
        }
        match mac.join() {
            Ok(check) => checks.push(check),
            Err(_) => checks.push(failed("macos", 0, None)),
        }
    });
    checks
}

fn message(
    git: &Git,
    branch: &str,
    base: &str,
    tip: &str,
    checks: &[Check],
    review: Option<&str>,
) -> String {
    let range = format!("{base}..{tip}");
    let subjects = git
        .lines(&["log", "--no-merges", "--format=%s", &range])
        .unwrap_or_default();
    let subject = subjects
        .first()
        .cloned()
        .unwrap_or_else(|| "merge".to_owned());
    let mut text = format!("Land {branch}: {subject}\n\n");
    if subjects.len() > 1 {
        for s in subjects.iter().take(30) {
            text.push_str(&format!("- {s}\n"));
        }
        if subjects.len() > 30 {
            text.push_str(&format!("- and {} more\n", subjects.len() - 30));
        }
        text.push('\n');
    }
    text.push_str(&record::trailers(&tool(), checks));
    if let Some(review) = review {
        text.push('\n');
        text.push_str(review);
    }
    text.push('\n');
    text
}

fn tool() -> String {
    std::env::var(TOOL_VARIABLE).unwrap_or_else(|_| "unknown".to_owned())
}

/// `url.*.insteadOf` and `url.*.pushInsteadOf` rewrite an address, so this reads each address as it
/// is written and as a push uses it.
fn local_remote(git: &Git, remote: &str) -> bool {
    let mut urls = Vec::new();
    for key in ["url", "pushurl"] {
        let name = format!("remote.{remote}.{key}");
        urls.extend(
            git.lines(&["config", "--get-all", &name])
                .unwrap_or_default(),
        );
    }
    urls.extend(
        git.lines(&["remote", "get-url", "--push", "--all", remote])
            .unwrap_or_default(),
    );
    if urls.is_empty() {
        urls.push(remote.to_owned());
    }
    urls.iter()
        .all(|url| url.starts_with('/') || url.starts_with("file://") || url.starts_with('.'))
}

/// The checkout is the holder of the turn, so a second command in it would share the turn, and end
/// it at its own end.
fn lock_checkout(logs: &Logs) -> Result<File, String> {
    std::fs::create_dir_all(&logs.dir).map_err(|e| format!("{}: {e}", logs.dir.display()))?;
    let lock_path = logs.dir.join("lock");
    let lock = File::create(&lock_path).map_err(|e| format!("{}: {e}", lock_path.display()))?;
    if lock.try_lock().is_err() {
        return Err(
            "another tools/land runs in this checkout: wait for its end, or run the command in \
             another checkout"
                .to_owned(),
        );
    }
    Ok(lock)
}

fn stopped(shown: &str) -> String {
    format!(
        "{}: {shown} is as it was, and the branch too",
        signals::STOPPED
    )
}

fn merge(tree: &Tree, head: &str, base: &str, branch: &str, shown: &str) -> Result<String, String> {
    tree.reset(head)?;
    if tree.git.ok(&["merge-base", "--is-ancestor", base, head]) {
        return Ok(head.to_owned());
    }
    let text = format!("Merge {shown} into {branch}");
    let out = tree
        .git
        .output(&["merge", "--no-edit", "-q", "-m", &text, base])?;
    if !out.status.success() {
        let files = tree
            .git
            .lines(&["diff", "--name-only", "--diff-filter=U"])?;
        tree.reset(head)?;
        return Err(if files.is_empty() {
            format!(
                "the merge of {shown} failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            )
        } else {
            format!(
                "the merge of {shown} has a conflict in: {}. Merge {shown} into the branch by \
                 hand, commit, and run tools/land again.",
                files.join(", ")
            )
        });
    }
    tree.head()
}

fn fetch(git: &Git, options: &Options, target: &str) -> Result<String, String> {
    let refspec = format!("+refs/heads/{}:{target}", options.branch);
    git.run(&["fetch", "-q", &options.remote, &refspec])?;
    git.run(&["rev-parse", target])
}

pub fn land(
    options: &Options,
    worktree_roots: &Result<Vec<std::path::PathBuf>, String>,
) -> Result<(), String> {
    signals::install();
    let total = Instant::now();
    let git = Git::here()?;
    let branch = git
        .run(&["symbolic-ref", "--short", "-q", "HEAD"])
        .map_err(|_| "the checkout has no branch: switch to the branch to land".to_owned())?;
    if branch == options.branch {
        return Err(format!(
            "tools/land does not land the branch {branch} itself: commit on another branch, \
             and run tools/land in its checkout"
        ));
    }
    if !git.run(&["status", "--porcelain"])?.is_empty() {
        return Err(
            "the checkout has uncommitted changes: commit them, or set them aside".to_owned(),
        );
    }
    let hook_path = hook::path(&git)?;
    match hook::state(&git)? {
        hook::State::Current => {}
        hook::State::Foreign => hook::ensure(&git).map(drop)?,
        hook::State::Missing | hook::State::Old => println!(
            "the pre-push hook {} is missing or old: a landing whose push passes installs it, \
             or run `tools/land install`",
            hook_path.display()
        ),
    }
    let head = git.run(&["rev-parse", "HEAD"])?;
    let logs = Logs {
        dir: git.folder("--git-dir")?.join("land"),
    };
    let _lock = lock_checkout(&logs)?;
    let target = format!("refs/remotes/{}/{}", options.remote, options.branch);
    let shown = format!("{}/{}", options.remote, options.branch);
    // Before the turn: a branch without its review does not wait in the queue. A later `main`
    // cannot change the additions of the branch.
    fetch(&git, options, &target)?;
    let review = docs_review::check(&git, &target, &branch, &head)?;
    let start = Instant::now();
    println!("waiting for the turn ...");
    let mut turn = Turn::take(&git.dir)?;
    println!("turn ({} s)", step::seconds(start));
    let disk = crate::host_disk::at_landing(&git.dir, worktree_roots);
    for line in &disk {
        println!("{line}");
    }
    crate::landings::note(&disk);
    let tree = Tree::open(&git, &head)?;
    let mac_closed = AtomicBool::new(false);
    for attempt in 1..=ATTEMPTS {
        if signals::signalled() {
            return Err(stopped(&shown));
        }
        let start = Instant::now();
        let base = fetch(&git, options, &target)?;
        let tip = merge(&tree, &head, &base, &branch, &shown)?;
        println!("merged {shown} ({} s)", step::seconds(start));
        if tree.git.ok(&["merge-base", "--is-ancestor", &tip, &base]) {
            return Err(format!(
                "the branch {branch} has nothing that {shown} lacks"
            ));
        }
        let documents = documents::documents_only(&tree.git, &base, &tip)?;
        let stop = AtomicBool::new(false);
        let checks = turn.during(&stop, || {
            checks(&git, &tree, &logs, &tip, documents, &mac_closed, &stop)
        })?;
        if !checks.iter().any(Check::injected) {
            crate::landings::append(&branch, &tip, &checks, &logs);
        }
        if signals::signalled() {
            return Err(stopped(&shown));
        }
        if checks.iter().any(|c| c.outcome == Outcome::Fail) {
            return Err(format!(
                "a check failed: {shown} is as it was, and the branch too ({} s in all)",
                step::seconds(total)
            ));
        }
        let changes = tree.changes()?;
        if tree.head()? != tip || !changes.is_empty() {
            return Err(format!(
                "the tree of the landings ({}) changed during the checks: {shown} is as it \
                 was. Changed paths: {}",
                tree.git.dir.display(),
                if changes.is_empty() {
                    "none, but its commit is not the checked merge".to_owned()
                } else {
                    changes.join(", ")
                }
            ));
        }
        if git.run(&["rev-parse", &format!("refs/heads/{branch}")])? != head {
            return Err(format!(
                "the branch {branch} moved during the checks: {shown} is as it was. Run \
                 tools/land again to land the new commits."
            ));
        }
        if git
            .remote_head(&options.remote, &options.branch)?
            .as_deref()
            != Some(&base)
        {
            println!("{shown} moved during the checks: merge and check again");
            continue;
        }
        let tree_id = format!("{tip}^{{tree}}");
        let text = message(&git, &branch, &base, &tip, &checks, review.as_deref());
        let landed = git.run(&[
            "commit-tree",
            &tree_id,
            "-p",
            &base,
            "-p",
            &tip,
            "-m",
            &text,
        ])?;
        if options.dry_run {
            println!(
                "dry run: every check passed; the landing commit would be {landed}, not \
                 pushed; the branch stays at {head} ({} s in all)",
                step::seconds(total)
            );
            return Ok(());
        }
        if checks.iter().any(Check::injected) && !local_remote(&git, &options.remote) {
            return Err(format!(
                "a command of a test ran in place of a check (injected: RYN_LAND_QUICK, \
                 RYN_LAND_GATE, RYN_LAND_JOURNEY, or RYN_LAND_MACOS is set), and {} is no \
                 path of this machine: no push",
                options.remote
            ));
        }
        // The last look: a push that started can move `main` also after a signal.
        if signals::signalled() {
            return Err(stopped(&shown));
        }
        turn.held()?;
        let out = git
            .command(&[
                "push",
                "-q",
                &options.remote,
                &format!("{landed}:refs/heads/{}", options.branch),
            ])
            .env(PUSH_VARIABLE, "1")
            .output()
            .map_err(|e| format!("git push: {e}"))?;
        if !out.status.success() {
            let why = String::from_utf8_lossy(&out.stderr).trim().to_owned();
            // A lost connection or a signal can end `git push` after the remote took the commit.
            let now = fetch(&git, options, &target).map_err(|e| {
                format!(
                    "the push failed: {why}\n{shown} may be at the landing commit {landed}: it \
                     gave no answer after the push ({e})"
                )
            })?;
            if !git.ok(&["merge-base", "--is-ancestor", &landed, &now]) {
                if now != base {
                    println!("{shown} moved before the push: merge and check again");
                    continue;
                }
                return Err(format!("the push failed: {why}"));
            }
        }
        let _ = git.run(&["fetch", "-q", &options.remote]);
        println!(
            "landed {landed} on {shown} ({} s in all, attempt {attempt})",
            step::seconds(total)
        );
        if tip != head {
            let now = git.run(&["symbolic-ref", "--short", "-q", "HEAD"]);
            if now.as_ref() != Ok(&branch) {
                println!(
                    "the branch {branch} stays as it is, because the checkout left it: run \
                     `git fetch . {tip}:{branch}`"
                );
            } else if git.ok(&["merge", "--ff-only", "-q", &tip]) {
                println!("the branch {branch} is at the checked merge {tip}");
            } else {
                println!("the branch {branch} stays as it is: run `git merge --ff-only {tip}`");
            }
        }
        drop(turn);
        if let Err(e) = docs_review::forget(&git, &branch) {
            println!("warning: the verdicts of the documents stay: {e}");
        }
        match hook::ensure(&git) {
            Ok((path, true)) => println!("installed the pre-push hook {}", path.display()),
            Ok((_, false)) => {}
            Err(e) => println!("warning: the pre-push hook is not installed: {e}"),
        }
        return Ok(());
    }
    Err(format!(
        "{shown} moved {ATTEMPTS} times during the checks: run tools/land again later"
    ))
}

pub fn check_macos(options: &Options) -> Result<Outcome, String> {
    signals::install();
    let git = Git::here()?;
    let target = format!("refs/remotes/{}/{}", options.remote, options.branch);
    let logs = Logs {
        dir: git.folder("--git-dir")?.join("land"),
    };
    let _lock = lock_checkout(&logs)?;
    let mut turn = Turn::take(&git.dir)?;
    let tip = fetch(&git, options, &target)?;
    let tree = Tree::open(&git, &tip)?;
    println!("the macOS check of {tip}");
    let stop = AtomicBool::new(false);
    let check = turn.during(&stop, || {
        macos(&tree.git, &tip, &logs, &stop, &AtomicBool::new(false))
    })?;
    if check.injected() {
        println!("(injected)");
    }
    Ok(check.outcome)
}
