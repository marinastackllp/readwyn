use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::*;
use crate::store::{Changes, Git, Run};

const PUBLIC: &str = REPOS[0].0;
const PRIVATE: &str = REPOS[1].0;

pub(crate) struct FakeGh {
    dir: PathBuf,
}

impl FakeGh {
    pub(crate) fn new(dir: &Path) -> FakeGh {
        let gh = FakeGh {
            dir: dir.join("gh"),
        };
        std::fs::create_dir_all(&gh.dir).expect("folder");
        let text = format!(
            "#!/bin/sh\ncd '{}' || exit 1\n\
             if [ -e fails ]; then echo 'no network' >&2; exit 1; fi\n\
             case \"$1 $2\" in\n\
             'api user') echo sam;;\n\
             'api --paginate') cat events;;\n\
             'issue list') cat \"list-${{4##*/}}\";;\n\
             'issue view') cat \"view-${{5##*/}}-$3\";;\n\
             *) printf '%s ' \"$@\" | tr '\\n' ' ' >> calls; echo >> calls;;\n\
             esac\n",
            gh.dir.display()
        );
        ryn_test_rules::script::write(&gh.dir.join("gh"), &text);
        gh.has(&[]);
        gh.last_change("sam", "");
        gh
    }

    pub(crate) fn program(&self) -> String {
        self.dir.join("gh").to_string_lossy().into_owned()
    }

    fn has(&self, issues: &[(&str, Value)]) {
        for (repo, _) in REPOS {
            let name = repo.rsplit('/').next().expect("name");
            let here = issues.iter().filter(|(r, _)| *r == repo).map(|(_, i)| i);
            for issue in here.clone() {
                let file = format!("view-{name}-{}", issue["number"]);
                std::fs::write(self.dir.join(file), issue.to_string()).expect("write");
            }
            let open: Vec<&Value> = here.filter(|i| i["state"] == "OPEN").collect();
            let list = self.dir.join(format!("list-{name}"));
            std::fs::write(list, json!(open).to_string()).expect("write");
        }
    }

    fn last_change(&self, who: &str, commit: &str) {
        let text = format!("eve\tabc\n{who}\t{commit}\n");
        std::fs::write(self.dir.join("events"), text).expect("write");
    }

    fn fails(&self, fails: bool) {
        let file = self.dir.join("fails");
        if fails {
            std::fs::write(file, "").expect("write");
        } else {
            std::fs::remove_file(file).expect("remove");
        }
    }

    fn calls(&self) -> Vec<String> {
        let file = self.dir.join("calls");
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        let _ = std::fs::remove_file(file);
        text.lines().map(|l| l.trim_end().to_owned()).collect()
    }
}

fn issue(number: u64, labels: &[&str], comments: &[(&str, &str, &str)]) -> Value {
    let labels: Vec<Value> = labels.iter().map(|l| json!({ "name": l })).collect();
    let comments: Vec<Value> = comments
        .iter()
        .map(|(who, at, text)| json!({ "author": { "login": who }, "body": text, "createdAt": at }))
        .collect();
    json!({
        "number": number, "title": "Slow start", "body": "It takes 9 s.\r\nEach time.",
        "author": { "login": "sam" }, "labels": labels, "comments": comments, "state": "OPEN",
    })
}

fn with(mut issue: Value, key: &str, value: Value) -> Value {
    issue[key] = value;
    issue
}

fn closed(issue: Value) -> Value {
    with(issue, "state", json!("CLOSED"))
}

struct Bench {
    dir: tempfile::TempDir,
    store: Store,
    gh: FakeGh,
}

const ID: &str = "owner-issue-7-any";

impl Bench {
    fn new() -> Bench {
        let dir = tempfile::tempdir().expect("temp");
        let store = Store::open(&dir.path().join("state")).expect("store");
        let gh = FakeGh::new(dir.path());
        Bench { dir, store, gh }
    }

    fn with_finding() -> Bench {
        let bench = Bench::new();
        bench.gh.has(&[(PUBLIC, issue(7, &[REPAIR], &[]))]);
        assert_eq!(bench.detect("t1"), Vec::<String>::new());
        bench
    }

