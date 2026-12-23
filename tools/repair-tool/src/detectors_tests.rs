use super::*;

pub(crate) fn context(state: &Path) -> Context {
    Context {
        tree: state.to_owned(),
        commit: "c1".into(),
        logs: state.join("logs"),
        state: state.to_owned(),
        mac_wait: Duration::from_secs(1),
        macos_closed: None,
        dc_lease: "dc-lease".into(),
        now: time::macros::datetime!(2026-12-18 02:30 UTC),
        started: std::time::Instant::now(),
    }
}

#[test]
fn an_inbox_file_becomes_a_finding_of_the_owner_and_moves_to_read() {
    let dir = tempfile::tempdir().expect("temp");
    let inbox = dir.path().join("inbox");
    std::fs::create_dir_all(&inbox).expect("inbox");
    std::fs::write(
        inbox.join("slow-start.txt"),
        "The app takes 9 s to start.\n",
    )
    .expect("write");
    std::fs::write(inbox.join(".hidden"), "x").expect("write");
    let outcome = owner(&context(dir.path()));
    assert_eq!(outcome.found.len(), 1);
    let seen = &outcome.found[0];
    assert_eq!(seen.id(), "owner-slow-start-any");
    assert_eq!(seen.output, ["The app takes 9 s to start."]);
    assert!(!inbox.join("slow-start.txt").exists());
    assert!(inbox.join("read/slow-start.txt").exists());
}

#[test]
fn a_run_of_owner_passes_each_finding_of_owner_so_that_a_landed_one_is_confirmed() {
    let dir = tempfile::tempdir().expect("temp");
    let outcome = owner(&context(dir.path()));
    assert!(outcome.found.is_empty());
    assert_eq!(outcome.passed, [crate::store::Pass::all("owner", "any")]);
}

/// Runs `owner` on the inbox of `store`, and records the outcome.
fn record_owner(store: &crate::store::Store, now: &str) -> crate::store::Tally {
    let outcome = owner(&context(&store.dir));
    let run = crate::store::Run {
        main: "c2".into(),
        now: now.into(),
        found: outcome.found,
        passed: outcome.passed,
    };
    store.record(&run, &|_, _| true).expect("record")
}

/// The text of each finding of `store`.
fn texts(store: &crate::store::Store) -> Vec<String> {
    let all = store.all().expect("all");
    let mut texts: Vec<String> = all.iter().map(|f| f.output.join("\n")).collect();
    texts.sort();
    texts
}

#[test]
fn each_inbox_file_gives_its_own_finding_whatever_its_name() {
    for names in [
        ["a b.txt", "a-b.md"],
        ["a-b.txt", "A B.txt"],
        ["மெதுவான தொடக்கம்.txt", "本が開かない.txt"],
    ] {
        let (_dir, store) = store_with(vec![]);
        let inbox = store.dir.join("inbox");
        std::fs::write(inbox.join(names[0]), "first fault\n").expect("write");
        std::fs::write(inbox.join(names[1]), "second fault\n").expect("write");
        record_owner(&store, "t2");
        assert_eq!(texts(&store), ["first fault", "second fault"], "{names:?}");
    }
}

#[test]
fn a_second_fault_in_a_file_of_the_same_name_does_not_replace_a_fault_in_repair() {
    let (_dir, store) = store_with(vec![]);
    let file = store.dir.join("inbox/slow-start.txt");
    let id = "owner-slow-start-any";
    std::fs::write(&file, "first fault\n").expect("write");
    record_owner(&store, "t2");
    store
        .start(id, &format!("repair/{id}"), "t3")
        .expect("start");
    std::fs::write(&file, "second fault\n").expect("write");
    record_owner(&store, "t4");
    assert_eq!(texts(&store), ["first fault", "second fault"]);
    assert_eq!(store.need(id).expect("first").output, ["first fault"]);
    let mut kept: Vec<String> = std::fs::read_dir(store.dir.join("inbox/read"))
        .expect("read")
        .flatten()
        .map(|e| std::fs::read_to_string(e.path()).expect("text"))
        .collect();
    kept.sort();
    assert_eq!(kept, ["first fault\n", "second fault\n"]);
}

#[test]
fn a_file_with_the_name_of_a_landed_fault_finds_it_again_and_keeps_the_first_text() {
    let (_dir, store) = store_with(vec![]);
    let file = store.dir.join("inbox/slow-start.txt");
    let id = "owner-slow-start-any";
    std::fs::write(&file, "first text\n").expect("write");
    record_owner(&store, "t2");
    store
        .start(id, &format!("repair/{id}"), "t3")
        .expect("start");
    let changes = crate::store::Changes {
        files: vec!["a_tests.rs".into()],
    };
    store
        .landed(id, "l1", "t3", &|_| Ok(changes.clone()))
        .expect("landed");
    std::fs::write(&file, "it is back\n").expect("write");
    let tally = record_owner(&store, "t4");
    assert_eq!(tally.failed_repairs, [id], "{tally:?}");
    let finding = store.need(id).expect("again");
    assert_eq!(finding.output, ["it is back"]);
    assert!(
        finding.notes.iter().any(|n| n.contains("first text")),
        "{:?}",
        finding.notes
    );
}

#[test]
fn an_inbox_file_that_is_not_utf_8_becomes_a_finding() {
    let (_dir, store) = store_with(vec![]);
    let inbox = store.dir.join("inbox");
    std::fs::write(inbox.join("latin.txt"), b"caf\xe9 crashes\n").expect("write");
    let utf16 = |text: &str, bytes: fn(u16) -> [u8; 2]| -> Vec<u8> {
        text.encode_utf16().flat_map(bytes).collect()
    };
    let little = utf16("\u{feff}the café closes\r\n", u16::to_le_bytes);
    std::fs::write(inbox.join("little.txt"), little).expect("write");
    let big = utf16("\u{feff}the café is slow\r\n", u16::to_be_bytes);
    std::fs::write(inbox.join("big.txt"), big).expect("write");
    record_owner(&store, "t2");
    assert_eq!(
        texts(&store),
        ["caf\u{fffd} crashes", "the café closes", "the café is slow"]
    );
}

#[test]
fn an_inbox_file_that_does_not_read_is_named_and_waits_in_the_inbox() {
    let (_dir, store) = store_with(vec![]);
    let file = store.dir.join("inbox/slow-start.txt");
    // A link without its file does not read, whoever runs the test.
    std::os::unix::fs::symlink(store.dir.join("away.txt"), &file).expect("link");
    let outcome = owner(&context(&store.dir));
    assert!(
        outcome.lines.iter().any(|l| l.contains("slow-start.txt")),
        "{:?}",
        outcome.lines
    );
    record_owner(&store, "t2");
    let id = "owner-slow-start-any-not-run";
    assert_eq!(state_of(&store, id), crate::finding::State::Open);
    assert!(file.symlink_metadata().is_ok());
    std::fs::write(store.dir.join("away.txt"), "it takes 9 s\n").expect("write");
    let tally = record_owner(&store, "t3");
    assert_eq!(tally.new, ["owner-slow-start-any"]);
    assert_eq!(tally.confirmed, [id]);
}

#[test]
fn an_inbox_or_a_log_of_the_landings_that_does_not_read_is_no_pass() {
    let dir = tempfile::tempdir().expect("temp");
    std::fs::write(dir.path().join("inbox"), "a file, not a folder").expect("write");
    std::fs::create_dir(dir.path().join("landings.log")).expect("folder");
    let context = context(dir.path());
    for (outcome, id) in [
        (owner(&context), "owner-inbox-any-not-run"),
        (landings(&context), "landings-run-linux-not-run"),
    ] {
        let found: Vec<String> = outcome.found.iter().map(Observation::id).collect();
        assert_eq!(found, [id]);
        assert!(outcome.passed.is_empty(), "{:?}", outcome.passed);
    }
}

#[test]
fn a_test_that_failed_in_the_gates_of_two_branches_is_unstable() {
    let dir = tempfile::tempdir().expect("temp");
    let log = "\
2026-12-17T10:00:00Z\tsid/a\tt1\tfail\tnextest\tryn-a::checks t;ryn-b u\tpass
2026-12-17T11:00:00Z\tsid/a\tt2\tfail\tnextest\tryn-a::checks t\tpass
2026-12-17T12:00:00Z\tsid/b\tt3\tfail\tnextest\tryn-a::checks t\tnot-checked: the VM did not answer
2026-12-01T12:00:00Z\tsid/c\tt4\tfail\tnextest\tryn-b u\tpass
";
    std::fs::write(dir.path().join("landings.log"), log).expect("write");
    let outcome = landings(&context(dir.path()));
    assert_eq!(outcome.found.len(), 1, "{:?}", outcome.found);
    let seen = &outcome.found[0];
    assert_eq!(seen.kind, Kind::Unstable);
    assert_eq!(seen.name, "ryn-a::checks t");
    assert_eq!(seen.output.len(), 2);
}

#[test]
fn a_journey_that_passed_at_its_second_run_in_a_landing_is_unstable() {
    let dir = tempfile::tempdir().expect("temp");
    let log = "\
2026-12-17T10:00:00Z\tsid/a\tt1\tpass\t-\t-\tpass\tpass
2026-12-17T11:00:00Z\tsid/a\tt2\tpass\t-\t-\tpass\tpass: passed at the second run; the first run: gate-1: FAIL gate at step \"see the same page\"
2026-12-17T12:00:00Z\tsid/b\tt3\tpass\t-\t-\tpass\tnot-checked: no free slot
2026-12-17T13:00:00Z\tsid/c\tt4\tpass\t-\t-\tpass
";
    std::fs::write(dir.path().join("landings.log"), log).expect("write");
    let outcome = landings(&context(dir.path()));
    assert_eq!(outcome.found.len(), 1, "{:?}", outcome.found);
    let seen = &outcome.found[0];
    assert_eq!(seen.kind, Kind::Unstable);
    assert_eq!(seen.name, "journey-gate");
    assert_eq!(seen.output.len(), 1);
    assert!(seen.output[0].contains("sid/a t2"), "{:?}", seen.output);
    assert!(
        seen.output[0].contains("see the same page"),
        "{:?}",
        seen.output
    );
}

#[test]
fn a_full_host_disk_gives_not_run_findings_of_each_build_detector() {
    let dir = tempfile::tempdir().expect("temp");
    let context = context(dir.path());
    let why = Some("the disk of the host has 3 GiB free");
    let mut outcome = gate(&context, why);
    outcome.join(journeys(&context, "linux", why, &|_| JOURNEYS_LIMIT));
    let ids: Vec<String> = outcome.found.iter().map(Observation::id).collect();
    assert_eq!(
        ids,
        ["gate-run-linux-not-run", "journeys-run-linux-not-run",]
    );
    assert!(outcome.found.iter().all(|f| f.kind == Kind::NotRun));
    assert!(outcome.passed.is_empty());
}

#[test]
fn each_step_of_the_gate_requires_all_tests_as_tools_land_does() {
    let words = require_all(&["cargo", "nextest", "run"]);
    assert_eq!(
        words,
        ["env", "RYN_REQUIRE_ALL=1", "cargo", "nextest", "run"]
    );
    assert_eq!(
        REQUIRE_ALL,
        format!("{}=1", ryn_test_rules::REQUIRE_ALL),
        "the variable of ryn-test-rules"
    );
}

#[test]
fn landings_in_a_row_that_did_not_reach_the_macos_vm_give_one_finding_of_the_vm() {
    let row: Vec<String> = (0..3)
        .map(|i| format!("macOS not checked: c{i}  Land x  t: macos not-checked 600 s (the macOS VM did not answer: it passed its time limit)"))
        .collect();
    let finding = vm_finding(&row, "tools/land check").expect("finding");
    assert_eq!(finding.id(), "land-check-vm-does-not-answer-macos-not-run");
    assert_eq!(finding.cause, Some(crate::finding::Cause::Machine));
    assert!(
        finding.output[0].contains("the macOS VM does not answer"),
        "{:?}",
        finding.output
    );
    assert!(vm_finding(&row[..2], "tools/land check").is_none());
}

