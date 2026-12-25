use super::*;

fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().expect("temp");
    let store = Store::open(dir.path()).expect("store");
    (dir, store)
}

const FULL: &str = "cc9637a70d0f1e2a3b4c5d6e7f8091a2b3c4d5e6";
const SITE: &str = "b8a461704ff658cf7f6d9d6047d9ef1c10f53b10";
const LAND: &str = "99ac9100e0000000000000000000000000000000";
const QUARANTINE: &str = "5a1e0c0de0000000000000000000000000000000";
const WINDOW: &str = "a1d0c0de10000000000000000000000000000000";

struct Stub {
    held: bool,
    test: bool,
}

const GOOD: Stub = Stub {
    held: false,
    test: true,
};

impl Repo for Stub {
    fn on_main(&self, commit: &str) -> Result<String, String> {
        [FULL, SITE, LAND, QUARANTINE, WINDOW]
            .into_iter()
            .find(|full| full.starts_with(commit))
            .map(str::to_owned)
            .ok_or_else(|| format!("{commit} is not on origin/main"))
    }

    fn holds(&self, _of: &str, _commit: &str) -> bool {
        self.held
    }

    fn changes(&self, _commit: &str) -> Result<Changes, String> {
        let file = if self.test { "a_tests.rs" } else { "a.rs" };
        Ok(Changes {
            files: vec![file.into()],
        })
    }
}

fn record(id: &str, detector: &str, kind: &str, state: &str, attempts: &str) -> Finding {
    let text = format!(
        r#"{{
  "id": "{id}",
  "detector": "{detector}",
  "kind": "{kind}",
  "system": "any",
  "name": "{id}",
  "main": "74d95080ba27c5357c5d0770d80a8e0966fc28a1",
  "command": "none",
  "output": ["the fault"],
  "cause": null,
  "alone": [],
  "found": 1,
  "first_found": "2026-12-19T04:03:46Z",
  "last_found": "2026-12-19T04:03:46Z",
  "last_passed": null,
  "state": "{state}",
  "attempts": [{attempts}],
  "landing": null,
  "question": "Which option is right?",
  "options": ["A: the first", "B: the second"],
  "notes": ["2026-12-19T04:03:46Z: escalated: Which option is right?"]
}}"#
    );
    serde_json::from_str(&text).expect("record")
}

fn failed_attempt(id: &str, started: &str) -> String {
    format!(
        r#"{{"started": "{started}", "branch": "repair/{id}", "result": "failed: no fix and no commit"}}"#
    )
}

fn escalated(store: &Store, id: &str, detector: &str, attempts: &str) {
    let finding = record(id, detector, "fault", "escalated", attempts);
    store.save(&finding).expect("save");
}

const NOW: &str = "2026-12-20T15:00:00Z";

fn answer(store: &Store, id: &str, decision: Decision) -> Result<Finding, String> {
    store.answer(id, &decision, "the words of the owner", NOW, &GOOD)
}

fn path(store: &Store, folder: &str, id: &str) -> PathBuf {
    store.dir.join(folder).join(format!("{id}.json"))
}

#[test]
fn the_answers_of_2026_12_20_end_three_records_and_three_wait_for_their_carrier() {
    let (_dir, store) = store();
    let macos =
        "macos-tests-checks-reader-find-find-again-selects-the-old-words-so-that-typing-r-c194f099";
    escalated(
        &store,
        macos,
        "macos-tests",
        &failed_attempt(macos, "2026-12-19T05:29:37Z"),
    );
    let toast = "owner-toast-covers-add-to-shelf-any";
    escalated(&store, toast, "owner", "");
    let csv = "owner-site-crates-csv-not-up-to-date-any";
    escalated(
        &store,
        csv,
        "owner",
        &failed_attempt(csv, "2026-12-20T00:01:07Z"),
    );
    let land_check = "land-check-macos-check-macos-not-run";
    store
        .save(&record(
            land_check,
            "land-check",
            "not-run",
            "escalated",
            "",
        ))
        .expect("save");
    let window = "owner-repair-detectors-with-a-window-count-landings-before-the-fix-any";
    let kobo = "journeys-kobo-sync-macos";
    escalated(
        &store,
        kobo,
        "journeys",
        &failed_attempt(kobo, "2026-12-20T04:04:19Z"),
    );
    let kindle = "owner-kindle-sync-check-misses-appledouble-files-any";
    escalated(&store, kindle, "owner", "");
    let quarantine = "owner-no-quarantine-files-on-an-e-reader-any";
    for carrier in [quarantine, window] {
        store
            .save(&record(carrier, "owner", "fault", "open", ""))
            .expect("save");
    }

    for (id, commit, full) in [(macos, "cc9637a70", FULL), (csv, "b8a461704", SITE)] {
        let done = answer(&store, id, Decision::Landed(commit.into())).expect(id);
        assert_eq!(done.state, State::Landed, "{id}");
        assert_eq!(done.landing.as_deref(), Some(full), "{id}");
    }
    let done = answer(&store, toast, Decision::Keep).expect(toast);
    assert_eq!(done.state, State::Kept);
    assert!(path(&store, "closed", toast).exists());
    for (id, carrier) in [
        (kobo, quarantine),
        (kindle, quarantine),
        (land_check, window),
    ] {
        let done = answer(&store, id, Decision::Carried(carrier.into())).expect(id);
        assert_eq!(done.state, State::Escalated, "{id}");
        assert!(path(&store, "escalated", id).exists(), "{id}");
    }
    assert_eq!(escalated_count(&store), 3);
    assert!(store.all_reminders().expect("reminders").is_empty());

    let printed = land(&store, quarantine, QUARANTINE);
    let text =
        format!("{quarantine} landed as {QUARANTINE}, which carries the answer of the owner");
    let mut wanted: Vec<String> = [kindle, kobo]
        .iter()
        .map(|id| {
            format!(
                "carried: {id}: run tools/repair answer {id} --text \"{text}\" landed {QUARANTINE}"
            )
        })
        .collect();
    wanted.sort();
    let mut sorted = printed.clone();
    sorted.sort();
    assert_eq!(sorted, wanted);
    assert_eq!(store.all_reminders().expect("detect"), printed);
    run_printed(&store, &printed, QUARANTINE);
    assert_eq!(escalated_count(&store), 1);
    let printed = land(&store, window, WINDOW);
    assert_eq!(printed.len(), 1);
    run_printed(&store, &printed, WINDOW);
    assert_eq!(escalated_count(&store), 0);
    assert!(store.all_reminders().expect("reminders").is_empty());
}

fn escalated_count(store: &Store) -> usize {
    std::fs::read_dir(store.dir.join("escalated"))
        .expect("escalated")
        .count()
}