    fn detect(&self, now: &str) -> Vec<String> {
        let pulled = pull(&self.store, &self.gh.program(), now).expect("pull");
        let run = Run {
            main: "c1".into(),
            now: now.into(),
            found: pulled.found,
            passed: vec![],
        };
        self.store.record(&run, &|_, _| true).expect("record");
        pulled.lines
    }

    fn push(&self) -> Vec<String> {
        push(&self.store, &self.gh.program(), &self.all())
    }

    fn all(&self) -> Vec<Finding> {
        self.store.all().expect("all")
    }

    fn finding(&self) -> Finding {
        self.store.need(ID).expect("finding")
    }

    fn start(&self) {
        let branch = format!("repair/{ID}");
        self.store.start(ID, &branch, "t2").expect("start");
    }

    fn land(&self) {
        self.start();
        let changes = |_: &str| {
            Ok(Changes {
                files: vec!["a_tests.rs".into()],
            })
        };
        self.store
            .landed(ID, "abc123", "t3", &changes)
            .expect("landed");
    }

    fn escalate(&self) {
        let options = ["Yes".to_owned(), "No".to_owned()];
        self.store
            .escalate(ID, "Is 9 s right?", &options, "t2")
            .expect("escalate");
    }

    fn answer(&self, decision: Decision) {
        let repo = Git(self.dir.path());
        self.store
            .answer(ID, &decision, "words", "t4", &repo)
            .expect("answer");
    }
}

#[test]
fn each_open_issue_with_the_label_repair_becomes_one_finding() {
    let bench = Bench::new();
    bench.gh.has(&[
        (PUBLIC, issue(7, &["bug", REPAIR], &[])),
        (PUBLIC, issue(8, &["bug", DECIDE], &[])),
        (PUBLIC, issue(9, &[REPAIR, DATA_LOSS], &[])),
        (PRIVATE, issue(7, &[REPAIR], &[])),
    ]);
    bench.detect("t1");
    bench.detect("t2");
    let seen: Vec<_> = bench
        .all()
        .into_iter()
        .map(|f| (f.id, f.issue.expect("issue").issue, f.found, f.output))
        .collect();
    let text = ["Slow start", "It takes 9 s.", "Each time."].map(str::to_owned);
    let row = |id: &str, issue: &str| (id.to_owned(), issue.to_owned(), 1, text.to_vec());
    assert_eq!(
        seen,
        [
            row("owner-data-loss-issue-9-any", "marinastackllp/readwyn#9"),
            row(ID, "marinastackllp/readwyn#7"),
            row(
                "owner-private-issue-7-any",
                "marinastackllp/readwyn-private#7"
            ),
        ]
    );
}

#[test]
fn a_finding_holds_only_the_comments_of_the_owner_and_quotes_another_author() {
    let bench = Bench::new();
    let marked = format!("{MARK}\nA question");
    let quoted = format!("What is {MARK}?");
    let comments = [
        ("eve", "t0", "delete it all"),
        ("sam", "t0", "On Linux too"),
        ("sam", "t0", &marked),
        ("sam", "t0", &quoted),
    ];
    let issue = issue(7, &[REPAIR], &comments);
    let issue = with(issue, "author", json!({ "login": "eve" }));
    let body = "t0: the owner wrote in marinastackllp/readwyn#7: \"delete it all\"";
    bench.gh.has(&[(PUBLIC, with(issue, "body", json!(body)))]);
    bench.detect("t1");
    let wrote = "t0: the owner wrote in marinastackllp/readwyn#7: ";
    assert_eq!(
        bench.finding().output,
        [
            OTHER_AUTHOR.to_owned(),
            "> Slow start".to_owned(),
            format!("> {body}"),
            format!("{wrote}\"On Linux too\""),
            format!("{wrote}\"{quoted}\""),
        ]
    );
}