/// The ids of the findings of `land_check` with a stand-in `tools/land` that prints the
/// landings `(commit, line)`, newest first, and the line `macOS not checked` of each landing
/// whose line says so.
fn land_check_ids(landings: &[(&str, &str)]) -> Vec<String> {
    let dir = tempfile::tempdir().expect("temp");
    std::fs::create_dir_all(dir.path().join("logs")).expect("logs");
    std::fs::create_dir_all(dir.path().join("tools")).expect("tools");
    let reason = "macos not-checked 600 s (the macOS VM did not answer: it passed its time limit)";
    let mut output = String::new();
    for (commit, line) in landings {
        output.push_str(&format!("{commit} {line}  Land x\n"));
    }
    for (commit, line) in landings {
        if line.contains("macOS not checked") {
            output.push_str(&format!(
                "macOS not checked: {commit}  Land x  t: {reason}\n"
            ));
        }
    }
    let land = dir.path().join("tools/land");
    ryn_test_rules::script::write(&land, &format!("#!/bin/sh\ncat <<'END'\n{output}END\n"));
    let outcome = land_check(&context(dir.path()));
    outcome.found.iter().map(Observation::id).collect()
}

const VM_FINDING: &str = "land-check-vm-does-not-answer-macos-not-run";
const NOT_CHECKED: &str = "landed (macOS not checked)";

#[test]
fn land_check_files_the_finding_of_a_macos_vm_that_does_not_answer() {
    let ids = land_check_ids(&[
        ("aaaa000001", NOT_CHECKED),
        ("aaaa000002", NOT_CHECKED),
        ("aaaa000003", NOT_CHECKED),
    ]);
    assert!(ids.contains(&VM_FINDING.to_owned()), "{ids:?}");
}

#[test]
fn a_landing_of_documents_only_does_not_end_the_row_of_a_vm_that_does_not_answer() {
    // Newest first: did not answer, skipped, did not answer, did not answer.
    let ids = land_check_ids(&[
        ("aaaa000001", NOT_CHECKED),
        ("aaaa000002", "landed (documents only)"),
        ("aaaa000003", NOT_CHECKED),
        ("aaaa000004", NOT_CHECKED),
    ]);
    assert!(ids.contains(&VM_FINDING.to_owned()), "{ids:?}");
    // A skipped check is not one of the 3, and a check that passed ends the row.
    let ids = land_check_ids(&[
        ("aaaa000001", NOT_CHECKED),
        ("aaaa000002", "landed (documents only)"),
        ("aaaa000003", NOT_CHECKED),
        ("aaaa000004", "landed"),
        ("aaaa000005", NOT_CHECKED),
    ]);
    assert!(!ids.contains(&VM_FINDING.to_owned()), "{ids:?}");
}

#[test]
fn a_landing_before_the_last_20_is_not_in_the_window_of_the_macos_check() {
    let commits: Vec<String> = (0..23).map(|n| format!("aaaa{n:06}")).collect();
    let landings: Vec<(&str, &str)> = commits
        .iter()
        .enumerate()
        .map(|(n, commit)| (commit.as_str(), if n < 20 { "landed" } else { NOT_CHECKED }))
        .collect();
    assert_eq!(land_check_ids(&landings), Vec::<String>::new());
}

const JOURNEY_NOT_CHECKED: &str = "journey-not-checked";

/// [`land_check_ids`] with the line `journey not checked` of each landing whose line is
/// [`JOURNEY_NOT_CHECKED`].
fn land_check_journey_ids(landings: &[(&str, &str)]) -> Vec<String> {
    let dir = tempfile::tempdir().expect("temp");
    std::fs::create_dir_all(dir.path().join("logs")).expect("logs");
    std::fs::create_dir_all(dir.path().join("tools")).expect("tools");
    let mut output = String::new();
    for (commit, line) in landings {
        let shown = if *line == JOURNEY_NOT_CHECKED {
            "landed (journey not checked)"
        } else {
            line
        };
        output.push_str(&format!("{commit} {shown}  Land x\n"));
    }
    for (commit, line) in landings {
        if *line == JOURNEY_NOT_CHECKED {
            output.push_str(&format!(
                "journey not checked: {commit}  Land x  t: journey not-checked 600 s (no free \
                 slot of readwyn-linux-desktop within 600 s)\n"
            ));
        }
    }
    let land = dir.path().join("tools/land");
    ryn_test_rules::script::write(&land, &format!("#!/bin/sh\ncat <<'END'\n{output}END\n"));
    let outcome = land_check(&context(dir.path()));
    outcome.found.iter().map(Observation::id).collect()
}

#[test]
fn three_landings_without_a_journey_give_a_finding_and_two_do_not() {
    let finding = "land-check-journey-check-linux-not-run".to_owned();
    let ids = land_check_journey_ids(&[
        ("aaaa000001", JOURNEY_NOT_CHECKED),
        ("aaaa000002", "landed"),
        ("aaaa000003", JOURNEY_NOT_CHECKED),
        ("aaaa000004", JOURNEY_NOT_CHECKED),
    ]);
    assert!(ids.contains(&finding), "{ids:?}");
    let ids = land_check_journey_ids(&[
        ("aaaa000001", JOURNEY_NOT_CHECKED),
        ("aaaa000002", "landed"),
        ("aaaa000003", JOURNEY_NOT_CHECKED),
    ]);
    assert!(!ids.contains(&finding), "{ids:?}");
}

/// A landing whose journey did not run gets it on the head of `main` in the next run: the
/// detector `journeys-linux` names no journey, so each journey of the list runs, and the
/// journey of the landings is one of them.
#[test]
fn the_linux_journeys_of_each_run_include_the_journey_of_the_landings() {
    let Some(root) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    let words = journeys_words("linux");
    assert_eq!(words[words.len() - 2..], ["run", "linux"], "{words:?}");
    let file = root
        .join("tools/journeys/journeys")
        .join(format!("{}.json", ryn_land::journey::JOURNEY));
    assert!(file.exists(), "{}", file.display());
    // The daily run names no detector: each detector runs, also `journeys-linux`.
    assert!(crate::detect::Options::default().only.is_none());
    assert!(crate::detect::DETECTORS.contains(&"journeys-linux"));
}

fn ended(status: Option<i32>, timed_out: bool) -> Ended {
    Ended {
        text: String::new(),
        status,
        timed_out,
        error: None,
        seconds: 1,
        log: PathBuf::from("x.log"),
    }
}

/// A store in a temporary folder that holds `seen`, found on the commit `c1`.
fn store_with(seen: Vec<Observation>) -> (tempfile::TempDir, crate::store::Store) {
    let dir = tempfile::tempdir().expect("temp");
    let store = crate::store::Store::open(dir.path()).expect("store");
    let first = crate::store::Run {
        main: "c1".into(),
        now: "t1".into(),
        found: seen,
        passed: vec![],
    };
    store.record(&first, &|_, _| false).expect("found");
    (dir, store)
}

/// A tree with the journey files `names` (`tools/journeys/journeys/<name>.json`).
fn tree_with_journeys(names: &[&str]) -> tempfile::TempDir {
    let tree = tempfile::tempdir().expect("temp");
    let folder = tree.path().join("tools/journeys/journeys");
    std::fs::create_dir_all(&folder).expect("folder");
    for name in names {
        std::fs::write(folder.join(format!("{name}.json")), "{}").expect("write");
    }
    tree
}

/// The text of `ryn-journeys list` for the journeys `(id, about)`, in the form of `list` in
/// tools/journeys/src/main.rs: `<id>: <about>`, the numbered steps, and the faults. The
/// build of `cargo run -q` prints a warning of the compiler before it.
fn list_text(journeys: &[(&str, &str)]) -> String {
    let mut text = "warning: use of deprecated method `fetch_update`\n\
                    help: replace the use of the deprecated method\n\n"
        .to_owned();
    for (id, about) in journeys {
        text.push_str(&format!(
            "{id}: {about}\n  1. start\n  2. quit\n  fault K: K after \"start\"\n"
        ));
    }
    text
}

/// Records in `store` a run of the Linux journeys `gate`, `navigate`, and `listen` on the
/// commit `c2` that printed `text`. The IDs come through `parse::journey_ids` from a list
/// that passed, and they are the journey files of the tree: a whole list. `holds` says if
/// `c2` holds each landing.
fn record_journeys_run(
    store: &crate::store::Store,
    text: &str,
    ended: Ended,
    holds: bool,
) -> crate::store::Tally {
    let tree = tree_with_journeys(&["gate", "navigate", "listen"]);
    let list = list_text(&[("gate", "Add."), ("navigate", "Go."), ("listen", "Hear.")]);
    let ids = parse::journey_ids(&list);
    assert_eq!(ids, ["gate", "navigate", "listen"]);
    let list = list_of(true, &ids, tree.path());
    assert!(matches!(list, List::Whole(_)));
    record_run_of_list(store, list, text, ended, holds)
}

/// Records in `store` a run of the Linux journeys of `list` on the commit `c2`, as
/// [`record_journeys_run`] does.
fn record_run_of_list(
    store: &crate::store::Store,
    list: List,
    text: &str,
    ended: Ended,
    holds: bool,
) -> crate::store::Tally {
    let ended = Ended {
        text: text.into(),
        ..ended
    };
    let command = "cargo run -p ryn-journeys -- run linux";
    let outcome = journeys_ran(
        Outcome::default(),
        "linux",
        command,
        list,
        &ended,
        JOURNEYS_LIMIT,
    );
    let second = crate::store::Run {
        main: "c2".into(),
        now: "t2".into(),
        found: outcome.found,
        passed: outcome.passed,
    };
    store.record(&second, &|_, _| holds).expect("ran")
}

fn journey_fault(system: &str, name: &str) -> Observation {
    Observation::new("journeys", Kind::Fault, system, name, "x")
}

fn journey_not_run(system: &str, name: &str) -> Observation {
    let why = Why::repository("the run printed no line for this journey");
    Observation::not_run("journeys", system, name, "x", &why)
}

fn state_of(store: &crate::store::Store, id: &str) -> crate::finding::State {
    store.need(id).expect("finding").state
}

/// Lands a repair of the finding `id` as the commit `l1`.
fn land(store: &crate::store::Store, id: &str) {
    store
        .start(id, &format!("repair/{id}"), "t")
        .expect("start");
    store
        .landed(id, "l1", "t", &|_| Ok(crate::store::Changes::default()))
        .expect("landed");
}

/// `gate` and `navigate` passed; the run stopped at its limit before `listen`.
const STOPPED_BEFORE_LISTEN: &str = "gate-1: PASS gate\nnavigate-1: PASS navigate\n";

#[test]
fn a_journeys_run_closes_the_not_run_finding_of_a_name_that_is_no_journey() {
    // An old daily check took the lines `warning: ...` and `help: ...` of the compiler for
    // journeys. The repair of `help` landed. The whole list of today has neither name.
    let (_dir, store) = store_with(vec![
        journey_not_run("linux", "warning"),
        journey_not_run("linux", "help"),
    ]);
    land(&store, "journeys-help-linux-not-run");
    let text = "gate-1: PASS gate\nnavigate-1: FAIL navigate at step \"find\"\n\
                listen-1: PASS listen\n";
    let tally = record_journeys_run(&store, text, ended(Some(1), false), true);
    assert_eq!(tally.new, ["journeys-navigate-linux"]);
    assert_eq!(
        tally.confirmed,
        [
            "journeys-help-linux-not-run",
            "journeys-warning-linux-not-run"
        ]
    );
}

