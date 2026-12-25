#![cfg(unix)]

use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

struct Fixture {
    dir: tempfile::TempDir,
}

fn git_in(dir: &Path, args: &[&str]) -> Output {
    isolated(Command::new("git").args(args).current_dir(dir))
        .output()
        .unwrap()
}

fn git(dir: &Path, args: &[&str]) -> String {
    let out = git_in(dir, args);
    assert!(
        out.status.success(),
        "git {args:?} in {}: {}",
        dir.display(),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap().trim().to_owned()
}

fn isolated(command: &mut Command) -> &mut Command {
    command
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "Test")
        .env("GIT_AUTHOR_EMAIL", "test@example.com")
        .env("GIT_COMMITTER_NAME", "Test")
        .env("GIT_COMMITTER_EMAIL", "test@example.com")
        .env_remove("RYN_LAND_PUSH")
        .env_remove("RYN_LAND_GATE")
        .env_remove("RYN_LAND_QUICK")
        .env_remove("RYN_LAND_MACOS")
        .env_remove("RYN_LAND_JOURNEY")
        .env_remove("RYN_LAND_TURN_FILE")
        .env_remove("RYN_LAND_DC_LEASE")
        .env_remove("RYN_LAND_TOOL")
        .env_remove("RYN_REQUIRE_ALL")
}

fn write(dir: &Path, path: &str, text: &str) {
    let file = dir.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

fn commit(dir: &Path, path: &str, text: &str, message: &str) {
    write(dir, path, text);
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", message]);
}

impl Fixture {
    fn new() -> Fixture {
        let dir = tempfile::tempdir().unwrap();
        let f = Fixture { dir };
        git(
            f.root(),
            &["init", "-q", "--bare", "-b", "main", "remote.git"],
        );
        git(f.root(), &["clone", "-q", "remote.git", "other"]);
        commit(&f.other(), "src/lib.txt", "one\n", "The first commit");
        commit(
            &f.other(),
            "docs/information/process.md",
            "# Guide\n",
            "A guide",
        );
        git(&f.other(), &["push", "-q", "origin", "HEAD:main"]);
        f.clone_branch("work", "feature");
        f
    }

    fn root(&self) -> &Path {
        self.dir.path()
    }

    fn other(&self) -> PathBuf {
        self.root().join("other")
    }

    fn work(&self) -> PathBuf {
        self.root().join("work")
    }

    fn clone_branch(&self, name: &str, branch: &str) -> PathBuf {
        git(self.root(), &["clone", "-q", "remote.git", name]);
        let dir = self.root().join(name);
        git(&dir, &["switch", "-q", "-c", branch]);
        dir
    }

    fn main(&self) -> String {
        git(&self.root().join("remote.git"), &["rev-parse", "main"])
    }

    fn move_main(&self, path: &str, text: &str) {
        git(
            &self.other(),
            &["pull", "-q", "--no-rebase", "origin", "main"],
        );
        commit(&self.other(), path, text, "A change of another person");
        git(&self.other(), &["push", "-q", "origin", "HEAD:main"]);
    }

    fn land(&self, dir: &Path, args: &[&str], env: &[(&str, String)]) -> Command {
        let roots = [
            self.root().join("worktrees"),
            self.root().join("t3-worktrees"),
        ];
        for root in &roots {
            std::fs::create_dir_all(root).unwrap();
        }
        let mut command = Command::new(env!("CARGO_BIN_EXE_ryn-land"));
        isolated(&mut command)
            .arg("--worktree-roots")
            .arg(format!("{}:{}", roots[0].display(), roots[1].display()))
            .args(args)
            .current_dir(dir)
            .env("RYN_LAND_TURN_FILE", self.root().join("turn.lock"))
            .env("RYN_LAND_QUICK", "true")
            .env("RYN_LAND_GATE", "true")
            .env("RYN_LAND_JOURNEY", "true")
            .env("RYN_LAND_MACOS", "true");
        for (key, value) in env {
            command.env(key, value);
        }
        command
    }

    fn docs_id(&self) -> String {
        let r = self.run(&self.work(), &["docs-review"], &[]);
        assert!(r.passed(), "{r:?}");
        let (_, rest) = r.text.split_once("docs-review approve ").unwrap();
        rest.chars().take_while(char::is_ascii_hexdigit).collect()
    }

    fn approve_docs(&self) {
        let r = self.run(
            &self.work(),
            &["docs-review", "approve", &self.docs_id()],
            &[],
        );
        assert!(r.passed(), "{r:?}");
    }

    fn run(&self, dir: &Path, args: &[&str], env: &[(&str, String)]) -> Result {
        let out = self.land(dir, args, env).output().unwrap();
        Result {
            code: out.status.code(),
            text: format!(
                "{}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            ),
        }
    }
}

#[derive(Debug)]
struct Result {
    code: Option<i32>,
    text: String,
}

impl Result {
    fn passed(&self) -> bool {
        self.code == Some(0)
    }
}

fn env(key: &str, value: impl Into<String>) -> (&str, String) {
    (key, value.into())
}

fn wait_for(path: &Path) {
    let start = Instant::now();
    while !path.exists() {
        assert!(
            start.elapsed() < Duration::from_secs(30),
            "{} never came",
            path.display()
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn stop(child: &mut Child) {
    child.kill().unwrap();
    child.wait().unwrap();
}

#[test]
fn a_branch_with_passing_checks_lands_as_one_commit_with_its_record() {
    let f = Fixture::new();
    let before = f.main();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let r = f.run(&f.work(), &[], &[]);
    assert!(r.passed(), "{r:?}");
    let landed = f.main();
    let remote = f.root().join("remote.git");
    assert_eq!(git(&remote, &["rev-parse", "main^1"]), before);
    assert_eq!(
        git(&remote, &["rev-parse", "main^2"]),
        git(&f.work(), &["rev-parse", "HEAD"])
    );
    let message = git(&remote, &["log", "-1", "--format=%B", &landed]);
    assert!(
        message.starts_with("Land feature: Count to two"),
        "{message}"
    );
    assert!(message.contains("Landed-by: tools/land"), "{message}");
    assert!(message.contains("Land-check: quick pass"), "{message}");
    assert!(message.contains("Land-check: gate pass"), "{message}");
    assert!(message.contains("Land-check: journey pass"), "{message}");
    assert!(message.contains("Land-check: macos pass"), "{message}");
    assert!(r.text.contains("quick"), "{}", r.text);
    assert!(r.text.contains("landed"), "{}", r.text);
}

#[test]
fn a_failed_quick_check_prints_its_output_and_leaves_main() {
    let f = Fixture::new();
    let before = f.main();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let r = f.run(
        &f.work(),
        &[],
        &[env("RYN_LAND_QUICK", "echo the format is wrong; exit 1")],
    );
    assert!(!r.passed(), "{r:?}");
    assert!(r.text.contains("quick failed"), "{}", r.text);
    assert!(r.text.contains("the format is wrong"), "{}", r.text);
    assert_eq!(f.main(), before);
}

#[test]
fn each_check_runs_with_require_all() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let r = f.run(
        &f.work(),
        &[],
        &[
            env("RYN_LAND_QUICK", "test \"$RYN_REQUIRE_ALL\" = 1"),
            env("RYN_LAND_GATE", "test \"$RYN_REQUIRE_ALL\" = 1"),
        ],
    );
    assert!(r.passed(), "{r:?}");
}

#[test]
fn a_failed_gate_prints_its_output_and_leaves_main() {
    let f = Fixture::new();
    let before = f.main();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let r = f.run(
        &f.work(),
        &[],
        &[env(
            "RYN_LAND_GATE",
            "echo a test of the gate failed; exit 3",
        )],
    );
    assert!(!r.passed(), "{r:?}");
    assert!(r.text.contains("gate failed"), "{}", r.text);
    assert!(r.text.contains("a test of the gate failed"), "{}", r.text);
    assert_eq!(f.main(), before);
    assert!(f.run(&f.work(), &[], &[]).passed());
}

#[test]
fn a_merge_conflict_names_the_files_and_leaves_the_checkout_as_it_was() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let head = git(&f.work(), &["rev-parse", "HEAD"]);
    f.move_main("src/lib.txt", "zwei\n");
    let before = f.main();
    let r = f.run(&f.work(), &[], &[]);
    assert!(!r.passed(), "{r:?}");
    assert!(r.text.contains("conflict"), "{}", r.text);
    assert!(r.text.contains("src/lib.txt"), "{}", r.text);
    assert_eq!(f.main(), before);
    assert_eq!(git(&f.work(), &["rev-parse", "HEAD"]), head);
    assert_eq!(git(&f.work(), &["status", "--porcelain"]), "");
}

#[test]
fn a_main_that_moves_during_the_checks_is_merged_and_checked_again() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let moved = f.root().join("moved");
    let runs = f.root().join("runs");
    let gate = format!(
        "echo run >> '{runs}'; if [ ! -e '{moved}' ]; then touch '{moved}'; cd '{other}' && \
         git pull -q --no-rebase origin main && echo x > other.txt && git add other.txt && \
         git commit -q -m Other && git push -q origin HEAD:main; fi",
        runs = runs.display(),
        moved = moved.display(),
        other = f.other().display(),
    );
    let r = f.run(&f.work(), &[], &[env("RYN_LAND_GATE", gate)]);
    assert!(r.passed(), "{r:?}");
    assert!(r.text.contains("main moved"), "{}", r.text);
    assert_eq!(std::fs::read_to_string(&runs).unwrap().lines().count(), 2);
    let remote = f.root().join("remote.git");
    assert_eq!(
        git(&remote, &["log", "-1", "--format=%s", "main^1"]),
        "Other"
    );
    assert!(git(&remote, &["ls-tree", "--name-only", "main"]).contains("other.txt"));
}

#[test]
fn a_landing_moves_no_other_branch_that_the_checkout_switched_to() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let head = git(&f.work(), &["rev-parse", "HEAD"]);
    f.move_main("src/new.txt", "new\n");
    let gate = format!("git -C '{}' switch -q -c next", f.work().display());
    let r = f.run(&f.work(), &[], &[env("RYN_LAND_GATE", gate)]);
    assert!(r.passed(), "{r:?}");
    let at = |branch: &str| git(&f.work(), &["rev-parse", branch]);
    assert_eq!(at("next"), head);
    assert_eq!(at("feature"), head);
    assert!(!r.text.contains("is at the checked merge"), "{}", r.text);
    let (_, rest) = r.text.split_once("run `git ").unwrap();
    let (command, _) = rest.split_once('`').unwrap();
    let words: Vec<&str> = command.split(' ').collect();
    git(&f.work(), &words);
    assert_eq!(at("feature"), at("origin/main^2"));
    assert_eq!(at("next"), head);
}

#[test]
fn a_main_that_never_stops_moving_ends_the_landing_with_a_message() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let count = f.root().join("count");
    let gate = format!(
        "echo n >> '{count}'; cd '{other}' && git pull -q --no-rebase origin main && \
         echo $(wc -l < '{count}') > other.txt && git add other.txt && \
         git commit -q -m Other && git push -q origin HEAD:main",
        count = count.display(),
        other = f.other().display(),
    );
    let r = f.run(&f.work(), &[], &[env("RYN_LAND_GATE", gate)]);
    assert!(!r.passed(), "{r:?}");
    assert!(r.text.contains("main moved"), "{}", r.text);
    assert_eq!(
        git(
            &f.root().join("remote.git"),
            &["log", "-1", "--format=%s", "main"]
        ),
        "Other"
    );
}