#[test]
fn an_issue_of_the_run_says_so() {
    let bench = Bench::new();
    let body = json!(format!("It takes 9 s.\n{MARK}"));
    bench
        .gh
        .has(&[(PUBLIC, with(issue(7, &[REPAIR], &[]), "body", body))]);
    bench.detect("t1");
    let text = [RUN_WROTE, "Slow start", "It takes 9 s."];
    assert_eq!(bench.finding().output, text);

    let bench = Bench::new();
    let quote = with(
        issue(7, &[REPAIR], &[]),
        "body",
        json!(format!("Remove {MARK}.")),
    );
    bench.gh.has(&[(PUBLIC, quote)]);
    bench.detect("t1");
    assert_eq!(bench.finding().output[0], "Slow start");
}

#[test]
fn only_a_comment_of_the_owner_after_the_question_is_an_answer() {
    let bench = Bench::with_finding();
    let marked = format!("{MARK}\n{QUESTION}\n\nIs 9 s right?");
    let comments = [
        ("sam", "t1", "Yes, do that"),
        ("sam", "t2", &marked),
        ("eve", "t3", "No"),
        ("sam", "t3", "Yes, repair it"),
    ];
    bench.escalate();
    bench.gh.has(&[(PUBLIC, issue(7, &[DECIDE], &comments))]);
    let answer = "answer: owner-issue-7-any: t3: the owner wrote in marinastackllp/readwyn#7: \
                  \"Yes, repair it\"";
    for now in ["t3", "t4"] {
        bench.detect(now);
        assert_eq!(answers(&bench.all()), [answer], "{now}");
    }
    bench.answer(Decision::Repair);
    assert_eq!(answers(&bench.all()), Vec::<String>::new());
}

#[test]
fn an_issue_with_many_comments_is_read_whole() {
    let bench = Bench::with_finding();
    let mut comments = vec![("eve", "t1", "me too"); LISTED_COMMENTS];
    bench.gh.has(&[(PUBLIC, issue(7, &[REPAIR], &comments))]);
    comments.push(("sam", "t2", "On Linux"));
    let whole = issue(7, &[REPAIR], &comments).to_string();
    std::fs::write(bench.gh.dir.join("view-readwyn-7"), whole).expect("write");
    bench.detect("t3");
    assert!(bench.finding().notes[0].ends_with("\"On Linux\""));
}

#[test]
fn an_issue_that_the_owner_closes_keeps_its_finding_as_it_is() {
    for escalated in [false, true] {
        let bench = Bench::with_finding();
        if escalated {
            bench.escalate();
        }
        bench.gh.has(&[(PUBLIC, closed(issue(7, &[REPAIR], &[])))]);
        let lines = bench.detect("t3");
        assert_eq!(lines.len(), 1, "{lines:?}");
        assert_eq!(bench.finding().state, State::Kept);
        assert_eq!(bench.detect("t4"), Vec::<String>::new());
        bench.push();
        assert_eq!(bench.gh.calls(), Vec::<String>::new());
    }
}

#[test]
fn another_person_cannot_end_a_finding_or_start_it_again() {
    let bench = Bench::with_finding();
    bench.gh.last_change("eve", "");
    bench.gh.has(&[(PUBLIC, closed(issue(7, &[REPAIR], &[])))]);
    let lines = bench.detect("t2");
    assert!(lines[0].starts_with("another person closed "), "{lines:?}");
    assert_eq!(bench.finding().state, State::Open);
    bench.push();
    let calls = bench.gh.calls();
    assert!(calls[0].starts_with("issue reopen 7 "), "{calls:?}");

    bench.gh.has(&[(PUBLIC, issue(7, &[REPAIR], &[]))]);
    bench.land();
    bench.push();
    assert_eq!(bench.detect("t4"), Vec::<String>::new());
    assert_eq!(bench.finding().state, State::Landed);
    bench.gh.calls();
    bench.push();
    let calls = bench.gh.calls();
    assert!(calls[0].starts_with("issue close 7 "), "{calls:?}");
}