#[test]
fn a_cut_list_keeps_each_finding_of_a_journey_after_the_cut_that_the_run_did_not_reach() {
    // `ryn-journeys list` stopped after `gate` at a journey that does not read; `run` ran
    // `gate` and stopped at its limit before the other journeys.
    let (_dir, store) = store_with(vec![
        journey_fault("linux", "listen"),
        journey_fault("linux", "navigate"),
        journey_not_run("linux", "offline"),
    ]);
    land(&store, "journeys-navigate-linux");
    let ids = ["gate".to_owned()];
    let text = "gate-1: PASS gate\n";
    let tally = record_run_of_list(&store, List::Cut(&ids), text, ended(None, true), true);
    assert!(tally.confirmed.is_empty(), "{tally:?}");
    use crate::finding::State;
    assert_eq!(state_of(&store, "journeys-listen-linux"), State::Open);
    assert_eq!(state_of(&store, "journeys-navigate-linux"), State::Landed);
    assert_eq!(
        state_of(&store, "journeys-offline-linux-not-run"),
        State::Open
    );
}

#[test]
fn a_list_that_passed_and_hides_a_journey_file_keeps_the_findings_of_that_journey() {
    // The `about` of `comic-pdf` has a line break: `list` passes, but `journey_ids` reads
    // `Then` in place of `comic-pdf`. The run stopped at its limit after `calibre-import`.
    let tree = tree_with_journeys(&["calibre-import", "comic-pdf", "gate"]);
    let text = list_text(&[
        ("calibre-import", "Import."),
        ("comic-pdf", "Read a CBZ comic and a PDF.\nThen: turn pages"),
        ("gate", "Add."),
    ]);
    let ids = parse::journey_ids(&text);
    assert_eq!(ids, ["calibre-import", "Then", "gate"]);
    let (_dir, store) = store_with(vec![
        journey_fault("linux", "comic-pdf"),
        journey_not_run("linux", "warning"),
    ]);
    let list = list_of(true, &ids, tree.path());
    let run = "calibre-import-1: PASS calibre-import\n";
    let tally = record_run_of_list(&store, list, run, ended(None, true), true);
    assert!(tally.confirmed.is_empty(), "{tally:?}");
    use crate::finding::State;
    assert_eq!(state_of(&store, "journeys-comic-pdf-linux"), State::Open);
    assert!(matches!(list_of(true, &ids, tree.path()), List::Cut(_)));
}

#[test]
fn a_list_that_passed_with_no_id_closes_no_finding_of_a_journey() {
    // A new form of the text of `list` (no `  1. `): the list passes, `journey_ids` reads
    // nothing. The run stopped at its limit after `gate`.
    let tree = tree_with_journeys(&["gate", "listen"]);
    let (_dir, store) = store_with(vec![
        journey_fault("linux", "listen"),
        journey_not_run("linux", "offline"),
    ]);
    let list = list_of(true, &[], tree.path());
    let tally = record_run_of_list(&store, list, "gate-1: PASS gate\n", ended(None, true), true);
    assert!(tally.confirmed.is_empty(), "{tally:?}");
    use crate::finding::State;
    assert_eq!(state_of(&store, "journeys-listen-linux"), State::Open);
    assert_eq!(
        state_of(&store, "journeys-offline-linux-not-run"),
        State::Open
    );
}

#[test]
fn a_list_is_whole_only_with_the_journey_files_of_the_tree() {
    let tree = tree_with_journeys(&["gate", "listen"]);
    let ids = ["listen".to_owned(), "gate".to_owned()];
    assert!(matches!(list_of(true, &ids, tree.path()), List::Whole(_)));
    assert!(matches!(list_of(false, &ids, tree.path()), List::Cut(_)));
    assert!(matches!(
        list_of(true, &ids[..1], tree.path()),
        List::Cut(_)
    ));
    let more = ["listen".to_owned(), "gate".to_owned(), "warning".to_owned()];
    assert!(matches!(list_of(true, &more, tree.path()), List::Cut(_)));
    // A folder that does not read proves nothing.
    let empty = tempfile::tempdir().expect("temp");
    assert!(matches!(list_of(true, &ids, empty.path()), List::Cut(_)));
}

#[test]
fn an_empty_cut_list_closes_no_finding_of_a_journey_that_did_not_pass() {
    // `ryn-journeys list` stopped at its first journey; `run` ran `gate` and stopped.
    let (_dir, store) = store_with(vec![
        journey_fault("linux", "listen"),
        journey_not_run("linux", "offline"),
    ]);
    let text = "gate-1: PASS gate\n";
    let tally = record_run_of_list(&store, List::Cut(&[]), text, ended(None, true), true);
    assert!(tally.confirmed.is_empty(), "{tally:?}");
    use crate::finding::State;
    assert_eq!(state_of(&store, "journeys-listen-linux"), State::Open);
    assert_eq!(
        state_of(&store, "journeys-offline-linux-not-run"),
        State::Open
    );
}

#[test]
fn a_journey_that_printed_pass_closes_its_fault() {
    let (_dir, store) = store_with(vec![journey_fault("linux", "gate")]);
    let tally = record_journeys_run(&store, STOPPED_BEFORE_LISTEN, ended(None, true), false);
    assert_eq!(tally.confirmed, ["journeys-gate-linux"]);
}

#[test]
fn the_fault_of_a_journey_after_the_limit_of_the_run_stays_open() {
    let (_dir, store) = store_with(vec![journey_fault("linux", "listen")]);
    let tally = record_journeys_run(&store, STOPPED_BEFORE_LISTEN, ended(None, true), true);
    assert_eq!(tally.new, ["journeys-listen-linux-not-run"]);
    assert!(tally.confirmed.is_empty(), "{tally:?}");
    assert_eq!(
        state_of(&store, "journeys-listen-linux"),
        crate::finding::State::Open
    );
}

#[test]
fn the_fault_of_a_journey_that_printed_not_run_stays_open() {
    let (_dir, store) = store_with(vec![journey_fault("linux", "listen")]);
    let text = format!("{STOPPED_BEFORE_LISTEN}listen-1: NOT RUN listen: no voice\n");
    let tally = record_journeys_run(&store, &text, ended(Some(2), false), true);
    assert_eq!(tally.new, ["journeys-listen-linux-not-run"]);
    assert!(tally.confirmed.is_empty(), "{tally:?}");
    assert_eq!(
        state_of(&store, "journeys-listen-linux"),
        crate::finding::State::Open
    );
}

#[test]
fn a_landed_fault_of_a_journey_after_the_limit_of_the_run_stays_landed() {
    let id = "journeys-listen-linux";
    let (_dir, store) = store_with(vec![journey_fault("linux", "listen")]);
    land(&store, id);
    // `c2` holds the landing `l1`, but `listen` did not run on it.
    let tally = record_journeys_run(&store, STOPPED_BEFORE_LISTEN, ended(None, true), true);
    assert!(tally.confirmed.is_empty(), "{tally:?}");
    assert_eq!(state_of(&store, id), crate::finding::State::Landed);
}

#[test]
fn the_not_run_finding_of_a_journey_that_the_run_did_not_reach_stays_open() {
    let id = "journeys-listen-linux-not-run";
    let (_dir, store) = store_with(vec![journey_not_run("linux", "listen")]);
    let tally = record_journeys_run(&store, STOPPED_BEFORE_LISTEN, ended(None, true), true);
    assert_eq!(tally.again, [id]);
    assert!(tally.confirmed.is_empty(), "{tally:?}");
    assert_eq!(state_of(&store, id), crate::finding::State::Open);
}

#[test]
fn a_journeys_run_leaves_the_findings_of_the_other_system() {
    let (_dir, store) = store_with(vec![
        journey_not_run("macos", "warning"),
        journey_fault("macos", "gate"),
    ]);
    let tally = record_journeys_run(&store, STOPPED_BEFORE_LISTEN, ended(None, true), true);
    assert!(tally.confirmed.is_empty(), "{tally:?}");
    for id in ["journeys-warning-macos-not-run", "journeys-gate-macos"] {
        assert_eq!(state_of(&store, id), crate::finding::State::Open);
        assert_eq!(store.need(id).expect("finding").last_passed, None);
    }
}

#[test]
fn an_escalated_not_run_finding_of_a_journey_that_did_not_pass_stays_escalated() {
    let id = "journeys-listen-linux-not-run";
    let (_dir, store) = store_with(vec![journey_not_run("linux", "listen")]);
    store
        .escalate(id, "Which voice?", &["a".into(), "b".into()], "t")
        .expect("escalate");
    // `listen` ran and failed: its fault is new, and the escalated finding stays.
    let text = format!("{STOPPED_BEFORE_LISTEN}listen-1: FAIL listen at step \"speak\"\n");
    let tally = record_journeys_run(&store, &text, ended(Some(1), false), true);
    assert_eq!(tally.new, ["journeys-listen-linux"]);
    assert!(tally.confirmed.is_empty(), "{tally:?}");
    assert_eq!(state_of(&store, id), crate::finding::State::Escalated);
}

#[test]
fn a_journeys_run_without_a_line_has_the_cause_of_its_status() {
    use crate::finding::Cause;
    // Status 2: `ryn-journeys` says NOT RUN, so the machine did not fit.
    assert_eq!(
        no_line_cause(&ended(Some(2), false), "x".into()).cause,
        Cause::Machine
    );
    assert_eq!(
        no_line_cause(&ended(None, true), "x".into()).cause,
        Cause::Machine
    );
    assert_eq!(
        no_line_cause(&ended(None, false), "x".into()).cause,
        Cause::Machine
    );
    // Another status: a build of the guest or a fault of `ryn-journeys`.
    assert_eq!(
        no_line_cause(&ended(Some(101), false), "x".into()).cause,
        Cause::Repository
    );
    assert_eq!(
        no_line_cause(&ended(Some(1), false), "x".into()).cause,
        Cause::Repository
    );
}

#[test]
fn a_closed_pool_of_the_work_container_gives_one_not_run_step_and_no_other_claim() {
    let dir = tempfile::tempdir().expect("temp");
    std::fs::create_dir_all(dir.path().join("logs")).expect("logs");
    // A tree whose wrapper passes the 69 of `dc-lease` through, as `tools/readwyn-linux` does.
    let tools = dir.path().join("tools");
    std::fs::create_dir_all(&tools).expect("tools");
    let wrapper = tools.join("readwyn-linux");
    ryn_test_rules::script::write(
        &wrapper,
        &format!(
            "#!/bin/sh\necho \"$*\" >> '{}'\n\
             echo 'readwyn-linux is closed by the owner: a test. Do not retry.' >&2\nexit 69\n",
            dir.path().join("calls").display()
        ),
    );
    let closed_context = Context {
        dc_lease: linux_status(dir.path(), true),
        ..context(dir.path())
    };
    let outcome = gate(&closed_context, None);
    let closed: Vec<&Observation> = outcome
        .found
        .iter()
        .filter(|f| f.kind == Kind::NotRun)
        .collect();
    assert_eq!(closed.len(), 1, "{:?}", outcome.found);
    assert_eq!(closed[0].id(), "gate-sync-linux-not-run");
    let why = closed[0].output.join(" ");
    assert!(
        why.contains("the owner closed the pool readwyn-linux"),
        "{why}"
    );
    let calls = std::fs::read_to_string(dir.path().join("calls")).expect("calls");
    assert_eq!(calls.lines().collect::<Vec<_>>(), ["box sync"]);

    // With the pool open, the 69 is the failure of the step, and the later steps run.
    let open = Context {
        dc_lease: linux_status(dir.path(), false),
        ..context(dir.path())
    };
    std::fs::remove_file(dir.path().join("calls")).expect("calls");
    let outcome = gate(&open, None);
    assert!(
        !outcome
            .found
            .iter()
            .any(|f| f.output.join(" ").contains("the owner closed")),
        "{:?}",
        outcome.found
    );
    let calls = std::fs::read_to_string(dir.path().join("calls")).expect("calls");
    assert_eq!(calls.lines().count(), 1, "{calls}");
    assert!(
        outcome.found.iter().any(|f| f.id() == "gate-sync-linux"),
        "{:?}",
        outcome.found
    );
}

