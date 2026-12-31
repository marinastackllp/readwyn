//! `tools/repair detect` that ends in the middle of its macOS parts, with stand-ins for `cargo`,
//! `dc-lease`, and `df`.

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use ryn_repair::finding::{Kind, Observation, State};
use ryn_repair::store::{Changes, Pass, Run, Store};

#[path = "cut_run/landed.rs"]
mod landed;

const TREE: &str = "daily-check";

/// The journeys `gate` and `listen` ended, and `navigate` runs. A stop gives `navigate` a line that
/// looks like a fault.
const IN_A_JOURNEY: &str = "\
echo 'gate-1: PASS gate in 1.0 s'
echo 'readwyn-macos for 1:gate: 2 s with the wait for the turn, then the lease released'
echo 'listen-1: FAIL listen at step \"speak\" in 1.0 s'
echo '  record: /no/record'
echo 'readwyn-macos for 1:listen: 2 s with the wait for the turn, then the lease released'
trap 'echo \"navigate-1: FAIL navigate at step \\\"stop\\\"\"; echo end; exit 1' TERM
wait_for_the_end";

const EACH_JOURNEY: &str = "\
echo 'gate-1: PASS gate in 1.0 s'
echo 'listen-1: FAIL listen at step \"speak\" in 1.0 s'
echo 'navigate-1: PASS navigate in 1.0 s'
exit 1";

/// The store has a broken record while `gate` and `listen` end. A refused save writes the finding of
/// `listen` first.
const WITH_A_BROKEN_STORE: &str = r#"echo '{' > "$RYN_REPAIR_DIR/open/broken.json"
echo 'gate-1: PASS gate in 1.0 s'
echo 'listen-1: FAIL listen at step "speak" in 1.0 s'
echo 'end'
wait_for_text "$RYN_REPAIR_DIR/open/journeys-listen-macos.json" '"found": 1'
rm "$RYN_REPAIR_DIR/open/broken.json"
echo 'navigate-1: PASS navigate in 1.0 s'
exit 1"#;

/// `closed/` cannot be written while `listen` and `navigate` end.
const WITH_A_LOCKED_FOLDER: &str = r#"chmod 555 "$RYN_REPAIR_DIR/closed"
echo 'listen-1: FAIL listen at step "speak" in 1.0 s'
echo 'end'
wait_for_text "$RYN_REPAIR_DIR/open/journeys-listen-macos.json" '"found": 2'
echo 'navigate-1: FAIL navigate at step "turn" in 1.0 s'
echo 'end'
wait_for_text "$RYN_REPAIR_DIR/open/journeys-navigate-macos.json" '"found": 2'
chmod 755 "$RYN_REPAIR_DIR/closed"
echo 'gate-1: PASS gate in 1.0 s'
exit 1"#;

struct Bench {
    dir: tempfile::TempDir,
    repo: PathBuf,
    store: Store,
}

fn git(dir: &Path, args: &[&str]) {
    let done = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .current_dir(dir)
        .output()
        .expect("git");
    assert!(done.status.success(), "{args:?}: {done:?}");
}

impl Bench {
    /// `journeys` is the shell text of `cargo run -p ryn-journeys -- run macos`. A claim of the VM
    /// waits until the end of the test.
    fn new(journeys: &str) -> Bench {
        let dir = tempfile::tempdir().expect("temp");
        let repo = dir.path().join("clone");
        let folder = repo.join("tools/journeys/journeys");
        std::fs::create_dir_all(&folder).expect("folder");
        for id in ["gate", "listen", "navigate"] {
            std::fs::write(folder.join(format!("{id}.json")), "{}").expect("journey");
        }
        git(&repo, &["init", "-q", "-b", "main"]);
        git(&repo, &["add", "."]);
        git(&repo, &["commit", "-q", "-m", "one"]);
        git(&repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);

        let bin = dir.path().join("bin");
        std::fs::create_dir_all(&bin).expect("bin");
        let hold = dir.path().join("hold");
        std::fs::write(&hold, "").expect("hold");
        let wait = format!(
            "wait_for_the_end() {{ while [ -e '{}' ]; do sleep 0.1; done; }}\n\
             wait_for_text() {{ until grep -q -- \"$2\" \"$1\" 2>/dev/null; do sleep 0.02; done; }}",
            hold.display()
        );
        let stand_in = |name: &str, text: &str| {
            ryn_test_rules::script::write(&bin.join(name), &format!("#!/bin/sh\n{wait}\n{text}\n"));
        };
        stand_in(
            "cargo",
            &format!(
                "case \"$*\" in *' list')\n\
                 for id in gate listen navigate; do printf '%s: About.\\n  1. start\\n' $id; done\nexit 0;;\nesac\n\
                 {journeys}"
            ),
        );
        stand_in(
            "dc-lease",
            "case \"$1\" in status) echo 'readwyn-macos:'; exit 0;; claim) wait_for_the_end;; esac",
        );
        stand_in("gh", "case \"$1\" in api) echo sam;; *) echo '[]';; esac");
        stand_in(
            "df",
            "echo 'Filesystem 1024-blocks Used Available Capacity Mounted on'\n\
             echo 'disk 999999999 1 900000000 1% /'",
        );

        let store = Store::open(&dir.path().join("state")).expect("store");
        let fault = |detector, name| Observation::new(detector, Kind::Fault, "macos", name, "x");
        let before = Run {
            main: "c0".into(),
            now: "t0".into(),
            found: vec![
                fault("journeys", "gate"),
                fault("journeys", "navigate"),
                fault("macos-clippy", "clippy"),
                fault("macos-tests", "ryn_core a::b"),
            ],
            passed: vec![],
        };
        store.record(&before, &|_, _| false).expect("record");
        Bench { dir, repo, store }
    }