fn land(store: &Store, carrier: &str, commit: &str) -> Vec<String> {
    store
        .start(
            carrier,
            &format!("repair/{carrier}"),
            "2026-12-21T04:00:00Z",
        )
        .expect("start");
    let changes = |_: &str| {
        Ok(Changes {
            files: vec!["crates/ryn-device-files/src/files_tests.rs".into()],
        })
    };
    let landed = store
        .landed(carrier, commit, "2026-12-21T05:00:00Z", &changes)
        .expect("landed");
    store.reminders(&landed).expect("reminders")
}

fn run_printed(store: &Store, printed: &[String], commit: &str) {
    for line in printed {
        let (id, text, words) = command_of(line);
        let done = store
            .answer(
                &id,
                &Decision::parse(&words).expect("parse"),
                &text,
                NOW,
                &GOOD,
            )
            .expect(&id);
        assert_eq!(done.state, State::Landed, "{id}");
        assert_eq!(done.landing.as_deref(), Some(commit), "{id}");
    }
}

fn command_of(line: &str) -> (String, String, Vec<String>) {
    let (_, command) = line
        .split_once(": run tools/repair answer ")
        .expect("a command");
    let (id, rest) = command.split_once(" --text \"").expect("--text");
    let (text, words) = rest.split_once("\" ").expect("the end of the text");
    let words = words.split_whitespace().map(str::to_owned).collect();
    (id.to_owned(), text.to_owned(), words)
}

#[test]
fn an_answer_keeps_its_text_word_for_word_with_its_time_and_the_question_in_its_note() {
    let (_dir, store) = store();
    let id = "owner-toast-covers-add-to-shelf-any";
    escalated(&store, id, "owner", "");
    let text = "do A with a switcher that user can press to switch between diff targets";
    let finding = store
        .answer(id, &Decision::Repair, text, NOW, &GOOD)
        .expect("answer");
    let note = finding.notes.last().expect("note");
    assert_eq!(
        note,
        &format!(
            "{NOW}: the answer of the owner: \"{text}\". The question was: Which option is \
             right? The options were: A: the first; B: the second. The result: repair: {id} is \
             open again, with 2 new attempts"
        )
    );
    assert_eq!(finding.question, None);
    assert!(finding.options.is_empty());
    assert_eq!(
        finding.answer,
        Some(Answer {
            at: NOW.into(),
            decision: Decision::Repair,
            saw: Vec::new(),
            cause: None,
        })
    );
    assert_eq!(store.need(id).expect("get"), finding);
}

#[test]
fn an_answer_repair_opens_the_finding_with_two_new_attempts() {
    let (_dir, store) = store();
    let id = "journeys-kobo-sync-macos";
    let attempts = [
        failed_attempt(id, "2026-12-19T04:00:00Z"),
        failed_attempt(id, "2026-12-20T04:00:00Z"),
    ]
    .join(", ");
    escalated(&store, id, "journeys", &attempts);
    let finding = answer(&store, id, Decision::Repair).expect("answer");
    assert_eq!(finding.state, State::Open);
    assert!(path(&store, "open", id).exists());
    assert!(!path(&store, "escalated", id).exists());
    let branch = format!("repair/{id}");
    store
        .start(id, &branch, "2026-12-20T15:01:00Z")
        .expect("the first attempt after the answer");
    store
        .failed(id, "no fix", "2026-12-20T15:30:00Z")
        .expect("failed");
    store
        .start(id, &branch, "2026-12-20T15:31:00Z")
        .expect("the second attempt after the answer");
    store
        .failed(id, "no fix", "2026-12-20T16:00:00Z")
        .expect("failed");
    let refused = store
        .start(id, &branch, "2026-12-20T16:01:00Z")
        .expect_err("a third attempt after the answer");
    assert!(
        refused.contains("had 2 attempts after the last answer of the owner"),
        "{refused}"
    );
}

#[test]
fn an_attempt_that_starts_in_the_second_of_the_answer_counts() {
    let (_dir, store) = store();
    let id = "journeys-kobo-sync-macos";
    escalated(&store, id, "journeys", "");
    answer(&store, id, Decision::Repair).expect("answer");
    let branch = format!("repair/{id}");
    store.start(id, &branch, NOW).expect("in the same second");
    store.failed(id, "no fix", NOW).expect("failed");
    store.start(id, &branch, NOW).expect("second");
    store.failed(id, "no fix", NOW).expect("failed");
    let refused = store.start(id, &branch, NOW).expect_err("third");
    assert!(refused.contains("had 2 attempts"), "{refused}");
}

#[test]
fn an_answer_landed_takes_the_full_commit_and_the_next_detect_confirms_it() {
    let (_dir, store) = store();
    let id =
        "macos-tests-checks-reader-find-find-again-selects-the-old-words-so-that-typing-r-c194f099";
    let attempt = failed_attempt(id, "2026-12-19T05:29:37Z");
    escalated(&store, id, "macos-tests", &attempt);
    let finding = answer(&store, id, Decision::Landed("cc9637a70".into())).expect("answer");
    assert_eq!(finding.state, State::Landed);
    assert_eq!(finding.landing.as_deref(), Some(FULL));
    assert_eq!(
        finding.answer.expect("answer").decision,
        Decision::Landed(FULL.into())
    );
    assert_eq!(finding.attempts.len(), 1);
    assert!(path(&store, "open", id).exists());
    let run = Run {
        main: "d1".into(),
        now: "2026-12-21T03:00:00Z".into(),
        found: vec![],
        passed: vec![Pass::all("macos-tests", "any")],
    };
    let tally = store
        .record(&run, &|landing, _| landing == FULL)
        .expect("run");
    assert_eq!(tally.confirmed, [id]);
    assert_eq!(store.need(id).expect("get").state, State::Confirmed);
}

#[test]
fn a_fault_found_again_after_a_fix_that_the_owner_named_goes_back_to_the_owner() {
    let (_dir, store) = store();
    let seen = Observation::new("macos-tests", Kind::Fault, "macos", "checks find", "none");
    let id = seen.id();
    let run = |main: &str| Run {
        main: main.into(),
        now: format!("time of {main}"),
        found: vec![seen.clone()],
        passed: vec![],
    };
    store.record(&run("c1"), &|_, _| false).expect("found");
    store
        .start(&id, &format!("repair/{id}"), "t1")
        .expect("start");
    store
        .failed(&id, "no fix and no commit", "t2")
        .expect("failed");
    store
        .escalate(&id, "What closes it?", &[], "t3")
        .expect("escalate");
    answer(&store, &id, Decision::Landed("cc9637a70".into())).expect("answer");
    let tally = store.record(&run("c2"), &|_, _| false).expect("again");
    assert_eq!(tally.named_landings, std::slice::from_ref(&id));
    assert!(tally.failed_repairs.is_empty());
    let finding = store.need(&id).expect("get");
    assert_eq!(finding.state, State::Escalated);
    assert!(path(&store, "escalated", &id).exists());
    assert_eq!(
        finding.attempts[0].result.as_deref(),
        Some("failed: no fix and no commit")
    );
    assert_eq!(finding.answer, None);
    let question = format!(
        "The fix {FULL} that the owner named did not fix {id}: the fault came back on c2. What \
         now?"
    );
    assert_eq!(finding.question.as_deref(), Some(question.as_str()));
    assert_eq!(finding.options.len(), 3);
    let note = finding.notes.last().expect("note");
    assert!(
        note.contains(&format!(
            "after the landing {FULL} that the owner named: escalated"
        )),
        "{note}"
    );
}