fn receive_pack(f: &Fixture, after: &str) {
    let program = f.root().join("receive-pack");
    ryn_test_rules::script::write(
        &program,
        &format!("#!/bin/sh\ngit-receive-pack \"$@\"\n{after}\nexit 1\n"),
    );
    git(
        &f.work(),
        &[
            "config",
            "remote.origin.receivepack",
            program.to_str().unwrap(),
        ],
    );
}

#[test]
fn a_push_that_moved_main_and_then_failed_is_a_landing() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    f.move_main("src/new.txt", "new\n");
    receive_pack(&f, "");
    let r = f.run(&f.work(), &[], &[]);
    assert!(r.passed(), "{r:?}");
    let landed = f.main();
    assert!(r.text.contains(&format!("landed {landed}")), "{}", r.text);
    assert_eq!(
        git(&f.work(), &["rev-parse", "HEAD"]),
        git(&f.work(), &["rev-parse", &format!("{landed}^2")])
    );
}

#[test]
fn a_failed_push_to_a_remote_that_is_gone_names_the_commit_that_main_may_hold() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let remote = f.root().join("remote.git");
    let gone = f.root().join("gone.git");
    receive_pack(
        &f,
        &format!("mv '{}' '{}'", remote.display(), gone.display()),
    );
    let r = f.run(&f.work(), &[], &[]);
    assert!(!r.passed(), "{r:?}");
    let landed = git(&gone, &["rev-parse", "main"]);
    assert!(
        r.text.contains(&format!(
            "origin/main may be at the landing commit {landed}"
        )),
        "{}",
        r.text
    );
}

#[test]
fn two_landings_at_the_same_time_take_turns() {
    let f = Fixture::new();
    let second = f.clone_branch("second", "other-feature");
    commit(&f.work(), "src/a.txt", "a\n", "Add a");
    commit(&second, "src/b.txt", "b\n", "Add b");
    let log = f.root().join("gate.log");
    let gate = |name: &str| {
        format!(
            "echo start {name} >> '{log}'; sleep 1; echo end {name} >> '{log}'",
            log = log.display()
        )
    };
    let mut a = f
        .land(&f.work(), &[], &[env("RYN_LAND_GATE", gate("a"))])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut b = f
        .land(&second, &[], &[env("RYN_LAND_GATE", gate("b"))])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    assert!(a.wait().unwrap().success());
    assert!(b.wait().unwrap().success());
    let lines: Vec<String> = std::fs::read_to_string(&log)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(lines.len(), 4, "{lines:?}");
    for pair in lines.chunks(2) {
        assert_eq!(pair[0].replace("start", "end"), pair[1], "{lines:?}");
    }
    let remote = f.root().join("remote.git");
    let tree = git(&remote, &["ls-tree", "-r", "--name-only", "main"]);
    assert!(
        tree.contains("src/a.txt") && tree.contains("src/b.txt"),
        "{tree}"
    );
    let landings = git(&remote, &["log", "--first-parent", "--format=%s", "main"]);
    assert_eq!(
        landings.lines().filter(|l| l.starts_with("Land ")).count(),
        2
    );
}

#[test]
fn a_stop_in_the_middle_releases_the_turn_and_leaves_main() {
    let f = Fixture::new();
    let before = f.main();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let started = f.root().join("started");
    let gate = format!("touch '{}'; sleep 30", started.display());
    let mut child = f
        .land(&f.work(), &[], &[env("RYN_LAND_GATE", gate)])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    wait_for(&started);
    stop(&mut child);
    assert_eq!(f.main(), before);
    let start = Instant::now();
    let r = f.run(&f.work(), &[], &[]);
    assert!(r.passed(), "{r:?}");
    assert!(start.elapsed() < Duration::from_secs(20));
}

fn fake_dc_lease(f: &Fixture) -> (PathBuf, PathBuf) {
    let log = f.root().join("dc-lease.log");
    let program = f.root().join("dc-lease");
    ryn_test_rules::script::write(
        &program,
        &format!(
            "#!/bin/sh\necho \"$*\" >> '{log}'\nif [ \"$1\" = run ]; then\n  while [ \"$1\" != -- ]; do shift; done\n  shift\n  DC_LEASE_NEW=1 exec \"$@\"\nfi\n",
            log = log.display()
        ),
    );
    (program, log)
}

fn turn_calls(log: &Path) -> Vec<String> {
    std::fs::read_to_string(log)
        .unwrap_or_default()
        .lines()
        .filter(|l| l.contains("readwyn-land"))
        .map(|l| l.split(" --").next().unwrap_or(l).to_owned())
        .collect()
}

#[test]
fn the_turn_is_the_lease_of_the_pool_readwyn_land_and_ends_with_the_landing() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let (program, log) = fake_dc_lease(&f);
    let mut command = f.land(&f.work(), &[], &[]);
    command
        .env_remove("RYN_LAND_TURN_FILE")
        .env("RYN_LAND_DC_LEASE", &program);
    let out = command.output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert_eq!(
        turn_calls(&log),
        ["run readwyn-land", "release readwyn-land"],
        "{}",
        std::fs::read_to_string(&log).unwrap()
    );
}

#[test]
fn the_turn_comes_also_when_the_binary_was_deleted_in_the_queue() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let (program, log) = fake_dc_lease(&f);
    let copy = f.root().join("ryn-land-copy");
    ryn_test_rules::script::copy(std::path::Path::new(env!("CARGO_BIN_EXE_ryn-land")), &copy);
    let queue = f.root().join("dc-lease-queue");
    ryn_test_rules::script::write(
        &queue,
        &format!(
            "#!/bin/sh\nrm -f '{copy}'\nexec '{program}' \"$@\"\n",
            copy = copy.display(),
            program = program.display()
        ),
    );
    let command = f.land(&f.work(), &[], &[]);
    let mut moved = Command::new(&copy);
    moved.args(command.get_args()).current_dir(f.work());
    for (key, value) in command.get_envs() {
        match value {
            Some(value) => moved.env(key, value),
            None => moved.env_remove(key),
        };
    }
    moved
        .env_remove("RYN_LAND_TURN_FILE")
        .env("RYN_LAND_DC_LEASE", &queue);
    let out = moved.output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(!copy.exists());
    assert_eq!(
        turn_calls(&log),
        ["run readwyn-land", "release readwyn-land"],
        "{}",
        std::fs::read_to_string(&log).unwrap()
    );
}

#[test]
fn a_closed_pool_of_the_turn_stops_the_landing_at_once_with_the_note_of_the_owner() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let before = f.main();
    let (program, log) = closed_pool(&f);
    let mut command = f.land(&f.work(), &[], &[]);
    command
        .env_remove("RYN_LAND_TURN_FILE")
        .env("RYN_LAND_DC_LEASE", &program);
    let start = Instant::now();
    let out = command.output().unwrap();
    assert!(
        start.elapsed() < Duration::from_secs(5),
        "{:?}",
        start.elapsed()
    );
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!out.status.success(), "{text}");
    assert!(
        text.contains("the owner closed the pool readwyn-land: no landing now; do not retry"),
        "{text}"
    );
    assert_eq!(f.main(), before);
    assert_eq!(
        turn_calls(&log),
        ["run readwyn-land", "status readwyn-land"]
    );
}

#[test]
fn a_stop_in_the_middle_releases_the_lease_of_the_turn() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let (program, log) = fake_dc_lease(&f);
    let started = f.root().join("started");
    let mut command = f.land(
        &f.work(),
        &[],
        &[env(
            "RYN_LAND_GATE",
            format!("touch '{}'; sleep 30", started.display()),
        )],
    );
    command
        .env_remove("RYN_LAND_TURN_FILE")
        .env("RYN_LAND_DC_LEASE", &program)
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child = command.spawn().unwrap();
    wait_for(&started);
    stop(&mut child);
    let start = Instant::now();
    while turn_calls(&log).len() < 2 {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "{:?}",
            turn_calls(&log)
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(
        turn_calls(&log),
        ["run readwyn-land", "release readwyn-land"]
    );
}

#[test]
fn a_branch_of_documents_only_skips_the_gate_and_the_macos_check() {
    let f = Fixture::new();
    commit(
        &f.work(),
        "docs/information/process.md",
        "# Guide\n\nMore.\n",
        "A longer guide",
    );
    f.approve_docs();
    let r = f.run(
        &f.work(),
        &[],
        &[
            env("RYN_LAND_GATE", "echo the gate ran; exit 1"),
            env("RYN_LAND_JOURNEY", "echo the journey ran; exit 1"),
            env("RYN_LAND_MACOS", "echo the macos check ran; exit 1"),
        ],
    );
    assert!(r.passed(), "{r:?}");
    let message = git(
        &f.root().join("remote.git"),
        &["log", "-1", "--format=%B", "main"],
    );
    assert!(message.contains("Land-check: quick pass"), "{message}");
    assert!(
        message.contains("Land-check: gate skipped (documents only)"),
        "{message}"
    );
    assert!(
        message.contains("Land-check: journey skipped (documents only)"),
        "{message}"
    );
    assert!(
        message.contains("Land-check: macos skipped (documents only)"),
        "{message}"
    );
}

#[test]
fn a_document_that_the_code_reads_is_no_document() {
    let f = Fixture::new();
    commit(
        &f.other(),
        "crates/cli/tests/program.rs",
        "let doc = read(\"docs/information/process.md\");\n",
        "A test reads the guide",
    );
    git(&f.other(), &["push", "-q", "origin", "HEAD:main"]);
    git(&f.work(), &["pull", "-q", "--no-rebase", "origin", "main"]);
    commit(
        &f.work(),
        "docs/information/process.md",
        "# Guide\n\nMore.\n",
        "A longer guide",
    );
    f.approve_docs();
    let r = f.run(
        &f.work(),
        &[],
        &[env("RYN_LAND_GATE", "echo the gate ran; exit 1")],
    );
    assert!(!r.passed(), "{r:?}");
    assert!(r.text.contains("the gate ran"), "{}", r.text);
}

const GUIDE: &str = "docs/information/process.md";

#[test]
fn an_addition_to_the_documents_lands_only_after_its_approval() {
    let f = Fixture::new();
    let before = f.main();
    commit(&f.work(), GUIDE, "# Guide\n\nMore.\n", "A longer guide");
    let r = f.run(&f.work(), &[], &[]);
    assert!(!r.passed(), "{r:?}");
    assert!(r.text.contains(GUIDE), "{}", r.text);
    assert!(r.text.contains("tools/land docs-review"), "{}", r.text);
    assert!(!r.text.contains("turn"), "it waits for no turn: {}", r.text);
    assert_eq!(f.main(), before);

    f.approve_docs();
    commit(&f.work(), GUIDE, "# Guide\n\nMuch more.\n", "More");
    assert!(!f.run(&f.work(), &[], &[]).passed());
    let old = f.run(&f.work(), &["docs-review", "approve", "0123"], &[]);
    assert!(!old.passed(), "{old:?}");
    f.approve_docs();
    f.move_main(GUIDE, "# The guide\n");
    f.move_main("docs/information/server.md", "# Server\n");
    let r = f.run(&f.work(), &["--dry-run"], &[]);
    // The two changes of neighbouring lines conflict, which comes after the review.
    assert!(!r.text.contains("no reviewer"), "{}", r.text);
}

