use super::*;

fn git_in(dir: &Path, args: &[&str]) {
    git(dir, args).expect("git");
}

pub(crate) fn clone_and_store() -> (tempfile::TempDir, PathBuf, Store) {
    let dir = tempfile::tempdir().expect("temp");
    let repo = dir.path().join("clone");
    std::fs::create_dir_all(&repo).expect("clone");
    git_in(&repo, &["init", "-q", "-b", "main"]);
    std::fs::write(repo.join("README.md"), "x\n").expect("write");
    git_in(&repo, &["add", "README.md"]);
    git_in(
        &repo,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-q",
            "-m",
            "one",
        ],
    );
    git_in(&repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let store = Store::open(&dir.path().join("state")).expect("store");
    (dir, repo, store)
}

fn df_with(dir: &Path, free_gib: u64) -> String {
    let fake = dir.join(format!("df-{free_gib}"));
    ryn_test_rules::script::write(
        &fake,
        &format!(
            "#!/bin/sh\necho 'Filesystem 1024-blocks Used Available Capacity Mounted on'\n\
             echo 'disk 209715200 0 {} 0% /'\n",
            free_gib * 1024 * 1024
        ),
    );
    fake.to_string_lossy().into_owned()
}

fn closed_machine(dir: &Path) -> (Machine, PathBuf) {
    let calls = dir.join("calls");
    let fake = dir.join("dc-lease");
    ryn_test_rules::script::write(
        &fake,
        &format!(
            "#!/bin/sh\nif [ \"$1\" = status ]; then\n  echo 'readwyn-macos:'\n  \
             echo '  closed since 2026-12-19 08:00:00 UTC (3 min) by user@machine: a test'\n  \
             exit 0\nfi\necho \"$*\" >> {}\n[ \"$1\" = release ] || exit 69\n",
            calls.display()
        ),
    );
    let machine = Machine {
        df: df_with(dir, detectors::HOST_FREE_GIB),
        ..machine(fake.to_string_lossy().into_owned())
    };
    assert!(
        machine.macos_closed.is_some(),
        "{:?}",
        ryn_land::lease::status_line(&fake.to_string_lossy(), macos::MACOS_POOL)
    );
    (machine, calls)
}

fn only_macos() -> Options {
    Options {
        only: Some(vec!["macos".into()]),
        ..Options::default()
    }
}

#[test]
fn a_run_with_the_pool_closed_by_the_owner_records_one_finding_and_claims_no_vm() {
    let (dir, repo, store) = clone_and_store();
    let (machine, calls) = closed_machine(dir.path());
    let report = run_detect(&repo, &store, &only_macos(), &machine).expect("detect");
    let id = "macos-closed-macos-not-run";
    assert_eq!(report.tally.new, [id]);
    assert!(store.dir.join("open").join(format!("{id}.json")).exists());
    let open: Vec<_> = std::fs::read_dir(store.dir.join("open"))
        .expect("open")
        .flatten()
        .map(|e| e.file_name())
        .collect();
    assert_eq!(open.len(), 1, "{open:?}");
    let logs: Vec<_> = std::fs::read_dir(store.dir.join("logs"))
        .expect("logs")
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("macos-"))
        .collect();
    assert!(logs.is_empty(), "{logs:?}");
    assert!(!calls.exists(), "no call of dc-lease");
}

#[test]
fn an_inbox_file_waits_in_the_inbox_until_its_finding_is_saved() {
    let (dir, repo, store) = clone_and_store();
    let (machine, _calls) = closed_machine(dir.path());
    let inbox = store.dir.join("inbox");
    for name in ["a", "b", "c"] {
        std::fs::write(inbox.join(format!("{name}.txt")), "a fault\n").expect("write");
    }
    let damaged = store.dir.join("open").join("owner-b-any.json");
    std::fs::write(&damaged, "no JSON").expect("write");
    let owner = Options {
        only: Some(vec!["owner".into()]),
        ..Options::default()
    };
    let waits = || ["a", "b", "c"].map(|name| inbox.join(format!("{name}.txt")).exists());
    let found = |name: &str| store.need(&format!("owner-{name}-any")).map(|f| f.found);

    let report = run_detect(&repo, &store, &owner, &machine).expect("detect");
    assert!(
        report
            .lines
            .iter()
            .any(|l| l.contains("the record failed") && l.contains("owner-b-any.json")),
        "{:?}",
        report.lines
    );
    assert_eq!(found("a"), Ok(1));
    assert!(found("c").is_err());
    assert_eq!(waits(), [false, true, true]);

    std::fs::remove_file(&damaged).expect("remove");
    run_detect(&repo, &store, &owner, &machine).expect("detect");
    assert_eq!(["a", "b", "c"].map(found), [Ok(1), Ok(1), Ok(1)]);
    assert_eq!(waits(), [false, false, false]);
}

