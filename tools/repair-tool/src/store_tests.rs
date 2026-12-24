use super::*;

fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().expect("temp");
    let store = Store::open(dir.path()).expect("store");
    (dir, store)
}

fn journey_fault() -> Observation {
    Observation::new(
        "journeys",
        Kind::Fault,
        "linux",
        "read-continue",
        "cargo run -p ryn-journeys -- run linux read-continue",
    )
    .with_output(vec!["FAIL read-continue at step \"quit\"".into()])
}

fn run(main: &str, found: Vec<Observation>, passed: Vec<Pass>) -> Run {
    Run {
        main: main.into(),
        now: format!("time of {main}"),
        found,
        passed,
    }
}

fn never(_: &str, _: &str) -> bool {
    false
}

fn always(_: &str, _: &str) -> bool {
    true
}

const ID: &str = "journeys-read-continue-linux";
const BRANCH: &str = "repair/journeys-read-continue-linux";

fn no_changes(_: &str) -> Result<Changes, String> {
    Ok(Changes::default())
}

#[test]
fn the_same_fault_found_twice_is_one_record_with_the_count_2() {
    let (_dir, store) = store();
    let first = store
        .record(&run("c1", vec![journey_fault()], vec![]), &never)
        .expect("first");
    assert_eq!(first.new, [ID]);
    let second = store
        .record(&run("c2", vec![journey_fault()], vec![]), &never)
        .expect("second");
    assert_eq!(second.again, [ID]);
    let all = store.all().expect("all");
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].found, 2);
    assert_eq!(all[0].main, "c2");
    assert_eq!(all[0].first_found, "time of c1");
    assert!(store.dir.join("open").join(format!("{ID}.json")).exists());
}

#[test]
fn a_landed_repair_is_confirmed_only_on_a_commit_that_holds_the_landing() {
    let (_dir, store) = store();
    store
        .record(&run("c1", vec![journey_fault()], vec![]), &never)
        .expect("found");
    store.start(ID, BRANCH, "t").expect("start");
    store.landed(ID, "l1", "t", &no_changes).expect("landed");
    let pass = || {
        vec![Pass::these(
            "journeys",
            "linux",
            vec!["read-continue".into()],
        )]
    };
    let before = store
        .record(&run("c2", vec![], pass()), &never)
        .expect("run");
    assert!(before.confirmed.is_empty());
    assert_eq!(store.need(ID).expect("get").state, State::Landed);
    let after = store
        .record(&run("c3", vec![], pass()), &always)
        .expect("run");
    assert_eq!(after.confirmed, [ID]);
    let finding = store.need(ID).expect("get");
    assert_eq!(finding.state, State::Confirmed);
    assert!(store.dir.join("closed").join(format!("{ID}.json")).exists());
    assert!(!store.dir.join("open").join(format!("{ID}.json")).exists());
}

#[test]
fn a_fault_found_again_after_its_landing_counts_a_failed_attempt() {
    let (_dir, store) = store();
    store
        .record(&run("c1", vec![journey_fault()], vec![]), &never)
        .expect("found");
    store.start(ID, BRANCH, "t").expect("start");
    store.landed(ID, "l1", "t", &no_changes).expect("landed");
    let tally = store
        .record(&run("c2", vec![journey_fault()], vec![]), &never)
        .expect("again");
    assert_eq!(tally.failed_repairs, [ID]);
    let finding = store.need(ID).expect("get");
    assert_eq!(finding.state, State::Open);
    assert_eq!(finding.found, 2);
    let result = finding.attempts[0].result.as_deref().unwrap_or_default();
    assert!(result.contains("failed: found again on c2"), "{result}");
}

fn main_holds_l1_since_c2(landing: &str, commit: &str) -> bool {
    landing == "l1" && commit != "c1"
}