#[test]
fn the_landing_commit_names_the_review_and_the_next_addition_needs_its_own() {
    let f = Fixture::new();
    commit(&f.work(), GUIDE, "# Guide\n\nMore.\n", "A longer guide");
    let id = f.docs_id();
    f.approve_docs();
    f.move_main("docs/information/server.md", "# Server\n");
    let r = f.run(&f.work(), &[], &[]);
    assert!(r.passed(), "{r:?}");
    let remote = f.root().join("remote.git");
    let trailers = git(&remote, &["log", "-1", "--format=%(trailers)", "main"]);
    assert!(
        trailers.contains(&format!("Docs-review: approve {id}")),
        "{trailers}"
    );
    assert!(trailers.contains("Landed-by: tools/land"), "{trailers}");
    commit(&f.work(), GUIDE, "# Guide\n\nMore.\n\nAgain.\n", "Again");
    let r = f.run(&f.work(), &["docs-review"], &[]);
    assert!(r.text.contains("pass 1 of 3"), "{}", r.text);
    assert!(!f.run(&f.work(), &[], &[]).passed());
}

#[test]
fn after_three_rejections_the_text_comes_out_or_the_owner_decides() {
    let f = Fixture::new();
    for pass in 1..=3 {
        let text = format!("# Guide\n\nMore {pass}.\n");
        commit(&f.work(), GUIDE, &text, "A longer guide");
        let task = f.run(&f.work(), &["docs-review"], &[]).text;
        assert!(task.contains(&format!("pass {pass} of 3")), "{task}");
        assert_eq!(task.contains("Fault 1."), pass > 1, "{task}");
        let why = format!("Fault {pass}.");
        let id = f.docs_id();
        let r = f.run(
            &f.work(),
            &["docs-review", "reject", &id, "--text", &why],
            &[],
        );
        assert!(r.passed(), "{r:?}");
    }
    commit(&f.work(), GUIDE, "# Guide\n\nMore 4.\n", "A longer guide");
    let r = f.run(&f.work(), &["docs-review"], &[]);
    assert!(!r.passed() && r.text.contains("3 times"), "{r:?}");
    let r = f.run(&f.work(), &["--dry-run"], &[]);
    assert!(!r.passed() && r.text.contains("3 times"), "{r:?}");
    let r = f.run(&f.work(), &["docs-review", "approve", "0123"], &[]);
    let (_, rest) = r.text.split_once("have the id ").unwrap();
    let id: String = rest.chars().take_while(char::is_ascii_hexdigit).collect();
    let r = f.run(&f.work(), &["docs-review", "approve", &id], &[]);
    assert!(!r.passed(), "{r:?}");
    let owner = ["docs-review", "owner", &id, "--text", "Keep it"];
    assert!(f.run(&f.work(), &owner, &[]).passed());
    let r = f.run(&f.work(), &["--dry-run"], &[]);
    assert!(r.passed(), "{r:?}");
}

#[test]
fn a_deletion_a_plan_and_a_generated_document_need_no_review() {
    let f = Fixture::new();
    commit(&f.work(), GUIDE, "", "No guide");
    let plan = ["docs/plan", "work.md"].join("/");
    commit(&f.work(), &plan, "# Work\n", "A plan");
    commit(&f.work(), "docs/map.md", "# Map\n", "The map");
    let r = f.run(&f.work(), &["docs-review"], &[]);
    assert!(r.text.contains("no review is necessary"), "{r:?}");
    assert!(f.run(&f.work(), &["--dry-run"], &[]).passed());
}

const SOURCE: &str = "crates/a/src/lib.rs";

#[test]
fn a_branch_with_more_comment_lines_lands_only_after_its_approval() {
    let f = Fixture::new();
    let commented = "/// Adds.\nfn add() {}\n\n// Loud.\nfn b() {}\n";
    commit(&f.work(), SOURCE, commented, "Add");
    let r = f.run(&f.work(), &["--dry-run"], &[]);
    assert!(!r.passed(), "{r:?}");
    assert!(
        r.text.contains(SOURCE) && r.text.contains("tools/land docs-review"),
        "{}",
        r.text
    );
    let task = f.run(&f.work(), &["docs-review"], &[]).text;
    assert!(
        task.contains("/// Adds.") && task.contains("// Loud."),
        "{task}"
    );
    f.approve_docs();
    assert!(f.run(&f.work(), &["--dry-run"], &[]).passed());
    let code = commented.replace("fn b() {}", "fn b() { add() }");
    commit(&f.work(), SOURCE, &code, "Use it");
    assert!(f.run(&f.work(), &["--dry-run"], &[]).passed());
    commit(&f.work(), SOURCE, &format!("{code}// More.\n"), "More");
    assert!(!f.run(&f.work(), &["--dry-run"], &[]).passed());
}

#[test]
fn a_moved_comment_and_a_comment_out_of_scope_need_no_review() {
    let f = Fixture::new();
    f.move_main(SOURCE, "// One.\nfn a() {}\nfn b() {}\n");
    git(&f.work(), &["pull", "-q", "--no-rebase", "origin", "main"]);
    commit(&f.work(), SOURCE, "fn a() {}\nfn b() {}\n", "Out");
    commit(
        &f.work(),
        "crates/b/src/lib.rs",
        "// One.\nfn a() {}\n",
        "In",
    );
    commit(&f.work(), "vendor/x/src/lib.rs", "// A.\n// B.\n", "Vendor");
    commit(&f.work(), "tools/start", "#!/bin/sh\nexit 0\n", "A script");
    let r = f.run(&f.work(), &["docs-review"], &[]);
    assert!(r.text.contains("no review is necessary"), "{r:?}");
    assert!(f.run(&f.work(), &["--dry-run"], &[]).passed());
}

#[test]
fn one_approval_covers_the_documents_and_the_comments() {
    let f = Fixture::new();
    commit(&f.work(), GUIDE, "# Guide\n\nMore.\n", "A longer guide");
    let id = f.docs_id();
    commit(&f.work(), "tools/start", "#!/bin/sh\n# Starts.\n", "Start");
    assert_ne!(f.docs_id(), id);
    let task = f.run(&f.work(), &["docs-review"], &[]).text;
    assert!(task.contains(GUIDE) && task.contains("# Starts."), "{task}");
    f.approve_docs();
    assert!(f.run(&f.work(), &["--dry-run"], &[]).passed());
}

#[test]
fn a_dry_run_checks_everything_and_pushes_nothing() {
    let f = Fixture::new();
    let before = f.main();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let r = f.run(&f.work(), &["--dry-run"], &[]);
    assert!(r.passed(), "{r:?}");
    assert!(r.text.contains("dry run"), "{}", r.text);
    assert_eq!(f.main(), before);
    assert!(!hook_file(&f.work()).exists());
    assert!(r.text.contains("tools/land install"), "{}", r.text);
}

#[test]
fn a_checkout_with_changes_or_on_main_is_refused() {
    let f = Fixture::new();
    write(&f.work(), "src/lib.txt", "dirty\n");
    let r = f.run(&f.work(), &[], &[]);
    assert!(!r.passed());
    assert!(r.text.contains("uncommitted"), "{}", r.text);
    git(&f.work(), &["checkout", "-q", "--", "."]);
    git(&f.work(), &["switch", "-q", "main"]);
    let r = f.run(&f.work(), &[], &[]);
    assert!(!r.passed());
    assert!(r.text.contains("branch main"), "{}", r.text);
}

#[test]
fn the_remote_and_the_branch_are_parameters() {
    let f = Fixture::new();
    git(
        f.root(),
        &["init", "-q", "--bare", "-b", "main", "second.git"],
    );
    let second = f.root().join("second.git");
    git(
        &f.work(),
        &["remote", "add", "spare", second.to_str().unwrap()],
    );
    git(&f.work(), &["push", "-q", "spare", "main:trunk"]);
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let r = f.run(&f.work(), &["--remote", "spare", "--branch", "trunk"], &[]);
    assert!(r.passed(), "{r:?}");
    assert!(git(&second, &["log", "-1", "--format=%s", "trunk"]).starts_with("Land feature"));
    assert_eq!(git(&second, &["branch", "--list", "main"]), "");
}

#[test]
fn the_hook_refuses_a_direct_push_to_main_in_every_worktree() {
    let f = Fixture::new();
    let r = f.run(&f.work(), &["install"], &[]);
    assert!(r.passed(), "{r:?}");
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    for spelling in [
        vec!["push", "origin", "HEAD:main"],
        vec!["push", "origin", "HEAD:refs/heads/main"],
        vec!["push", "--force", "origin", "feature:main"],
        vec!["push", "origin", ":main"],
    ] {
        let out = git_in(&f.work(), &spelling);
        assert!(!out.status.success(), "{spelling:?} passed");
        let text = String::from_utf8_lossy(&out.stderr);
        assert!(text.contains("tools/land"), "{text}");
    }
    let before = f.main();
    git(&f.work(), &["push", "-q", "origin", "feature"]);
    git(&f.work(), &["branch", "old", "HEAD~1"]);
    let tree = f.root().join("old-tree");
    git(
        &f.work(),
        &["worktree", "add", "-q", tree.to_str().unwrap(), "old"],
    );
    commit(&tree, "src/old.txt", "old\n", "An old change");
    assert!(
        !git_in(&tree, &["push", "origin", "HEAD:main"])
            .status
            .success()
    );
    assert_eq!(f.main(), before);
    let r = f.run(&f.work(), &[], &[]);
    assert!(r.passed(), "{r:?}");
    assert_ne!(f.main(), before);
}

#[test]
fn the_hook_refuses_a_branch_with_the_history_of_another_repository() {
    let f = Fixture::new();
    let r = f.run(&f.work(), &["install"], &[]);
    assert!(r.passed(), "{r:?}");
    let work = f.work();
    git(&work, &["switch", "-q", "--orphan", "older"]);
    commit(
        &work,
        "src/older.txt",
        "old\n",
        "The history of another repository",
    );
    git(&work, &["switch", "-q", "feature"]);
    git(
        &work,
        &[
            "merge",
            "-q",
            "--allow-unrelated-histories",
            "-m",
            "Merge older",
            "older",
        ],
    );
    let refused = |args: &[&str], env: &[(&str, &str)]| {
        let mut push = Command::new("git");
        isolated(&mut push).args(args).current_dir(&work);
        push.envs(env.iter().copied());
        let out = push.output().unwrap();
        assert!(!out.status.success(), "{args:?} passed");
        let text = String::from_utf8_lossy(&out.stderr);
        assert!(text.contains("the history of another repository"), "{text}");
    };
    refused(&["push", "origin", "older"], &[]);
    refused(&["push", "origin", "older:refs/tags/v1"], &[]);
    refused(&["push", "origin", "feature"], &[]);
    refused(
        &["push", "origin", "feature:main"],
        &[("RYN_LAND_PUSH", "1")],
    );
    git(
        &f.other(),
        &["push", "-q", "origin", "HEAD:refs/heads/done"],
    );
    git(&work, &["push", "-q", "origin", ":done"]);
}

#[test]
fn install_keeps_a_hook_of_someone_else() {
    let f = Fixture::new();
    let hooks = PathBuf::from(git(&f.work(), &["rev-parse", "--git-common-dir"]));
    let hook = f.work().join(hooks).join("hooks/pre-push");
    std::fs::write(&hook, "#!/bin/sh\nexit 0\n").unwrap();
    let r = f.run(&f.work(), &["install"], &[]);
    assert!(!r.passed(), "{r:?}");
    assert!(r.text.contains("pre-push"), "{}", r.text);
    assert_eq!(
        std::fs::read_to_string(&hook).unwrap(),
        "#!/bin/sh\nexit 0\n"
    );
}