#[test]
fn a_run_after_a_run_that_did_not_end_releases_the_leases_of_its_tree() {
    let (dir, repo, store) = clone_and_store();
    let (machine, calls) = closed_machine(dir.path());
    run_detect(&repo, &store, &only_macos(), &machine).expect("detect");
    let tree = tree_path(&repo, "daily-check").expect("tree");
    let handles = PathBuf::from(
        git(&tree, &["rev-parse", "--path-format=absolute", "--git-dir"]).expect("git dir"),
    )
    .join("dc-lease");
    std::fs::create_dir_all(&handles).expect("handles");
    for pool in [macos::MACOS_POOL, "readwyn-linux"] {
        std::fs::write(handles.join(format!("{pool}.json")), "{}").expect("handle");
    }
    let mark = tree.with_extension("running");
    std::fs::write(&mark, "t on c\n").expect("mark");
    let owner = Options {
        only: Some(vec!["owner".into()]),
        ..Options::default()
    };
    let report = run_detect(&repo, &store, &owner, &machine).expect("detect");
    let calls = std::fs::read_to_string(calls).expect("calls");
    let tree = tree.display();
    assert!(
        calls.contains(&format!("release readwyn-macos --repo {tree}")),
        "{calls}"
    );
    assert!(
        calls.contains(&format!("release readwyn-linux --repo {tree}")),
        "{calls}"
    );
    assert!(!calls.contains("readwyn-linux-desktop"), "{calls}");
    assert!(report.released.contains(&"readwyn-macos".to_owned()));
    let cut = "detect-run-any-not-run";
    assert!(store.dir.join("open").join(format!("{cut}.json")).exists());
    let next = run_detect(&repo, &store, &owner, &machine).expect("detect");
    assert_eq!(next.tally.confirmed, [cut]);
}

#[test]
fn a_second_run_in_the_same_tree_stops_also_with_another_state_folder() {
    let (dir, repo, store) = clone_and_store();
    let (machine, _calls) = closed_machine(dir.path());
    run_detect(&repo, &store, &only_macos(), &machine).expect("detect");
    let lock_path = tree_path(&repo, "daily-check")
        .expect("tree")
        .with_extension("lock");
    let lock = File::create(&lock_path).expect("lock");
    // A child that another test thread starts has a copy of the lock handle of the first run until
    // it starts its program.
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while let Err(e) = lock.try_lock() {
        assert!(std::time::Instant::now() < deadline, "held: {e:?}");
        std::thread::sleep(Duration::from_millis(20));
    }
    let other = Store::open(&dir.path().join("other-state")).expect("store");
    let second = run_detect(&repo, &other, &only_macos(), &machine);
    let error = second.err().expect("the second run stops");
    assert!(error.contains("another tools/repair detect"), "{error}");
}