/// A stand-in `dc-lease` in `dir` whose `status readwyn-linux` shows the pool closed if
/// `closed`, else open. The status of each other pool shows it open.
fn linux_status(dir: &Path, closed: bool) -> String {
    let open = "  box-1  free";
    let line = if closed {
        "  closed since 2026-12-19 08:00:00 UTC (3 min) by user@machine: a test"
    } else {
        open
    };
    let program = dir.join(if closed {
        "dc-lease-closed"
    } else {
        "dc-lease-open"
    });
    ryn_test_rules::script::write(
        &program,
        &format!(
            "#!/bin/sh\necho \"$2:\"\nif [ \"$2\" = readwyn-linux ]; then echo '{line}'; \
             else echo '{open}'; fi\n"
        ),
    );
    program.display().to_string()
}

#[test]
fn a_close_during_the_runs_alone_stops_them_and_gives_a_not_run_finding_of_each_test() {
    let dir = tempfile::tempdir().expect("temp");
    std::fs::create_dir_all(dir.path().join("logs")).expect("logs");
    // The gate passes up to nextest, two tests fail in it, and then the owner closes the
    // pool: each run alone (`-E binary_id(...)`) ends with 69. The step `nextest` has the
    // filter `not (...)`, and the step `daily` passes.
    let tools = dir.path().join("tools");
    std::fs::create_dir_all(&tools).expect("tools");
    let wrapper = tools.join("readwyn-linux");
    ryn_test_rules::script::write(
        &wrapper,
        &format!(
            "#!/bin/sh\necho \"$*\" >> '{}'\n\
             case \"$*\" in\n\
             *'-E binary_id('*) echo 'readwyn-linux is closed by the owner: a test.' >&2; exit 69;;\n\
             *'-E not ('*) echo '        FAIL [   1.000s] (1/9) ryn-core a::fails'\n  \
             echo '        FAIL [   1.000s] (2/9) ryn-core b::fails'; exit 100;;\n\
             esac\n",
            dir.path().join("calls").display()
        ),
    );
    let context = Context {
        dc_lease: linux_status(dir.path(), true),
        ..context(dir.path())
    };
    let outcome = gate(&context, None);
    // The steps on the host (`fmt`, `repo-rules`) fail in the temporary folder.
    let ids: Vec<String> = outcome
        .found
        .iter()
        .map(Observation::id)
        .filter(|id| id.contains("ryn-core"))
        .collect();
    assert_eq!(
        ids,
        [
            "gate-ryn-core-a-fails-linux-not-run",
            "gate-ryn-core-b-fails-linux-not-run"
        ]
    );
    let why = outcome
        .found
        .iter()
        .filter(|f| f.name.contains("ryn-core"))
        .map(|f| f.output.join(" "))
        .collect::<Vec<_>>();
    assert!(
        why.iter()
            .all(|w| w.contains("the owner closed the pool readwyn-linux")),
        "{why:?}"
    );
    // One run alone, then no claim: also the step `daily` does not run.
    let calls = std::fs::read_to_string(dir.path().join("calls")).expect("calls");
    assert_eq!(
        calls
            .lines()
            .filter(|l| l.contains(" -E binary_id("))
            .count(),
        1,
        "{calls}"
    );
    assert_eq!(
        calls.lines().last(),
        Some(
            "box cargo nextest run --profile container --workspace -E binary_id(ryn-core) & test(=a::fails)"
        ),
        "{calls}"
    );
}

/// A scratch history for the detector `co-change`, written with one `git fast-import`.
struct History {
    stream: String,
    marks: usize,
    /// The committer time of the next commit.
    time: i64,
    /// The renames of the next commit: lines `R FROM TO` of `git fast-import`.
    renames: String,
}

/// The time of the first commit of a `History`: 2026-12-01.
const START: i64 = 1_796_083_200;

impl History {
    fn new() -> History {
        History {
            stream: String::new(),
            marks: 0,
            time: START,
            renames: String::new(),
        }
    }

    /// A commit on `branch` that writes each file of `write` and deletes each of `delete`,
    /// one minute after the last commit. `from` starts the branch at a mark, and `merge`
    /// makes a merge. Returns its mark.
    fn commit(
        &mut self,
        branch: &str,
        from: Option<usize>,
        merge: Option<usize>,
        message: &str,
        write: &[String],
        delete: &[&str],
    ) -> usize {
        self.marks += 1;
        self.time += 60;
        let mark = self.marks;
        let time = self.time;
        let mut s = format!(
            "commit refs/heads/{branch}\nmark :{mark}\ncommitter t <t@t> {time} +0000\ndata {}\n{message}\n",
            message.len() + 1
        );
        if let Some(from) = from {
            s.push_str(&format!("from :{from}\n"));
        }
        if let Some(merge) = merge {
            s.push_str(&format!("merge :{merge}\n"));
        }
        s.push_str(&std::mem::take(&mut self.renames));
        for path in delete {
            s.push_str(&format!("D {path}\n"));
        }
        for path in write {
            let text = format!("{mark}\n");
            s.push_str(&format!(
                "M 100644 inline {path}\ndata {}\n{text}\n",
                text.len()
            ));
        }
        self.stream.push_str(&s);
        mark
    }

    /// Moves the file `from` to `to` in the next commit.
    fn rename_next(&mut self, from: &str, to: &str) {
        self.renames.push_str(&format!("R {from} {to}\n"));
    }

    /// Gives the next commit the committer time `time`.
    fn at(&mut self, time: i64) {
        self.time = time - 60;
    }

    /// A commit on `main` that touches `count` crates.
    fn crates(&mut self, count: usize, message: &str) -> usize {
        let files: Vec<String> = (0..count)
            .map(|n| format!("crates/ryn-{n}/src/lib.rs"))
            .collect();
        self.commit("main", None, None, message, &files, &[])
    }

    /// `main` with its first commit, which brings 6 crates at once. It is no change, so
    /// `co-change` never counts it.
    fn with_first_commit() -> History {
        let mut history = History::new();
        history.crates(6, "the first commit");
        history
    }

    /// The repository of the history, in `dir`.
    fn write(&self, dir: &Path) -> PathBuf {
        let repo = dir.join("repo");
        std::fs::create_dir_all(&repo).expect("repo");
        crate::detect::git(&repo, &["init", "-q", "-b", "main"]).expect("init");
        let mut import = std::process::Command::new("git")
            .args(["fast-import", "--quiet"])
            .current_dir(&repo)
            .stdin(std::process::Stdio::piped())
            .spawn()
            .expect("fast-import");
        use std::io::Write;
        import
            .stdin
            .take()
            .expect("stdin")
            .write_all(self.stream.as_bytes())
            .expect("stream");
        assert!(import.wait().expect("wait").success(), "fast-import");
        repo
    }
}

/// The detector `co-change` on `main` of the repository of `history`.
fn co_change_of(history: &History) -> (tempfile::TempDir, Outcome) {
    let dir = tempfile::tempdir().expect("temp");
    let repo = history.write(dir.path());
    let mut context = context(dir.path());
    context.tree = repo;
    context.commit = "main".into();
    let outcome = co_change(&context);
    (dir, outcome)
}

/// `narrow` commits of 1 crate and `wide` commits of 5 crates on `main`, the wide ones
/// first.
fn add_commits(history: &mut History, narrow: usize, wide: usize) {
    for n in 0..wide {
        history.crates(CO_CHANGE_CRATES, &format!("wide {n}"));
    }
    for n in 0..narrow {
        history.crates(1, &format!("narrow {n}"));
    }
}

fn passed_names(outcome: &Outcome) -> Vec<String> {
    outcome
        .passed
        .iter()
        .flat_map(|p| match &p.names {
            crate::store::Names::These(names) => names.clone(),
            crate::store::Names::All => vec!["all".into()],
            crate::store::Names::Except(names) => vec![format!("all but {names:?}")],
            crate::store::Names::Binaries(binaries) => vec![format!("binaries {binaries:?}")],
        })
        .collect()
}

#[test]
fn co_change_gives_no_finding_under_50_commits() {
    let mut history = History::with_first_commit();
    add_commits(&mut history, 9, 40);
    let (_dir, outcome) = co_change_of(&history);
    assert!(outcome.found.is_empty(), "{:?}", outcome.found);
    assert!(
        outcome.lines[0].ends_with("(49 of 50 commits)"),
        "{:?}",
        outcome.lines
    );
}

#[test]
fn co_change_passes_10_wide_of_the_newest_200() {
    let mut history = History::with_first_commit();
    // 10 more wide commits, older than the newest 200: outside the window.
    add_commits(&mut history, 0, 10);
    add_commits(&mut history, 190, 10);
    let (_dir, outcome) = co_change_of(&history);
    assert!(outcome.found.is_empty(), "{:?}", outcome.found);
    assert!(
        outcome.lines[0].contains("10 of 200 commits"),
        "{:?}",
        outcome.lines
    );
    assert_eq!(passed_names(&outcome), ["run", "wide-share"]);
}

#[test]
fn co_change_files_11_wide_of_200_for_the_owner() {
    let mut history = History::with_first_commit();
    add_commits(&mut history, 189, 11);
    let (dir, outcome) = co_change_of(&history);
    assert_eq!(outcome.found.len(), 1, "{:?}", outcome.lines);
    let seen = &outcome.found[0];
    assert_eq!(seen.id(), "co-change-wide-share-any");
    assert_eq!(seen.kind, Kind::Fault);
    // The detector ran: a not-run finding of an earlier run closes.
    assert_eq!(passed_names(&outcome), ["run"]);
    let output = seen.output.join("\n");
    assert!(
        output.contains("11 of 200 commits touch 5 crates or more: 5.5 %"),
        "{output}"
    );
    // The window starts at the oldest counted commit.
    let oldest = crate::detect::git(
        &dir.path().join("repo"),
        &["rev-parse", "--short=10", &format!("main~{}", 199)],
    )
    .expect("rev-parse");
    assert!(output.contains(&format!("from {oldest} ")), "{output}");
    let wide: Vec<&String> = seen
        .output
        .iter()
        .filter(|l| l.starts_with("wide: "))
        .collect();
    assert_eq!(wide.len(), 11, "{output}");
    assert!(
        wide[0].ends_with("5 crates (ryn-0, ryn-1, ryn-2, ryn-3, ryn-4): wide 10"),
        "{output}"
    );
}

#[test]
fn co_change_does_not_count_a_commit_outside_crates() {
    let mut history = History::with_first_commit();
    add_commits(&mut history, 49, 0);
    history.commit(
        "main",
        None,
        None,
        "the map and the lock",
        &["docs/map.md".into(), "Cargo.lock".into()],
        &[],
    );
    let (_dir, outcome) = co_change_of(&history);
    assert!(
        outcome.lines[0].ends_with("(49 of 50 commits)"),
        "{:?}",
        outcome.lines
    );
}

#[test]
fn co_change_in_a_shallow_clone_did_not_run() {
    // The first commit, then a branch of 200 commits (32 wide) from it, landed with a merge:
    // a clone with `--depth 3` holds the first commit and only 2 commits of the branch.
    let mut history = History::with_first_commit();
    let first = history.marks;
    let mut tip = first;
    for n in 0..200 {
        let count = if n % 25 < 4 { CO_CHANGE_CRATES } else { 1 };
        let files: Vec<String> = (0..count)
            .map(|c| format!("crates/ryn-{c}/src/lib.rs"))
            .collect();
        let from = (n == 0).then_some(first);
        tip = history.commit("side", from, None, &format!("side {n}"), &files, &[]);
    }
    history.commit("main", None, Some(tip), "Land side", &[], &[]);
    let (dir, outcome) = co_change_of(&history);
    assert_eq!(
        outcome.found.len(),
        1,
        "the whole history: {:?}",
        outcome.lines
    );
    let url = format!("file://{}", dir.path().join("repo").display());
    crate::detect::git(
        dir.path(),
        &["clone", "-q", "--depth", "3", &url, "shallow"],
    )
    .expect("clone");
    let mut context = context(dir.path());
    context.tree = dir.path().join("shallow");
    context.commit = "HEAD".into();
    let outcome = co_change(&context);
    let ids: Vec<String> = outcome.found.iter().map(Observation::id).collect();
    assert_eq!(ids, ["co-change-run-any-not-run"], "{:?}", outcome.lines);
    assert_eq!(
        outcome.found[0].cause,
        Some(crate::finding::Cause::Repository)
    );
    assert!(outcome.lines[0].contains("shallow"), "{:?}", outcome.lines);
}