#[test]
fn install_keeps_a_compiled_hook() {
    let f = Fixture::new();
    let hook = hook_file(&f.work());
    std::fs::write(&hook, b"\x7fELF\xff\xfe").unwrap();
    let r = f.run(&f.work(), &["install"], &[]);
    assert_eq!(std::fs::read(&hook).unwrap(), b"\x7fELF\xff\xfe", "{r:?}");
    assert!(!r.passed(), "{r:?}");
    assert!(r.text.contains("is another pre-push hook"), "{}", r.text);
}

#[test]
fn install_keeps_a_hook_that_it_cannot_read() {
    let f = Fixture::new();
    let hook = hook_file(&f.work());
    // Root reads a file without read permission, but not a link to itself.
    std::os::unix::fs::symlink("pre-push", &hook).unwrap();
    let r = f.run(&f.work(), &["install"], &[]);
    assert_eq!(
        std::fs::read_link(&hook).ok(),
        Some("pre-push".into()),
        "{r:?}"
    );
    assert!(!r.passed(), "{r:?}");
    assert!(r.text.contains("hooks/pre-push"), "{}", r.text);
}

const RECORD: &str = "Landed-by: tools/land\nLand-check: fmt pass 3 s\n\
                      Land-check: repo-rules pass 9 s\nLand-check: sync pass 4 s\n\
                      Land-check: clippy pass 8 s\nLand-check: build pass 5 s\n\
                      Land-check: nextest pass 240 s\n\
                      Land-check: journey pass 200 s\n\
                      Land-check: macos not-checked 5 s (the macOS VM did not answer)\n";

fn push_commit(f: &Fixture, tree: &str, parents: &[&str], message: &str) -> String {
    let tree = git(&f.work(), &["rev-parse", &format!("{tree}^{{tree}}")]);
    let mut args = vec!["commit-tree", tree.as_str()];
    for p in parents {
        args.extend(["-p", p]);
    }
    args.extend(["-m", message]);
    let made = git(&f.work(), &args);
    git(
        &f.work(),
        &["push", "-q", "origin", &format!("+{made}:refs/heads/main")],
    );
    made
}

fn hand_landing(f: &Fixture, record: &str) -> String {
    let base = f.main();
    let tip = git(&f.work(), &["rev-parse", "HEAD"]);
    push_commit(
        f,
        &tip,
        &[&base, &tip],
        &format!("Land feature: Count to two\n\n{record}"),
    )
}

#[test]
fn check_finds_a_commit_of_main_without_a_record() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    hand_landing(&f, RECORD);
    let r = f.run(&f.work(), &["check", "origin/main~1..origin/main"], &[]);
    assert!(r.passed(), "{r:?}");
    assert!(r.text.contains("macOS not checked"), "{}", r.text);
    let r = f.run(&f.work(), &["check"], &[]);
    assert!(r.passed(), "{r:?}");
    assert!(r.text.contains("read 1 commit"), "{}", r.text);
    assert!(!r.text.contains("A guide"), "{}", r.text);
    f.move_main("src/other.txt", "x\n");
    let r = f.run(&f.work(), &["check"], &[]);
    assert!(!r.passed(), "{r:?}");
    assert!(r.text.contains("no record"), "{}", r.text);
    assert!(r.text.contains("A change of another person"), "{}", r.text);
}

#[test]
fn check_refuses_a_hand_made_record_of_one_parent() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let base = f.main();
    push_commit(&f, "HEAD", &[&base], &format!("Count to two\n\n{RECORD}"));
    let r = f.run(&f.work(), &["check", "origin/main~1..origin/main"], &[]);
    assert!(!r.passed(), "{r:?}");
    assert!(r.text.contains("two parents"), "{}", r.text);
}

#[test]
fn check_refuses_a_record_in_the_body_and_a_tree_of_another_commit() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let base = f.main();
    let tip = git(&f.work(), &["rev-parse", "HEAD"]);
    push_commit(
        &f,
        &tip,
        &[&base, &tip],
        &format!("Land feature: x\n\n{RECORD}\nMore words after the record.\n"),
    );
    let r = f.run(&f.work(), &["check", "origin/main~1..origin/main"], &[]);
    assert!(!r.passed(), "{r:?}");
    assert!(r.text.contains("no record"), "{}", r.text);
    let base = f.main();
    push_commit(
        &f,
        &format!("{base}^1"),
        &[&base, &tip],
        &format!("Land feature: x\n\n{RECORD}"),
    );
    let r = f.run(&f.work(), &["check", "origin/main~1..origin/main"], &[]);
    assert!(!r.passed(), "{r:?}");
    assert!(r.text.contains("tree"), "{}", r.text);
}

#[test]
fn check_refuses_documents_only_on_a_change_of_code() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    hand_landing(
        &f,
        "Landed-by: tools/land\nLand-check: fmt pass 3 s\nLand-check: repo-rules pass 9 s\n\
         Land-check: gate skipped (documents only)\n\
         Land-check: macos skipped (documents only)\n",
    );
    let r = f.run(&f.work(), &["check", "origin/main~1..origin/main"], &[]);
    assert!(!r.passed(), "{r:?}");
    assert!(r.text.contains("documents only"), "{}", r.text);
}

#[test]
fn check_marks_a_landing_of_documents_only() {
    let f = Fixture::new();
    commit(
        &f.work(),
        "docs/information/process.md",
        "# Guide\n\nMore.\n",
        "A longer guide",
    );
    hand_landing(
        &f,
        "Landed-by: tools/land\nLand-check: fmt pass 3 s\nLand-check: repo-rules pass 9 s\n\
         Land-check: gate skipped (documents only)\n\
         Land-check: macos skipped (documents only)\n",
    );
    let r = f.run(&f.work(), &["check", "origin/main~1..origin/main"], &[]);
    assert!(r.passed(), "{r:?}");
    assert!(
        r.text.contains(" landed (documents only)  Land feature"),
        "{}",
        r.text
    );
    assert!(!r.text.contains("macOS not checked"), "{}", r.text);
}

#[test]
fn check_lists_the_landings_without_a_macos_check() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let landed = hand_landing(&f, RECORD);
    let r = f.run(&f.work(), &["check"], &[]);
    assert!(r.passed(), "{r:?}");
    let line = r
        .text
        .lines()
        .find(|l| l.starts_with("macOS not checked:"))
        .unwrap_or_else(|| panic!("{}", r.text));
    assert!(line.contains(&landed[..10]), "{line}");
    assert!(line.contains("(the macOS VM did not answer)"), "{line}");
    let time = git(&f.work(), &["log", "-1", "--format=%cI", &landed]);
    assert!(line.contains(time.trim()), "{line}");
}

#[test]
fn check_lists_the_landings_of_the_tool_of_the_checkout() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let record = format!("{RECORD}Land-tool: 0123456789ab of the checkout\n");
    let landed = hand_landing(&f, &record);
    let r = f.run(&f.work(), &["check"], &[]);
    assert!(r.passed(), "{r:?}");
    let lines: Vec<&str> = r
        .text
        .lines()
        .filter(|l| l.starts_with("tool of the checkout:"))
        .collect();
    assert_eq!(lines.len(), 1, "{}", r.text);
    assert!(lines[0].contains(&landed[..10]), "{}", r.text);
    commit(&f.work(), "src/lib.txt", "three\n", "Count to three");
    let record = format!("{RECORD}Land-tool: 0123456789ab of origin/main\n");
    hand_landing(&f, &record);
    let r = f.run(&f.work(), &["check"], &[]);
    assert!(r.passed(), "{r:?}");
    let count = r.text.matches("tool of the checkout:").count();
    assert_eq!(count, 1, "{}", r.text);
}

#[test]
fn check_macos_runs_the_macos_check_on_the_head_of_main() {
    let f = Fixture::new();
    let r = f.run(
        &f.work(),
        &["check", "--macos"],
        &[env("RYN_LAND_MACOS", "echo the mac built")],
    );
    assert!(r.passed(), "{r:?}");
    assert!(r.text.contains("macos pass"), "{}", r.text);
    let r = f.run(
        &f.work(),
        &["check", "--macos"],
        &[env("RYN_LAND_MACOS", "echo the mac broke; exit 1")],
    );
    assert!(!r.passed(), "{r:?}");
    assert!(r.text.contains("the mac broke"), "{}", r.text);
    let lock_path = f.work().join(".git/land/lock");
    std::fs::create_dir_all(lock_path.parent().unwrap()).unwrap();
    let lock = std::fs::File::create(&lock_path).unwrap();
    lock.try_lock().unwrap();
    let r = f.run(
        &f.work(),
        &["check", "--macos"],
        &[env("RYN_LAND_MACOS", "echo the mac built")],
    );
    assert!(!r.passed(), "{r:?}");
    assert!(r.text.contains("runs in this checkout"), "{}", r.text);
    assert!(!r.text.contains("the mac built"), "{}", r.text);
}

#[test]
fn check_macos_checks_the_main_that_it_finds_after_the_wait_for_the_turn() {
    let f = Fixture::new();
    let turn = std::fs::File::create(f.root().join("turn.lock")).unwrap();
    turn.try_lock().unwrap();
    let checked = f.root().join("checked");
    let mac = format!("git rev-parse HEAD > '{}'", checked.display());
    let mut child = f
        .land(
            &f.work(),
            &["check", "--macos"],
            &[env("RYN_LAND_MACOS", mac)],
        )
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut output = BufReader::new(child.stdout.take().unwrap());
    let mut line = String::new();
    while !line.contains("waiting for the turn") {
        line.clear();
        assert_ne!(output.read_line(&mut line).unwrap(), 0, "no wait");
    }
    f.move_main("src/new.txt", "new\n");
    drop(turn);
    let mut rest = String::new();
    output.read_to_string(&mut rest).unwrap();
    assert!(child.wait().unwrap().success(), "{rest}");
    assert_eq!(
        std::fs::read_to_string(&checked).unwrap().trim(),
        f.main(),
        "{rest}"
    );
}

#[test]
fn check_refuses_a_record_of_injected_checks() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    assert!(f.run(&f.work(), &[], &[]).passed());
    let r = f.run(&f.work(), &["check", "origin/main~1..origin/main"], &[]);
    assert!(!r.passed(), "{r:?}");
    assert!(r.text.contains("injected"), "{}", r.text);
}

#[test]
fn an_edit_in_the_checkout_during_the_checks_is_not_what_lands() {
    let f = Fixture::new();
    let before = f.main();
    commit(&f.work(), "f.txt", "bad\n", "A bad file");
    let gate = "sleep 2; grep -qx good f.txt".to_owned();
    let work = f.work();
    let writer = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(500));
        std::fs::write(work.join("f.txt"), "good\n").unwrap();
    });
    let r = f.run(&f.work(), &[], &[env("RYN_LAND_GATE", gate)]);
    writer.join().unwrap();
    assert!(!r.passed(), "{r:?}");
    assert_eq!(f.main(), before);
}

#[test]
fn the_checks_start_in_a_clean_tree_and_a_change_of_the_tree_is_named() {
    let f = Fixture::new();
    commit(
        &f.work(),
        ".gitignore",
        "*.local\n/target/\n",
        "Ignore files",
    );
    let leave = "touch stale.local && mkdir -p target && touch target/kept";
    let r = f.run(&f.work(), &["--dry-run"], &[env("RYN_LAND_GATE", leave)]);
    assert!(r.passed(), "{r:?}");
    let read = "test ! -e stale.local && test -e target/kept";
    let r = f.run(&f.work(), &["--dry-run"], &[env("RYN_LAND_GATE", read)]);
    assert!(r.passed(), "{r:?}");
    let change = "echo x >> .gitignore && touch new.txt";
    let r = f.run(&f.work(), &[], &[env("RYN_LAND_GATE", change)]);
    assert!(!r.passed(), "{r:?}");
    assert!(r.text.contains(".gitignore"), "{}", r.text);
    assert!(r.text.contains("new.txt"), "{}", r.text);
}

