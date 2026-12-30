use super::*;

/// A script that one test writes while another test starts a child can fail to run with "text file
/// busy": the child holds the open file until its exec.
static SERIAL: Mutex<()> = Mutex::new(());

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
        run_targets(self.root(), &self.bin(), &self.runs(), 1, 2, targets)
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

fn words(args: &[&str]) -> Vec<String> {
    args.iter().map(|a| (*a).to_owned()).collect()
}

#[test]
fn run_all_refuses_a_time_that_is_not_a_positive_number_of_seconds() {
    for secs in ["1h", "10m", "ryn-kobo", "0", "-5", "4294967296"] {
        let err = run_all(&words(&[secs])).expect_err("a wrong SECS must fail");
        assert!(err.contains("SECS"), "{secs}: {err}");
    }
    for args in [&[][..], &["5"], &["5", "2"]] {
        let err = run_all(&words(args)).expect_err("this folder has no target");
        assert!(err.contains("no fuzz target"), "{args:?}: {err}");
    }
}

#[test]
fn run_takes_0_seconds_only_with_an_input_file() {
    let folder = tempfile::tempdir().expect("temporary folder");
    let input = folder.path().join("crash-1");
    fs::write(&input, b"input").expect("input");
    let input = input.to_str().expect("path");
    for rest in [&["1h"][..], &["ryn-kobo"], &["0"], &["1h", input]] {
        let args = [&["ryn-x", "parse"], rest].concat();
        let err = run(&words(&args)).expect_err("a wrong SECS must fail");
        assert!(err.contains("SECS"), "{rest:?}: {err}");
    }
    for rest in [&[][..], &["5"], &["0", input]] {
        let args = [&["ryn-x", "parse"], rest].concat();
        let err = run(&words(&args)).expect_err("this folder has no target");
        assert!(err.contains("no target"), "{rest:?}: {err}");
    }
}

#[cfg(unix)]
const MINIMIZE_ROOT: &str = "RYN_FUZZ_MINIMIZE_ROOT";
#[cfg(unix)]
const MINIMIZE_LIMIT: &str = "RYN_FUZZ_MINIMIZE_LIMIT";

#[cfg(unix)]
fn minimize_in(root: std::ffi::OsString) {
    std::env::set_current_dir(root).expect("folder");
    if let Ok(limit) = std::env::var(MINIMIZE_LIMIT) {
        let bytes = limit.parse().expect("limit");
        let limit = libc::rlimit {
            rlim_cur: bytes,
            rlim_max: bytes,
        };
        // SAFETY: the calls change only this process: a write over the limit gives an error, as
        // a write to a full disk does, and not a signal that ends the process.
        unsafe {
            assert_ne!(libc::signal(libc::SIGXFSZ, libc::SIG_IGN), libc::SIG_ERR);
            assert_eq!(libc::setrlimit(libc::RLIMIT_FSIZE, &limit), 0);
        }
    }
    let artifact = Path::new("fuzz/ryn-x/artifacts/parse/crash-1");
    minimize(Path::new("bin"), Path::new("runs"), "ryn-x", artifact).expect("a fixture");
}

#[cfg(unix)]
#[test]
fn a_fixture_that_did_not_fit_on_the_disk_is_written_by_the_next_minimize() {
    if let Some(root) = std::env::var_os(MINIMIZE_ROOT) {
        return minimize_in(root);
    }
    let fixture = Fixture::new();
    fixture.binary("parse", "exit 0");
    let artifacts = fixture.root().join("fuzz/ryn-x/artifacts/parse");
    fs::create_dir_all(&artifacts).expect("folder");
    let input = vec![b'x'; 8192];
    fs::write(artifacts.join("crash-1"), &input).expect("artifact");
    let minimize = |limit: Option<&str>| {
        let mut child = Command::new(std::env::current_exe().expect("this program"));
        child
            .args([
                "--exact",
                "tests::a_fixture_that_did_not_fit_on_the_disk_is_written_by_the_next_minimize",
            ])
            .env(MINIMIZE_ROOT, fixture.root());
        if let Some(limit) = limit {
            child.env(MINIMIZE_LIMIT, limit);
        }
        // A child that writes to the output of this test gives the log a failed test.
        child.output().expect("child").status.success()
    };
    let fixtures = || -> Vec<Vec<u8>> {
        fs::read_dir(fixture.root().join("crates/ryn-x/tests/fixtures/fuzz"))
            .expect("the folder of the fixtures")
            .map(|e| fs::read(e.expect("entry").path()).expect("fixture"))
            .collect()
    };

    assert!(!minimize(Some("4096")), "the write told no failure");
    let left: Vec<usize> = fixtures().iter().map(Vec::len).collect();
    assert_eq!(left, [0; 0], "a cut fixture stays");
    assert!(minimize(None), "the next run writes no fixture");
    assert!(fixtures() == [input], "the fixture is not the whole input");
}