#[test]
fn a_fault_on_a_commit_older_than_the_fix_that_the_owner_named_asks_nothing() {
    let (_dir, store) = store();
    let (id, run) = asked(&store, noisy("quit", 12, "QJdzBE"));
    answer(&store, &id, Decision::Landed("cc9637a70".into())).expect("answer");
    let holds = |landing: &str, commit: &str| landing == FULL && commit != "c1";
    let find = |main: &str| {
        store
            .record(&run(main, noisy("quit", 12, "QJdzBE")), &holds)
            .expect("again")
    };
    assert!(find("c1").named_landings.is_empty());
    let finding = store.need(&id).expect("get");
    assert_eq!(finding.state, State::Landed);
    assert_eq!(finding.question, None);
    assert_eq!(find("c2").named_landings, [id]);
}

#[test]
fn a_new_text_of_the_owner_opens_a_landed_finding_on_each_commit() {
    let (_dir, store) = store();
    let seen = Observation::new("owner", Kind::Fault, "any", "lost", "none");
    let id = seen.id();
    let mut landed = record(&id, "owner", "fault", "landed", "");
    landed.landing = Some(FULL.into());
    store.save(&landed).expect("save");
    let run = Run {
        main: "c1".into(),
        now: "t".into(),
        found: vec![seen.with_output(vec!["it is lost again".into()])],
        passed: vec![],
    };
    let holds = |_: &str, commit: &str| commit != "c1";
    let tally = store.record(&run, &holds).expect("again");
    assert_eq!(tally.named_landings, [id]);
}

#[test]
fn an_answer_landed_of_a_finding_of_the_owner_needs_a_changed_test() {
    let (_dir, store) = store();
    let id = "owner-site-crates-csv-not-up-to-date-any";
    escalated(&store, id, "owner", "");
    let no_test = Stub {
        held: false,
        test: false,
    };
    let refused = store
        .answer(
            id,
            &Decision::Landed("b8a461704".into()),
            "x",
            NOW,
            &no_test,
        )
        .expect_err("no test");
    assert!(
        refused.contains("is a fault that a person found"),
        "{refused}"
    );
    assert!(refused.contains("needs a test"), "{refused}");
    assert_eq!(store.need(id).expect("get").state, State::Escalated);
    let finding = answer(&store, id, Decision::Landed("b8a461704".into())).expect("answer");
    assert_eq!(finding.state, State::Landed);
}

#[test]
fn an_answer_landed_of_another_detector_needs_no_test() {
    let (_dir, store) = store();
    let id = "land-check-macos-check-macos-not-run";
    escalated(&store, id, "land-check", "");
    let no_test = Stub {
        held: false,
        test: false,
    };
    let finding = store
        .answer(
            id,
            &Decision::Landed("99ac9100e".into()),
            "x",
            NOW,
            &no_test,
        )
        .expect("answer");
    assert_eq!(finding.state, State::Landed);
}

#[test]
fn an_answer_landed_with_a_commit_that_the_run_of_the_last_find_held_is_refused() {
    let (_dir, store) = store();
    let id = "journeys-linux-read-continue";
    escalated(&store, id, "journeys", "");
    let held = Stub {
        held: true,
        test: true,
    };
    let refused = store
        .answer(id, &Decision::Landed("cc9637a70".into()), "x", NOW, &held)
        .expect_err("older");
    assert!(
        refused.contains(&format!(
            "cc9637a70 cannot be the fix of {id}: the run of its last find on \
             74d95080ba27c5357c5d0770d80a8e0966fc28a1 held cc9637a70 already"
        )),
        "{refused}"
    );
    assert_eq!(store.need(id).expect("get").state, State::Escalated);
}

#[test]
fn an_answer_landed_of_a_finding_of_the_owner_takes_a_fix_older_than_the_find() {
    let (_dir, store) = store();
    let id = "owner-toast-covers-add-to-shelf-any";
    escalated(&store, id, "owner", "");
    let held = |test| Stub { held: true, test };
    let landed = Decision::Landed("cc9637a70".into());
    let refused = store
        .answer(id, &landed, "x", NOW, &held(false))
        .expect_err("no test");
    assert!(refused.contains("needs a test"), "{refused}");
    let finding = store
        .answer(id, &landed, "x", NOW, &held(true))
        .expect("the fix of an older build");
    assert_eq!(finding.state, State::Landed);
    assert_eq!(finding.landing.as_deref(), Some(FULL));
}

fn noisy(step: &str, seconds: u32, tmp: &str) -> Vec<String> {
    vec![
        format!("FAIL read-continue at step \"{step}\" after {seconds}.2 s"),
        format!("  log: /tmp/.tmp{tmp}/journey.log (thread 0x7ffd{seconds}a)"),
        format!("  on main cedf85776177865d34c7e539039c1a79{seconds:04}"),
        String::new(),
    ]
}

fn asked(store: &Store, output: Vec<String>) -> (String, impl Fn(&str, Vec<String>) -> Run) {
    let seen = Observation::new("journeys", Kind::Fault, "linux", "read-continue", "none");
    let id = seen.id();
    let run = move |main: &str, output: Vec<String>| Run {
        main: main.into(),
        now: format!("time of {main}"),
        found: vec![seen.clone().with_output(output)],
        passed: vec![],
    };
    store
        .record(&run("c1", output), &|_, _| false)
        .expect("found");
    store
        .escalate(&id, "Keep it?", &["yes".into(), "no".into()], "t")
        .expect("escalate");
    (id, run)
}

fn kept(store: &Store, output: Vec<String>) -> (String, impl Fn(&str, Vec<String>) -> Run) {
    let (id, run) = asked(store, output);
    let finding = answer(store, &id, Decision::Keep).expect("answer");
    assert_eq!(finding.state, State::Kept);
    assert_eq!(finding.answer.expect("answer").saw, finding.output);
    (id, run)
}