#[test]
fn a_branch_that_moves_during_the_checks_does_not_land() {
    let f = Fixture::new();
    let before = f.main();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let gate = format!(
        "cd '{}' && echo three > src/lib.txt && git commit -q -am Three",
        f.work().display()
    );
    let r = f.run(&f.work(), &[], &[env("RYN_LAND_GATE", gate)]);
    assert!(!r.passed(), "{r:?}");
    assert!(r.text.contains("moved"), "{}", r.text);
    assert_eq!(f.main(), before);
}

#[test]
fn a_failed_landing_leaves_the_branch_and_a_passed_one_moves_it_to_the_merge() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    f.move_main("src/other.txt", "x\n");
    let head = git(&f.work(), &["rev-parse", "HEAD"]);
    let r = f.run(&f.work(), &[], &[env("RYN_LAND_GATE", "exit 1")]);
    assert!(!r.passed(), "{r:?}");
    assert_eq!(git(&f.work(), &["rev-parse", "HEAD"]), head);
    let r = f.run(&f.work(), &[], &[]);
    assert!(r.passed(), "{r:?}");
    let remote = f.root().join("remote.git");
    assert_eq!(
        git(&f.work(), &["rev-parse", "HEAD"]),
        git(&remote, &["rev-parse", "main^2"])
    );
    assert_eq!(git(&f.work(), &["status", "--porcelain"]), "");
}

fn hook_file(dir: &Path) -> PathBuf {
    let common = dir.join(git(dir, &["rev-parse", "--git-common-dir"]));
    common.join("hooks").join("pre-push")
}

#[test]
fn a_landing_installs_the_hook_and_check_reports_a_missing_one() {
    let f = Fixture::new();
    let hook = hook_file(&f.work());
    let r = f.run(&f.work(), &["check"], &[]);
    assert!(r.text.contains("pre-push hook is missing"), "{}", r.text);
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let r = f.run(&f.work(), &[], &[env("RYN_LAND_GATE", "exit 1")]);
    assert!(!r.passed(), "{r:?}");
    assert!(r.text.contains("is missing or old"), "{}", r.text);
    assert!(!hook.exists());
    let r = f.run(&f.work(), &[], &[]);
    assert!(r.passed(), "{r:?}");
    let installed = r.text.find("installed the pre-push hook").unwrap();
    assert!(r.text.find("landed ").unwrap() < installed, "{}", r.text);
    assert!(
        std::fs::read_to_string(&hook)
            .unwrap()
            .contains("tools/land")
    );
    ryn_test_rules::script::write(
        &hook,
        "#!/bin/sh\n# The pre-push hook of tools/land\nexit 0\n",
    );
    let r = f.run(&f.work(), &["check"], &[]);
    assert!(r.text.contains("pre-push hook is old"), "{}", r.text);
    commit(&f.work(), "src/lib.txt", "three\n", "Count to three");
    assert!(f.run(&f.work(), &[], &[]).passed());
    assert!(
        !std::fs::read_to_string(&hook)
            .unwrap()
            .contains("\nexit 0\n")
    );
}

#[test]
fn a_landing_refuses_a_clone_with_core_hooks_path() {
    let f = Fixture::new();
    let before = f.main();
    git(&f.work(), &["config", "core.hooksPath", "/dev/null"]);
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    for args in [&[][..], &["install"][..]] {
        let r = f.run(&f.work(), args, &[]);
        assert!(!r.passed(), "{r:?}");
        assert!(
            r.text.contains("git config --unset core.hooksPath"),
            "{}",
            r.text
        );
    }
    assert_eq!(f.main(), before);
}

#[test]
fn the_record_names_the_commit_of_the_tool() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let r = f.run(
        &f.work(),
        &[],
        &[env("RYN_LAND_TOOL", "0123abcd of origin/main")],
    );
    assert!(r.passed(), "{r:?}");
    let message = git(
        &f.root().join("remote.git"),
        &["log", "-1", "--format=%B", "main"],
    );
    assert!(
        message.contains("Land-tool: 0123abcd of origin/main"),
        "{message}"
    );
}

#[test]
fn an_injected_check_never_reaches_a_remote_of_the_network() {
    let f = Fixture::new();
    let before = f.main();
    let url = "https://git.example.invalid/remote.git";
    let local = f.root().join("remote.git");
    git(&f.work(), &["remote", "set-url", "origin", url]);
    git(
        &f.work(),
        &["config", &format!("url.{}.insteadOf", local.display()), url],
    );
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let r = f.run(&f.work(), &[], &[]);
    assert!(!r.passed(), "{r:?}");
    assert!(r.text.contains("injected"), "{}", r.text);
    assert_eq!(f.main(), before);
}

#[test]
fn an_injected_check_never_pushes_to_a_push_address_of_the_network() {
    let url = "https://git.example.invalid/remote.git";
    for setting in ["pushurl", "pushInsteadOf"] {
        let f = Fixture::new();
        let before = f.main();
        // The address as the clone stores it. git resolves each link of the path (on macOS, `/var`
        // is a link to `/private/var`), and a rewrite matches only that text.
        let local = git(&f.work(), &["config", "remote.origin.url"]);
        let folder = local.strip_suffix("remote.git").unwrap();
        match setting {
            "pushurl" => git(&f.work(), &["config", "remote.origin.pushurl", url]),
            _ => git(
                &f.work(),
                &[
                    "config",
                    "url.https://git.example.invalid/.pushInsteadOf",
                    folder,
                ],
            ),
        };
        let shown = git(&f.work(), &["remote", "get-url", "--push", "origin"]);
        assert_eq!(shown, url, "{setting}");
        commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
        let r = f.run(&f.work(), &[], &[]);
        assert!(!r.passed(), "{setting}: {r:?}");
        assert!(r.text.contains("injected"), "{setting}: {}", r.text);
        assert_eq!(f.main(), before, "{setting}");
    }
}

#[test]
fn a_signal_stops_the_checks_and_releases_the_turn() {
    let f = Fixture::new();
    let before = f.main();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let (program, log) = fake_dc_lease(&f);
    let started = f.root().join("started");
    let ended = f.root().join("ended");
    let gate = format!(
        "touch '{}'; sleep 5; touch '{}'",
        started.display(),
        ended.display()
    );
    let mut command = f.land(&f.work(), &[], &[env("RYN_LAND_GATE", gate)]);
    command
        .env_remove("RYN_LAND_TURN_FILE")
        .env("RYN_LAND_DC_LEASE", &program)
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child = command.spawn().unwrap();
    wait_for(&started);
    let start = Instant::now();
    // SAFETY: kill(2) with the id of a child that was not waited for yet.
    unsafe { libc::kill(child.id() as i32, libc::SIGTERM) };
    let status = child.wait().unwrap();
    assert!(!status.success());
    assert!(
        start.elapsed() < Duration::from_secs(4),
        "{:?}",
        start.elapsed()
    );
    assert_eq!(
        turn_calls(&log),
        ["run readwyn-land", "release readwyn-land"]
    );
    assert_eq!(f.main(), before);
    std::thread::sleep(Duration::from_secs(6));
    assert!(!ended.exists(), "the gate ran on after the signal");
}

fn executable(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    ryn_test_rules::script::write(path, text);
}

fn touch_old(path: &Path) {
    let status = Command::new("touch")
        .args(["-t", "202001010000"])
        .arg(path)
        .status()
        .unwrap();
    assert!(status.success());
}

fn script(f: &Fixture, env: &[(&str, &str)]) -> Result {
    let fake = f.root().join("fake-bin");
    executable(
        &fake.join("cargo"),
        &format!(
            "#!/bin/sh\n\
             if [ \"$1\" = run ]; then echo \"checkout tool: $RYN_LAND_TOOL\"; exit 0; fi\n\
             [ -e '{fails}' ] && exit 101\n\
             while [ \"$1\" != --target-dir ]; do shift; done\n\
             mkdir -p \"$2/release\"\n\
             printf '#!/bin/sh\\necho \"main tool: $RYN_LAND_TOOL\"\\n' > \"$2/release/ryn-land\"\n\
             chmod +x \"$2/release/ryn-land\"\n",
            fails = f.root().join("build-fails").display()
        ),
    );
    let mut command = Command::new(f.work().join("tools/land"));
    isolated(&mut command)
        .arg("--help")
        .current_dir(f.work())
        .env(
            "PATH",
            format!("{}:{}", fake.display(), std::env::var("PATH").unwrap()),
        );
    for (key, value) in env {
        command.env(key, value);
    }
    let out = command.output().unwrap();
    Result {
        code: out.status.code(),
        text: format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    }
}

#[test]
fn the_script_runs_the_tool_of_main_and_the_owner_can_choose_the_checkout() {
    let Some(root) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    let f = Fixture::new();
    let source = root.join("tools/land");
    let text = std::fs::read_to_string(source).unwrap();
    executable(&f.work().join("tools/land"), &text);
    write(&f.work(), "tools/land-tool/Cargo.toml", "[package]\n");
    git(&f.work(), &["add", "-A"]);
    git(&f.work(), &["commit", "-q", "-m", "The tool"]);
    git(&f.work(), &["push", "-q", "origin", "HEAD:main"]);
    let main = git(&f.work(), &["rev-parse", "HEAD"]);
    let land = f.work().join(".git/land");
    std::fs::write(f.root().join("build-fails"), "").unwrap();
    let r = script(&f, &[]);
    assert!(!r.passed(), "{r:?}");
    assert!(r.text.contains("does not build"), "{}", r.text);
    let way_out = format!("{}=checkout tools/land", "RYN_LAND_TOOL");
    assert!(r.text.contains(&way_out), "{}", r.text);
    assert!(!land.join("tool.lock").exists());
    let r = script(&f, &[("RYN_LAND_TOOL", "checkout")]);
    assert!(r.passed(), "{r:?}");
    let checkout = format!("checkout tool: {} of the checkout", &main[..12]);
    assert!(r.text.contains(&checkout), "{}", r.text);
    std::fs::remove_file(f.root().join("build-fails")).unwrap();
    let bin = land.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let old = ["ryn-land-old1", "ryn-land-old2", "ryn-land-old3"];
    let recent: Vec<String> = (1..=6).map(|n| format!("ryn-land-recent{n}")).collect();
    for name in old.iter().copied().chain(recent.iter().map(String::as_str)) {
        std::fs::write(bin.join(name), "").unwrap();
    }
    for name in old {
        touch_old(&bin.join(name));
    }
    std::fs::create_dir_all(land.join("tool.lock")).unwrap();
    touch_old(&land.join("tool.lock"));
    let start = Instant::now();
    let r = script(&f, &[]);
    assert!(r.passed(), "{r:?}");
    assert!(
        start.elapsed() < Duration::from_secs(20),
        "{:?}",
        start.elapsed()
    );
    let tool = format!("main tool: {} of origin/main", &main[..12]);
    assert!(r.text.contains(&tool), "{}", r.text);
    for name in old {
        assert!(!bin.join(name).exists(), "{name}");
    }
    for name in &recent {
        assert!(bin.join(name).exists(), "{name}");
    }
    assert!(bin.join(format!("ryn-land-{main}")).exists());
    std::fs::remove_dir_all(land.join("tool")).unwrap();
    std::fs::remove_file(bin.join(format!("ryn-land-{main}"))).unwrap();
    let r = script(&f, &[]);
    assert!(r.passed(), "{r:?}");
    assert!(r.text.contains(&tool), "{}", r.text);
}

