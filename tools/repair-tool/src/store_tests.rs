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
    let newest = Observation {
        command: "the newest command".into(),
        output: vec!["the newest output".into()],
        alone: vec!["run 1 alone: pass".into()],
        ..journey_fault()
    };
    let second = store
        .record(&run("c2", vec![newest], vec![]), &never)
        .expect("second");
    assert_eq!(second.again, [ID]);
    let all = store.all().expect("all");
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].found, 2);
    assert_eq!(all[0].main, "c2");
    assert_eq!(all[0].first_found, "time of c1");
    assert_eq!(all[0].last_found, "time of c2");
    assert_eq!(all[0].command, "the newest command");
    assert_eq!(all[0].output, ["the newest output"]);
    assert_eq!(all[0].alone, ["run 1 alone: pass"]);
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
    let refused = store.start(ID, BRANCH, "t").expect_err("second repair");
    assert!(refused.contains("is in repair"), "{refused}");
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
    let command = "tools/repair detect --only co-change";
    let shallow = crate::finding::Why::repository("the clone is shallow");
    for (seen, id) in [
        (
            Observation::new("co-change", Kind::Fault, "any", "wide-share", command),
            "co-change-wide-share-any",
        ),
        (
            Observation::not_run("co-change", "any", "run", command, &shallow),
            "co-change-run-any-not-run",
        ),
    ] {
        let (_dir, store) = store();
        store
            .record(&run("c1", vec![seen], vec![]), &never)
            .expect("found");
        let refused = store.start(id, &format!("repair/{id}"), "t").expect_err(id);
        assert!(refused.contains("the owner decides it"), "{refused}");
        let finding = store.need(id).expect("get");
        assert_eq!(finding.state, State::Open, "{id}");
        assert!(finding.attempts.is_empty(), "{id}");
    }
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

const EACH_STATE: [Option<State>; 7] = [
    None,
    Some(State::Open),
    Some(State::InRepair),
    Some(State::Landed),
    Some(State::Confirmed),
    Some(State::Kept),
    Some(State::Escalated),
];

fn fault_of(at: usize) -> Observation {
    Observation::new("journeys", Kind::Fault, "macos", &format!("t{at}"), "x")
}

fn store_of(states: &[Option<State>]) -> (tempfile::TempDir, Store) {
    let (dir, store) = store();
    let first = run("c0", vec![], vec![]);
    for (at, state) in states.iter().enumerate() {
        let Some(state) = state else { continue };
        let seen = fault_of(at);
        let mut finding = new_finding(&seen.id(), &seen, &first);
        finding.state = *state;
        if *state == State::Landed {
            finding.landing = Some("abc".into());
            finding.attempts.push(Attempt {
                started: "t".into(),
                branch: "b".into(),
                result: Some("landed abc".into()),
            });
        }
        store.save(&finding).expect("save");
    }
    (dir, store)
}

fn files_of(store: &Store) -> Vec<(String, String)> {
    let mut files = Vec::new();
    for folder in FOLDERS {
        for entry in std::fs::read_dir(store.dir.join(folder)).expect("folder") {
            let path = entry.expect("entry").path();
            let name = path.strip_prefix(&store.dir).expect("name");
            let text = std::fs::read_to_string(&path).expect("text");
            files.push((name.display().to_string(), text));
        }
    }
    files.sort();
    files
}

#[test]
fn the_retry_of_a_run_that_a_locked_folder_refused_gives_the_records_and_the_tally_of_one_save() {
    use std::os::unix::fs::PermissionsExt as _;
    // SAFETY: geteuid has no preconditions.
    if unsafe { libc::geteuid() } == 0 {
        ryn_test_rules::skip("the test runs as the superuser, who writes into a locked folder");
        return;
    }
    let reverse = {
        let mut states = EACH_STATE;
        states.reverse();
        states
    };
    let each = EACH_STATE.len();
    // Bit `at` of a mask: the run finds the fault `at` again, else it passes.
    let masks: [usize; 4] = [0, 0b111_1111, 0b010_1010, 0b101_0101];
    let (mut inputs, mut refused) = (0, 0);
    for set in [EACH_STATE, reverse] {
        for (locked, mask) in FOLDERS
            .iter()
            .flat_map(|folder| masks.map(|mask| (folder, mask)))
        {
            inputs += 1;
            let (found, passed): (Vec<usize>, Vec<usize>) =
                (0..each).partition(|at| (mask >> at) & 1 == 1);
            let names = passed.iter().map(|at| format!("t{at}")).collect();
            let run = run(
                "c1",
                found.into_iter().map(fault_of).collect(),
                vec![Pass::these("journeys", "macos", names)],
            );
            let (_once_dir, once) = store_of(&set);
            let (_dir, store) = store_of(&set);
            let lock = |mode| {
                let mode = std::fs::Permissions::from_mode(mode);
                std::fs::set_permissions(store.dir.join(locked), mode).expect("mode");
            };
            lock(0o555);
            let first = store.record(&run, &always);
            lock(0o755);
            if first.is_ok() {
                continue;
            }
            refused += 1;
            let what = format!("{set:?}, {locked} locked, {run:?}");
            for (at, state) in set.iter().enumerate() {
                let kept = store.get(&fault_of(at).id()).expect("read");
                assert!(state.is_none() || kept.is_some(), "a lost record: {what}");
            }
            let retried = store.record(&run, &always).expect("retry");
            assert_eq!(retried, once.record(&run, &always).expect("once"), "{what}");
            assert_eq!(files_of(&store), files_of(&once), "{what}");
        }
    }
    assert!(refused > inputs / 2, "{refused} of {inputs}");
}