#[test]
fn a_kept_finding_found_again_with_the_same_fault_and_other_noise_stays_kept() {
    let (_dir, store) = store();
    let (id, run) = kept(&store, noisy("quit", 12, "QJdzBE"));
    assert!(path(&store, "closed", &id).exists());
    let notes = store.need(&id).expect("get").notes.len();
    let tally = store
        .record(&run("c2", noisy("quit", 97, "s6LV4m")), &|_, _| false)
        .expect("again");
    assert_eq!(tally.kept, std::slice::from_ref(&id));
    assert!(tally.again.is_empty() && tally.kept_changed.is_empty());
    let finding = store.need(&id).expect("get");
    assert_eq!(finding.state, State::Kept);
    assert_eq!(finding.found, 2);
    assert_eq!(finding.notes.len(), notes);
    assert!(path(&store, "closed", &id).exists());
    let refused = store
        .start(&id, &format!("repair/{id}"), "t")
        .expect_err("start");
    assert!(refused.contains("is kept"), "{refused}");
}

#[test]
fn a_kept_finding_found_again_with_another_fault_goes_back_to_the_owner() {
    let (_dir, store) = store();
    let (id, run) = kept(&store, noisy("quit", 12, "QJdzBE"));
    let tally = store
        .record(&run("c2", noisy("open book", 12, "QJdzBE")), &|_, _| false)
        .expect("again");
    assert_eq!(tally.kept_changed, std::slice::from_ref(&id));
    assert!(tally.kept.is_empty());
    let finding = store.need(&id).expect("get");
    assert_eq!(finding.state, State::Escalated);
    assert!(path(&store, "escalated", &id).exists());
    let question = finding.question.expect("question");
    for words in [
        "changed since the owner kept it",
        "before: FAIL read-continue at step \"quit\" after 12.2 s; now: FAIL read-continue at \
         step \"open book\" after 12.2 s. Keep",
    ] {
        assert!(question.contains(words), "{words}\n{question}");
    }
    assert_eq!(finding.options.len(), 2);
}

#[test]
fn a_kept_finding_of_a_detector_that_did_not_run_is_not_confirmed_by_a_pass() {
    let (_dir, store) = store();
    let why = crate::finding::Why::machine("no lease in 60 minutes");
    let seen = Observation::not_run("journeys", "linux", "help", "none", &why);
    let id = seen.id();
    let run = Run {
        main: "c1".into(),
        now: "t".into(),
        found: vec![seen],
        passed: vec![],
    };
    store.record(&run, &|_, _| false).expect("found");
    store.escalate(&id, "Keep it?", &[], "t").expect("escalate");
    answer(&store, &id, Decision::Keep).expect("keep");
    let pass = Run {
        main: "c2".into(),
        now: "t2".into(),
        found: vec![],
        passed: vec![Pass::all("journeys", "linux")],
    };
    let tally = store.record(&pass, &|_, _| true).expect("pass");
    assert!(tally.confirmed.is_empty());
    assert_eq!(store.need(&id).expect("get").state, State::Kept);
}

#[test]
fn a_landed_finding_of_the_owner_is_confirmed_by_a_pass_of_owner_on_a_commit_that_holds_it() {
    let (_dir, store) = store();
    let observe = |name: &str| {
        Observation::new(
            "owner",
            Kind::Fault,
            "any",
            name,
            "none: the owner wrote the fault in free text",
        )
    };
    let found = Run {
        main: "c0".into(),
        now: "t0".into(),
        found: vec![observe("landed"), observe("open"), observe("asked")],
        passed: vec![],
    };
    store.record(&found, &|_, _| false).expect("found");
    let landed = "owner-landed-any";
    store
        .start(landed, &format!("repair/{landed}"), "t1")
        .expect("start");
    let both = |_: &str| {
        Ok(Changes {
            files: vec!["a_tests.rs".into()],
        })
    };
    store.landed(landed, "l1", "t2", &both).expect("landed");
    store
        .escalate("owner-asked-any", "Which?", &[], "t3")
        .expect("escalate");
    let pass = |main: &str| Run {
        main: main.into(),
        now: format!("time of {main}"),
        found: vec![],
        passed: vec![Pass::all("owner", "any")],
    };
    let holds = |landing: &str, main: &str| landing == "l1" && main == "c2";
    let tally = store.record(&pass("c1"), &holds).expect("c1");
    assert!(tally.confirmed.is_empty());
    assert_eq!(store.need(landed).expect("get").state, State::Landed);
    let tally = store.record(&pass("c2"), &holds).expect("c2");
    assert_eq!(tally.confirmed, [landed]);
    assert!(path(&store, "closed", landed).exists());
    let open = store.need("owner-open-any").expect("open");
    assert_eq!(open.state, State::Open);
    assert_eq!(open.last_passed, None);
    let asked = store.need("owner-asked-any").expect("asked");
    assert_eq!(asked.state, State::Escalated);
    assert_eq!(asked.last_passed, None);
}

#[test]
fn an_answer_is_refused_for_a_finding_that_is_not_escalated() {
    let (_dir, store) = store();
    for state in ["open", "in repair", "landed", "confirmed", "kept"] {
        let id = format!("journeys-{}-linux", state.replace(' ', "-"));
        let finding = record(&id, "journeys", "fault", state, "");
        store.save(&finding).expect("save");
        let refused = answer(&store, &id, Decision::Repair).expect_err(state);
        assert!(
            refused.contains(&format!(
                "{id} is {state}: only an escalated finding takes an answer of the owner"
            )),
            "{refused}"
        );
        assert_eq!(store.need(&id).expect("get"), finding, "{state}");
    }
    let refused = answer(&store, "no-such-finding", Decision::Repair).expect_err("unknown");
    assert!(refused.contains("no finding no-such-finding"), "{refused}");
}

#[test]
fn an_answer_without_text_is_refused() {
    let (_dir, store) = store();
    let id = "owner-toast-covers-add-to-shelf-any";
    escalated(&store, id, "owner", "");
    let refused = store
        .answer(id, &Decision::Keep, " ", NOW, &GOOD)
        .expect_err("no text");
    assert!(refused.contains("has no text"), "{refused}");
    assert_eq!(store.need(id).expect("get").state, State::Escalated);
}

#[test]
fn an_answer_landed_with_a_commit_that_is_not_on_origin_main_is_refused() {
    let (_dir, store) = store();
    let id = "owner-toast-covers-add-to-shelf-any";
    escalated(&store, id, "owner", "");
    let refused = store
        .answer(id, &Decision::Landed("f00".into()), "x", NOW, &GOOD)
        .expect_err("not on main");
    assert!(refused.contains("not on origin/main"), "{refused}");
    let finding = store.need(id).expect("get");
    assert_eq!(finding.state, State::Escalated);
    assert_eq!(finding.landing, None);
}