fn windows_driver(dir: &Path, repo: &Path) -> PathBuf {
    let ran_in = dir.join("windows-ran-in");
    let wrapper = repo.join("tools").join("readwyn-windows");
    std::fs::create_dir_all(wrapper.parent().expect("tools")).expect("tools");
    ryn_test_rules::script::write(
        &wrapper,
        &format!("#!/bin/sh\npwd -P > '{}'\nexit 1\n", ran_in.display()),
    );
    git_in(repo, &["add", "tools/readwyn-windows"]);
    git_in(
        repo,
        &[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "commit",
            "-q",
            "-m",
            "driver",
        ],
    );
    git_in(repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    ran_in
}

fn only_windows_clippy() -> Options {
    Options {
        only: Some(only("windows-clippy").expect("a detector")),
        ..Options::default()
    }
}

#[test]
fn a_run_of_windows_clippy_runs_the_driver_in_the_tree_of_the_run_and_records_its_finding() {
    let (dir, repo, store) = clone_and_store();
    let ran_in = windows_driver(dir.path(), &repo);
    let (machine, _calls) = closed_machine(dir.path());
    run_detect(&repo, &store, &only_windows_clippy(), &machine).expect("detect");
    let tree = tree_path(&repo, "daily-check")
        .expect("tree")
        .canonicalize()
        .expect("the tree of the run");
    let ran_in = std::fs::read_to_string(&ran_in).expect("the driver ran");
    assert_eq!(ran_in.trim(), tree.display().to_string());
    assert!(
        store
            .dir
            .join("open")
            .join("windows-clippy-run-windows-not-run.json")
            .exists()
    );
}

#[test]
fn a_run_on_a_host_with_a_full_disk_does_not_run_the_driver_of_windows_clippy() {
    let (dir, repo, store) = clone_and_store();
    let ran_in = windows_driver(dir.path(), &repo);
    let (machine, _calls) = closed_machine(dir.path());
    let machine = Machine {
        df: df_with(dir.path(), detectors::HOST_FREE_GIB - 1),
        ..machine
    };
    run_detect(&repo, &store, &only_windows_clippy(), &machine).expect("detect");
    assert!(!ran_in.exists(), "the driver ran");
    let finding = store
        .dir
        .join("open")
        .join("windows-clippy-run-windows-not-run.json");
    let finding = std::fs::read_to_string(finding).expect("the finding");
    let why = format!(
        "the disk of the host has {} GiB free",
        detectors::HOST_FREE_GIB - 1
    );
    assert!(finding.contains(&why), "{finding}");
}

#[test]
fn the_report_names_each_list_of_the_tally_on_its_own_line() {
    let part = |n: u8| {
        let one = |id: &str| vec![format!("{id}{n}")];
        Tally {
            new: one("new"),
            again: one("again"),
            failed_repairs: one("a"),
            confirmed: one("confirmed"),
            named_landings: one("b"),
            kept: one("c"),
            kept_changed: one("e"),
            carried_confirmed: one("f (carried by g)"),
        }
    };
    let mut tally = part(1);
    tally.extend(part(2));
    let report = Report {
        commit: "c1".into(),
        tally,
        lines: vec!["owner any: ran in 0 s".into()],
        released: Vec::new(),
        carried: vec!["carried: f: run this".into()],
        seconds: 3,
    };
    let lines = report.lines();
    for line in [
        "the detectors of c1:",
        "  owner any: ran in 0 s",
        "new findings: new1, new2",
        "found again: again1, again2",
        "landed repairs whose fault came back: a1, a2",
        "fixes that the owner named, whose fault came back: b1, b2",
        "confirmed: confirmed1, confirmed2",
        "found again, kept by the owner: c1, c2",
        "kept by the owner, but the fault changed (escalated again): e1, e2",
        "confirmed while carried (no answer needed): f (carried by g)1, f (carried by g)2",
        "leases released: none",
        "carried findings whose carrier ended:",
        "  carried: f: run this",
        "3 s in all",
    ] {
        assert!(lines.contains(&line.to_owned()), "{line}\n{lines:?}");
    }
}

pub(crate) fn land(repo: &Path, subject: &str) -> String {
    let id = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let words = [&id[..], &["commit", "-q", "--allow-empty", "-m", subject]].concat();
    git_in(repo, &words);
    git_in(repo, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git(repo, &["rev-parse", "--short=10", "HEAD"]).expect("hash")
}

pub(crate) fn fast_import(repo: &Path, stream: &str) {
    use std::io::Write;
    let mut import = std::process::Command::new("git")
        .args(["fast-import", "--quiet"])
        .current_dir(repo)
        .stdin(std::process::Stdio::piped())
        .spawn()
        .expect("fast-import");
    let mut stdin = import.stdin.take().expect("stdin");
    stdin.write_all(stream.as_bytes()).expect("stream");
    drop(stdin);
    assert!(import.wait().expect("wait").success(), "fast-import");
}

fn land_21_more(repo: &Path) {
    let commit = "commit refs/heads/main\ncommitter t <t@t> 1800000000 +0000\n\
                  data <<END\nlanded  x\nEND\n";
    let first = format!("{commit}from refs/heads/main^0\n\n");
    fast_import(repo, &(first + &format!("{commit}\n").repeat(20)));
    git_in(repo, &["update-ref", "refs/remotes/origin/main", "main"]);
}

fn land_stand_in(repo: &Path, repaired: bool) {
    let wrapper = repo.join("tools").join("land");
    std::fs::create_dir_all(wrapper.parent().expect("tools")).expect("tools");
    let edit = if repaired { "s/no record/landed/" } else { "" };
    ryn_test_rules::script::write(
        &wrapper,
        &format!(
            "#!/bin/sh\ntext=$(git log --first-parent --abbrev=10 --format='%h %s' \"$2\" | \
             sed '{edit}')\necho \"$text\"\ncase \"$text\" in *'no record'*) exit 1;; esac\n"
        ),
    );
    git_in(repo, &["add", "tools/land"]);
    land(repo, "landed  the tool");
}

fn only_land_check() -> Options {
    Options {
        only: Some(vec!["land-check".into()]),
        ..Options::default()
    }
}

#[test]
fn land_check_reads_each_landing_after_its_last_run() {
    use crate::finding::State;
    let (dir, repo, store) = clone_and_store();
    let (machine, _calls) = closed_machine(dir.path());
    land_stand_in(&repo, false);
    run_detect(&repo, &store, &only_land_check(), &machine).expect("detect");
    let bad = land(&repo, "no record  the merge button");
    let id = format!("land-check-{bad}-any");
    for run in 1..=2 {
        land_21_more(&repo);
        run_detect(&repo, &store, &only_land_check(), &machine).expect("detect");
        let state = store.need(&id).expect("the commit without a record").state;
        assert_eq!(state, State::Open, "run {run}");
    }
}

#[test]
fn land_check_reads_the_commit_of_a_landed_repair_again() {
    use crate::finding::State;
    let (dir, repo, store) = clone_and_store();
    let (machine, _calls) = closed_machine(dir.path());
    land_stand_in(&repo, false);
    for repaired in [false, true] {
        let bad = land(&repo, "no record  x");
        run_detect(&repo, &store, &only_land_check(), &machine).expect("detect");
        let id = format!("land-check-{bad}-any");
        store
            .start(&id, &format!("repair/{id}"), "t")
            .expect("start");
        land_stand_in(&repo, repaired);
        let fix = git(&repo, &["rev-parse", "HEAD"]).expect("fix");
        store
            .landed(&id, &fix, "t", &|_| Ok(crate::store::Changes::default()))
            .expect("landed");
        land_21_more(&repo);
        run_detect(&repo, &store, &only_land_check(), &machine).expect("detect");
        let state = if repaired {
            State::Confirmed
        } else {
            State::Open
        };
        assert_eq!(store.need(&id).expect("finding").state, state);
    }
}

#[test]
fn a_part_whose_result_the_store_did_not_take_stays_a_part_without_a_result() {
    let (dir, repo, store) = clone_and_store();
    let (machine, _calls) = closed_machine(dir.path());
    let broken = store.dir.join("open").join("broken.json");
    std::fs::write(&broken, "{").expect("broken");
    let report = run_detect(&repo, &store, &only_macos(), &machine).expect("detect");
    let part = "macos-clippy macos clippy";
    assert!(
        report.lines.iter().any(|l| l.contains(part)),
        "{:?}",
        report.lines
    );
    let named = |lines: Vec<String>| lines.iter().any(|l| l.contains(part));
    assert!(named(cut_lines(&repo)));
    std::fs::remove_file(&broken).expect("remove");
    run_detect(&repo, &store, &only_macos(), &machine).expect("detect");
    assert!(named(
        store
            .need("detect-run-any-not-run")
            .expect("finding")
            .output
    ));
    assert!(cut_lines(&repo).is_empty());
}

#[test]
fn a_result_that_the_store_refused_is_saved_when_the_store_works_again() {
    use crate::finding::{Kind, Observation};
    let (dir, repo, store) = clone_and_store();
    let mark = dir.path().join("x.running");
    let part = |name: &str| format!("journeys macos {name}");
    let recorder = Recorder {
        store: &store,
        tree: &repo,
        commit: "c1",
        now: "t1".into(),
        sums: Mutex::default(),
        mark: Mark::new(mark.clone(), "t1 on c1".into(), vec![part("a"), part("b")]),
        unsaved: Mutex::default(),
    };
    let fault = |name: &str| Outcome {
        found: vec![Observation::new(
            "journeys",
            Kind::Fault,
            "macos",
            name,
            "x",
        )],
        ..Outcome::default()
    };
    let broken = store.dir.join("open").join("broken.json");
    std::fs::write(&broken, "{").expect("broken");
    recorder.end(&[part("a")], fault("a"));
    recorder.end(&[part("a"), part("b")], fault("b"));
    assert_eq!(recorder.mark.finish(), [part("a"), part("b")]);
    std::fs::remove_file(&broken).expect("remove");
    recorder.save_again();
    for id in ["journeys-a-macos", "journeys-b-macos"] {
        assert_eq!(store.need(id).expect("saved").found, 1, "{id}");
    }
    assert!(recorder.mark.finish().is_empty());
    assert!(!mark.exists());
}

#[test]
fn a_repair_fails_only_if_a_fetch_shows_that_main_does_not_hold_its_landing() {
    use crate::finding::State;
    let (dir, repo, store) = clone_and_store();
    let (machine, _calls) = closed_machine(dir.path());
    land_stand_in(&repo, false);
    let origin = dir.path().join("origin");
    let path = origin.to_string_lossy().into_owned();
    git_in(&repo, &["init", "-q", "--bare", "-b", "main", &path]);
    let push = |main: &str| {
        let refs = format!("{main}:refs/heads/main");
        git_in(&repo, &["push", "-q", "-f", &path, &refs]);
    };
    let bad = land(&repo, "no record  x");
    let old = git(&repo, &["rev-parse", "HEAD"]).expect("old");
    let on_side = |subject: &str| {
        let landing = land(&repo, subject);
        git_in(&repo, &["reset", "-q", "--hard", &old]);
        git_in(&repo, &["update-ref", "refs/remotes/origin/main", &old]);
        landing
    };
    run_detect(&repo, &store, &only_land_check(), &machine).expect("detect");
    let id = format!("land-check-{bad}-any");
    let branch = format!("repair/{id}");
    let none = |_: &str| Ok(crate::store::Changes::default());
    let options = Options {
        commit: Some(old.clone()),
        ..only_land_check()
    };
    let find = || {
        run_detect(&repo, &store, &options, &machine).expect("detect");
        store.need(&id).expect("finding").state
    };

    let landing = on_side("landed  the repair");
    store.start(&id, &branch, "t").expect("start");
    store.landed(&id, &landing, "t", &none).expect("landed");
    assert_eq!(find(), State::Landed, "no fetch is possible");

    git_in(&repo, &["remote", "add", "origin", &path]);
    push(&landing);
    assert_eq!(find(), State::Landed, "the fetched main holds the landing");

    push(&old);
    git_in(&repo, &["update-ref", "refs/remotes/origin/main", &old]);
    assert_eq!(find(), State::Open, "the fetched main does not hold it");
}

#[test]
fn a_run_makes_its_tree_again_after_a_person_deleted_the_folder() {
    let (_dir, repo, _store) = clone_and_store();
    let tree = tree_at(&repo, "tree", "HEAD").expect("the first tree");
    std::fs::remove_dir_all(&tree).expect("delete");
    let again = tree_at(&repo, "tree", "HEAD").expect("the tree again");
    assert!(again.join("README.md").exists());
}