#[test]
fn a_finding_that_a_stop_left_in_two_folders_goes_to_one_folder_at_its_pass() {
    let seen = || {
        let why = crate::finding::Why::machine("no VM");
        Observation::not_run("journeys", "macos", "n", "x", &why)
    };
    let id = seen().id();
    let file = format!("{id}.json");
    for state in [State::Open, State::Confirmed] {
        let (_dir, store) = store();
        store
            .record(&run("c0", vec![seen()], vec![]), &never)
            .expect("found");
        let mut first = store.need(&id).expect("finding");
        store.escalate(&id, "q", &[], "t").expect("escalate");
        first.state = state;
        let text = serde_json::to_string(&first).expect("text");
        std::fs::write(store.dir.join(state.folder()).join(&file), text).expect("write");
        assert_eq!(files_of(&store).len(), 2);

        let pass = Pass::these("journeys", "macos", vec!["n".into()]);
        let tally = store
            .record(&run("c1", vec![], vec![pass]), &never)
            .expect("the pass");
        let confirmed = usize::from(state == State::Open);
        assert_eq!(tally.confirmed.len(), confirmed, "{tally:?}");
        let names: Vec<String> = files_of(&store).into_iter().map(|(name, _)| name).collect();
        assert_eq!(names, [format!("closed/{file}")]);
    }
}

#[test]
fn a_reader_finds_a_record_that_another_process_moves_during_the_read() {
    for (from, to) in [("open", "closed"), ("escalated", "open")] {
        let (_dir, store) = store();
        store
            .record(&run("c0", vec![journey_fault()], vec![]), &never)
            .expect("found");
        let home = store.path("open", ID);
        let (old, new) = (store.path(from, ID), store.path(to, ID));
        std::fs::rename(&home, &old).unwrap_or_else(|e| panic!("{from}: {e}"));

        for reads_before in [0, 1] {
            let mover = || {
                let mut reads = 0;
                let (old, new) = (old.clone(), new.clone());
                move |path: &Path| {
                    if reads == reads_before && old.exists() {
                        std::fs::rename(&old, &new).expect("move");
                    }
                    reads += 1;
                    read(path)
                }
            };
            let one = store.get_by(ID, &mut mover()).expect("get");
            assert_eq!(one.expect("a record").id, ID, "{from}, {reads_before}");
            if new.exists() {
                std::fs::rename(&new, &old).expect("back");
            }
            let all = store.all_by(&mut mover()).expect("all");
            assert_eq!(all.len(), 1, "{from}, {reads_before}");
            if new.exists() {
                std::fs::rename(&new, &old).expect("back");
            }
        }
    }
}

#[test]
fn an_escalated_finding_with_another_output_counts_one_time_after_refused_saves() {
    let seen = |name: &str, output: &str| {
        Observation::new("journeys", Kind::Fault, "macos", name, "x")
            .with_output(vec![output.to_owned()])
    };
    let id = "journeys-a-macos";
    let (_dir, store) = store();
    store
        .record(&run("c1", vec![seen("a", "one")], vec![]), &never)
        .expect("found");
    store.escalate(id, "q", &[], "t").expect("escalate");
    let second = run("c2", vec![seen("a", "two"), seen("b", "x")], vec![]);
    // A folder at the place of the new text refuses the write, also for root.
    let blocked = store.dir.join("open").join("journeys-b-macos.json.new");
    std::fs::create_dir(&blocked).expect("block");
    for _ in 0..2 {
        assert!(store.record(&second, &never).is_err());
    }
    let other = run("c2", vec![seen("c", "x")], vec![]);
    store.record(&other, &never).expect("another part");
    store
        .answer(id, &Decision::Repair, "repair", "t", &Git(Path::new("/")))
        .expect("answer");
    std::fs::remove_dir(&blocked).expect("free");
    store.record(&second, &never).expect("retry");
    let finding = store.need(id).expect("finding");
    assert_eq!((finding.found, finding.state), (2, State::Open));
    assert_eq!(store.need("journeys-b-macos").expect("b").found, 1);
}