fn repository() -> (tempfile::TempDir, String, String) {
    let dir = tempfile::tempdir().expect("temp");
    let repo = dir.path();
    let git = |args: &[&str]| {
        let mut all = vec!["-c", "user.name=t", "-c", "user.email=t@t"];
        all.extend_from_slice(args);
        crate::detect::git(repo, &all).expect("git")
    };
    git(&["init", "-q", "-b", "main"]);
    std::fs::write(repo.join("a_tests.rs"), "").expect("write");
    git(&["add", "."]);
    git(&["commit", "-q", "-m", "fix"]);
    let fix = git(&["rev-parse", "HEAD"]);
    git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git(&["tag", "-a", "v1", "-m", "v1"]);
    git(&["commit", "-q", "--allow-empty", "-m", "branch only"]);
    let branch = git(&["rev-parse", "HEAD"]);
    (dir, fix, branch)
}

#[test]
fn on_main_gives_the_full_commit_only_for_a_commit_of_origin_main() {
    let (dir, fix, branch) = repository();
    let repo = dir.path();
    assert_eq!(on_main(repo, &fix[..9]).expect("on main"), fix);
    assert_eq!(on_main(repo, "v1").expect("a tag"), fix);
    let refused = on_main(repo, &branch).expect_err("not on main");
    assert!(refused.contains("is not on origin/main"), "{refused}");
    let refused = on_main(repo, "0000000").expect_err("no commit");
    assert!(refused.contains("no commit 0000000"), "{refused}");
    let tree = crate::detect::git(repo, &["rev-parse", "HEAD^{tree}"]).expect("tree");
    let refused = on_main(repo, &tree).expect_err("a tree");
    assert!(refused.contains(&format!("no commit {tree}")), "{refused}");
}

#[test]
fn git_holds_a_commit_only_in_its_descendants_and_never_in_an_unknown_commit() {
    let (dir, fix, branch) = repository();
    let git = Git(dir.path());
    assert!(git.holds(&branch, &fix));
    assert!(git.holds(&fix, &fix));
    assert!(!git.holds(&fix, &branch));
    assert!(!git.holds("74d95080ba27c5357c5d0770d80a8e0966fc28a1", &fix));
    assert!(git.changes(&branch).expect("changes").files.is_empty());
}

#[test]
fn on_main_refuses_a_short_commit_of_two_commits() {
    let dir = tempfile::tempdir().expect("temp");
    let repo = dir.path();
    crate::detect::git(repo, &["init", "-q", "-b", "main"]).expect("init");
    let mut stream = String::new();
    for i in 1..=1500 {
        let text = format!("c{i}\n");
        stream.push_str(&format!(
            "commit refs/heads/main\nmark :{i}\ncommitter t <t@t> 1700000000 +0000\ndata {}\n{text}",
            text.len()
        ));
        if i > 1 {
            stream.push_str(&format!("from :{}\n", i - 1));
        }
        stream.push('\n');
    }
    let mut import = std::process::Command::new("git")
        .args(["fast-import", "--quiet"])
        .current_dir(repo)
        .stdin(std::process::Stdio::piped())
        .spawn()
        .expect("fast-import");
    std::io::Write::write_all(import.stdin.as_mut().expect("stdin"), stream.as_bytes())
        .expect("stream");
    drop(import.stdin.take());
    assert!(import.wait().expect("wait").success());
    crate::detect::git(repo, &["update-ref", "refs/remotes/origin/main", "main"]).expect("ref");
    let all = crate::detect::git(repo, &["rev-list", "main"]).expect("rev-list");
    let mut seen = std::collections::BTreeSet::new();
    let short = all
        .lines()
        .map(|c| &c[..4])
        .find(|p| !seen.insert(*p))
        .expect("two commits with the same first 4 digits");
    let refused = on_main(repo, short).expect_err("ambiguous");
    assert!(refused.contains(&format!("no commit {short}")), "{refused}");
    assert!(refused.contains("ambiguous"), "{refused}");
}

#[test]
fn an_answer_carried_keeps_the_finding_escalated_and_names_its_carrier() {
    let (_dir, store) = store();
    let id = "journeys-kobo-sync-macos";
    escalated(&store, id, "journeys", "");
    let carrier = "owner-no-quarantine-files-on-an-e-reader-any";
    let refused = answer(&store, id, Decision::Carried(carrier.into())).expect_err("unknown");
    assert!(
        refused.contains(&format!("no finding {carrier}")),
        "{refused}"
    );
    let refused = answer(&store, id, Decision::Carried(id.into())).expect_err("itself");
    assert!(refused.contains("cannot carry itself"), "{refused}");
    assert_eq!(store.need(id).expect("get").answer, None);
    store
        .save(&record(carrier, "owner", "fault", "open", ""))
        .expect("save");
    let finding = answer(&store, id, Decision::Carried(carrier.into())).expect("carried");
    assert_eq!(finding.state, State::Escalated);
    assert!(path(&store, "escalated", id).exists());
    assert_eq!(finding.carried_by(), Some(carrier));
    assert_eq!(finding.question, None);
    let note = finding.notes.last().expect("note");
    assert!(
        note.ends_with(&format!(
            "The result: carried: {carrier} (open) carries the decision; {id} stays escalated \
             until it lands"
        )),
        "{note}"
    );
    assert_eq!(store.carried_by(carrier).expect("carried"), [finding]);
}

fn carried_store() -> (tempfile::TempDir, Store, &'static str, &'static str) {
    let (dir, store) = store();
    let (id, carrier) = ("journeys-kobo-sync-macos", "owner-q-any");
    escalated(&store, id, "journeys", "");
    store
        .save(&record(carrier, "owner", "fault", "open", ""))
        .expect("save");
    answer(&store, id, Decision::Carried(carrier.into())).expect("carried");
    (dir, store, id, carrier)
}

#[test]
fn a_carrier_that_is_open_or_in_repair_gives_no_reminder() {
    let (_dir, store, _id, carrier) = carried_store();
    let open = store.need(carrier).expect("open");
    assert!(store.reminders(&open).expect("open").is_empty());
    let started = store
        .start(carrier, &format!("repair/{carrier}"), "t1")
        .expect("start");
    assert!(store.reminders(&started).expect("in repair").is_empty());
    let failed = store.failed(carrier, "no fix", "t2").expect("failed");
    assert!(store.reminders(&failed).expect("one attempt").is_empty());
    assert!(store.all_reminders().expect("detect").is_empty());
}

#[test]
fn a_carrier_that_landed_or_was_confirmed_gives_the_command_of_the_answer() {
    let (_dir, store, id, carrier) = carried_store();
    let command = format!(
        "carried: {id}: run tools/repair answer {id} --text \"{carrier} landed as {LAND}, which \
         carries the answer of the owner\" landed {LAND}"
    );
    for state in [State::Landed, State::Confirmed] {
        let mut ended = store.need(carrier).expect("carrier");
        ended.state = state;
        ended.landing = Some(LAND.into());
        store.save(&ended).expect("save");
        assert_eq!(
            store.reminders(&ended).expect("reminders"),
            std::slice::from_ref(&command)
        );
        assert_eq!(
            store.all_reminders().expect("detect"),
            std::slice::from_ref(&command)
        );
    }
}