    fn repair(&self, args: &[&str]) -> Command {
        let bin = self.dir.path().join("bin");
        let path = std::env::var("PATH").expect("PATH");
        let mut command = Command::new(env!("CARGO_BIN_EXE_ryn-repair"));
        command
            .args(args)
            .current_dir(&self.repo)
            .env("PATH", format!("{}:{path}", bin.display()))
            .env("RYN_REPAIR_DIR", &self.store.dir)
            .env(ryn_land::DC_LEASE_VARIABLE, bin.join("dc-lease"))
            .env(ryn_repair::issues::GH_VARIABLE, bin.join("gh"));
        command
    }

    fn with_gate(readwyn_linux: &str) -> Bench {
        let bench = Bench::new("exit 0");
        let script = bench.repo.join("tools/readwyn-linux");
        ryn_test_rules::script::write(&script, &format!("#!/bin/sh\n{readwyn_linux}\n"));
        git(&bench.repo, &["add", "."]);
        git(&bench.repo, &["commit", "-q", "-m", "two"]);
        git(
            &bench.repo,
            &["update-ref", "refs/remotes/origin/main", "HEAD"],
        );
        bench
    }

    fn detect_until(&self, ready: impl Fn(&Bench) -> bool) -> Child {
        self.detect_only_until("macos", ready)
    }

    fn detect_only_until(&self, only: &str, ready: impl Fn(&Bench) -> bool) -> Child {
        let child = self
            .repair(&["detect", "--only", only])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("detect");
        let start = Instant::now();
        while !ready(self) {
            assert!(
                start.elapsed() < Duration::from_secs(30),
                "no result was saved while the run ran: {}",
                self.list()
            );
            std::thread::sleep(Duration::from_millis(50));
        }
        child
    }

    fn state(&self, id: &str) -> Option<State> {
        self.store.get(id).expect("read").map(|f| f.state)
    }

    fn found(&self, id: &str) -> u32 {
        self.store.need(id).expect("finding").found
    }

    fn list(&self) -> String {
        let done = self.repair(&["list"]).output().expect("list");
        assert!(done.status.success(), "{done:?}");
        String::from_utf8(done.stdout).expect("text")
    }

    fn assert_not_run(&self, parts: &[&str]) {
        let listed: Vec<String> = self
            .list()
            .lines()
            .filter_map(|l| l.strip_prefix("not run: "))
            .map(|l| l.split(" (").next().unwrap_or_default().to_owned())
            .collect();
        assert_eq!(listed, parts);
        let next = self.repair(&["detect", "--only", "owner"]).output();
        assert!(next.expect("detect").status.success());
        let cut = self.store.need("detect-run-any-not-run").expect("finding");
        let output = cut.output.join("\n");
        for part in parts {
            assert!(output.contains(&format!("not run: {part} (")), "{output}");
        }
        assert_eq!(cut.output.len(), 1 + parts.len(), "{output}");
        assert!(!self.list().contains("not run: "), "{}", self.list());
    }
}

const TESTS: [&str; 5] = [
    "macos-clippy macos clippy",
    "macos-tests macos convert/run",
    "macos-tests macos core/run",
    "macos-tests macos 3d/run",
    "macos-tests macos rest/run",
];

fn cut_in_a_journey(stop: impl Fn(&mut Child)) {
    let bench = Bench::new(IN_A_JOURNEY);
    let mut child = bench.detect_until(|b| b.state("journeys-listen-macos").is_some());
    let running = bench.list();
    assert!(!running.contains("not run: "), "the run still runs");
    stop(&mut child);
    child.wait().expect("wait");

    assert_eq!(bench.state("journeys-gate-macos"), Some(State::Confirmed));
    assert_eq!(bench.state("journeys-listen-macos"), Some(State::Open));
    for id in [
        "journeys-navigate-macos",
        "macos-clippy-clippy-macos",
        "macos-tests-ryn-core-a-b-macos",
    ] {
        assert_eq!(bench.state(id), Some(State::Open), "{id}");
        assert_eq!(bench.found(id), 1, "{id}");
    }
    let parts = [&["journeys macos navigate"][..], &TESTS].concat();
    bench.assert_not_run(&parts);
}

fn terminate(child: &Child) {
    let pid = i32::try_from(child.id()).expect("pid");
    // SAFETY: kill(2) of a child that the test has not waited for yet.
    assert_eq!(unsafe { libc::kill(pid, libc::SIGTERM) }, 0);
}

