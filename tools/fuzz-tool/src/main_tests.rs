use super::*;

/// One fixture at a time. A script that one test writes while another test starts a child
/// can fail to run with "text file busy": the child holds the open file until its exec.
static SERIAL: Mutex<()> = Mutex::new(());

/// A temporary repository root with the folders `bin` (the fuzz binaries) and `runs` (the
/// logs).
struct Fixture {
    root: tempfile::TempDir,
    _serial: std::sync::MutexGuard<'static, ()>,
}

impl Fixture {
    fn new() -> Self {
        let serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let root = tempfile::tempdir().expect("temporary folder");
        for dir in ["bin", "runs"] {
            fs::create_dir_all(root.path().join(dir)).expect("folder");
        }
        Self {
            root,
            _serial: serial,
        }
    }

    fn root(&self) -> &Path {
        self.root.path()
    }

    fn bin(&self) -> PathBuf {
        self.root().join("bin")
    }

    fn runs(&self) -> PathBuf {
        self.root().join("runs")
    }

    /// A fake fuzz binary: a shell script that runs `body`.
    #[cfg(unix)]
    fn binary(&self, t: &str, body: &str) {
        let path = self.bin().join(t);
        ryn_test_rules::script::write(&path, &format!("#!/bin/sh\n{body}\n"));
    }

    fn run(&self, targets: &[(&str, &str)]) -> Result<String, String> {
        let targets = targets
            .iter()
            .map(|(c, t)| ((*c).to_owned(), (*t).to_owned()))
            .collect();
        run_targets(self.root(), &self.bin(), &self.runs(), "1", 2, targets)
    }
}

#[test]
fn a_run_without_targets_is_an_error() {
    let fixture = Fixture::new();
    let err = fixture.run(&[]).expect_err("no target must fail");
    assert!(err.contains("no fuzz target"), "{err}");
}

#[test]
fn a_target_without_a_binary_is_an_error() {
    let fixture = Fixture::new();
    let err = fixture
        .run(&[("ryn-x", "parse")])
        .expect_err("a missing binary must fail");
    assert_eq!(
        err,
        "run-all: 1 target: 0 clean, 0 crashed, 1 without a binary, 0 errors"
    );
    // The folders of the run are under the given root, not under the real fuzz/.
    assert!(fixture.root().join("fuzz/ryn-x/corpus/parse").is_dir());
    assert!(fixture.root().join("fuzz/ryn-x/artifacts/parse").is_dir());
}

#[cfg(unix)]
#[test]
fn a_target_that_crashes_is_an_error() {
    let fixture = Fixture::new();
    fixture.binary("clean", "exit 0");
    fixture.binary("crash", "exit 77");
    let err = fixture
        .run(&[("ryn-x", "clean"), ("ryn-x", "crash")])
        .expect_err("a crash must fail");
    assert_eq!(
        err,
        "run-all: 2 targets: 1 clean, 1 crashed, 0 without a binary, 0 errors"
    );
    let log = fixture.runs().join("crash.log");
    assert!(log.is_file(), "the run writes the log of the target");
}

#[cfg(unix)]
#[test]
fn a_target_that_writes_an_artifact_crashed_even_if_it_exits_with_0() {
    let fixture = Fixture::new();
    // The script writes a file under the folder of -artifact_prefix=, as libFuzzer does.
    fixture.binary(
        "leak",
        r#"for a in "$@"; do
  case "$a" in
    -artifact_prefix=*) printf x > "${a#-artifact_prefix=}crash-1" ;;
  esac
done
exit 0"#,
    );
    let err = fixture
        .run(&[("ryn-x", "leak")])
        .expect_err("a new artifact must fail");
    assert_eq!(
        err,
        "run-all: 1 target: 0 clean, 1 crashed, 0 without a binary, 0 errors"
    );
    assert!(
        fixture
            .root()
            .join("fuzz/ryn-x/artifacts/leak/crash-1")
            .is_file()
    );
}

#[cfg(unix)]
#[test]
fn a_run_of_clean_targets_passes_and_gives_the_counts() {
    let fixture = Fixture::new();
    fixture.binary("one", "exit 0");
    fixture.binary("two", "exit 0");
    let summary = fixture
        .run(&[("ryn-x", "one"), ("ryn-y", "two")])
        .expect("clean targets pass");
    assert_eq!(
        summary,
        "run-all: 2 targets: 2 clean, 0 crashed, 0 without a binary, 0 errors"
    );
}

#[test]
fn the_tally_fails_on_each_result_other_than_clean() {
    let crash = Outcome::Crash {
        code: 70,
        new_artifacts: 1,
    };
    let error = Outcome::Error("cannot write its log".into());
    assert!(tally(&[]).is_err());
    assert!(tally(&[Outcome::Clean, crash]).is_err());
    assert!(tally(&[Outcome::Clean, Outcome::NoBinary]).is_err());
    assert_eq!(
        tally(&[Outcome::Clean, error]),
        Err("run-all: 2 targets: 1 clean, 0 crashed, 0 without a binary, 1 errors".into())
    );
    assert_eq!(
        tally(&[Outcome::Clean]),
        Ok("run-all: 1 target: 1 clean, 0 crashed, 0 without a binary, 0 errors".into())
    );
}

#[test]
fn an_exit_code_other_than_0_or_a_new_artifact_is_a_crash() {
    assert_eq!(Outcome::of_run(0, 0), Outcome::Clean);
    assert_eq!(
        Outcome::of_run(77, 0),
        Outcome::Crash {
            code: 77,
            new_artifacts: 0
        }
    );
    assert_eq!(
        Outcome::of_run(0, 2),
        Outcome::Crash {
            code: 0,
            new_artifacts: 2
        }
    );
}

#[test]
fn the_line_of_a_target_names_its_result() {
    let crash = Outcome::Crash {
        code: 77,
        new_artifacts: 1,
    };
    assert_eq!(
        crash.line("ryn-x", "parse"),
        "ryn-x parse exit=77 new-artifacts=1"
    );
    assert_eq!(
        Outcome::Clean.line("ryn-x", "parse"),
        "ryn-x parse exit=0 new-artifacts=0"
    );
    assert_eq!(
        Outcome::NoBinary.line("ryn-x", "parse"),
        "ryn-x parse NOBINARY (run tools/fuzz build ryn-x)"
    );
}