#[test]
fn a_carrier_that_ended_without_a_landing_sends_the_finding_back_to_the_owner() {
    let without = |how: &str| {
        format!(
            "carried: journeys-kobo-sync-macos: its carrier owner-q-any is {how}, with no \
             landing: escalate journeys-kobo-sync-macos again with the question of owner-q-any"
        )
    };
    let own = |how: &str| {
        format!(
            "carried: journeys-kobo-sync-macos: its carrier owner-q-any is {how}, with no \
             landing: escalate journeys-kobo-sync-macos again with its last question; \
             owner-q-any carries no decision"
        )
    };
    let (_dir, store, _id, carrier) = carried_store();
    let ended = store
        .escalate(carrier, "Which?", &[], "t1")
        .expect("escalate");
    assert_eq!(store.reminders(&ended).expect("r"), [without("escalated")]);
    assert_eq!(
        store.all_reminders().expect("detect"),
        [without("escalated")]
    );
    let ended = answer(&store, carrier, Decision::Keep).expect("keep");
    assert_eq!(store.reminders(&ended).expect("r"), [own("kept")]);
    assert_eq!(store.all_reminders().expect("detect"), [own("kept")]);
    let (_dir, store, _id, carrier) = carried_store();
    let branch = format!("repair/{carrier}");
    for at in ["t1", "t2"] {
        store.start(carrier, &branch, at).expect("start");
        let failed = store.failed(carrier, "no fix", at).expect("failed");
        let limit = at == "t2";
        assert_eq!(
            store.reminders(&failed).expect("r"),
            if limit {
                vec![without("at the limit of its attempts")]
            } else {
                vec![]
            },
            "{at}"
        );
    }
    let (_dir, store, _id, carrier) = carried_store();
    let mut ended = store.need(carrier).expect("carrier");
    ended.state = State::Confirmed;
    store.save(&ended).expect("save");
    assert_eq!(
        store.reminders(&ended).expect("r"),
        [own("confirmed with no landing")]
    );
}

#[test]
fn a_carried_finding_that_goes_to_the_owner_again_has_no_carrier_and_no_reminder() {
    let (_dir, store, id, carrier) = carried_store();
    let ended = store
        .escalate(carrier, "Which?", &[], "t1")
        .expect("escalate");
    assert_eq!(store.reminders(&ended).expect("r").len(), 1);
    let again = store
        .escalate(id, "Which? (the question of owner-q-any)", &[], "t2")
        .expect("again");
    assert_eq!(again.answer, None);
    assert_eq!(again.carried_by(), None);
    assert!(store.reminders(&ended).expect("r").is_empty());
    assert!(store.all_reminders().expect("detect").is_empty());
}

#[test]
fn a_carrier_without_a_record_is_named_in_the_reminders_of_detect() {
    let (_dir, store, _id, carrier) = carried_store();
    std::fs::remove_file(path(&store, "open", carrier)).expect("remove");
    assert_eq!(
        store.all_reminders().expect("detect"),
        [format!("carried: the carrier {carrier} has no record")]
    );
}

#[test]
fn a_second_keep_moves_the_new_question_to_the_note_and_the_question_ends_with_one_stop() {
    let (_dir, store) = store();
    let fault = |what: &str| vec![format!("FAIL read-continue: the book did not {what}.")];
    let (id, run) = kept(&store, fault("open"));
    store
        .record(&run("c2", fault("close")), &|_, _| false)
        .expect("again");
    let asked = store.need(&id).expect("get");
    let question = asked.question.clone().expect("question");
    assert!(!question.contains(".."), "{question}");
    assert!(
        question.contains(
            "before: FAIL read-continue: the book did not open; now: FAIL read-continue: the \
             book did not close. Keep"
        ),
        "{question}"
    );
    assert!(question.ends_with("Keep the new fault too, or repair it?"));
    let finding = answer(&store, &id, Decision::Keep).expect("second keep");
    assert_eq!(finding.state, State::Kept);
    assert_eq!(finding.question, None);
    assert!(finding.options.is_empty());
    let note = finding.notes.last().expect("note");
    assert!(
        note.contains(&format!("The question was: {question}")),
        "{note}"
    );
    assert_eq!(finding.answer.expect("answer").saw, asked.output);
}

fn asked_not_run() -> (
    tempfile::TempDir,
    Store,
    String,
    impl Fn(&str, crate::finding::Why) -> Run,
) {
    let (dir, store) = store();
    let seen =
        |why: &crate::finding::Why| Observation::not_run("journeys", "linux", "help", "none", why);
    let run = move |main: &str, why: crate::finding::Why| Run {
        main: main.into(),
        now: format!("time of {main}"),
        found: vec![seen(&why)],
        passed: vec![],
    };
    let first = crate::finding::Why::machine("no lease in 60 minutes");
    store
        .record(&run("c1", first.clone()), &|_, _| false)
        .expect("found");
    let id = seen(&first).id();
    store.escalate(&id, "Keep it?", &[], "t").expect("escalate");
    (dir, store, id, run)
}

fn kept_not_run() -> (
    tempfile::TempDir,
    Store,
    String,
    impl Fn(&str, crate::finding::Why) -> Run,
) {
    let (dir, store, id, run) = asked_not_run();
    let kept = answer(&store, &id, Decision::Keep).expect("keep");
    assert_eq!(kept.answer.expect("answer").cause, Some(Cause::Machine));
    (dir, store, id, run)
}

#[test]
fn a_kept_finding_of_a_detector_that_did_not_run_stays_kept_while_its_cause_is_the_same() {
    let (_dir, store, id, run) = kept_not_run();
    let why = crate::finding::Why::machine("the disk of the host is full");
    let tally = store.record(&run("c2", why), &|_, _| false).expect("again");
    assert_eq!(tally.kept, std::slice::from_ref(&id));
    assert!(tally.kept_changed.is_empty());
    assert_eq!(store.need(&id).expect("get").state, State::Kept);
}

#[test]
fn a_kept_finding_of_a_detector_that_did_not_run_goes_back_to_the_owner_when_its_cause_changes() {
    let (_dir, store, id, run) = kept_not_run();
    let why = crate::finding::Why::repository("the build of ryn-journeys fails");
    let tally = store.record(&run("c2", why), &|_, _| false).expect("again");
    assert_eq!(tally.kept_changed, std::slice::from_ref(&id));
    let finding = store.need(&id).expect("get");
    assert_eq!(finding.state, State::Escalated);
    assert_eq!(
        finding.question.as_deref(),
        Some(
            format!(
                "The cause of {id} changed since the owner kept it ({NOW}): before: machine; \
                 now: repository. Keep it with the new cause too, or repair it?"
            )
            .as_str()
        )
    );
}