#[test]
fn a_run_that_is_killed_in_a_journey_keeps_the_results_of_the_journeys_before_it() {
    cut_in_a_journey(|child| child.kill().expect("kill"));
}

#[test]
fn a_run_that_a_signal_stops_in_a_journey_saves_no_result_of_that_journey() {
    cut_in_a_journey(|child| {
        terminate(child);
    });
}

/// `dc-lease run` ends with 143 after a SIGTERM, and `timeout` gives that status on.
const STOPPED_IN_CLIPPY: &str = "\
case \"$*\" in *clippy*) ;; *) exit 0;; esac
trap 'echo \"error: could not compile\"; exit 143' TERM
touch \"$RYN_REPAIR_DIR/in-clippy\"
n=0
while [ $n -lt 600 ]; do sleep 0.1; n=$((n + 1)); done";

#[test]
fn a_run_that_a_signal_stops_in_a_step_of_the_gate_saves_no_fault_of_that_step() {
    let bench = Bench::with_gate(STOPPED_IN_CLIPPY);
    let id = "gate-clippy-linux";
    let fault = Run {
        main: "c0".into(),
        now: "t0".into(),
        found: vec![Observation::new(
            "gate",
            Kind::Fault,
            "linux",
            "clippy",
            "x",
        )],
        passed: vec![],
    };
    bench.store.record(&fault, &|_, _| false).expect("record");
    let started = bench.store.start(id, &format!("repair/{id}"), "t1");
    started.expect("start");
    let landed = bench
        .store
        .landed(id, "HEAD", "t2", &|_| Ok(Changes::default()));
    landed.expect("landed");

    let mut child = bench.detect_only_until("gate", |b| b.store.dir.join("in-clippy").exists());
    terminate(&child);
    assert_eq!(child.wait().expect("wait").code(), Some(130));

    assert_eq!(bench.state(id), Some(State::Landed));
    assert_eq!(bench.found(id), 1);
    bench.assert_not_run(&["gate"]);
}

#[test]
fn a_run_that_is_killed_after_the_journeys_keeps_each_journey_and_counts_it_one_time() {
    let bench = Bench::new(EACH_JOURNEY);
    let claims = |b: &Bench| {
        let mark = b
            .repo
            .join(".git/repair")
            .join(TREE)
            .with_extension("running");
        let left = std::fs::read_to_string(mark).unwrap_or_default();
        !left.is_empty() && !left.contains("journeys")
    };
    let mut child = bench.detect_until(claims);
    child.kill().expect("kill");
    child.wait().expect("wait");
    for id in ["journeys-gate-macos", "journeys-navigate-macos"] {
        assert_eq!(bench.state(id), Some(State::Confirmed), "{id}");
    }
    assert_eq!(bench.state("journeys-listen-macos"), Some(State::Open));
    assert_eq!(bench.found("journeys-listen-macos"), 1);
    assert_eq!(bench.state("macos-clippy-clippy-macos"), Some(State::Open));
    bench.assert_not_run(&TESTS);
}

#[test]
fn a_store_that_works_again_before_the_end_gets_the_results_that_it_refused() {
    let bench = Bench::new(WITH_A_BROKEN_STORE);
    let navigated = |b: &Bench| b.state("journeys-navigate-macos") == Some(State::Confirmed);
    let mut child = bench.detect_until(navigated);
    child.kill().expect("kill");
    child.wait().expect("wait");
    assert_eq!(bench.state("journeys-gate-macos"), Some(State::Confirmed));
    assert_eq!(bench.state("journeys-listen-macos"), Some(State::Open));
    assert_eq!(bench.found("journeys-listen-macos"), 1);
}

#[test]
fn a_run_counts_a_fault_one_time_if_a_locked_folder_refused_its_first_saves() {
    // SAFETY: geteuid has no preconditions.
    if unsafe { libc::geteuid() } == 0 {
        ryn_test_rules::skip("the test runs as the superuser, who writes into a locked folder");
        return;
    }
    let bench = Bench::new(WITH_A_LOCKED_FOLDER);
    let listen = "journeys-listen-macos";
    let mut before = Run {
        main: "c0".into(),
        now: "t0".into(),
        found: vec![Observation::new(
            "journeys",
            Kind::Fault,
            "macos",
            "listen",
            "x",
        )],
        passed: vec![],
    };
    bench.store.record(&before, &|_, _| false).expect("found");
    before.found.clear();
    before.passed = vec![Pass::these("journeys", "macos", vec!["listen".into()])];
    bench.store.record(&before, &|_, _| false).expect("passed");
    assert_eq!(bench.state(listen), Some(State::Confirmed));

    let passed = |b: &Bench| b.state("journeys-gate-macos") == Some(State::Confirmed);
    let mut child = bench.detect_until(passed);
    child.kill().expect("kill");
    child.wait().expect("wait");
    assert_eq!(bench.state(listen), Some(State::Open));
    assert_eq!(bench.found(listen), 2);
}