fn closed_pool(f: &Fixture) -> (PathBuf, PathBuf) {
    let log = f.root().join("dc-lease.log");
    let program = f.root().join("dc-lease");
    executable(
        &program,
        &format!(
            "#!/bin/sh\necho \"$*\" >> '{}'\n\
             [ \"$1\" = status ] && {{ echo \"  closed since 2026-12-19 08:00:00 UTC (1 min) by user@machine: a test\"; exit 0; }}\n\
             [ \"$1\" = run ] || {{ [ \"$1\" = claim ] && [ \"$2\" = readwyn-macos ]; }} || exit 0\n\
             echo \"$2 is closed by the owner: a test. Do not retry.\" >&2\nexit 69\n",
            log.display()
        ),
    );
    (program, log)
}

fn macos_calls(log: &Path) -> Vec<String> {
    std::fs::read_to_string(log)
        .unwrap_or_default()
        .lines()
        .filter(|l| l.contains("readwyn-macos"))
        .map(str::to_owned)
        .collect()
}

fn verbs(calls: &[String]) -> Vec<String> {
    calls
        .iter()
        .map(|c| c.split_whitespace().take(2).collect::<Vec<_>>().join(" "))
        .collect()
}

#[test]
fn a_landing_with_the_pool_closed_by_the_owner_says_so_at_once_and_claims_once() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let (program, log) = closed_pool(&f);
    let mut command = f.land(&f.work(), &[], &[]);
    command
        .env_remove("RYN_LAND_MACOS")
        .env("RYN_LAND_DC_LEASE", &program);
    let out = command.output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{out:?}");
    assert!(
        text.contains("macOS not checked: the owner closed the macOS VM"),
        "{text}"
    );
    assert_eq!(
        verbs(&macos_calls(&log)),
        [
            "status readwyn-macos",
            "claim readwyn-macos",
            "status readwyn-macos",
            "release readwyn-macos"
        ]
    );
    let message = git(&f.work(), &["log", "-1", "--format=%B", "origin/main"]);
    assert!(message.lines().any(|l| l == CLOSED), "{message}");
}

const CLOSED: &str = "Land-check: macos not-checked 0 s (the owner closed the macOS VM)";

#[test]
fn a_failed_journey_stops_the_wait_for_the_macos_vm() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let log = f.root().join("dc-lease.log");
    let program = f.root().join("dc-lease");
    executable(
        &program,
        &format!(
            "#!/bin/sh\necho \"$*\" >> '{}'\n\
             [ \"$1\" = status ] && {{ echo \"  closed since 2026-12-19 08:00:00 UTC (1 min) by user@machine: a test\"; exit 0; }}\n\
             if [ \"$1\" = claim ] && [ \"$2\" = readwyn-macos ]; then\n\
             \x20 trap 'kill $! 2>/dev/null; exit 143' TERM\n\
             \x20 sleep 30 & wait $!\n\
             \x20 exit 69\nfi\nexit 0\n",
            log.display()
        ),
    );
    let start = Instant::now();
    let mut command = f.land(
        &f.work(),
        &[],
        &[env("RYN_LAND_JOURNEY", "echo the journey failed; exit 1")],
    );
    command
        .env_remove("RYN_LAND_MACOS")
        .env("RYN_LAND_DC_LEASE", &program);
    let out = command.output().unwrap();
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!out.status.success(), "{text}");
    assert!(text.contains("a check failed"), "{text}");
    assert!(
        text.lines().any(|l| {
            l.trim_start().starts_with("macos failed after") && l.contains(" s (stopped)")
        }),
        "{text}"
    );
    assert!(
        start.elapsed() < Duration::from_secs(20),
        "the landing waited for the macOS VM after the failed journey: {:?}\n{text}",
        start.elapsed()
    );
}

#[test]
fn the_attempts_of_one_landing_claim_the_closed_pool_once() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let count = f.root().join("count");
    let gate = format!(
        "echo n >> '{count}'; cd '{other}' && git pull -q --no-rebase origin main && \
         echo $(wc -l < '{count}') > other.txt && git add other.txt && \
         git commit -q -m Other && git push -q origin HEAD:main",
        count = count.display(),
        other = f.other().display(),
    );
    let (program, log) = closed_pool(&f);
    let mut command = f.land(&f.work(), &[], &[env("RYN_LAND_GATE", gate)]);
    command
        .env_remove("RYN_LAND_MACOS")
        .env("RYN_LAND_DC_LEASE", &program);
    let out = command.output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("main moved"), "{text}");
    assert_eq!(std::fs::read_to_string(&count).unwrap().lines().count(), 3);
    assert_eq!(
        text.matches("macOS not checked: the owner closed the macOS VM")
            .count(),
        3,
        "{text}"
    );
    assert_eq!(
        verbs(&macos_calls(&log)),
        [
            "status readwyn-macos",
            "claim readwyn-macos",
            "status readwyn-macos",
            "release readwyn-macos"
        ]
    );
}

#[test]
fn check_counts_a_landing_with_the_pool_closed_as_one_without_a_macos_check() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let record = RECORD.replace(
        "Land-check: macos not-checked 5 s (the macOS VM did not answer)",
        CLOSED,
    );
    let landed = hand_landing(&f, &record);
    let r = f.run(&f.work(), &["check"], &[]);
    assert!(r.passed(), "{r:?}");
    let line = r
        .text
        .lines()
        .find(|l| l.starts_with("macOS not checked:"))
        .unwrap_or_else(|| panic!("{}", r.text));
    assert!(line.contains(&landed[..10]), "{line}");
    assert!(line.contains("(the owner closed the macOS VM)"), "{line}");
}

#[test]
fn check_macos_with_the_pool_closed_by_the_owner_ends_with_3_at_once() {
    let f = Fixture::new();
    let (program, log) = closed_pool(&f);
    let start = Instant::now();
    let mut command = f.land(&f.work(), &["check", "--macos"], &[]);
    command
        .env_remove("RYN_LAND_MACOS")
        .env("RYN_LAND_DC_LEASE", &program);
    let out = command.output().unwrap();
    assert!(
        start.elapsed() < Duration::from_secs(5),
        "{:?}",
        start.elapsed()
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(3), "{out:?}");
    assert!(text.contains("the owner closed the macOS VM"), "{text}");
    assert_eq!(
        verbs(&macos_calls(&log)),
        [
            "status readwyn-macos",
            "claim readwyn-macos",
            "status readwyn-macos",
            "release readwyn-macos"
        ]
    );
}

fn fake_mac(f: &Fixture, free: u64, probe: &str, status: i32) -> (PathBuf, PathBuf, String) {
    let (program, log) = fake_dc_lease(f);
    let bin = f.root().join("mac-bin");
    executable(
        &bin.join("orchard"),
        &format!(
            "#!/bin/sh\n\
             case \"$4\" in\n\
             *limit=*) echo 'ryn-disk: free {kib}'; echo 'ryn-disk: largest 15728640 /System/Library/AssetsV2/x'; echo 'ryn-disk: end';;\n\
             *'ryn-land: the VM answers'*) {probe}\n  echo 'ryn-disk: free {kib}'; echo 'ryn-disk: now 1'; echo 'ryn-disk: end'; echo 'ryn-land: the VM answers';;\n\
             *clippy*) cat > /dev/null; echo 'ryn-land: the build starts'\n  \
             echo 'ryn-land: the build ended with status {status}'; [ {status} = 0 ] || exit 1;;\n\
             esac\n",
            kib = free * 1024 * 1024
        ),
    );
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap());
    (program, log, path)
}

fn with_mac(f: &Fixture, args: &[&str], mac: &(PathBuf, PathBuf, String)) -> (Result, Vec<String>) {
    let (program, log, path) = mac;
    let _ = std::fs::remove_file(log);
    let mut command = f.land(&f.work(), args, &[]);
    command
        .env_remove("RYN_LAND_MACOS")
        .env("RYN_LAND_DC_LEASE", program)
        .env("PATH", path);
    let out = command.output().unwrap();
    let result = Result {
        code: out.status.code(),
        text: format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ),
    };
    (result, macos_calls(log))
}

#[test]
fn a_landing_whose_macos_clippy_fails_is_refused() {
    let f = Fixture::new();
    let before = f.main();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let (r, calls) = with_mac(&f, &[], &fake_mac(&f, 40, "", 1));
    assert!(!r.passed(), "{r:?}");
    assert_eq!(f.main(), before);
    assert_eq!(
        calls
            .iter()
            .filter(|c| c.starts_with("run readwyn-macos"))
            .count(),
        2,
        "{calls:?}"
    );
    assert!(
        calls
            .last()
            .is_some_and(|c| c.starts_with("release readwyn-macos")),
        "{calls:?}"
    );
    let (r, _) = with_mac(&f, &[], &fake_mac(&f, 40, "", 0));
    assert!(r.passed(), "{r:?}");
    let message = git(&f.work(), &["log", "-1", "--format=%B", "origin/main"]);
    assert!(message.contains("Land-check: macos pass"), "{message}");
}

#[test]
fn a_vm_with_too_little_free_space_after_the_cleanup_builds_nothing_and_gives_not_checked() {
    let f = Fixture::new();
    let (r, calls) = with_mac(&f, &["check", "--macos"], &fake_mac(&f, 12, "", 0));
    assert_eq!(r.code, Some(3), "{r:?}");
    assert!(
        r.text.contains(
            "the macOS VM has 12 GiB free after the cleanup; a build needs 30 GiB: no build \
             ran; the cleanup removed nothing; the largest folders: 15 GiB \
             /System/Library/AssetsV2/x"
        ),
        "{}",
        r.text
    );
    assert_eq!(
        calls
            .iter()
            .filter(|c| c.starts_with("run readwyn-macos"))
            .count(),
        2,
        "{calls:?}"
    );
    assert!(
        calls
            .last()
            .is_some_and(|c| c.starts_with("release readwyn-macos")),
        "{calls:?}"
    );
}

#[test]
fn a_pool_that_the_owner_closes_after_the_probe_stops_the_check_with_the_note_of_the_owner() {
    let f = Fixture::new();
    let (program, log, path) = fake_mac(&f, 40, "", 0);
    executable(
        &program,
        &format!(
            "#!/bin/sh\necho \"$*\" >> '{log}'\n\
             [ \"$1\" = status ] && {{ echo \"  closed since 2026-12-19 08:00:00 UTC (1 min) by user@machine: a test\"; exit 0; }}\n\
             [ \"$1\" = run ] || exit 0\n\
             if [ \"$(grep -c '^run ' '{log}')\" -gt 1 ]; then\n\
             \x20 echo 'readwyn-macos is closed by the owner: a test. Do not retry.' >&2; exit 69\nfi\n\
             while [ \"$1\" != -- ]; do shift; done\nshift\nexec \"$@\"\n",
            log = log.display()
        ),
    );
    let start = Instant::now();
    let (r, calls) = with_mac(&f, &["check", "--macos"], &(program, log, path));
    assert!(
        start.elapsed() < Duration::from_secs(5),
        "{:?}",
        start.elapsed()
    );
    assert_eq!(r.code, Some(3), "{r:?}");
    assert!(
        r.text
            .contains("macOS not checked: the owner closed the macOS VM"),
        "{}",
        r.text
    );
    assert_eq!(
        verbs(&calls),
        [
            "status readwyn-macos",
            "claim readwyn-macos",
            "run readwyn-macos",
            "run readwyn-macos",
            "status readwyn-macos",
            "release readwyn-macos"
        ]
    );
}