/// The lines `wide: …` of the finding of `outcome`.
fn wide_lines(outcome: &Outcome) -> Vec<String> {
    outcome
        .found
        .iter()
        .flat_map(|f| f.output.iter())
        .filter(|l| l.starts_with("wide: "))
        .cloned()
        .collect()
}

#[test]
fn co_change_counts_a_branch_merged_with_the_strategy_ours() {
    let mut history = History::with_first_commit();
    let first = history.marks;
    // A branch of 3 wide commits, merged with `-s ours`: the tree of the
    // merge is the tree of main, so a walk that simplifies the history leaves out the branch.
    let files: Vec<String> = (0..CO_CHANGE_CRATES)
        .map(|n| format!("crates/ryn-{n}/b.rs"))
        .collect();
    let mut side = first;
    for n in 0..3 {
        let from = (n == 0).then_some(first);
        side = history.commit("side", from, None, &format!("side {n}"), &files, &[]);
    }
    add_commits(&mut history, 47, 0);
    history.commit(
        "main",
        None,
        Some(side),
        "Merge side with -s ours",
        &[],
        &[],
    );
    let (_dir, outcome) = co_change_of(&history);
    assert!(
        outcome.lines[0].contains("3 of 50 commits"),
        "{:?}",
        outcome.lines
    );
}

#[test]
fn co_change_counts_a_rename_of_a_crate_folder_as_two_crates() {
    let mut history = History::with_first_commit();
    history.commit(
        "main",
        None,
        None,
        "two crates",
        &[
            "crates/ryn-a/src/lib.rs".into(),
            "crates/ryn-c/src/lib.rs".into(),
        ],
        &[],
    );
    history.rename_next("crates/ryn-a/src/lib.rs", "crates/ryn-x/src/lib.rs");
    history.rename_next("crates/ryn-c/src/lib.rs", "crates/ryn-y/src/lib.rs");
    history.commit(
        "main",
        None,
        None,
        "rename two crates",
        &["crates/ryn-e/src/lib.rs".into()],
        &[],
    );
    add_commits(&mut history, 48, 0);
    let (_dir, outcome) = co_change_of(&history);
    // ryn-a, ryn-c, ryn-e, ryn-x, and ryn-y: 5 crates.
    assert!(
        outcome.lines[0].contains("1 of 50 commits"),
        "{:?}",
        outcome.lines
    );
}

#[test]
fn co_change_marks_a_revert() {
    let mut history = History::with_first_commit();
    add_commits(&mut history, 47, 2);
    history.crates(
        CO_CHANGE_CRATES,
        "Revert \"wide 1\"\n\nThis reverts commit 0123456789.",
    );
    let (_dir, outcome) = co_change_of(&history);
    let wide = wide_lines(&outcome);
    assert_eq!(wide.len(), 3, "{:?}", outcome.lines);
    assert!(
        wide[0].ends_with(": Revert \"wide 1\" (a revert)"),
        "{wide:?}"
    );
    assert!(wide[1].ends_with(": wide 1"), "{wide:?}");
}

#[test]
fn co_change_names_a_crate_folder_that_is_not_ascii() {
    let mut history = History::with_first_commit();
    add_commits(&mut history, 46, 3);
    let files: Vec<String> = ["ryn-é", "ryn-1", "ryn-2", "ryn-3", "ryn-4"]
        .iter()
        .map(|n| format!("crates/{n}/src/lib.rs"))
        .collect();
    history.commit("main", None, None, "wide with é", &files, &[]);
    let (_dir, outcome) = co_change_of(&history);
    let wide = wide_lines(&outcome);
    assert!(
        wide[0].ends_with("5 crates (ryn-1, ryn-2, ryn-3, ryn-4, ryn-é): wide with é"),
        "{wide:?}"
    );
}

#[test]
fn co_change_keeps_a_commit_with_a_clock_behind_in_the_window() {
    let mut history = History::with_first_commit();
    let first = history.time;
    add_commits(&mut history, 200, 0);
    // 11 wide commits at the tip, with a clock 5,000 s behind the first commit.
    history.at(first - 5_000);
    for n in 0..11 {
        history.crates(CO_CHANGE_CRATES, &format!("wide behind {n}"));
    }
    let (_dir, outcome) = co_change_of(&history);
    assert!(
        outcome.lines[0].contains("11 of 200 commits"),
        "{:?}",
        outcome.lines
    );
    assert_eq!(outcome.found.len(), 1, "{:?}", outcome.lines);
}

#[test]
fn co_change_counts_every_commit_but_the_first_one() {
    // The first commit brings 6 crates at once, and no later commit deletes a file.
    let mut history = History::with_first_commit();
    add_commits(&mut history, 48, 2);
    let (_dir, outcome) = co_change_of(&history);
    assert!(outcome.found.is_empty(), "{:?}", outcome.found);
    assert!(
        outcome.lines[0].contains("2 of 50 commits touch"),
        "{:?}",
        outcome.lines
    );
    // A second commit whose parent touches no crate has a parent too: it counts.
    let mut history = History::new();
    history.commit("main", None, None, "first", &["README.md".into()], &[]);
    add_commits(&mut history, 47, 3);
    let (_dir, outcome) = co_change_of(&history);
    assert_eq!(wide_lines(&outcome).len(), 3, "{:?}", outcome.lines);
}

#[test]
fn co_change_of_a_repository_with_one_commit_gives_no_finding() {
    let (_dir, outcome) = co_change_of(&History::with_first_commit());
    assert!(outcome.found.is_empty(), "{:?}", outcome.found);
    assert!(
        outcome.lines[0].ends_with("(0 of 50 commits)"),
        "{:?}",
        outcome.lines
    );
    assert_eq!(passed_names(&outcome), ["run"]);
}

/// The range of `land-check` in a clone whose `origin/main` has `landings` commits after
/// its first one, and the first commit.
fn range_after(landings: usize) -> (String, String) {
    let mut history = History::with_first_commit();
    add_commits(&mut history, landings, 0);
    let dir = tempfile::tempdir().expect("temp");
    let repo = history.write(dir.path());
    crate::detect::git(&repo, &["update-ref", "refs/remotes/origin/main", "main"]).expect("ref");
    let first = crate::detect::git(&repo, &["rev-list", "--max-parents=0", "main"]).expect("first");
    (land_check_range(&repo, &[]), first)
}

#[test]
fn land_check_starts_after_the_first_commit_of_a_young_repository() {
    for landings in [0, 1, LAND_CHECK_COMMITS - 1] {
        let (range, first) = range_after(landings);
        assert_eq!(
            range,
            format!("{first}..origin/main"),
            "{landings} landings"
        );
    }
    for landings in [LAND_CHECK_COMMITS, LAND_CHECK_COMMITS + 5] {
        let (range, _) = range_after(landings);
        assert_eq!(range, "origin/main~20..origin/main", "{landings} landings");
    }
}

/// A tree in a new folder whose `tools/readwyn-windows` runs `body` (shell) and writes each
/// call to `calls`, and the context of a run in it with the stand-in `dc-lease` of
/// [`linux_status`] (`closed`).
fn windows_tree(body: &str, closed: bool) -> (tempfile::TempDir, Context) {
    let dir = tempfile::tempdir().expect("temp");
    std::fs::create_dir_all(dir.path().join("logs")).expect("logs");
    let tools = dir.path().join("tools");
    std::fs::create_dir_all(&tools).expect("tools");
    let wrapper = tools.join("readwyn-windows");
    ryn_test_rules::script::write(
        &wrapper,
        &format!(
            "#!/bin/sh\necho \"$*\" >> '{}'\n{body}\n",
            dir.path().join("calls").display()
        ),
    );
    // The workspace of the tree: the members `ryn-a` and `ryn-b`.
    std::fs::write(
        dir.path().join("Cargo.toml"),
        "[workspace]\nmembers = [\"crates/*\"]\nresolver = \"2\"\n",
    )
    .expect("workspace");
    for name in ["ryn-a", "ryn-b"] {
        let crate_dir = dir.path().join("crates").join(name);
        std::fs::create_dir_all(crate_dir.join("src")).expect("crate");
        std::fs::write(
            crate_dir.join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
        )
        .expect("manifest");
        std::fs::write(crate_dir.join("src/lib.rs"), "").expect("lib");
    }
    let context = Context {
        dc_lease: linux_status(dir.path(), closed),
        ..context(dir.path())
    };
    (dir, context)
}

fn ids(outcome: &Outcome) -> Vec<String> {
    outcome.found.iter().map(Observation::id).collect()
}

/// The line of the driver after its sync of the work container.
const SYNC: &str = "echo 'sync: 0 files to send, 0 to remove'";

#[test]
fn a_windows_clippy_that_passes_gives_a_pass_of_each_finding_of_the_detector() {
    let (dir, context) = windows_tree(&format!("{SYNC}; echo '    Finished dev'"), false);
    let outcome = windows_clippy(&context, None);
    assert!(outcome.found.is_empty(), "{:?}", outcome.found);
    assert_eq!(outcome.passed, [Pass::all("windows-clippy", "windows")]);
    assert_eq!(outcome.lines.len(), 1, "{:?}", outcome.lines);
    let seconds = outcome.lines[0]
        .strip_prefix("windows-clippy windows: ran in ")
        .and_then(|rest| rest.strip_suffix(" s"));
    assert!(
        seconds.is_some_and(|s| s.parse::<u64>().is_ok()),
        "{:?}",
        outcome.lines
    );
    let calls = std::fs::read_to_string(dir.path().join("calls")).expect("calls");
    assert_eq!(calls, "clippy --keep-going -- -D warnings\n");
}

#[test]
fn a_windows_warning_or_error_is_a_fault_of_its_package() {
    let (_dir, context) = windows_tree(
        &format!(
            "{SYNC}\necho '    Checking ryn-a v0.1.0 (/work/readwyn/crates/ryn-a)'\n\
             echo 'error: unused import: `std::os::windows`'\n\
             echo '  --> crates/ryn-a/src/lib.rs:3:5'\n\
             echo 'error: could not compile `ryn-a` (lib) due to 1 previous error'\n\
             echo 'error[E0425]: cannot find value `X` in this scope'\n\
             echo 'error: could not compile `ryn-b` (bin \"b\" test) due to 1 previous error'\n\
             exit 101"
        ),
        false,
    );
    let outcome = windows_clippy(&context, None);
    assert_eq!(
        ids(&outcome),
        [
            "windows-clippy-ryn-a-windows",
            "windows-clippy-ryn-b-windows"
        ]
    );
    assert!(outcome.found.iter().all(|f| f.kind == Kind::Fault));
    let output = outcome.found[0].output.join("\n");
    assert!(output.contains("unused import"), "{output}");
    assert!(output.contains("crates/ryn-a/src/lib.rs:3:5"), "{output}");
    // The output holds the diagnostics, not the lines of the progress of cargo.
    assert!(!output.contains("Checking"), "{output}");
    assert!(!output.contains("sync:"), "{output}");
    assert_eq!(
        outcome.found[0].command,
        "tools/readwyn-windows clippy --keep-going -- -D warnings"
    );
    // The run ended: only the finding of a run that did not run is confirmed.
    assert_eq!(
        outcome.passed,
        [Pass::these("windows-clippy", "windows", vec!["run".into()])]
    );
}