#[test]
fn a_fault_on_a_commit_older_than_the_landing_does_not_fail_the_repair() {
    let (_dir, store) = store();
    let find = |main: &str| {
        store
            .record(
                &run(main, vec![journey_fault()], vec![]),
                &main_holds_l1_since_c2,
            )
            .expect("found")
    };
    find("c1");
    store.start(ID, BRANCH, "t").expect("start");
    store.landed(ID, "l1", "t", &no_changes).expect("landed");
    let tally = find("c1");
    assert!(tally.failed_repairs.is_empty());
    assert_eq!(tally.again, [ID]);
    let finding = store.need(ID).expect("get");
    assert_eq!(finding.state, State::Landed);
    assert_eq!(finding.attempts[0].result.as_deref(), Some("landed l1"));

    let pass = vec![Pass::all("journeys", "linux")];
    store
        .record(&run("c2", vec![], pass), &main_holds_l1_since_c2)
        .expect("pass");
    assert_eq!(store.need(ID).expect("get").state, State::Confirmed);
    find("c1");
    assert_eq!(store.need(ID).expect("get").state, State::Confirmed);
    find("c3");
    assert_eq!(store.need(ID).expect("get").state, State::Open);

    store.start(ID, BRANCH, "t").expect("start");
    store.landed(ID, "l1", "t", &no_changes).expect("landed");
    assert_eq!(find("c3").failed_repairs, [ID]);
}

#[test]
fn a_third_attempt_and_a_second_repair_are_refused() {
    let (_dir, store) = store();
    store
        .record(&run("c1", vec![journey_fault()], vec![]), &never)
        .expect("found");
    store.start(ID, BRANCH, "t").expect("start");
    assert!(store.start(ID, BRANCH, "t").is_err());
    store.failed(ID, "no cause found", "t").expect("failed");
    store.start(ID, BRANCH, "t").expect("second");
    store.failed(ID, "no cause found", "t").expect("failed");
    let refused = store.start(ID, BRANCH, "t").expect_err("third");
    assert!(refused.contains("escalate"), "{refused}");
}

#[test]
fn a_repair_starts_only_on_the_branch_repair_and_its_id() {
    let (_dir, store) = store();
    store
        .record(&run("c1", vec![journey_fault()], vec![]), &never)
        .expect("found");
    for branch in [
        "sid/x",
        "repair/x",
        "repair/journeys-read-continue-linux-review",
    ] {
        let refused = store.start(ID, branch, "t").expect_err(branch);
        assert!(refused.contains(BRANCH), "{refused}");
    }
    let finding = store.need(ID).expect("get");
    assert_eq!(finding.state, State::Open);
    assert!(finding.attempts.is_empty());
    store.start(ID, BRANCH, "t").expect("start");
}

#[test]
fn an_escalated_finding_moves_to_its_folder_and_stays_when_found_again() {
    let (_dir, store) = store();
    store
        .record(&run("c1", vec![journey_fault()], vec![]), &never)
        .expect("found");
    store
        .escalate(
            ID,
            "Which size is right?",
            &["20 pt".into(), "19 pt".into()],
            "t",
        )
        .expect("escalate");
    store
        .record(&run("c2", vec![journey_fault()], vec![]), &never)
        .expect("again");
    let finding = store.need(ID).expect("get");
    assert_eq!(finding.state, State::Escalated);
    assert_eq!(finding.found, 2);
    assert!(
        store
            .dir
            .join("escalated")
            .join(format!("{ID}.json"))
            .exists()
    );
}

#[test]
fn a_detector_that_runs_again_closes_its_finding_of_not_run() {
    let (_dir, store) = store();
    let not_run = Observation::not_run(
        "journeys",
        "macos",
        "run",
        "x",
        &crate::finding::Why::machine("no lease in 60 min"),
    );
    store
        .record(&run("c1", vec![not_run], vec![]), &never)
        .expect("found");
    let tally = store
        .record(
            &run("c2", vec![], vec![Pass::all("journeys", "macos")]),
            &never,
        )
        .expect("ran");
    assert_eq!(tally.confirmed, ["journeys-run-macos-not-run"]);
}

#[test]
fn an_unstable_test_that_passes_stays_open() {
    let (_dir, store) = store();
    let unstable = Observation::new("gate", Kind::Unstable, "linux", "ryn-a t", "x");
    store
        .record(&run("c1", vec![unstable], vec![]), &never)
        .expect("found");
    let tally = store
        .record(&run("c2", vec![], vec![Pass::all("gate", "linux")]), &never)
        .expect("ran");
    assert!(tally.confirmed.is_empty());
    let finding = store.need("gate-ryn-a-t-linux").expect("get");
    assert_eq!(finding.state, State::Open);
    assert_eq!(finding.last_passed.as_deref(), Some("c2 at time of c2"));
}