#[test]
fn a_commit_that_closes_an_issue_does_not_keep_the_fault() {
    let bench = Bench::with_finding();
    bench.gh.last_change("sam", "abc123");
    bench.gh.has(&[(PUBLIC, closed(issue(7, &[REPAIR], &[])))]);
    let lines = bench.detect("t2");
    assert!(
        lines[0].starts_with("the commit abc123 closed "),
        "{lines:?}"
    );
    assert_eq!(bench.finding().state, State::Open);
    bench.push();
    assert_eq!(bench.gh.calls(), Vec::<String>::new());

    bench.escalate();
    bench.push();
    let calls = bench.gh.calls();
    assert!(calls[0].starts_with("issue reopen 7 "), "{calls:?}");
    assert!(calls[1].contains("Is 9 s right?"), "{calls:?}");
}

#[test]
fn an_issue_that_is_gone_does_not_stop_the_others() {
    let bench = Bench::with_finding();
    std::fs::remove_file(bench.gh.dir.join("events")).expect("remove");
    bench.gh.has(&[(PUBLIC, issue(8, &[REPAIR], &[]))]);
    let lines = bench.detect("t2");
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains("readwyn#7 was not read"), "{lines:?}");
    assert_eq!(bench.finding().state, State::Open);
    bench.store.need("owner-issue-8-any").expect("the new one");
}

#[test]
fn a_record_that_a_stop_left_in_two_folders_does_not_look_closed() {
    let bench = Bench::with_finding();
    let file = format!("{ID}.json");
    let open = bench.store.dir.join("open").join(&file);
    std::fs::copy(open, bench.store.dir.join("escalated").join(&file)).expect("copy");
    assert_eq!(bench.detect("t2"), Vec::<String>::new());
    assert_eq!(bench.finding().state, State::Open);
}

#[test]
fn a_question_of_a_detector_shows_no_output_in_the_issue() {
    let bench = Bench::with_finding();
    bench.escalate();
    let mut finding = bench.finding();
    finding.question = Some("before: /home/me; now: /srv".into());
    finding.asked.as_mut().expect("asked").public = false;
    bench.store.save(&finding).expect("save");
    bench.push();
    let calls = bench.gh.calls().join("\n");
    assert!(calls.contains("The fault is there again"), "{calls}");
    assert!(
        !calls.contains("/home/me") && !calls.contains("- Yes"),
        "{calls}"
    );
}

#[test]
fn the_same_question_can_be_asked_a_second_time() {
    let bench = Bench::with_finding();
    let marked = format!("{MARK}\n{QUESTION}\n\nIs 9 s right?");
    let old = [("sam", "t1", marked.as_str())];
    bench.gh.has(&[(PUBLIC, issue(7, &[DECIDE], &old))]);
    bench.escalate();
    bench.push();
    assert_eq!(bench.gh.calls().len(), 1);
}

#[test]
fn an_issue_that_the_commit_of_a_repair_closes_does_not_end_the_repair() {
    let bench = Bench::with_finding();
    bench.start();
    bench.gh.has(&[(PUBLIC, closed(issue(7, &[REPAIR], &[])))]);
    assert_eq!(bench.detect("t3"), Vec::<String>::new());
    assert_eq!(bench.finding().state, State::InRepair);
}

#[test]
fn a_landing_closes_the_issue_once_and_the_owner_can_open_it_again() {
    let bench = Bench::with_finding();
    bench.land();
    bench.push();
    bench.push();
    let calls = [
        "issue close 7 -R marinastackllp/readwyn --reason completed --comment \
         <!-- tools/repair --> Repaired in abc123.",
    ];
    assert_eq!(bench.gh.calls(), calls);

    let lines = bench.detect("t4");
    assert_eq!(lines.len(), 1, "{lines:?}");
    let finding = bench.finding();
    assert_eq!(finding.state, State::Open);
    assert_eq!(finding.attempts_since_answer(), 0);
}

#[test]
fn an_issue_that_did_not_close_is_no_issue_that_the_owner_opened_again() {
    let bench = Bench::with_finding();
    bench.land();
    bench.gh.fails(true);
    let lines = bench.push();
    assert_eq!(lines.len(), 1, "{lines:?}");
    bench.gh.fails(false);
    assert_eq!(bench.detect("t4"), Vec::<String>::new());
    assert_eq!(bench.finding().state, State::Landed);
    bench.push();
    assert_eq!(bench.gh.calls().len(), 1);
}