#[test]
fn a_broken_manifest_is_not_run_of_the_repository_with_the_line_of_its_cause() {
    // The host build of the driver reads each manifest of the workspace first: a broken
    // manifest stops it before the sync (the output of cargo 1.97).
    let (_dir, context) = windows_tree(
        "echo 'error: unclosed table, expected `]`'\n\
         echo ' --> crates/ryn-math/Cargo.toml:21:21'\necho '   |'\n\
         echo '21 | [dependencies'\n\
         echo 'error: failed to load manifest for workspace member `/x/crates/ryn-math`'\n\
         echo 'referenced via `crates/*` by workspace at `/x/Cargo.toml`'\nexit 101",
        false,
    );
    let outcome = windows_clippy(&context, None);
    assert_eq!(ids(&outcome), [NOT_RUN]);
    assert_eq!(
        outcome.found[0].cause,
        Some(crate::finding::Cause::Repository)
    );
    let output = outcome.found[0].output.join("\n");
    assert!(
        output.contains(
            "the host build of the driver ryn-windows failed (a fault of the driver or of a \
             manifest of the workspace)"
        ),
        "{output}"
    );
    assert!(output.contains("error: unclosed table"), "{output}");
    assert!(
        output.contains("crates/ryn-math/Cargo.toml:21:21"),
        "{output}"
    );
}

#[test]
fn a_driver_that_does_not_build_or_does_not_reach_the_container_is_not_run() {
    // No line `sync:`: the driver did not build, a cause of the repository. A line with
    // the word `async` is no line of the sync.
    let (_dir, context) = windows_tree(
        "echo 'error[E0728]: `await` is only allowed inside `async` functions and blocks'\n\
         echo 'error: could not compile `ryn-windows` (bin \"ryn-windows\")'\nexit 101",
        false,
    );
    let outcome = windows_clippy(&context, None);
    assert_eq!(ids(&outcome), ["windows-clippy-run-windows-not-run"]);
    assert_eq!(
        outcome.found[0].cause,
        Some(crate::finding::Cause::Repository)
    );
    // No error line: the work container failed, a cause of the machine, with or without
    // the line `sync:`.
    for sync in [SYNC, "true"] {
        let (_dir, context) =
            windows_tree(&format!("{sync}\necho 'incus: no answer'\nexit 1"), false);
        let outcome = windows_clippy(&context, None);
        assert_eq!(ids(&outcome), ["windows-clippy-run-windows-not-run"]);
        assert_eq!(outcome.found[0].cause, Some(crate::finding::Cause::Machine));
    }
}

#[test]
fn a_full_disk_of_the_host_gives_not_run_and_no_call_of_the_driver() {
    let (dir, context) = windows_tree(&format!("{SYNC}; echo '    Finished dev'"), false);
    let outcome = windows_clippy(&context, Some("the disk of the host has 3 GiB free"));
    assert_eq!(ids(&outcome), ["windows-clippy-run-windows-not-run"]);
    assert_eq!(outcome.found[0].cause, Some(crate::finding::Cause::Machine));
    assert!(
        outcome.found[0].output.join(" ").contains("3 GiB free"),
        "{:?}",
        outcome.found[0].output
    );
    assert!(outcome.passed.is_empty(), "{:?}", outcome.passed);
    assert!(!dir.path().join("calls").exists(), "the driver ran");
}

#[test]
fn a_windows_clippy_that_does_not_end_is_not_run_of_the_machine() {
    let (_dir, context) = windows_tree(&format!("{SYNC}\nsleep 30"), false);
    let start = std::time::Instant::now();
    let outcome = windows_clippy_within(&context, None, Duration::from_secs(1));
    assert!(
        start.elapsed() < Duration::from_secs(20),
        "{:?}",
        start.elapsed()
    );
    assert_eq!(ids(&outcome), ["windows-clippy-run-windows-not-run"]);
    assert_eq!(outcome.found[0].cause, Some(crate::finding::Cause::Machine));
    assert!(
        outcome.found[0].output.join(" ").contains("time limit"),
        "{:?}",
        outcome.found[0].output
    );
}

#[test]
fn a_closed_pool_of_the_work_container_gives_one_not_run_of_windows_clippy_and_no_second_call() {
    let (dir, context) = windows_tree(
        "echo 'readwyn-linux is closed by the owner: a test. Do not retry.' >&2\nexit 69",
        true,
    );
    let outcome = windows_clippy(&context, None);
    assert_eq!(ids(&outcome), ["windows-clippy-run-windows-not-run"]);
    assert_eq!(outcome.found[0].cause, Some(crate::finding::Cause::Machine));
    let why = outcome.found[0].output.join(" ");
    assert!(
        why.contains("the owner closed the pool readwyn-linux"),
        "{why}"
    );
    let calls = std::fs::read_to_string(dir.path().join("calls")).expect("calls");
    assert_eq!(calls.lines().count(), 1, "{calls}");
    // With the pool open, the 69 is a failure of the command, not the note of the owner.
    let (_dir, open) = windows_tree(&format!("{SYNC}\nexit 69"), false);
    let outcome = windows_clippy(&open, None);
    assert!(
        !outcome.found[0]
            .output
            .join(" ")
            .contains("the owner closed"),
        "{:?}",
        outcome.found
    );
}

/// The not-run finding of a run of `windows-clippy` with `body`, and its cause.
fn not_run_of(body: &str) -> (Vec<String>, Option<crate::finding::Cause>) {
    let (_dir, context) = windows_tree(body, false);
    let outcome = windows_clippy(&context, None);
    let cause = outcome.found.first().and_then(|f| f.cause);
    (ids(&outcome), cause)
}

const NOT_RUN: &str = "windows-clippy-run-windows-not-run";

#[test]
fn a_container_without_the_windows_target_is_not_run_of_the_machine() {
    let (ids, cause) = not_run_of(&format!(
        "{SYNC}\necho \"error: component 'rust-std' for target 'x86_64-pc-windows-msvc' is \
         unavailable for download\"\n\
         echo 'readwyn-windows: the setup of the Windows builds in readwyn-work-1 ended with 1'\n\
         exit 1"
    ));
    assert_eq!(ids, [NOT_RUN]);
    assert_eq!(cause, Some(crate::finding::Cause::Machine));
}

#[test]
fn a_full_disk_of_the_container_is_not_run_of_the_machine() {
    let (ids, cause) = not_run_of(&format!(
        "{SYNC}\necho 'error: failed to write /work/target/debug/deps/libserde.rmeta: No \
         space left on device (os error 28)'\n\
         echo 'error: could not compile `serde` (lib) due to 1 previous error'\n\
         echo 'error: could not compile `ryn-a` (lib) due to 1 previous error'\nexit 101"
    ));
    assert_eq!(ids, [NOT_RUN]);
    assert_eq!(cause, Some(crate::finding::Cause::Machine));
}

#[test]
fn a_network_that_is_down_in_the_container_is_not_run_of_the_machine() {
    let (ids, cause) = not_run_of(&format!(
        "{SYNC}\necho '    Updating crates.io index'\n\
         echo 'warning: spurious network error (3 tries remaining): [6] Could not resolve \
         host: static.crates.io'\n\
         echo 'error: failed to download from `https://static.crates.io/crates/serde/1.0.0/download`'\n\
         echo 'Caused by:'\necho '  [6] Could not resolve host: static.crates.io'\nexit 101"
    ));
    assert_eq!(ids, [NOT_RUN]);
    assert_eq!(cause, Some(crate::finding::Cause::Machine));
}

#[test]
fn a_network_that_is_down_in_the_host_build_of_the_driver_is_not_run_of_the_machine() {
    // No line `sync:`: the host build of the driver failed, without the network.
    let (ids, cause) = not_run_of(
        "echo 'error: failed to download from `https://static.crates.io/crates/tar/0.4.0/download`'\n\
         echo 'Caused by:'\necho '  [6] Could not resolve host: static.crates.io'\nexit 101",
    );
    assert_eq!(ids, [NOT_RUN]);
    assert_eq!(cause, Some(crate::finding::Cause::Machine));
}

#[test]
fn a_dependency_that_does_not_compile_is_a_fault_of_the_workspace_not_of_the_dependency() {
    // `serde` is no member of the workspace: the workspace pulls a dependency that does not
    // build for Windows.
    let (ids, _) = not_run_of(&format!(
        "{SYNC}\necho 'error[E0433]: failed to resolve: could not find `unix` in `os`'\n\
         echo 'error: could not compile `serde` (lib) due to 1 previous error'\nexit 101"
    ));
    assert_eq!(ids, ["windows-clippy-workspace-windows"]);
    // With a member, only the member is a fault.
    let (ids, _) = not_run_of(&format!(
        "{SYNC}\necho 'error: could not compile `serde` (lib) due to 1 previous error'\n\
         echo 'error: could not compile `ryn-b` (lib) due to 1 previous error'\nexit 101"
    ));
    assert_eq!(ids, ["windows-clippy-ryn-b-windows"]);
}

#[test]
fn a_lint_after_a_network_retry_that_succeeded_stays_a_fault_of_its_package() {
    // Cargo retries after a spurious network error: a warning is no cause of the machine.
    let (ids, _) = not_run_of(&format!(
        "{SYNC}\necho 'warning: spurious network error (2 tries remaining): [6] Could not \
         resolve host: index.crates.io'\necho '  Downloaded serde v1.0.0'\n\
         echo 'error: unused import: `std::os::windows`'\n\
         echo 'error: could not compile `ryn-a` (lib) due to 1 previous error'\nexit 101"
    ));
    assert_eq!(ids, ["windows-clippy-ryn-a-windows"]);
}

#[test]
fn each_windows_fault_shows_the_diagnostics_of_its_own_package_first() {
    let (_dir, context) = windows_tree(
        &format!(
            "{SYNC}\necho 'error: unused variable: `b`'\n\
             echo '  --> crates/ryn-b/src/lib.rs:9:1'\n\
             echo 'error: could not compile `ryn-b` (lib) due to 1 previous error'\n\
             echo 'error: unused import: `std::os::windows`'\n\
             echo '  --> crates/ryn-a/src/lib.rs:3:5'\n\
             echo 'error: could not compile `ryn-a` (lib) due to 1 previous error'\nexit 101"
        ),
        false,
    );
    let outcome = windows_clippy(&context, None);
    assert_eq!(
        ids(&outcome),
        [
            "windows-clippy-ryn-b-windows",
            "windows-clippy-ryn-a-windows"
        ]
    );
    let a = &outcome.found[1].output;
    assert_eq!(
        a[..3],
        [
            "error: unused import: `std::os::windows`",
            "  --> crates/ryn-a/src/lib.rs:3:5",
            "error: could not compile `ryn-a` (lib) due to 1 previous error",
        ]
    );
    // The diagnostics of the other packages follow.
    assert!(
        a.iter().any(|l| l.contains("crates/ryn-b/src/lib.rs")),
        "{a:?}"
    );
    let b = &outcome.found[0].output;
    assert_eq!(b[0], "error: unused variable: `b`");
    assert_eq!(b[1], "  --> crates/ryn-b/src/lib.rs:9:1");
}