#[test]
fn the_build_of_the_macos_check_has_one_home() {
    let script = ryn_land::macos::build_script("0123abcd");
    assert!(
        script.contains("CARGO_TARGET_DIR=$HOME/readwyn-check/target"),
        "{script}"
    );
}

#[test]
fn macos_space_with_the_pool_closed_by_the_owner_exits_with_69_and_claims_once() {
    let f = Fixture::new();
    let (program, log) = closed_pool(&f);
    let mut command = f.land(&f.work(), &["macos-space"], &[]);
    command.env("RYN_LAND_DC_LEASE", &program);
    let out = command.output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(69), "{text}");
    assert_eq!(text, "the owner closed the macOS VM\n");
    assert_eq!(
        verbs(&macos_calls(&log)),
        [
            "claim readwyn-macos",
            "status readwyn-macos",
            "release readwyn-macos"
        ]
    );
}

#[test]
fn a_cleanup_that_the_guard_of_the_vm_refuses_gives_not_checked_with_the_reason() {
    let f = Fixture::new();
    let refuse =
        "echo 'ryn-disk: refused the machine is not a VM'; echo 'ryn-land: the VM answers'; exit 0";
    let (r, calls) = with_mac(&f, &["check", "--macos"], &fake_mac(&f, 40, refuse, 0));
    assert_eq!(r.code, Some(3), "{r:?}");
    assert!(
        r.text.contains(
            "macOS not checked: the cleanup of the macOS VM refused to run: the machine is \
             not a VM: no build ran"
        ),
        "{}",
        r.text
    );
    assert_eq!(
        verbs(&calls),
        [
            "status readwyn-macos",
            "claim readwyn-macos",
            "run readwyn-macos",
            "release readwyn-macos"
        ]
    );
}

#[test]
fn macos_space_with_a_stand_in_orchard_that_runs_the_script_here_refuses_before_a_path() {
    let Some(root) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    let f = Fixture::new();
    let (program, log) = fake_dc_lease(&f);
    let bin = f.root().join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let ran = f.root().join("ran");
    ryn_test_rules::script::write(
        &bin.join("orchard"),
        &format!(
            "#!/bin/sh\necho \"$1 $2\" >> '{ran}'\nexec sh -c \"$4\"\n",
            ran = ran.display()
        ),
    );
    let mut command = f.land(&f.work(), &["macos-space"], &[]);
    command
        .env("RYN_LAND_DC_LEASE", &program)
        .env("CARGO_MANIFEST_DIR", root.join("tools/land-tool"))
        .env(
            "PATH",
            format!(
                "{}:{}",
                bin.display(),
                std::env::var("PATH").unwrap_or_default()
            ),
        );
    let out = command.output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(
        text.contains(
            "refused to run: a cargo process runs the script: a test with a stand-in orchard"
        ),
        "{text}"
    );
    assert_eq!(std::fs::read_to_string(&ran).unwrap(), "ssh vm\n");
    let calls = std::fs::read_to_string(&log).unwrap();
    assert!(calls.contains("claim readwyn-macos"), "{calls}");
    assert!(calls.contains("release readwyn-macos"), "{calls}");
}

fn journey_stand_in(f: &Fixture, runs: &[&str]) -> String {
    let path = f.root().join("journey.sh");
    let count = f.root().join("journey-runs");
    let mut cases = String::new();
    for (index, run) in runs.iter().enumerate() {
        let body = match *run {
            "pass" => "echo 'gate-1: PASS gate in 40.0 s'; exit 0",
            "fail" => {
                "echo 'gate-1: FAIL gate at step \"see the same page\" in 41.0 s: the page is 1, \
                 not 4'; echo \"  record: $PWD/target/journeys/9-1/linux/gate-1\"; exit 1"
            }
            "build-fail" => {
                "echo 'build: FAIL gate at step \"the release build and the package\": \
                 tools/readwyn-linux box cargo build: exit status: 101'; exit 1"
            }
            "other-not-run" => "echo 'NOT RUN: incus file push: exit status: 1'; exit 2",
            "no-slot" => {
                "echo 'ryn-journeys: no free slot of readwyn-linux-desktop within 600 s \
                 (dc-lease status readwyn-linux-desktop)' >&2; exit 2"
            }
            _ => "echo 'readwyn-linux-desktop is closed by the owner: a test.' >&2; exit 69",
        };
        cases.push_str(&format!("  {}) {body};;\n", index + 1));
    }
    ryn_test_rules::script::write(
        &path,
        &format!(
            "#!/bin/sh\necho run >> '{count}'\nn=$(wc -l < '{count}' | tr -d ' ')\n\
             case \"$n\" in\n{cases}esac\nexit 1\n",
            count = count.display()
        ),
    );
    path.display().to_string()
}

fn journey_runs(f: &Fixture) -> usize {
    std::fs::read_to_string(f.root().join("journey-runs"))
        .unwrap_or_default()
        .lines()
        .count()
}

fn open_pool(f: &Fixture) -> PathBuf {
    let program = f.root().join("dc-lease-open");
    ryn_test_rules::script::write(
        &program,
        "#!/bin/sh\n[ \"$1\" = status ] && { echo \"$2:\"; echo '  slot-1  free'; exit 0; }\nexit 1\n",
    );
    program
}

fn landed_message(f: &Fixture) -> String {
    git(
        &f.root().join("remote.git"),
        &["log", "-1", "--format=%B", "main"],
    )
}

#[test]
fn a_journey_that_passes_is_in_the_record() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let journey = journey_stand_in(&f, &["pass"]);
    let r = f.run(&f.work(), &[], &[env("RYN_LAND_JOURNEY", journey)]);
    assert!(r.passed(), "{r:?}");
    assert_eq!(journey_runs(&f), 1);
    let message = landed_message(&f);
    let line = message
        .lines()
        .find(|l| l.starts_with("Land-check: journey pass"))
        .unwrap_or_else(|| panic!("{message}"));
    let at = |name: &str| message.find(name).unwrap_or_else(|| panic!("{message}"));
    assert!(at("Land-check: gate") < at(line), "{message}");
    assert!(at(line) < at("Land-check: macos"), "{message}");
}

#[test]
fn a_journey_that_fails_twice_stops_the_landing_with_the_step_and_the_record() {
    let f = Fixture::new();
    let before = f.main();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let head = git(&f.work(), &["rev-parse", "HEAD"]);
    let journey = journey_stand_in(&f, &["fail", "fail"]);
    let r = f.run(&f.work(), &[], &[env("RYN_LAND_JOURNEY", journey)]);
    assert!(!r.passed(), "{r:?}");
    assert_eq!(journey_runs(&f), 2, "{}", r.text);
    assert_eq!(f.main(), before, "nothing is pushed");
    assert_eq!(git(&f.work(), &["rev-parse", "HEAD"]), head);
    assert!(r.text.contains("a check failed"), "{}", r.text);
    let failed = r
        .text
        .lines()
        .find(|l| l.contains("journey failed after"))
        .unwrap_or_else(|| panic!("{}", r.text));
    assert!(failed.contains("at step \"see the same page\""), "{failed}");
    assert!(
        failed.contains("record target/journeys/9-1/linux/gate-1 of the tree of the landings"),
        "{failed}"
    );
}

#[test]
fn a_journey_that_fails_once_and_passes_at_the_second_run_lands_with_the_note() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let journey = journey_stand_in(&f, &["fail", "pass"]);
    let r = f.run(&f.work(), &[], &[env("RYN_LAND_JOURNEY", journey)]);
    assert!(r.passed(), "{r:?}");
    assert_eq!(journey_runs(&f), 2);
    let message = landed_message(&f);
    let line = message
        .lines()
        .find(|l| l.starts_with("Land-check: journey pass"))
        .unwrap_or_else(|| panic!("{message}"));
    assert!(line.contains("passed at the second run"), "{line}");
    assert!(
        line.contains("the first run: gate-1: FAIL gate at step"),
        "{line}"
    );
}

#[test]
fn a_journey_without_a_free_slot_is_not_checked_and_the_branch_lands() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let journey = journey_stand_in(&f, &["no-slot"]);
    let mut command = f.land(&f.work(), &[], &[env("RYN_LAND_JOURNEY", journey)]);
    command.env("RYN_LAND_DC_LEASE", open_pool(&f));
    let out = command.output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(journey_runs(&f), 1);
    assert!(text.contains("journey not checked: "), "{text}");
    let message = landed_message(&f);
    let line = message
        .lines()
        .find(|l| l.starts_with("Land-check: journey not-checked"))
        .unwrap_or_else(|| panic!("{message}"));
    assert!(
        line.contains("no free slot of readwyn-linux-desktop within 600 s"),
        "{line}"
    );
}

#[test]
fn a_journey_whose_pool_the_owner_closed_is_not_checked_with_the_reason_of_the_owner() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let journey = journey_stand_in(&f, &["closed"]);
    let (program, log) = closed_pool(&f);
    let mut command = f.land(&f.work(), &[], &[env("RYN_LAND_JOURNEY", journey)]);
    command.env("RYN_LAND_DC_LEASE", &program);
    let out = command.output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert_eq!(journey_runs(&f), 1);
    let message = landed_message(&f);
    let line = message
        .lines()
        .find(|l| l.starts_with("Land-check: journey not-checked"))
        .unwrap_or_else(|| panic!("{message}"));
    assert!(
        line.contains("the owner closed the pool readwyn-linux-desktop: a test)"),
        "{line}"
    );
    assert!(!line.contains("user@machine"), "{line}");
    let calls = std::fs::read_to_string(&log).unwrap();
    let desktop: Vec<&str> = calls
        .lines()
        .filter(|l| l.contains("readwyn-linux-desktop"))
        .collect();
    assert_eq!(desktop.len(), 2, "{desktop:?}");
    assert_eq!(desktop[0], "status readwyn-linux-desktop");
    assert!(
        desktop[1].starts_with("release readwyn-linux-desktop --repo "),
        "{desktop:?}"
    );
}

#[test]
fn a_journey_whose_release_build_fails_stops_the_landing() {
    let f = Fixture::new();
    let before = f.main();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let journey = journey_stand_in(&f, &["build-fail", "build-fail"]);
    let r = f.run(&f.work(), &[], &[env("RYN_LAND_JOURNEY", journey)]);
    assert!(!r.passed(), "{r:?}");
    assert_eq!(journey_runs(&f), 2, "{}", r.text);
    assert_eq!(f.main(), before, "nothing is pushed");
    let failed = r
        .text
        .lines()
        .find(|l| l.contains("journey failed after"))
        .unwrap_or_else(|| panic!("{}", r.text));
    assert!(
        failed.contains("at step \"the release build and the package\""),
        "{failed}"
    );
    assert!(!r.text.contains("journey not checked"), "{}", r.text);
}

#[test]
fn a_journey_that_did_not_run_for_another_reason_stops_the_landing() {
    let f = Fixture::new();
    let before = f.main();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let journey = journey_stand_in(&f, &["other-not-run", "other-not-run"]);
    let mut command = f.land(&f.work(), &[], &[env("RYN_LAND_JOURNEY", journey)]);
    command.env("RYN_LAND_DC_LEASE", open_pool(&f));
    let out = command.output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(!out.status.success(), "{out:?}");
    assert_eq!(journey_runs(&f), 2, "{text}");
    assert_eq!(f.main(), before, "nothing is pushed");
    assert!(
        text.contains("the runner says NOT RUN for a reason that is no reason of the machine"),
        "{text}"
    );
    assert!(!text.contains("journey not checked"), "{text}");
}