#[test]
fn a_pass_on_a_commit_that_does_not_hold_the_landing_leaves_a_landed_finding_as_it_is() {
    let (_dir, store) = store();
    let seen = Observation::new("journeys", Kind::Fault, "linux", "read", "none");
    let id = seen.id();
    let found = Run {
        main: "c0".into(),
        now: "t0".into(),
        found: vec![seen],
        passed: vec![],
    };
    store.record(&found, &|_, _| false).expect("found");
    store
        .start(&id, &format!("repair/{id}"), "t1")
        .expect("start");
    let none = |_: &str| Err("no changes for another detector".to_owned());
    store.landed(&id, "l1", "t2", &none).expect("landed");
    let before = store.need(&id).expect("get");
    let pass = |main: &str| Run {
        main: main.into(),
        now: format!("time of {main}"),
        found: vec![],
        passed: vec![Pass::all("journeys", "linux")],
    };
    let holds = |landing: &str, main: &str| landing == "l1" && main == "c2";
    let tally = store.record(&pass("c1"), &holds).expect("older");
    assert!(tally.confirmed.is_empty());
    assert_eq!(store.need(&id).expect("get"), before);
    let tally = store.record(&pass("c2"), &holds).expect("newer");
    assert_eq!(tally.confirmed, std::slice::from_ref(&id));
    assert_eq!(
        store.need(&id).expect("get").last_passed.as_deref(),
        Some("c2 at time of c2")
    );
}

#[test]
fn an_answer_carried_by_a_carried_finding_is_refused_and_names_the_end_of_the_chain() {
    let (_dir, store, id, carrier) = carried_store();
    let kindle = "owner-kindle-sync-check-misses-appledouble-files-any";
    escalated(&store, kindle, "owner", "");
    let refused = answer(&store, kindle, Decision::Carried(id.into())).expect_err("chain");
    assert!(
        refused.contains(&format!(
            "{id} is carried by {carrier} itself: answer {kindle} with carried {carrier}"
        )),
        "{refused}"
    );
    assert_eq!(store.need(kindle).expect("get").answer, None);
    answer(&store, kindle, Decision::Carried(carrier.into())).expect("the end of the chain");
    assert_eq!(store.carried_by(carrier).expect("carried").len(), 2);
}

#[test]
fn a_finding_that_carries_others_cannot_be_carried_itself_so_no_cycle_is_possible() {
    let (_dir, store, id, carrier) = carried_store();
    store
        .escalate(carrier, "Which?", &[], "t1")
        .expect("escalate");
    let other = "owner-other-any";
    store
        .save(&record(other, "owner", "fault", "open", ""))
        .expect("save");
    let refused = answer(&store, carrier, Decision::Carried(other.into())).expect_err("carries");
    assert!(
        refused.contains(&format!(
            "{carrier} carries {id}: answer them first with carried {other}"
        )),
        "{refused}"
    );
    let refused = answer(&store, carrier, Decision::Carried(id.into())).expect_err("cycle");
    assert!(
        refused.contains(&format!(
            "{id} is carried by {carrier}: {carrier} cannot be carried by it"
        )),
        "{refused}"
    );
    let ended = store.need(carrier).expect("carrier");
    assert_eq!(store.reminders(&ended).expect("r").len(), 1);
    assert!(store.reminders(&ended).expect("r")[0].contains("is escalated, with no landing"));
    answer(&store, id, Decision::Carried(other.into())).expect("move");
    answer(&store, carrier, Decision::Carried(other.into())).expect("no chain now");
}

#[test]
fn a_printed_command_that_is_refused_goes_to_the_owner_and_the_reminder_stops() {
    let (_dir, store) = store();
    let owner = "owner-kindle-sync-check-misses-appledouble-files-any";
    escalated(&store, owner, "owner", "");
    let carrier = "journeys-kobo-sync-macos";
    store
        .save(&record(carrier, "journeys", "fault", "open", ""))
        .expect("save");
    answer(&store, owner, Decision::Carried(carrier.into())).expect("carried");
    store
        .start(carrier, &format!("repair/{carrier}"), "t1")
        .expect("start");
    let none = |_: &str| Err("no changes for another detector".to_owned());
    let landed = store.landed(carrier, LAND, "t2", &none).expect("landed");
    let printed = store.reminders(&landed).expect("reminders");
    assert_eq!(printed.len(), 1);
    let (id, text, words) = command_of(&printed[0]);
    let no_test = Stub {
        held: false,
        test: false,
    };
    let refused = store
        .answer(
            &id,
            &Decision::parse(&words).expect("parse"),
            &text,
            NOW,
            &no_test,
        )
        .expect_err("no test");
    assert!(refused.contains("needs a test"), "{refused}");
    assert_eq!(store.all_reminders().expect("detect"), printed);
    store
        .escalate(
            owner,
            &format!("{carrier} landed as {LAND}, but: {refused}"),
            &[],
            "t3",
        )
        .expect("escalate");
    assert!(store.reminders(&landed).expect("r").is_empty());
    assert!(store.all_reminders().expect("detect").is_empty());
}

#[test]
fn the_note_of_an_answer_ends_the_options_with_one_stop() {
    let (_dir, store) = store();
    let id = "owner-toast-covers-add-to-shelf-any";
    let mut finding = record(id, "owner", "fault", "escalated", "");
    finding.options = vec!["A: the first.".into(), "B: the second.".into()];
    store.save(&finding).expect("save");
    let note = answer(&store, id, Decision::Keep)
        .expect("keep")
        .notes
        .pop()
        .expect("note");
    assert!(!note.contains(".."), "{note}");
    assert!(
        note.contains("The options were: A: the first.; B: the second. The result:"),
        "{note}"
    );
}

#[test]
fn a_kept_finding_that_goes_back_to_the_owner_keeps_the_whole_output_that_the_owner_saw() {
    let (_dir, store) = store();
    let saw: Vec<String> = (1..=6)
        .map(|i| format!("FAIL read-continue: step {i} gave no page"))
        .collect();
    let (id, run) = kept(&store, saw.clone());
    store
        .record(
            &run("c2", vec!["FAIL read-continue: no window".into()]),
            &|_, _| false,
        )
        .expect("again");
    let finding = store.need(&id).expect("get");
    assert_eq!(finding.state, State::Escalated);
    assert_eq!(finding.answer, None);
    let note = finding.notes.last().expect("note");
    assert!(
        note.ends_with(&format!(
            "The output that the owner kept: {}",
            saw.join(" | ")
        )),
        "{note}"
    );
}