/// The detector `gate` runs the daily set after the gate: a test that fails there, and
/// alone, is a fault of the gate, with the run alone as its command.
#[test]
fn a_test_of_the_daily_set_that_fails_is_a_finding_of_the_gate() {
    let dir = tempfile::tempdir().expect("temp");
    std::fs::create_dir_all(dir.path().join("logs")).expect("logs");
    let tools = dir.path().join("tools");
    std::fs::create_dir_all(&tools).expect("tools");
    ryn_test_rules::script::write(
        &tools.join("readwyn-linux"),
        &format!(
            "#!/bin/sh\necho \"$*\" >> '{}'\n\
             case \"$*\" in\n\
             *'-E not ('*) exit 0;;\n\
             *nextest*) echo '        FAIL [   9.000s] (1/2) ryn-core c::slow'; exit 100;;\n\
             esac\n",
            dir.path().join("calls").display()
        ),
    );
    let context = Context {
        dc_lease: linux_status(dir.path(), false),
        ..context(dir.path())
    };
    let outcome = gate(&context, None);
    let slow = outcome
        .found
        .iter()
        .find(|f| f.id() == "gate-ryn-core-c-slow-linux")
        .unwrap_or_else(|| panic!("{:?}", outcome.found));
    assert_eq!(slow.kind, Kind::Fault);
    assert!(
        slow.command
            .ends_with("-E 'binary_id(ryn-core) & test(=c::slow)'"),
        "{}",
        slow.command
    );
    let calls = std::fs::read_to_string(dir.path().join("calls")).expect("calls");
    let daily = format!("-E {}", ryn_land::daily::DAILY);
    assert!(calls.lines().any(|l| l.ends_with(&daily)), "{calls}");
}

/// The state of the landed finding of the test `ryn-core a::fails` after a run of `gate`
/// whose step `nextest` prints `output` and exits with `status`. Each other step in the work
/// container passes, and each run alone fails.
fn landed_after_nextest(output: &str, status: i32) -> (crate::finding::State, Vec<String>) {
    let ids = [("linux", "ryn-core a::fails", Kind::Fault)];
    let dir = landed_state("gate", &ids, "l1", false);
    let tools = dir.path().join("tools");
    std::fs::create_dir_all(&tools).expect("tools");
    ryn_test_rules::script::write(
        &tools.join("readwyn-linux"),
        &format!(
            "#!/bin/sh\ncase \"$*\" in\n*'-E binary_id('*) exit 100;;\n\
             *'-E not ('*) cat <<'END'\n{output}\nEND\nexit {status};;\nesac\n"
        ),
    );
    let context = Context {
        dc_lease: linux_status(dir.path(), false),
        ..context(dir.path())
    };
    let outcome = gate(&context, None);
    let found = outcome.found.iter().map(Observation::id).collect();
    let run = crate::store::Run {
        main: "c2".into(),
        now: "t2".into(),
        found: outcome.found,
        passed: outcome.passed,
    };
    let store = crate::store::Store::open(dir.path()).expect("store");
    store.record(&run, &|_, _| true).expect("record");
    (state_of(&store, "gate-ryn-core-a-fails-linux"), found)
}

#[test]
fn a_test_step_that_did_not_run_each_test_confirms_no_test() {
    use crate::finding::State::{Confirmed, Landed};
    let other = "        FAIL [   1.000s] (1/9) ryn-core b::fails";
    for (output, status) in [
        ("readwyn-linux box: rsync failed: exit status: 12", 1),
        ("error: could not compile `ryn-core` (lib test)", 101),
        (other, 255),
        (
            &format!(
                "{other}\n     Summary [   2.000s] 3/9 tests run: 2 passed, 1 failed, 0 skipped"
            ),
            100,
        ),
    ] {
        let (state, found) = landed_after_nextest(output, status);
        assert_eq!(state, Landed, "{output}");
        assert!(
            found.contains(&"gate-nextest-linux".to_owned()),
            "{output}: {found:?}"
        );
    }
    // Each test ran, and another one failed.
    let output =
        format!("{other}\n     Summary [   2.000s] 9 tests run: 8 passed, 1 failed, 0 skipped");
    let (state, found) = landed_after_nextest(&output, 100);
    assert_eq!(state, Confirmed);
    assert!(
        found.contains(&"gate-ryn-core-b-fails-linux".to_owned()),
        "{found:?}"
    );
    assert!(
        !found.contains(&"gate-nextest-linux".to_owned()),
        "{found:?}"
    );
}

#[test]
fn old_data_runs_once_for_each_saved_home_of_the_system() {
    let tree = tempfile::tempdir().expect("temp");
    let ids: Vec<String> = ["gate", "old-data"].map(str::to_owned).to_vec();
    assert_eq!(run_count(&ids, tree.path(), "macos"), 2);
    for build in ["0.9.0", "1.0.0", "1.1.0"] {
        std::fs::create_dir_all(tree.path().join("tools/journeys/homes/macos").join(build))
            .expect("home");
    }
    assert_eq!(run_count(&ids, tree.path(), "macos"), 4);
    assert_eq!(run_count(&ids, tree.path(), "linux"), 2);
    assert_eq!(run_count(&ids[..1], tree.path(), "macos"), 1);
}

/// A history of `main` with 6 landings after its first commit, in a new folder: the folder,
/// the repository (its `origin/main` is `main`), and the 6 landings, oldest first.
fn six_landings() -> (tempfile::TempDir, PathBuf, Vec<String>) {
    let mut history = History::with_first_commit();
    add_commits(&mut history, 6, 0);
    let dir = tempfile::tempdir().expect("temp");
    let repo = history.write(dir.path());
    crate::detect::git(&repo, &["update-ref", "refs/remotes/origin/main", "main"]).expect("ref");
    let list = crate::detect::git(&repo, &["rev-list", "--first-parent", "--reverse", "main"])
        .expect("list");
    let landings = list.lines().skip(1).map(str::to_owned).collect();
    (dir, repo, landings)
}

/// The landing commit of the findings in the tests of the windows of the detectors.
#[derive(Debug, Clone, Copy)]
enum Cut {
    /// The landing of this index of [`six_landings`].
    On(usize),
    /// A commit that git does not know, as after a rewrite of `main`.
    Unknown,
    /// A commit off `main`: a child of the landing of the index 2.
    Side,
}

impl Cut {
    fn commit(self, repo: &Path, landings: &[String]) -> String {
        match self {
            Cut::On(index) => landings[index].clone(),
            Cut::Unknown => "0123456789abcdef0123456789abcdef01234567".into(),
            Cut::Side => {
                let base = &landings[2];
                let tree = format!("{base}^{{tree}}");
                let id = ["-c", "user.name=t", "-c", "user.email=t@t"];
                let words = [&id[..], &["commit-tree", &tree, "-p", base, "-m", "side"]].concat();
                crate::detect::git(repo, &words).expect("side commit")
            }
        }
    }
}

/// A state folder whose findings `ids` of the detector `detector` (`(system, name, kind)`)
/// are landed with the commit `landing`, and `confirmed` after it if `confirm`.
fn landed_state(
    detector: &str,
    ids: &[(&str, &str, Kind)],
    landing: &str,
    confirm: bool,
) -> tempfile::TempDir {
    let seen = ids
        .iter()
        .map(|(system, name, kind)| match kind {
            Kind::NotRun => Observation::not_run(detector, system, name, "x", &Why::machine("x")),
            kind => Observation::new(detector, *kind, system, name, "x"),
        })
        .collect();
    let (dir, store) = store_with(seen);
    for (system, name, kind) in ids {
        let id = crate::finding::id_of(detector, name, system, *kind);
        store
            .start(&id, &format!("repair/{id}"), "t")
            .expect("start");
        store
            .landed(&id, landing, "t", &|_| Ok(crate::store::Changes::default()))
            .expect("landed");
    }
    if confirm {
        let run = crate::store::Run {
            main: "c2".into(),
            now: "t2".into(),
            found: vec![],
            passed: ids
                .iter()
                .map(|(system, _, _)| crate::store::Pass::all(detector, system))
                .collect(),
        };
        let tally = store.record(&run, &|_, _| true).expect("confirm");
        assert_eq!(tally.confirmed.len(), ids.len(), "{tally:?}");
    }
    dir
}

/// The findings of the windows of `land-check`, with their system and kind.
const LAND_CHECK_WINDOWS: [(&str, &str, Kind); 3] = [
    ("macos", "macos-check", Kind::NotRun),
    ("macos", "vm-does-not-answer", Kind::NotRun),
    ("linux", "journey-check", Kind::NotRun),
];

/// `land_check` on the 6 landings of [`six_landings`], with a stand-in `tools/land` that
/// prints, for each landing whose index `unchecked` holds, a landing whose macOS VM did not
/// answer and whose journey did not run. The findings of [`LAND_CHECK_WINDOWS`] are landed
/// with the landing of the index `landing`, or have no record with `None`.
fn land_check_after(unchecked: &[usize], landing: Option<usize>) -> Outcome {
    land_check_cut(unchecked, landing.map(Cut::On), false)
}

/// [`land_check_after`] with the landing commit `cut`, `confirmed` after it if `confirm`.
fn land_check_cut(unchecked: &[usize], cut: Option<Cut>, confirm: bool) -> Outcome {
    let (_dir, repo, landings) = six_landings();
    let reason = "macos not-checked 600 s (the macOS VM did not answer: it passed its time limit)";
    let mut output = String::new();
    let mut notes = String::new();
    for (index, commit) in landings.iter().enumerate().rev() {
        let short = &commit[..10];
        if unchecked.contains(&index) {
            output.push_str(&format!(
                "{short} landed (macOS not checked) (journey not checked)  Land x\n"
            ));
            notes.push_str(&format!(
                "macOS not checked: {short}  Land x  t: {reason}\n"
            ));
            notes.push_str(&format!(
                "journey not checked: {short}  Land x  t: journey not-checked 600 s\n"
            ));
        } else {
            output.push_str(&format!("{short} landed  Land x\n"));
        }
    }
    std::fs::create_dir_all(repo.join("tools")).expect("tools");
    ryn_test_rules::script::write(
        &repo.join("tools/land"),
        &format!("#!/bin/sh\ncat <<'END'\n{output}{notes}END\n"),
    );
    let state = match cut {
        Some(cut) => {
            let landing = cut.commit(&repo, &landings);
            landed_state("land-check", &LAND_CHECK_WINDOWS, &landing, confirm)
        }
        None => tempfile::tempdir().expect("temp"),
    };
    std::fs::create_dir_all(state.path().join("logs")).expect("logs");
    let mut context = context(state.path());
    context.tree = repo;
    land_check(&context)
}

/// The ids of the findings of `outcome`, and the names of the passes of `detector`.
fn found_and_passed(outcome: &Outcome, detector: &str) -> (Vec<String>, Vec<String>) {
    let found = outcome.found.iter().map(Observation::id).collect();
    let passed = outcome
        .passed
        .iter()
        .filter(|p| p.detector == detector)
        .flat_map(|p| match &p.names {
            crate::store::Names::These(names) => names.clone(),
            crate::store::Names::All => vec!["all".into()],
            crate::store::Names::Except(names) => vec![format!("all but {names:?}")],
            crate::store::Names::Binaries(binaries) => vec![format!("binaries {binaries:?}")],
        })
        .collect();
    (found, passed)
}

const WINDOW_IDS: [&str; 3] = [
    "land-check-vm-does-not-answer-macos-not-run",
    "land-check-macos-check-macos-not-run",
    "land-check-journey-check-linux-not-run",
];