#[test]
fn a_pass_of_another_system_changes_nothing() {
    let (_dir, store) = store();
    store
        .record(&run("c1", vec![journey_fault()], vec![]), &never)
        .expect("found");
    store
        .record(
            &run("c2", vec![], vec![Pass::all("journeys", "macos")]),
            &always,
        )
        .expect("ran");
    assert_eq!(store.need(ID).expect("get").state, State::Open);
}

#[test]
fn the_file_stop_refuses_each_repair() {
    let (_dir, store) = store();
    store
        .record(&run("c1", vec![journey_fault()], vec![]), &never)
        .expect("found");
    std::fs::write(store.dir.join(STOP), "").expect("stop");
    let refused = store.start(ID, BRANCH, "t").expect_err("stopped");
    assert!(refused.contains("stopped"), "{refused}");
    assert_eq!(store.need(ID).expect("get").state, State::Open);
}

#[test]
fn a_finding_of_co_change_starts_no_repair() {
    let (_dir, store) = store();
    let wide = Observation::new(
        "co-change",
        Kind::Fault,
        "any",
        "wide-share",
        "tools/repair detect --only co-change",
    );
    store
        .record(&run("c1", vec![wide], vec![]), &never)
        .expect("found");
    let id = "co-change-wide-share-any";
    let refused = store
        .start(id, &format!("repair/{id}"), "t")
        .expect_err("the owner decides");
    assert!(refused.contains("the owner decides it"), "{refused}");
    let finding = store.need(id).expect("get");
    assert_eq!(finding.state, State::Open);
    assert!(finding.attempts.is_empty());
}

#[test]
fn a_not_run_finding_of_co_change_starts_no_repair() {
    let (_dir, store) = store();
    let why = crate::finding::Why::repository("the clone is shallow");
    let seen = Observation::not_run(
        "co-change",
        "any",
        "run",
        "tools/repair detect --only co-change",
        &why,
    );
    store
        .record(&run("c1", vec![seen], vec![]), &never)
        .expect("found");
    let refused = store
        .start(
            "co-change-run-any-not-run",
            "repair/co-change-run-any-not-run",
            "t",
        )
        .expect_err("the owner decides");
    assert!(refused.contains("the owner decides it"), "{refused}");
}

const OWNER_ID: &str = "owner-highlight-lost-any";

#[test]
fn a_fault_that_the_owner_found_lands_only_with_a_test() {
    let (_dir, store) = store();
    let seen = Observation::new(
        "owner",
        Kind::Fault,
        "any",
        "highlight-lost",
        "none: the owner wrote the fault in free text",
    );
    store
        .record(&run("c1", vec![seen], vec![]), &never)
        .expect("found");
    store
        .start(OWNER_ID, &format!("repair/{OWNER_ID}"), "t")
        .expect("start");
    let fix_only = |_: &str| {
        Ok(Changes {
            files: vec!["crates/ryn-store/src/highlights.rs".into()],
        })
    };
    let refused = store.landed(OWNER_ID, "l1", "t", &fix_only).unwrap_err();
    assert!(refused.contains("needs a test"), "{refused}");
    assert_eq!(store.need(OWNER_ID).expect("get").state, State::InRepair);
    let with_test = |_: &str| {
        Ok(Changes {
            files: vec![
                "crates/ryn-store/src/highlights.rs".into(),
                "crates/ryn-store/tests/notes.rs".into(),
            ],
        })
    };
    let finding = store
        .landed(OWNER_ID, "l1", "t", &with_test)
        .expect("landed");
    assert_eq!(finding.state, State::Landed);
}

#[test]
fn the_changes_of_a_landing_are_its_files() {
    let dir = tempfile::tempdir().expect("temp");
    let repo = dir.path();
    let git = |args: &[&str]| {
        let mut all = vec!["-c", "user.name=t", "-c", "user.email=t@t"];
        all.extend_from_slice(args);
        crate::detect::git(repo, &all).expect("git")
    };
    git(&["init", "-q", "-b", "main"]);
    std::fs::write(repo.join("a.rs"), "").expect("write");
    git(&["add", "."]);
    git(&["commit", "-q", "-m", "one"]);
    std::fs::write(repo.join("a_tests.rs"), "").expect("write");
    git(&["add", "."]);
    git(&["commit", "-q", "-m", "two"]);
    let changes = changes_of(repo, "HEAD").expect("changes");
    assert_eq!(changes.files, ["a_tests.rs"]);
    assert!(person_found("owner-x-any", "HEAD", &changes).is_ok());
}