#[test]
fn a_passing_injected_journey_alone_is_injected_and_never_reaches_the_network() {
    let f = Fixture::new();
    let before = f.main();
    let url = "https://git.example.invalid/remote.git";
    let local = f.root().join("remote.git");
    git(&f.work(), &["remote", "set-url", "origin", url]);
    git(
        &f.work(),
        &["config", &format!("url.{}.insteadOf", local.display()), url],
    );
    let bin = f.root().join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    ryn_test_rules::script::write(&bin.join("cargo"), "#!/bin/sh\nexit 0\n");
    std::fs::create_dir_all(f.work().join("tools")).unwrap();
    ryn_test_rules::script::write(&f.work().join("tools/readwyn-linux"), "#!/bin/sh\nexit 0\n");
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let (program, _) = closed_pool(&f);
    let mut command = f.land(&f.work(), &[], &[]);
    command
        .env_remove("RYN_LAND_QUICK")
        .env_remove("RYN_LAND_GATE")
        .env_remove("RYN_LAND_MACOS")
        .env("RYN_LAND_JOURNEY", "echo 'gate-1: PASS gate in 1.0 s'")
        .env("RYN_LAND_DC_LEASE", &program)
        .env(
            "PATH",
            format!(
                "{}:{}",
                bin.display(),
                std::env::var("PATH").unwrap_or_default()
            ),
        );
    let out = command.output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(!out.status.success(), "{out:?}");
    assert!(!text.contains("a check failed"), "{text}");
    assert!(text.contains("journey pass"), "{text}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        format!("{text}{stderr}").contains("injected: RYN_LAND_QUICK"),
        "{text}{stderr}"
    );
    assert_eq!(f.main(), before, "nothing is pushed");
}

fn record_with(journey: Option<&str>) -> String {
    let mut record = "Landed-by: tools/land\nLand-check: fmt pass 3 s\n\
                      Land-check: repo-rules pass 9 s\nLand-check: sync pass 4 s\n\
                      Land-check: clippy pass 8 s\nLand-check: build pass 5 s\n\
                      Land-check: nextest pass 240 s\n"
        .to_owned();
    if let Some(line) = journey {
        record.push_str(&format!("Land-check: {line}\n"));
    }
    record.push_str("Land-check: macos pass 300 s\n");
    record
}

#[test]
fn check_lists_the_landings_without_a_journey_and_refuses_a_record_without_it_after_one_with_it() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let before = hand_landing(&f, &record_with(None));
    commit(&f.work(), "src/lib.txt", "three\n", "Count to three");
    let unchecked = hand_landing(
        &f,
        &record_with(Some(
            "journey not-checked 600 s (no free slot of readwyn-linux-desktop within 600 s)",
        )),
    );
    let r = f.run(&f.work(), &["check"], &[]);
    assert!(r.passed(), "{r:?}");
    assert!(
        r.text
            .contains(&format!("{} landed  Land feature", &before[..10])),
        "{}",
        r.text
    );
    assert!(
        r.text.contains(&format!(
            "{} landed (journey not checked)",
            &unchecked[..10]
        )),
        "{}",
        r.text
    );
    let line = r
        .text
        .lines()
        .find(|l| l.starts_with("journey not checked:"))
        .unwrap_or_else(|| panic!("{}", r.text));
    assert!(line.contains(&unchecked[..10]), "{line}");
    assert!(
        line.contains("(no free slot of readwyn-linux-desktop"),
        "{line}"
    );
    commit(&f.work(), "src/lib.txt", "four\n", "Count to four");
    let without = hand_landing(&f, &record_with(None));
    let r = f.run(&f.work(), &["check"], &[]);
    assert!(!r.passed(), "{r:?}");
    assert!(
        r.text.contains(&format!(
            "{} wrong record: the record has no journey step, and an older landing has one",
            &without[..10]
        )),
        "{}",
        r.text
    );
}

#[test]
fn a_landing_makes_its_tree_again_after_a_person_deleted_the_folder() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let r = f.run(&f.work(), &[], &[]);
    assert!(r.passed(), "{r:?}");
    std::fs::remove_dir_all(f.work().join(".git/land/landing")).unwrap();
    commit(&f.work(), "src/lib.txt", "three\n", "Count to three");
    let r = f.run(&f.work(), &[], &[]);
    assert!(r.passed(), "{r:?}");
    let remote = f.root().join("remote.git");
    assert_eq!(git(&remote, &["show", "main:src/lib.txt"]), "three");
}

fn signalled_at(f: &Fixture, mut command: Command, line: &str, signal: i32) -> Result {
    let output = f.root().join("signalled.log");
    let file = std::fs::File::create(&output).unwrap();
    let mut child = command
        .stdout(file.try_clone().unwrap())
        .stderr(file)
        .spawn()
        .unwrap();
    let text = || std::fs::read_to_string(&output).unwrap();
    let start = Instant::now();
    while !text().contains(line) {
        if start.elapsed() > Duration::from_secs(30) {
            stop(&mut child);
            panic!("no {line:?} in {}", text());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    // SAFETY: kill(2) with the id of a child that was not waited for yet.
    unsafe { libc::kill(child.id() as i32, signal) };
    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return Result {
                code: status.code(),
                text: text(),
            };
        }
        if start.elapsed() > Duration::from_secs(15) {
            stop(&mut child);
            panic!("signal {signal} did not end the command: {}", text());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn a_signal_in_the_queue_of_the_turn_ends_the_landing_and_its_place_in_the_queue() {
    for signal in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
        let f = Fixture::new();
        commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
        let before = f.main();
        let log = f.root().join("dc-lease.log");
        let queued = f.root().join("queued");
        let program = f.root().join("dc-lease");
        executable(
            &program,
            &format!(
                "#!/bin/sh\necho \"$*\" >> '{}'\n[ \"$1\" = run ] || exit 0\n\
                 echo $$ > '{}'\necho in the queue\nexec sleep 60\n",
                log.display(),
                queued.display()
            ),
        );
        let mut command = f.land(&f.work(), &[], &[]);
        command
            .env_remove("RYN_LAND_TURN_FILE")
            .env("RYN_LAND_DC_LEASE", &program);
        let r = signalled_at(&f, command, "in the queue", signal);
        assert_eq!(r.code, Some(1), "{r:?}");
        assert!(r.text.contains("stopped by a signal"), "{r:?}");
        let waiter: i32 = std::fs::read_to_string(&queued)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        // SAFETY: signal 0 only asks if the process is there.
        assert_eq!(unsafe { libc::kill(waiter, 0) }, -1, "the waiter runs on");
        assert_eq!(
            turn_calls(&log),
            ["run readwyn-land", "release readwyn-land"]
        );
        assert_eq!(f.main(), before);
    }
}

#[test]
fn a_signal_ends_the_wait_for_a_lock_of_another_landing() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let before = f.main();
    let land = f.work().join(".git/land");
    std::fs::create_dir_all(&land).unwrap();
    for (lock, line) in [
        (f.root().join("turn.lock"), "waiting for the turn ("),
        (land.join("landing.lock"), "waiting for the tree"),
    ] {
        let held = std::fs::File::create(&lock).unwrap();
        held.try_lock().unwrap();
        for args in [&[][..], &["check", "--macos"]] {
            let command = f.land(&f.work(), args, &[]);
            let r = signalled_at(&f, command, line, libc::SIGTERM);
            assert_eq!(r.code, Some(1), "{args:?}: {r:?}");
            assert!(r.text.contains("stopped by a signal"), "{args:?}: {r:?}");
        }
    }
    assert_eq!(f.main(), before);
}

fn at_commit_tree(f: &Fixture, action: &str) -> String {
    let path = std::env::var("PATH").unwrap();
    let folder = f.root().join("git-first");
    executable(
        &folder.join("git"),
        &format!(
            "#!/bin/sh\nPATH='{path}'\nif [ \"$1\" = commit-tree ]; then\n{action}\nfi\n\
             exec git \"$@\"\n"
        ),
    );
    format!("{}:{path}", folder.display())
}

#[test]
fn a_signal_after_the_checks_stops_the_landing_before_its_push() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let before = f.main();
    let path = at_commit_tree(&f, "kill -TERM $PPID");
    let r = f.run(&f.work(), &[], &[env("PATH", path)]);
    assert_eq!(r.code, Some(1), "{r:?}");
    assert!(r.text.contains("stopped by a signal"), "{r:?}");
    assert_eq!(f.main(), before);
}

fn turn_that_ends(f: &Fixture, code: i32, status: &str) -> (PathBuf, PathBuf) {
    let end = f.root().join("end");
    let program = f.root().join("dc-lease");
    executable(
        &program,
        &format!(
            "#!/bin/sh\n[ \"$1\" = status ] && {{ echo '{status}'; exit 0; }}\n\
             [ \"$1\" = run ] || exit 0\n\
             echo 'ryn-land: turn'\n\
             while [ ! -e '{end}' ]; do sleep 0.1; done\n\
             touch '{end}ed'\nexit {code}\n",
            end = end.display()
        ),
    );
    (program, end)
}

const CLOSED_TURN: &str = "  closed since 2026-12-19 08:00:00 UTC (1 min) by user@machine: a test";

#[test]
fn a_turn_that_ends_during_the_checks_stops_them_and_the_landing() {
    for (code, status, why) in [
        (
            69,
            CLOSED_TURN,
            "the owner closed the pool readwyn-land: no landing now; do not retry",
        ),
        (1, "", "the lease of the turn ended"),
    ] {
        let f = Fixture::new();
        commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
        let before = f.main();
        let (program, end) = turn_that_ends(&f, code, status);
        let check = format!("touch '{}'; sleep 30", end.display());
        for (args, variable) in [
            (&[][..], "RYN_LAND_GATE"),
            (&["check", "--macos"], "RYN_LAND_MACOS"),
        ] {
            let _ = std::fs::remove_file(&end);
            let mut command = f.land(&f.work(), args, &[env(variable, check.clone())]);
            command
                .env_remove("RYN_LAND_TURN_FILE")
                .env("RYN_LAND_DC_LEASE", &program);
            let start = Instant::now();
            let out = command.output().unwrap();
            let text = format!(
                "{}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
            assert_eq!(out.status.code(), Some(1), "{text}");
            assert!(text.contains(why), "{text}");
            assert!(
                start.elapsed() < Duration::from_secs(25),
                "the check ran on: {text}"
            );
        }
        assert_eq!(f.main(), before);
    }
}

#[test]
fn a_turn_that_ends_after_the_checks_stops_the_landing_before_its_push() {
    let f = Fixture::new();
    commit(&f.work(), "src/lib.txt", "two\n", "Count to two");
    let before = f.main();
    let (program, end) = turn_that_ends(&f, 69, CLOSED_TURN);
    let path = at_commit_tree(
        &f,
        &format!(
            "touch '{end}'; until [ -e '{end}ed' ]; do sleep 0.1; done; sleep 1",
            end = end.display()
        ),
    );
    let mut command = f.land(&f.work(), &[], &[env("PATH", path)]);
    command
        .env_remove("RYN_LAND_TURN_FILE")
        .env("RYN_LAND_DC_LEASE", &program);
    let out = command.output().unwrap();
    let text = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(
        text.contains("the owner closed the pool readwyn-land"),
        "{text}"
    );
    assert_eq!(f.main(), before);
}