/// The fault `owner-repair-detectors-with-a-window-count-landings-before-the-fix-any`: the
/// landings before the landing of a repair stayed in the window of 20, so the next run found
/// the fault again although the fix held, and the repair failed.
#[test]
fn land_check_counts_only_the_landings_after_the_landing_of_a_finding() {
    // Without a landed finding, the 3 newest landings give the 3 findings.
    let (found, _) = found_and_passed(&land_check_after(&[3, 4, 5], None), "land-check");
    assert_eq!(found, WINDOW_IDS, "no landing");
    // The fix landed as the newest landing: no landing after it yet, so no verdict.
    let outcome = land_check_after(&[3, 4, 5], Some(5));
    let (found, passed) = found_and_passed(&outcome, "land-check");
    assert!(found.is_empty(), "{found:?}");
    // The faults of the records pass: the run and the 6 commits that the check read.
    assert_eq!(passed.len(), 7, "{passed:?}");
    assert_eq!(passed[0], "run");
    let no_verdict: Vec<&String> = outcome
        .lines
        .iter()
        .filter(|l| l.contains("no verdict"))
        .collect();
    assert_eq!(no_verdict.len(), 3, "{:?}", outcome.lines);
    // Two good landings after the fix: each window passes.
    let (found, passed) = found_and_passed(&land_check_after(&[1, 2, 3], Some(3)), "land-check");
    assert!(found.is_empty(), "{found:?}");
    assert_eq!(
        passed[7..],
        ["vm-does-not-answer", "macos-check", "journey-check"]
    );
    // The fault came back after the fix: 3 landings after it give the 3 findings again.
    let outcome = land_check_after(&[0, 1, 3, 4, 5], Some(2));
    let (found, passed) = found_and_passed(&outcome, "land-check");
    assert_eq!(found, WINDOW_IDS);
    assert_eq!(passed.len(), 7, "{passed:?}");
    let macos = &outcome.found[1].output;
    assert!(
        macos[0].starts_with("3 of the landings after "),
        "{macos:?}"
    );
    assert_eq!(macos.len(), 4, "the 3 landings after the fix: {macos:?}");
}

/// The record of the runs of [`land_check_counts_only_the_landings_after_the_landing_of_a_finding`]:
/// a landed repair stays landed while no landing came after it, is confirmed after a good
/// landing, and stays confirmed in the next run, whose window of 20 still holds the old
/// landings.
#[test]
fn a_landed_repair_of_land_check_fails_only_if_its_fault_comes_back_after_the_landing() {
    let (_dir, repo, landings) = six_landings();
    let id = "land-check-macos-check-macos-not-run";
    let state = landed_state("land-check", &LAND_CHECK_WINDOWS[..1], &landings[3], false);
    let store = crate::store::Store::open(state.path()).expect("store");
    let record = |unchecked: &[usize], newest: usize| {
        // The landings up to `newest` are on `main`.
        let mut history = String::new();
        for (index, commit) in landings.iter().enumerate().take(newest + 1).rev() {
            let short = &commit[..10];
            let mark = if unchecked.contains(&index) {
                " (macOS not checked)"
            } else {
                ""
            };
            history.push_str(&format!("{short} landed{mark}  Land x\n"));
        }
        for index in unchecked.iter().filter(|i| **i <= newest) {
            let short = &landings[*index][..10];
            history.push_str(&format!("macOS not checked: {short}  Land x  t: macos x\n"));
        }
        std::fs::create_dir_all(repo.join("tools")).expect("tools");
        ryn_test_rules::script::write(
            &repo.join("tools/land"),
            &format!("#!/bin/sh\ncat <<'END'\n{history}END\n"),
        );
        std::fs::create_dir_all(state.path().join("logs")).expect("logs");
        let mut context = context(state.path());
        context.tree = repo.clone();
        let outcome = land_check(&context);
        let run = crate::store::Run {
            main: landings[newest].clone(),
            now: format!("t{newest}"),
            found: outcome.found,
            passed: outcome.passed,
        };
        store
            .record(&run, &|landing, main| {
                crate::detect::git(&repo, &["merge-base", "--is-ancestor", landing, main]).is_ok()
            })
            .expect("record")
    };
    use crate::finding::State;
    // The fix is the newest landing: no verdict.
    let tally = record(&[0, 1, 2], 3);
    assert!(tally.failed_repairs.is_empty(), "{tally:?}");
    assert_eq!(state_of(&store, id), State::Landed);
    // A good landing after the fix: confirmed.
    let tally = record(&[0, 1, 2], 4);
    assert_eq!(tally.confirmed, [id], "{tally:?}");
    // The next run: the window of 20 still holds the 3 old landings, and the finding stays
    // confirmed.
    let tally = record(&[0, 1, 2], 5);
    assert!(tally.again.is_empty(), "{tally:?}");
    assert_eq!(state_of(&store, id), State::Confirmed);
}

/// The log of the landings with a line for each `(landing, branch, failed test)`, at the
/// landing of that index of [`six_landings`] as its checked merge.
fn landings_log(landings: &[String], lines: &[(usize, &str, &str)]) -> String {
    lines
        .iter()
        .map(|(index, branch, test)| {
            let result = if test.is_empty() {
                "pass\t-\t-".to_owned()
            } else {
                format!("fail\tnextest\t{test}")
            };
            format!(
                "2026-12-17T1{index}:00:00Z\t{branch}\t{}\t{result}\tpass\n",
                landings[*index]
            )
        })
        .collect()
}

/// The ids of the findings and the names of the passes of the detector `landings` on the
/// log `lines` of [`landings_log`], with the finding of the test `test` landed with `cut`
/// and `confirmed` after it if `confirm`, or with no record with `None`.
fn landings_cut(
    test: &str,
    cut: Option<Cut>,
    confirm: bool,
    lines: &[(usize, &str, &str)],
) -> (Vec<String>, Vec<String>) {
    let (_dir, repo, commits) = six_landings();
    let state = match cut {
        Some(cut) => landed_state(
            "landings",
            &[("linux", test, Kind::Unstable)],
            &cut.commit(&repo, &commits),
            confirm,
        ),
        None => tempfile::tempdir().expect("temp"),
    };
    std::fs::write(
        state.path().join("landings.log"),
        landings_log(&commits, lines),
    )
    .expect("log");
    let mut context = context(state.path());
    context.tree = repo;
    context.commit = "main".into();
    found_and_passed(&landings(&context), "landings")
}

#[test]
fn landings_counts_only_the_lines_after_the_landing_of_a_finding() {
    let test = "ryn-a::checks t";
    let id = "landings-ryn-a-checks-t-linux";
    let run = |landing: Option<usize>, lines: &[(usize, &str, &str)]| {
        landings_cut(test, landing.map(Cut::On), false, lines)
    };
    let before = [(0, "sid/a", test), (1, "sid/b", test)];
    // Without a landed finding, the test failed in the gates of 2 branches.
    assert_eq!(run(None, &before).0, [id]);
    // The fix landed after them, and no gate ran on it yet: no verdict.
    let (found, passed) = run(Some(2), &before);
    assert!(found.is_empty(), "{found:?}");
    assert_eq!(passed, [format!("all but {:?}", [test])]);
    // The gate of the landing commit itself is no gate after the fix.
    let (found, passed) = run(Some(2), &[before[0], before[1], (2, "sid/c", "")]);
    assert!(found.is_empty(), "{found:?}");
    assert_eq!(passed, [format!("all but {:?}", [test])]);
    // A gate passed after the fix: the test passes.
    let after = [before[0], before[1], (3, "sid/c", "")];
    let (found, passed) = run(Some(2), &after);
    assert!(found.is_empty(), "{found:?}");
    assert_eq!(passed, ["all but []"]);
    // The test failed again in the gates of 2 branches after the fix.
    let again = [before[0], before[1], (3, "sid/c", test), (4, "sid/d", test)];
    let (found, _) = run(Some(2), &again);
    assert_eq!(found, [id]);
}

/// The review of the first fix: a landing commit that the checked commit does not hold (git
/// does not know it, or it is off `main`) gave "no verdict" on each run for good, so the
/// detectors never found the fault again. Such a fix never reached the landings: the
/// detectors count the whole window.
#[test]
fn a_landing_commit_that_main_does_not_hold_cuts_nothing() {
    let test = "ryn-a::checks t";
    let failed: Vec<(usize, &str, &str)> = ["sid/a", "sid/b", "sid/c", "sid/d", "sid/e", "sid/f"]
        .into_iter()
        .enumerate()
        .map(|(index, branch)| (index, branch, test))
        .collect();
    for cut in [Cut::Unknown, Cut::Side] {
        for confirm in [false, true] {
            let outcome = land_check_cut(&[0, 1, 2, 3, 4, 5], Some(cut), confirm);
            let (found, _) = found_and_passed(&outcome, "land-check");
            assert_eq!(found, WINDOW_IDS, "{cut:?}, confirmed {confirm}");
            assert!(
                !outcome.lines.iter().any(|l| l.contains("no verdict")),
                "{cut:?}, confirmed {confirm}: {:?}",
                outcome.lines
            );
            let (found, passed) = landings_cut(test, Some(cut), confirm, &failed);
            assert_eq!(
                found,
                ["landings-ryn-a-checks-t-linux"],
                "{cut:?}, confirmed {confirm}"
            );
            assert_eq!(passed, ["all but []"], "{cut:?}, confirmed {confirm}");
        }
    }
}

/// The state of the landed finding `name` of `landings` after a run whose log has one line
/// after the landing, with the fields `fields` from its result on.
fn landed_after_line(name: &str, fields: &str) -> crate::finding::State {
    let (_dir, repo, commits) = six_landings();
    let ids = [("linux", name, Kind::Unstable)];
    let state = landed_state("landings", &ids, &commits[2], false);
    let line = format!("2026-12-17T13:00:00Z\tsid/c\t{}\t{fields}\n", commits[3]);
    std::fs::write(state.path().join("landings.log"), line).expect("log");
    let store = crate::store::Store::open(state.path()).expect("store");
    let mut context = context(state.path());
    context.tree = repo;
    context.commit = "main".into();
    let outcome = landings(&context);
    let run = crate::store::Run {
        main: "main".into(),
        now: "t2".into(),
        found: outcome.found,
        passed: outcome.passed,
    };
    store.record(&run, &|_, _| true).expect("record");
    state_of(
        &store,
        &crate::finding::id_of("landings", name, "linux", Kind::Unstable),
    )
}

#[test]
fn only_a_landing_whose_check_passed_confirms_a_landed_finding_of_landings() {
    use crate::finding::State::{Confirmed, Landed};
    let test = "ryn-a::checks t";
    let journey = "journey-gate";
    for (name, fields, state) in [
        (test, "pass\t-\t-\tskipped\tskipped", Landed),
        (test, "pass\t-\t-\tskipped", Landed),
        (test, "fail\trepo-rules\t-\t-\t-", Landed),
        (test, "fail\trepo-rules\trules docs::a\t-\t-", Landed),
        (test, "fail\tnextest\t-\tpass\tpass", Landed),
        (test, "fail\tnextest\tryn-a::checks t\tpass\tpass", Landed),
        (test, "fail\tjourney\t-\tpass\tfail: step 2", Confirmed),
        (test, "pass\t-\t-\tpass\tpass", Confirmed),
        (journey, "pass\t-\t-\tskipped\tskipped", Landed),
        (journey, "fail\tfmt\t-\t-\t-", Landed),
        (journey, "pass\t-\t-\tpass\tnot-checked: no slot", Landed),
        (journey, "pass\t-\t-\tpass\tpass", Confirmed),
    ] {
        assert_eq!(landed_after_line(name, fields), state, "{name}: {fields}");
    }
}

/// A landing of documents only runs no macOS check and no journey.
#[test]
fn a_landing_of_documents_only_gives_no_verdict_on_a_landed_finding_of_land_check() {
    let (_dir, repo, landings) = six_landings();
    let state = landed_state("land-check", &LAND_CHECK_WINDOWS, &landings[3], false);
    std::fs::create_dir_all(repo.join("tools")).expect("tools");
    ryn_test_rules::script::write(
        &repo.join("tools/land"),
        &format!(
            "#!/bin/sh\necho '{} landed (documents only)  Land x'\n",
            &landings[4][..10]
        ),
    );
    let mut context = context(state.path());
    context.tree = repo;
    let outcome = land_check(&context);
    let verdicts: Vec<&String> = outcome
        .lines
        .iter()
        .filter(|l| l.contains("no verdict"))
        .collect();
    assert_eq!(verdicts.len(), 3, "{:?}", outcome.lines);
    assert!(
        outcome.passed.iter().all(|p| p.system == "any"),
        "{:?}",
        outcome.passed
    );
}
