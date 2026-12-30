//! `tools/repair landed` with a stand-in state folder and a real git history.

use std::path::Path;
use std::process::{Command, Output};

use ryn_repair::finding::{Kind, Observation, State};
use ryn_repair::store::{Run, Store};

const ID: &str = "gate-clippy-linux";

fn git(repo: &Path, args: &[&str]) -> String {
    let done = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .current_dir(repo)
        .output()
        .expect("git");
    assert!(done.status.success(), "{args:?}: {done:?}");
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

#[test]
fn landed_takes_only_a_commit_that_origin_main_holds() {
    let dir = tempfile::tempdir().expect("temp");
    let repo = dir.path().join("clone");
    std::fs::create_dir(&repo).expect("folder");
    git(&repo, &["init", "-q", "-b", "main"]);
    git(&repo, &["commit", "-q", "--allow-empty", "-m", "base"]);
    git(&repo, &["commit", "-q", "--allow-empty", "-m", "landing"]);
    let landing = git(&repo, &["rev-parse", "HEAD"]);
    git(&repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git(&repo, &["commit", "-q", "--allow-empty", "-m", "side"]);
    let side = git(&repo, &["rev-parse", "HEAD"]);

    let state = dir.path().join("state");
    let store = Store::open(&state).expect("store");
    let fault = Observation::new("gate", Kind::Fault, "linux", "clippy", "x");
    let run = Run {
        main: "c1".into(),
        now: "t1".into(),
        found: vec![fault],
        passed: vec![],
    };
    store.record(&run, &|_, _| false).expect("record");
    let started = store.start(ID, &format!("repair/{ID}"), "t2");
    started.expect("start");
    let landed = |commit: &str| -> Output {
        Command::new(env!("CARGO_BIN_EXE_ryn-repair"))
            .args(["landed", ID, commit])
            .current_dir(&repo)
            .env("RYN_REPAIR_DIR", &state)
            .env("HOME", dir.path())
            .output()
            .expect("ryn-repair")
    };

    let refused = landed(&side);
    let why = String::from_utf8_lossy(&refused.stderr).into_owned();
    assert!(!refused.status.success(), "{refused:?}");
    assert!(why.contains("is not on origin/main"), "{why}");
    assert!(why.contains("Run git fetch origin"), "{why}");
    assert_eq!(store.need(ID).expect("record").state, State::InRepair);

    let taken = landed(&landing[..9]);
    assert!(taken.status.success(), "{taken:?}");
    let record = store.need(ID).expect("record");
    assert_eq!(record.state, State::Landed);
    assert_eq!(record.landing, Some(landing));
}