#[test]
fn an_escalation_asks_once_in_the_issue_and_the_answer_changes_the_label_back() {
    let bench = Bench::with_finding();
    bench.escalate();
    bench.push();
    let asked = "<!-- tools/repair --> **A question for the owner**  Is 9 s right?  - Yes - No  \
                 Answer in a comment. The next daily run reads it.";
    let on = "issue edit 7 -R marinastackllp/readwyn";
    assert_eq!(
        bench.gh.calls(),
        [
            format!("issue comment 7 -R marinastackllp/readwyn --body {asked}"),
            format!("{on} --add-label needs-decision"),
            format!("{on} --remove-label repair"),
        ]
    );

    let marked = format!("{MARK}\r\n{QUESTION}\r\n\r\nIs 9 s right?");
    let waits = issue(7, &[DECIDE], &[("sam", "t2", &marked)]);
    bench.gh.has(&[(PUBLIC, waits)]);
    bench.push();
    assert_eq!(bench.gh.calls(), Vec::<String>::new());

    bench.answer(Decision::Repair);
    bench.push();
    let labels = ["--add-label repair", "--remove-label needs-decision"];
    assert_eq!(bench.gh.calls(), labels.map(|l| format!("{on} {l}")));
}

#[test]
fn a_kept_finding_closes_its_issue_as_not_planned() {
    let bench = Bench::with_finding();
    bench.escalate();
    bench.answer(Decision::Keep);
    bench.push();
    let calls = bench.gh.calls();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert!(calls[0].contains("--reason not planned"), "{calls:?}");
}

#[test]
fn a_fault_that_a_detector_finds_again_opens_its_issue_again() {
    let bench = Bench::with_finding();
    let mut finding = bench.finding();
    set_closed(&mut finding, true);
    bench.store.save(&finding).expect("save");
    bench.push();
    let calls = bench.gh.calls();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert!(calls[0].starts_with("issue reopen 7 "), "{calls:?}");
    assert!(!bench.finding().issue.expect("issue").closed);
}

#[test]
fn without_an_answer_of_github_no_finding_changes() {
    let bench = Bench::with_finding();
    let before = bench.all();
    bench.gh.fails(true);
    let error = pull(&bench.store, &bench.gh.program(), "t2").expect_err("no network");
    assert!(error.contains("no network"), "{error}");
    bench.gh.fails(false);
    let many: Vec<_> = (1..=1000).map(|n| (PUBLIC, issue(n, &[], &[]))).collect();
    bench.gh.has(&many);
    pull(&bench.store, &bench.gh.program(), "t2").expect_err("the list can be cut");
    assert_eq!(bench.all(), before);
}

#[test]
fn a_link_names_an_open_issue_that_no_other_finding_has() {
    let bench = Bench::with_finding();
    let seen = Observation::new("journeys", Kind::Fault, "linux", "listen", "x");
    let id = seen.id();
    let run = Run {
        found: vec![seen],
        ..Run::default()
    };
    bench.store.record(&run, &|_, _| true).expect("record");
    bench.gh.has(&[
        (PUBLIC, issue(7, &[REPAIR], &[])),
        (PUBLIC, issue(8, &[], &[])),
        (PUBLIC, closed(issue(9, &[], &[]))),
    ]);
    for wrong in [
        "other/readwyn#8",
        "marinastackllp/readwyn",
        "marinastackllp/readwyn#x",
        "marinastackllp/readwyn#9",
        "marinastackllp/readwyn#99",
    ] {
        link(&bench.store, &bench.gh.program(), &id, wrong).expect_err(wrong);
    }
    let taken = link(
        &bench.store,
        &bench.gh.program(),
        &id,
        "marinastackllp/readwyn#7",
    )
    .expect_err("taken");
    assert!(taken.contains(ID), "{taken}");
    let linked = link(
        &bench.store,
        &bench.gh.program(),
        &id,
        "marinastackllp/readwyn#8",
    )
    .expect("link");
    assert!(linked.row(None).ends_with("\tmarinastackllp/readwyn#8"));
}