#[test]
fn a_carried_finding_that_a_run_confirms_is_named_in_the_report() {
    let (_dir, store) = store();
    let why = crate::finding::Why::machine("no lease in 60 minutes");
    let seen = Observation::not_run("journeys", "linux", "help", "none", &why);
    let id = seen.id();
    let found = Run {
        main: "c1".into(),
        now: "t".into(),
        found: vec![seen],
        passed: vec![],
    };
    store.record(&found, &|_, _| false).expect("found");
    store.escalate(&id, "Which?", &[], "t").expect("escalate");
    let carrier = "owner-q-any";
    store
        .save(&record(carrier, "owner", "fault", "open", ""))
        .expect("save");
    answer(&store, &id, Decision::Carried(carrier.into())).expect("carried");
    let pass = Run {
        main: "c2".into(),
        now: "t2".into(),
        found: vec![],
        passed: vec![Pass::all("journeys", "linux")],
    };
    let tally = store.record(&pass, &|_, _| true).expect("pass");
    assert_eq!(tally.confirmed, std::slice::from_ref(&id));
    assert_eq!(
        tally.carried_confirmed,
        [format!("{id} (carried by {carrier})")]
    );
    assert!(store.carried_by(carrier).expect("carried").is_empty());
}

#[test]
fn a_kept_fault_that_comes_back_without_a_line_of_a_fault_says_no_other_line() {
    let (_dir, store) = store();
    let (id, run) = kept(&store, noisy("quit", 12, "QJdzBE"));
    let only = vec![noisy("quit", 12, "QJdzBE")[1].clone()];
    store
        .record(&run("c2", only), &|_, _| false)
        .expect("again");
    let finding = store.need(&id).expect("get");
    assert_eq!(finding.state, State::Escalated);
    let question = finding.question.expect("question");
    assert!(
        question.contains("; now: no other line. Keep"),
        "{question}"
    );
}

#[test]
fn keep_accepts_only_the_fault_of_the_question_and_not_one_that_a_run_found_before_the_answer() {
    let (_dir, store) = store();
    let (id, run) = asked(&store, noisy("quit", 12, "QJdzBE"));
    let find = |main: &str, step: &str, seconds: u32| {
        store
            .record(&run(main, noisy(step, seconds, "s6LV4m")), &|_, _| false)
            .expect("again")
    };
    find("c2", "open book", 13);
    answer(&store, &id, Decision::Keep).expect("keep");
    assert_eq!(find("c3", "quit", 14).kept, std::slice::from_ref(&id));
    let tally = find("c4", "open book", 15);
    assert_eq!(tally.kept_changed, std::slice::from_ref(&id));
    let question = store.need(&id).expect("get").question.expect("question");
    assert!(question.contains("now: FAIL read-continue at step \"open book\""));
}

#[test]
fn a_fault_that_a_run_finds_under_an_open_question_is_named_once_in_the_notes() {
    let (_dir, store) = store();
    let output = |right: u32, tests: u32| {
        vec![
            format!("test result: FAILED. 0 passed; 1 failed; {tests} filtered out"),
            "assertion `left == right` failed".to_owned(),
            format!("right: {right}"),
        ]
    };
    let (id, run) = asked(&store, output(7, 8));
    let notes = |main: &str, output: Vec<String>| {
        store
            .record(&run(main, output), &|_, _| false)
            .expect("again");
        store.need(&id).expect("get").notes
    };
    let before = notes("c2", output(7, 9)).len();
    let first = notes("c3", output(12, 9));
    assert_eq!(first.len(), before + 1);
    let note = first.last().expect("note");
    assert!(
        note.starts_with("time of c3: found again on c3 with an output that the question does"),
        "{note}"
    );
    assert!(note.ends_with("right: 12"), "{note}");
    assert_eq!(notes("c4", output(12, 10)), first);
    let second = notes("c5", output(1, 10));
    assert_eq!(second.len(), before + 2);
    assert!(second.last().expect("note").ends_with("right: 1"));
}

#[test]
fn a_usual_change_of_the_free_space_under_an_open_question_is_no_other_fault() {
    let (_dir, store) = store();
    let run = |main: &str, free: u32| Run {
        main: main.into(),
        now: format!("time of {main}"),
        found: vec![
            Observation::new("host-disk", Kind::Fault, "any", "free-space", "none")
                .with_output(vec![format!("{free} GiB free, still less than 60 GiB")]),
        ],
        passed: vec![],
    };
    let id = "host-disk-free-space-any";
    let find = |main: &str, free: u32| {
        store
            .record(&run(main, free), &|_, _| false)
            .expect("found");
        store.need(id).expect("get").notes.len()
    };
    find("c1", 40);
    store.escalate(id, "Keep it?", &[], "t").expect("escalate");
    assert_eq!(find("c2", 39), 1);
    assert_eq!(find("c3", 30), 2);
    assert_eq!(find("c4", 29), 2);
}

#[test]
fn keep_accepts_only_the_cause_of_the_question_for_a_detector_that_did_not_run() {
    let (_dir, store, id, run) = asked_not_run();
    let find = |main: &str, why| store.record(&run(main, why), &|_, _| false).expect("again");
    let full = crate::finding::Why::machine("the disk of the host is full");
    find("c2", full.clone());
    let output = store.need(&id).expect("get").output;
    assert_eq!(
        output,
        ["the detector did not run: the disk of the host is full"]
    );
    let broken = crate::finding::Why::repository("the build of ryn-journeys fails");
    find("c3", broken.clone());
    let asked = store.need(&id).expect("get");
    let note = asked.notes.last().expect("note");
    assert!(note.contains("the build of ryn-journeys fails"), "{note}");
    answer(&store, &id, Decision::Keep).expect("keep");
    assert_eq!(find("c4", full).kept, std::slice::from_ref(&id));
    let tally = find("c5", broken);
    assert_eq!(tally.kept_changed, std::slice::from_ref(&id));
}

#[test]
fn a_carried_finding_with_another_fault_stays_carried_and_names_the_fault_in_a_note() {
    let (_dir, store) = store();
    let (id, run) = asked(&store, noisy("quit", 12, "QJdzBE"));
    let carrier = "owner-q-any";
    store
        .save(&record(carrier, "owner", "fault", "open", ""))
        .expect("save");
    answer(&store, &id, Decision::Carried(carrier.into())).expect("carried");
    store
        .record(&run("c2", noisy("open book", 12, "QJdzBE")), &|_, _| false)
        .expect("again");
    let finding = store.need(&id).expect("get");
    assert_eq!(finding.carried_by(), Some(carrier));
    let note = finding.notes.last().expect("note");
    assert!(note.contains("step \"open book\""), "{note}");
}
