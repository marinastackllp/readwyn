use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::process::ExitStatus;

use super::*;
use crate::desktop::Folders;

const TOOLBAR_ADD: usize = 20;

struct Fake {
    folders: Folders,
    running: bool,
    quit_status: ExitStatus,
    exit_status: Option<ExitStatus>,
    page: u32,
    hidden_reads: u32,
    twice: bool,
    alert: Option<String>,
    log: Vec<String>,
    failing_reads: u32,
    field: String,
    find_delay: Option<u32>,
    find_pressed: bool,
    clear_fails: bool,
    pressed: Vec<String>,
    keys: Vec<String>,
    starts: u32,
    answers: VecDeque<CliAnswer>,
    cli_takes: Duration,
    calls: Vec<Vec<String>>,
    nodes: Vec<(usize, String)>,
    title: String,
    takes_text: bool,
    queues: usize,
    loading_reads: Option<u32>,
}

fn node(id: usize, role: &str, name: &str, children: Vec<Node>) -> Node {
    Node {
        id,
        role: role.to_owned(),
        native_role: role.to_owned(),
        name: name.to_owned(),
        value: String::new(),
        description: String::new(),
        focused: false,
        enabled: true,
        active: false,
        bounds: None,
        children,
    }
}

fn answer(stdout: &str) -> CliAnswer {
    CliAnswer {
        status: 0,
        stdout: stdout.to_owned(),
        ..CliAnswer::default()
    }
}

impl Fake {
    fn new(home: &Path) -> Fake {
        let app = home.join("app");
        let library = app.join("Libraries/My library");
        std::fs::create_dir_all(library.join("log")).unwrap();
        std::fs::write(library.join("library.json"), "{}").unwrap();
        let libraries = serde_json::json!({"libraries": [{"data_folder": library}]});
        std::fs::write(app.join("libraries.json"), libraries.to_string()).unwrap();
        Fake {
            folders: Folders {
                app,
                cache: home.join("cache"),
                downloads: home.join("Downloads"),
            },
            running: false,
            quit_status: ExitStatus::default(),
            exit_status: None,
            page: 1,
            hidden_reads: 0,
            twice: false,
            alert: None,
            log: Vec::new(),
            failing_reads: 0,
            field: String::new(),
            find_delay: None,
            find_pressed: false,
            clear_fails: false,
            pressed: Vec::new(),
            keys: Vec::new(),
            starts: 0,
            answers: VecDeque::new(),
            cli_takes: Duration::ZERO,
            calls: Vec::new(),
            nodes: Vec::new(),
            title: "Readwyn".to_owned(),
            takes_text: false,
            queues: 0,
            loading_reads: None,
        }
    }

    fn field_focused(&self) -> bool {
        match self.find_delay {
            None => true,
            Some(n) => self.find_pressed && n == 0,
        }
    }

    /// The toolbar of the library page while the books load, and then the welcome page: each has
    /// its own "Add books".
    fn empty_library(&mut self) -> Vec<Node> {
        let Some(reads) = self.loading_reads.as_mut() else {
            return Vec::new();
        };
        let mut nodes = if *reads > 0 {
            *reads -= 1;
            vec![node(TOOLBAR_ADD, "button", "Add books", vec![])]
        } else {
            vec![
                node(21, "button", "Add books", vec![]),
                node(22, "button", "Import from calibre", vec![]),
            ]
        };
        nodes.push(node(23, "button", "Open Sea stories", vec![]));
        nodes.push(node(24, "button", "Sea stories, 0 books", vec![]));
        if !self.pressed.iter().any(|p| p == "Skip introduction") {
            nodes.push(node(25, "button", "Skip introduction", vec![]));
        }
        nodes
    }

    fn answer(mut self, stdout: &str) -> Fake {
        self.answers.push_back(answer(stdout));
        self
    }
}

impl Desktop for Fake {
    fn folders(&self) -> &Folders {
        &self.folders
    }

    fn primary(&self) -> &'static str {
        "ctrl"
    }

    fn clear(&mut self) -> Result<()> {
        if self.clear_fails {
            return Err("the keyring did not start".into());
        }
        Ok(())
    }

    fn set_variable(&mut self, _name: &'static str, _value: String) {}

    fn start(&mut self, log: &Path) -> Result<()> {
        self.running = true;
        self.exit_status = None;
        self.starts += 1;
        let text: String = self.log.iter().map(|l| format!("{l}\n")).collect();
        std::fs::write(log, text).map_err(|e| e.to_string())
    }

    fn pid(&self) -> Option<u32> {
        None
    }

    fn running(&mut self) -> bool {
        self.running
    }

    fn exit_status(&mut self) -> Option<ExitStatus> {
        self.exit_status
    }

    fn kill(&mut self) -> Result<()> {
        self.running = false;
        Ok(())
    }

    fn snapshot(&mut self) -> Result<Node> {
        if !self.running {
            return Err("no app".into());
        }
        if self.failing_reads > 0 {
            self.failing_reads -= 1;
            return Err("a read of the tree failed".into());
        }
        let line = format!("p. {} of 78", self.page);
        let mut children = vec![
            node(2, "button", &line, vec![]),
            node(5, "status", &format!("Page {}, 13%", self.page), vec![]),
        ];
        if self.twice {
            children.push(node(4, "button", &line, vec![]));
        }
        if self.hidden_reads > 0 {
            self.hidden_reads -= 1;
        } else {
            children.insert(0, node(3, "button", "Read The Quiet Harbour", vec![]));
        }
        if let Some(alert) = &self.alert {
            children.push(node(6, "alert", alert, vec![]));
        }
        let mut field = node(7, "textfield", "Search", vec![]);
        field.value = self.field.clone();
        field.focused = self.field_focused();
        children.push(field);
        let mut page = node(8, "document", "Page", vec![]);
        page.focused = !self.field_focused();
        children.push(page);
        children.push(node(9, "button", "Find", vec![]));
        children.extend(self.empty_library());
        if self.find_pressed
            && let Some(n) = self.find_delay.as_mut()
        {
            *n = n.saturating_sub(1);
        }
        let tree = node(
            0,
            "application",
            "readwyn",
            vec![node(1, "window", &self.title, children)],
        );
        self.nodes = tree.each().iter().map(|n| (n.id, n.name.clone())).collect();
        Ok(tree)
    }

    fn press(&mut self, id: usize) -> Result<()> {
        let (_, name) = self
            .nodes
            .iter()
            .find(|(n, _)| *n == id)
            .cloned()
            .ok_or("no node")?;
        if name == "Find" {
            self.find_pressed = true;
        }
        if id == TOOLBAR_ADD {
            self.loading_reads = Some(0);
            return Err("the toolbar left before the press".into());
        }
        self.pressed.push(name);
        Ok(())
    }

    fn click(&mut self, id: usize) -> Result<()> {
        self.press(id)
    }

    fn focus(&mut self, _id: usize) -> Result<()> {
        Ok(())
    }

    fn selected_text(&mut self, _id: usize) -> Result<String> {
        Ok(String::new())
    }

    fn key(&mut self, spec: &str) -> Result<()> {
        self.keys.push(spec.to_owned());
        match spec {
            "right" => {
                self.page += 2;
                let segment = self.folders.app.join("Libraries/My library/log/0001.jsonl");
                std::fs::write(segment, "").map_err(|e| e.to_string())?;
                if self.queues > 0 {
                    let queue = self.folders.app.join("Offline/server");
                    std::fs::create_dir_all(&queue).map_err(|e| e.to_string())?;
                    let lines = "{\"kind\": \"progress\"}\n".repeat(self.queues);
                    std::fs::write(queue.join("queue.jsonl"), lines).map_err(|e| e.to_string())?;
                }
            }
            "ctrl-q" => {
                self.running = false;
                self.exit_status = Some(self.quit_status);
            }
            _ => {}
        }
        Ok(())
    }

    fn type_text(&mut self, text: &str) -> Result<()> {
        if self.field_focused() && !self.takes_text {
            self.field.push_str(text);
        }
        Ok(())
    }

    fn open_file(&mut self, _path: &Path, _limit: Duration) -> Result<()> {
        Ok(())
    }

    fn screenshot(&mut self, path: &Path) -> Result<()> {
        std::fs::write(path, b"png").map_err(|e| e.to_string())
    }

    fn cli(&mut self, args: &[String], limit: Duration) -> Result<CliAnswer> {
        self.calls.push(args.to_vec());
        std::thread::sleep(self.cli_takes.min(limit));
        if limit < self.cli_takes {
            return Ok(CliAnswer {
                status: -1,
                timed_out: true,
                ..CliAnswer::default()
            });
        }
        Ok(self.answers.pop_front().unwrap_or_else(|| answer("{}")))
    }
}

const PAGE_LINE: &str = r##"{"id": "reader-page-line", "args": {"page": "#", "total": "#"}}"##;

fn read_and_turn(extra: &str, faults: &str) -> String {
    format!(
        r##"{{"id": "t", "about": "A test.", "steps": [
    {{"name": "start", "start": {{}}}},
    {{"name": "read", "press": {{"role": "button", "name": {{"id": "book-action-read-spoken", "args": {{"title": "The Quiet Harbour"}}}}}}}},
    {{"name": "first page", "see": {{"role": "button", "name": {PAGE_LINE}, "save": "page"}}}},
    {{"name": "turn", "key": {{"keys": "right", "times": 2}}}},
    {{"name": "later page", "see": {{"role": "button", "name": {PAGE_LINE}, "unlike": "page", "save": "page", "keep": {{"page": "page-number"}}}}}},
    {{"name": "see the percent", "see": {{"role": "status", "name": {{"id": "reader-spoken-place", "args": {{"pages": "*", "percent": {{"id": "shared-percent", "args": {{"percent": "#"}}}}}}}}, "keep": {{"percent": "percent"}}}}}}{extra},
    {{"name": "quit", "quit": {{}}, "checks": [{{"cli": {{"args": ["book", "show", "1"], "expect": [{{"pointer": "/progress", "equals_saved": "percent"}}]}}}}]}}
]{faults}}}"##
    )
}

fn short() -> Limits {
    Limits {
        step: Duration::from_millis(400),
        start: Duration::from_millis(400),
        journey: Duration::from_secs(30),
    }
}

fn run_fake(fake: &mut Fake, journey: &str, fault: Option<&str>, home: &Path) -> (Outcome, String) {
    let journey = Journey::parse(journey).unwrap();
    let mut record = Record::new(&home.join("record")).unwrap();
    let outcome = run(
        fake,
        &journey,
        "en",
        fault,
        &mut record,
        short(),
        &Homes::default(),
    );
    let steps = std::fs::read_to_string(record.file("steps.md")).unwrap();
    (outcome, steps)
}

#[test]
fn a_journey_whose_conditions_hold_passes_and_writes_its_steps() {
    let home = tempfile::tempdir().unwrap();
    let mut fake = Fake::new(home.path()).answer(r#"{"progress": 13.0}"#);
    fake.hidden_reads = 2;
    let (outcome, steps) = run_fake(&mut fake, &read_and_turn("", ""), None, home.path());
    assert_eq!(outcome.verdict, Verdict::Pass, "{outcome:?}");
    assert_eq!(fake.pressed, vec!["Read The Quiet Harbour".to_owned()]);
    assert_eq!(fake.keys, vec!["right", "right", "ctrl-q"]);
    assert!(
        steps.contains("| 6 | later page | ok: \"p. 5 of 78\" |"),
        "{steps}"
    );
    assert!(steps.contains("/progress = 13.0"), "{steps}");
    assert!(steps.starts_with("# t: PASS"), "{steps}");
    let line = std::fs::read_to_string(home.path().join("record/outcome.txt")).unwrap();
    assert!(line.starts_with("PASS t in "), "{line}");
    assert!(!home.path().join("record/tree.txt").exists());
}

#[test]
fn a_control_that_never_shows_fails_at_the_deadline_with_the_expected_text() {
    let home = tempfile::tempdir().unwrap();
    let mut fake = Fake::new(home.path());
    fake.hidden_reads = u32::MAX;
    let (outcome, _) = run_fake(&mut fake, &read_and_turn("", ""), None, home.path());
    assert_eq!(outcome.verdict, Verdict::Fail);
    let (step, reason) = outcome.failure.clone().unwrap();
    assert_eq!(step, "read");
    assert!(
        reason.starts_with("after ")
            && reason.ends_with(" s: no control: button \"Read The Quiet Harbour\""),
        "{reason}"
    );
    let tree = std::fs::read_to_string(home.path().join("record/tree.txt")).unwrap();
    assert!(tree.contains("button \"p. 1 of 78\""), "{tree}");
    assert!(home.path().join("record/screen.png").exists());
    assert!(!fake.running, "the app ends after a failure");
    assert_eq!(fake.calls.last().unwrap(), &["host", "stop"]);
}

#[test]
fn a_saved_value_that_the_data_does_not_hold_fails_the_check() {
    let home = tempfile::tempdir().unwrap();
    let mut fake = Fake::new(home.path()).answer(r#"{"progress": 6.0}"#);
    let (outcome, _) = run_fake(&mut fake, &read_and_turn("", ""), None, home.path());
    let (step, reason) = outcome.failure.unwrap();
    assert_eq!(step, "quit");
    assert_eq!(reason, "/progress is 6.0, not \"13\" (saved \"percent\")");
}

#[test]
fn two_matching_controls_fail_the_step_and_name_both_unless_it_takes_the_nth() {
    let home = tempfile::tempdir().unwrap();
    let mut fake = Fake::new(home.path()).answer(r#"{"progress": 13.0}"#);
    fake.twice = true;
    let (outcome, _) = run_fake(&mut fake, &read_and_turn("", ""), None, home.path());
    let (step, reason) = outcome.failure.unwrap();
    assert_eq!(step, "first page");
    assert!(
        reason.contains("2 controls match, \"p. 1 of 78\" and \"p. 1 of 78\""),
        "{reason}"
    );
    let journey = read_and_turn("", "")
        .replace(r#""save": "page"}"#, r#""save": "page", "nth": 2}"#)
        .replace(
            r#""save": "page", "keep""#,
            r#""save": "page", "nth": 1, "keep""#,
        );
    let mut fake = Fake::new(home.path()).answer(r#"{"progress": 13.0}"#);
    fake.twice = true;
    let (outcome, _) = run_fake(&mut fake, &journey, None, home.path());
    assert_eq!(outcome.verdict, Verdict::Pass, "{outcome:?}");
}

#[test]
fn an_error_toast_that_no_step_expects_fails_the_journey() {
    let home = tempfile::tempdir().unwrap();
    let mut fake = Fake::new(home.path()).answer(r#"{"progress": 13.0}"#);
    fake.alert = Some("Error: The page could not be saved.".into());
    let (outcome, steps) = run_fake(&mut fake, &read_and_turn("", ""), None, home.path());
    assert_eq!(outcome.verdict, Verdict::Fail);
    let (step, reason) = outcome.failure.unwrap();
    assert_eq!(step, "start");
    assert_eq!(
        reason,
        "the app shows an error that no step expects: \"Error: The page could not be saved.\""
    );
    assert!(steps.contains("**FAIL**"), "{steps}");
    let expected = read_and_turn("", "").replace(
        r#"{"name": "start", "start": {}}"#,
        r#"{"name": "start", "start": {}, "errors": [{"alert": {"text": "could not be saved", "part": true}}]}"#,
    );
    let mut fake = Fake::new(home.path()).answer(r#"{"progress": 13.0}"#);
    fake.alert = Some("Error: The page could not be saved.".into());
    let (outcome, _) = run_fake(&mut fake, &expected, None, home.path());
    assert_eq!(outcome.verdict, Verdict::Pass, "{outcome:?}");
}

#[test]
fn an_error_line_of_the_log_that_no_step_expects_fails_the_journey() {
    let home = tempfile::tempdir().unwrap();
    let mut fake = Fake::new(home.path()).answer(r#"{"progress": 13.0}"#);
    fake.log = vec![
        "DEBUG naga: a shader".into(),
        "ERROR ryn_ui::reader: the save of the position failed".into(),
    ];
    let (outcome, _) = run_fake(&mut fake, &read_and_turn("", ""), None, home.path());
    let (step, reason) = outcome.failure.unwrap();
    assert_eq!(step, "start");
    assert_eq!(
        reason,
        "app.log has an error that no step expects: ERROR ryn_ui::reader: the save of the position failed"
    );
    let expected = read_and_turn("", "").replace(
        r#"{"name": "start", "start": {}}"#,
        r#"{"name": "start", "start": {}, "errors": [{"log": "the save of the position failed"}]}"#,
    );
    let mut fake = Fake::new(home.path()).answer(r#"{"progress": 13.0}"#);
    fake.log = vec!["ERROR ryn_ui::reader: the save of the position failed".into()];
    let (outcome, _) = run_fake(&mut fake, &expected, None, home.path());
    assert_eq!(outcome.verdict, Verdict::Pass, "{outcome:?}");
}

#[test]
fn a_machine_that_cannot_clear_the_home_does_not_run_the_journey() {
    let home = tempfile::tempdir().unwrap();
    let mut fake = Fake::new(home.path());
    fake.clear_fails = true;
    let (outcome, steps) = run_fake(&mut fake, &read_and_turn("", ""), None, home.path());
    assert_eq!(outcome.verdict, Verdict::NotRun);
    assert_eq!(
        outcome.summary("t", None).split(" in ").next().unwrap(),
        "NOT RUN t at step \"empty home and books\""
    );
    assert!(
        steps.contains("not run: the keyring did not start"),
        "{steps}"
    );
    assert_eq!(fake.starts, 0);
}

#[test]
fn a_cli_that_gives_no_answer_by_its_deadline_fails_the_step() {
    let home = tempfile::tempdir().unwrap();
    let mut fake = Fake::new(home.path());
    fake.answers.push_back(CliAnswer {
        status: -1,
        timed_out: true,
        ..CliAnswer::default()
    });
    let (outcome, _) = run_fake(&mut fake, &read_and_turn("", ""), None, home.path());
    assert_eq!(outcome.verdict, Verdict::Fail);
    let (step, reason) = outcome.failure.unwrap();
    assert_eq!(step, "quit");
    assert!(
        reason.starts_with("readwyn-cli book show 1 gave no answer"),
        "{reason}"
    );
}

fn runner_of(desktop: &mut dyn Desktop) -> Runner<'_> {
    Runner {
        limits: short(),
        homes: Homes::default(),
        loaded: None,
        desktop,
        texts: ryn_text::texts_of("en"),
        language: "en".into(),
        saved: BTreeMap::new(),
        last_tree: None,
        starts: 0,
        number: 0,
        logs: Vec::new(),
        allowed_alerts: Vec::new(),
        allowed_logs: Vec::new(),
        unexpected: None,
        device: None,
        server: None,
        network: None,
        started: Instant::now(),
        source: None,
    }
}

#[test]
fn gone_does_not_pass_on_a_tree_that_the_app_did_not_serve() {
    let home = tempfile::tempdir().unwrap();
    let mut fake = Fake::new(home.path()).answer(r#"{"progress": 13.0}"#);
    let gone = r#",
    {"name": "no read button", "gone": {"role": "button", "name": {"id": "book-action-read-spoken", "args": {"title": "The Quiet Harbour"}}}}"#;
    let journey = read_and_turn(gone, "");
    let (outcome, _) = run_fake(&mut fake, &journey, None, home.path());
    let (step, reason) = outcome.failure.unwrap();
    assert_eq!(step, "no read button");
    assert!(reason.contains("is still there"), "{reason}");
    let mut runner_fake = Fake::new(home.path());
    runner_fake.running = true;
    runner_fake.failing_reads = 100;
    let journey = Journey::parse(&journey).unwrap();
    let target = journey.steps[6].target().unwrap().clone();
    let mut runner = runner_of(&mut runner_fake);
    let waited = runner.wait_gone(&target, Duration::from_millis(300));
    assert!(
        matches!(&waited, Err(Stop::Fail(r)) if r.ends_with(" s: a read of the tree failed")),
        "{waited:?}"
    );
}

#[test]
fn type_waits_for_the_value_of_the_field() {
    let home = tempfile::tempdir().unwrap();
    let mut fake = Fake::new(home.path()).answer(r#"{"progress": 13.0}"#);
    let typed = r#",
    {"name": "type", "type": {"text": "harbour"}}"#;
    let (outcome, steps) = run_fake(&mut fake, &read_and_turn(typed, ""), None, home.path());
    assert_eq!(outcome.verdict, Verdict::Pass, "{outcome:?}");
    assert!(steps.contains("ok: the value \"harbour\""), "{steps}");
}

#[test]
fn type_waits_for_a_text_field_to_take_the_focus() {
    let home = tempfile::tempdir().unwrap();
    let mut fake = Fake::new(home.path()).answer(r#"{"progress": 13.0}"#);
    fake.find_delay = Some(3);
    let typed = r#",
    {"name": "open find", "press": {"role": "button", "name": {"text": "Find"}}},
    {"name": "type", "type": {"text": "harbour"}}"#;
    let (outcome, steps) = run_fake(&mut fake, &read_and_turn(typed, ""), None, home.path());
    assert_eq!(outcome.verdict, Verdict::Pass, "{outcome:?}\n{steps}");
    assert_eq!(fake.field, "harbour");
}

#[test]
fn type_fails_if_no_text_field_takes_the_focus() {
    let home = tempfile::tempdir().unwrap();
    let mut fake = Fake::new(home.path()).answer(r#"{"progress": 13.0}"#);
    fake.find_delay = Some(3);
    let typed = r#",
    {"name": "type", "type": {"text": "harbour"}}"#;
    let (outcome, steps) = run_fake(&mut fake, &read_and_turn(typed, ""), None, home.path());
    assert_eq!(outcome.verdict, Verdict::Fail, "{outcome:?}");
    assert!(steps.contains("document \"Page\""), "{steps}");
    assert!(fake.field.is_empty(), "{:?}", fake.field);
}

const FAULT_AFTER: &str = r#", "faults": {"K": {"after": "later page", "kind": "K",
    "recover": [{"name": "the same page", "see": {"role": "button", "name": {"saved": "page"}}}],
    "checks": [{"cli": {"args": ["book", "show", "1"], "expect": [{"pointer": "/progress", "above": 0}]}}]}}"#;

#[test]
fn fault_k_kills_starts_the_app_again_runs_the_recovery_and_checks_the_data() {
    let home = tempfile::tempdir().unwrap();
    let mut fake = Fake::new(home.path()).answer(r#"{"progress": 6.0}"#);
    let (outcome, steps) = run_fake(
        &mut fake,
        &read_and_turn("", FAULT_AFTER),
        Some("K"),
        home.path(),
    );
    assert_eq!(outcome.verdict, Verdict::Pass, "{outcome:?}");
    assert_eq!(fake.starts, 2, "the recovery starts the app again");
    assert_eq!(fake.keys, vec!["right", "right", "ctrl-q"]);
    let calls: Vec<String> = fake.calls.iter().map(|c| c.join(" ")).collect();
    assert_eq!(calls, vec!["book show 1", "library check", "host stop"]);
    for row in [
        "fault K: K | ok: killed",
        "fault K: start | ok: the main window",
        "the same page | ok: \"p. 5 of 78\"",
        "fault K: quit",
        "fault K: check 2 | ok: 1 log segments",
    ] {
        assert!(steps.contains(row), "{row} in {steps}");
    }
}

#[test]
fn fault_k_during_a_step_kills_at_the_first_write() {
    let home = tempfile::tempdir().unwrap();
    let mut fake = Fake::new(home.path());
    let faults = FAULT_AFTER
        .replace(
            r#""after": "later page""#,
            r#""during": "turn", "when": {"write": {}}"#,
        )
        .replace(r#"{"saved": "page"}"#, PAGE_LINE)
        .replace(r#""above": 0"#, r#""present": false"#);
    let (outcome, steps) = run_fake(
        &mut fake,
        &read_and_turn("", &faults),
        Some("K"),
        home.path(),
    );
    assert_eq!(outcome.verdict, Verdict::Pass, "{outcome:?}");
    assert_eq!(
        fake.keys,
        vec!["right", "right", "ctrl-q"],
        "the step acts whole"
    );
    assert!(steps.contains("fault K at the write of"), "{steps}");
    let changed = if cfg!(target_os = "macos") {
        "My library/log"
    } else {
        "My library/log/0001.jsonl"
    };
    assert!(steps.contains(changed), "{steps}");
    assert_eq!(fake.starts, 2);
}

#[cfg(unix)]
fn segmentation_fault() -> ExitStatus {
    std::os::unix::process::ExitStatusExt::from_raw(libc::SIGSEGV)
}

#[cfg(unix)]
#[test]
fn an_app_that_a_signal_ends_at_its_quit_fails_the_journey() {
    let home = tempfile::tempdir().unwrap();
    let mut fake = Fake::new(home.path()).answer(r#"{"progress": 13.0}"#);
    fake.quit_status = segmentation_fault();
    let (outcome, _) = run_fake(&mut fake, &read_and_turn("", ""), None, home.path());
    assert_eq!(outcome.verdict, Verdict::Fail, "{outcome:?}");
    let (step, reason) = outcome.failure.unwrap();
    assert_eq!(step, "quit");
    assert!(reason.contains("signal: 11"), "{reason}");
}

#[cfg(unix)]
struct CrashAfterMessage;

#[cfg(unix)]
impl Injector for CrashAfterMessage {
    fn inject(
        &mut self,
        _desktop: &mut dyn Desktop,
        _written: Option<&Path>,
    ) -> crate::faults::Injected {
        Ok("the app shows the message".to_owned())
    }
}

#[cfg(unix)]
#[test]
fn an_app_that_a_signal_ends_after_a_fault_fails_the_recovery() {
    let home = tempfile::tempdir().unwrap();
    let mut fake = Fake::new(home.path()).answer(r#"{"progress": 6.0}"#);
    let faults = FAULT_AFTER.replace(r#""K""#, r#""D""#);
    let journey = Journey::parse(&read_and_turn("", &faults)).unwrap();
    let recovered = |fake: &mut Fake| {
        let mut record = Record::new(&home.path().join("record")).unwrap();
        let mut runner = runner_of(fake);
        runner
            .saved
            .insert("page".to_owned(), "p. 1 of 78".to_owned());
        let mut plan = Planned {
            name: "D",
            fault: &journey.faults["D"],
            index: 4,
            during: false,
            injector: Box::new(CrashAfterMessage),
        };
        runner.recover(&journey, &mut plan, &mut record)
    };
    fake.exit_status = Some(segmentation_fault());
    let (step, stop) = recovered(&mut fake).unwrap_err();
    assert_eq!(step, "fault D: quit");
    assert!(
        matches!(&stop, Stop::Fail(reason) if reason.contains("signal: 11")),
        "{stop:?}"
    );
    fake.exit_status = Some(ExitStatus::default());
    assert_eq!(recovered(&mut fake), Ok(()));
}

#[test]
fn a_device_check_fails_for_the_app_and_does_not_run_for_the_machine() {
    use crate::device::Wrong;
    assert_eq!(
        Stop::from(Wrong::App("other rows".into())),
        Stop::Fail("other rows".into())
    );
    assert_eq!(
        Stop::from(Wrong::Machine("no mount".into())),
        Stop::NotRun("no mount".into())
    );
}

#[test]
fn a_fault_that_fails_fails_and_a_late_fault_does_not_run() {
    use crate::faults::NoFault;
    assert_eq!(
        Stop::from(NoFault::Fail("kept the disk".into())),
        Stop::Fail("kept the disk".into())
    );
    assert_eq!(
        Stop::from(NoFault::Late("the write ended".into())),
        Stop::NotRun("the write ended".into())
    );
}

#[test]
fn the_verdict_has_a_word_and_an_exit_status() {
    for (verdict, word, status) in [
        (Verdict::Pass, "PASS", 0),
        (Verdict::Fail, "FAIL", 1),
        (Verdict::NotRun, "NOT RUN", 2),
    ] {
        assert_eq!(verdict.word(), word);
        assert_eq!(verdict.exit_status(), status);
        assert_eq!(
            Verdict::of_summary(&format!("{word} t in 1.0 s")),
            Some(verdict)
        );
    }
    assert_eq!(Verdict::of_summary("ryn-journeys: no such file"), None);
}

#[test]
fn the_answer_of_the_cli_is_checked_by_its_pointers() {
    let saved: BTreeMap<String, String> = [
        ("size".to_owned(), "20".to_owned()),
        ("count".to_owned(), "1.204".to_owned()),
    ]
    .into();
    let check = |stdout: &str, json: &str| {
        let expects: Vec<Expect> = serde_json::from_str(json).unwrap();
        expect(&answer(stdout), &expects, &saved, "de")
    };
    let progress =
        r#"[{"pointer": "/progress", "above": 0}, {"pointer": "/time_left", "present": true}]"#;
    assert!(
        check(
            r#"{"progress": 13.0, "time_left": {"book_seconds": 1}}"#,
            progress
        )
        .is_ok()
    );
    assert!(check(r#"{"progress": 13.0, "time_left": null}"#, progress).is_err());
    assert!(check(r#"{"progress": 0}"#, progress).is_err());
    let added = r#"[{"pointer": "/added/0", "equals": 1}]"#;
    assert!(check(r#"{"added": [1]}"#, added).is_ok());
    assert!(check(r#"{"added": []}"#, added).is_err());
    let size = r#"[{"pointer": "/font_size", "equals_saved": "size"}]"#;
    assert!(check(r#"{"font_size": 20.0}"#, size).is_ok());
    assert!(check(r#"{"font_size": 19.0}"#, size).is_err());
    let count = r#"[{"pointer": "/books", "equals_saved": "count"}]"#;
    assert!(
        check(r#"{"books": 1204}"#, count).is_ok(),
        "German groups with a dot"
    );
    let failed = CliAnswer {
        status: 3,
        stderr: "{\"error\":{\"kind\":\"not-found\"}}".into(),
        ..CliAnswer::default()
    };
    assert!(
        expect(&failed, &[], &saved, "en")
            .unwrap_err()
            .contains("status 3")
    );
}

#[test]
fn unlike_a_hole_waits_for_another_number_whatever_the_rest_of_the_name() {
    let line = resolve(
        ryn_text::texts_of("en"),
        &Journey::parse(&read_and_turn("", "")).unwrap().steps[2]
            .target()
            .unwrap()
            .name,
        &BTreeMap::new(),
    )
    .unwrap();
    let differs = Differs {
        name: None,
        holes: vec![("page".to_owned(), "11".to_owned())],
    };
    assert!(!differs.holds(&line, "p. 11 of 78"));
    assert!(
        !differs.holds(&line, "p. 11 of 84"),
        "a new total is no turn"
    );
    assert!(differs.holds(&line, "p. 13 of 84"));
}

#[test]
fn the_main_window_of_the_libraries_of_another_computer_is_the_main_window() {
    let home = tempfile::tempdir().unwrap();
    let mut fake = Fake::new(home.path());
    fake.title = "Readwyn, libraries on Sid’s iMac".to_owned();
    let journey = r#"{"id": "t", "about": "A test.", "steps": [{"name": "start", "start": {}}]}"#;
    let (outcome, steps) = run_fake(&mut fake, journey, None, home.path());
    assert_eq!(outcome.verdict, Verdict::Pass, "{outcome:?}");
    assert!(steps.contains("the main window after"), "{steps}");
    fake.title = "Settings".to_owned();
    let (outcome, _) = run_fake(&mut fake, journey, None, home.path());
    assert_eq!(outcome.verdict, Verdict::Fail, "{outcome:?}");
}

#[test]
fn type_with_clears_passes_when_the_app_takes_the_text() {
    let home = tempfile::tempdir().unwrap();
    let mut fake = Fake::new(home.path()).answer(r#"{"progress": 13.0}"#);
    fake.takes_text = true;
    let typed = r#",
    {"name": "type", "type": {"text": "481516", "clears": true}}"#;
    let (outcome, steps) = run_fake(&mut fake, &read_and_turn(typed, ""), None, home.path());
    assert_eq!(outcome.verdict, Verdict::Pass, "{outcome:?}\n{steps}");
    assert!(steps.contains("ok: the app took the text"), "{steps}");
}

#[test]
fn type_with_clears_fails_while_the_field_holds_the_text() {
    let home = tempfile::tempdir().unwrap();
    let mut fake = Fake::new(home.path()).answer(r#"{"progress": 13.0}"#);
    let typed = r#",
    {"name": "type", "type": {"text": "481516", "clears": true}}"#;
    let (outcome, steps) = run_fake(&mut fake, &read_and_turn(typed, ""), None, home.path());
    assert_eq!(outcome.verdict, Verdict::Fail, "{outcome:?}");
    assert!(steps.contains("holds \"481516\""), "{steps}");
}

#[test]
fn fault_k_with_a_write_path_kills_at_a_write_under_that_folder() {
    let home = tempfile::tempdir().unwrap();
    let mut fake = Fake::new(home.path());
    fake.queues = 1;
    let faults = FAULT_AFTER
        .replace(
            r#""after": "later page""#,
            r#""during": "turn", "when": {"write": {"path": "Offline"}}"#,
        )
        .replace(r#"{"saved": "page"}"#, PAGE_LINE)
        .replace(r#""above": 0"#, r#""present": false"#);
    let (outcome, steps) = run_fake(
        &mut fake,
        &read_and_turn("", &faults),
        Some("K"),
        home.path(),
    );
    assert_eq!(outcome.verdict, Verdict::Pass, "{outcome:?}\n{steps}");
    assert!(steps.contains("fault K at the write of"), "{steps}");
    assert!(steps.contains("queue.jsonl"), "{steps}");
    assert!(!steps.contains("0001.jsonl"), "{steps}");
}

#[test]
fn a_wait_for_an_answer_that_does_not_come_true_names_the_last_value() {
    let home = tempfile::tempdir().unwrap();
    let mut fake = Fake::new(home.path());
    fake.cli_takes = Duration::from_millis(200);
    let journey = r#"{"id": "t", "about": "A test.", "steps": [{"name": "wait", "wait":
        {"cli": {"args": ["jobs"], "expect": [{"pointer": "/jobs", "present": true}]}}}]}"#;
    let (outcome, _) = run_fake(&mut fake, journey, None, home.path());
    assert_eq!(outcome.verdict, Verdict::Fail);
    let (step, reason) = outcome.failure.unwrap();
    assert_eq!(step, "wait");
    assert!(reason.contains("/jobs"), "{reason}");
    assert!(!reason.contains("gave no answer"), "{reason}");
}

#[test]
fn queue_empty_fails_while_changes_wait() {
    let journey = read_and_turn("", "").replace(
        r#""checks": [{"cli""#,
        r#""checks": [{"queue_empty": {}}, {"cli""#,
    );
    let home = tempfile::tempdir().unwrap();
    let mut fake = Fake::new(home.path()).answer(r#"{"progress": 13.0}"#);
    let (outcome, steps) = run_fake(&mut fake, &journey, None, home.path());
    assert_eq!(outcome.verdict, Verdict::Pass, "{outcome:?}\n{steps}");
    assert!(steps.contains("0 queues, each empty"), "{steps}");
    let home = tempfile::tempdir().unwrap();
    let mut fake = Fake::new(home.path()).answer(r#"{"progress": 13.0}"#);
    fake.queues = 2;
    let (outcome, steps) = run_fake(&mut fake, &journey, None, home.path());
    assert_eq!(outcome.verdict, Verdict::Fail, "{outcome:?}");
    assert!(steps.contains("queue.jsonl has 2 lines"), "{steps}");
}

#[test]
fn a_refused_library_check_fails_without_another_computer() {
    let home = tempfile::tempdir().unwrap();
    let mut fake = Fake::new(home.path());
    fake.answers.push_back(CliAnswer {
        status: 5,
        stderr: "forbidden".to_owned(),
        ..answer("")
    });
    fake.answers.push_back(answer(r#"{"progress": 13.0}"#));
    let journey = read_and_turn("", "").replace(
        r#""checks": [{"cli""#,
        r#""checks": [{"files": {}}, {"cli""#,
    );
    let (outcome, steps) = run_fake(&mut fake, &journey, None, home.path());
    assert_eq!(outcome.verdict, Verdict::Fail, "{outcome:?}\n{steps}");
    let calls: Vec<String> = fake.calls.iter().map(|c| c.join(" ")).collect();
    assert_eq!(calls[0], "library check", "{calls:?}");
    assert!(steps.contains("quit | **FAIL**"), "{steps}");
    assert!(!steps.contains("book show"), "{steps}");
}

#[test]
fn the_condition_device_write_watches_a_folder_of_the_volume() {
    let volume = tempfile::tempdir().unwrap();
    for folder in ["Books", ".kobo"] {
        std::fs::create_dir_all(volume.path().join(folder)).unwrap();
    }
    assert_eq!(
        device_folder(volume.path(), Some("Books")),
        volume.path().join("Books")
    );
    assert_eq!(device_folder(volume.path(), None), volume.path());
    let mut books = files::Watch::folder(&device_folder(volume.path(), Some("Books")));
    std::fs::write(volume.path().join(".kobo/KoboReader.sqlite"), "db").unwrap();
    assert_eq!(books.changed(), None, "a write outside Books");
    let temporary = volume.path().join("Books/.A - B.kepub.epub.77-1.tmp");
    std::fs::write(&temporary, "a part").unwrap();
    std::fs::remove_file(&temporary).unwrap();
    let changed = books.changed().expect("the temporary file of the send");
    assert!(
        changed.starts_with(volume.path().join("Books")),
        "{changed:?}"
    );
}

#[test]
fn a_file_of_open_file_is_in_the_downloads_folder_or_at_the_path_of_a_placeholder() {
    let downloads = Path::new("/home/u/Downloads");
    assert_eq!(
        open_path(downloads, "a.epub"),
        Path::new("/home/u/Downloads/a.epub")
    );
    assert_eq!(
        open_path(downloads, "/vm/volume/Keyes, Daniel/F.kepub.epub"),
        Path::new("/vm/volume/Keyes, Daniel/F.kepub.epub")
    );
}

#[test]
fn the_placeholder_device_becomes_the_mount_of_the_e_reader() {
    let mount = Path::new("/mnt/reader");
    assert_eq!(
        with_device("{device}/documents/guide.azw", mount),
        "/mnt/reader/documents/guide.azw"
    );
    assert_eq!(with_device("--to={device}", mount), "--to=/mnt/reader");
    assert_eq!(with_device("no placeholder", mount), "no placeholder");
}

const ON_HOME: &str = r#"{"id": "o", "about": "A test.", "home": {"values": ["title"]}, "steps": [
    {"name": "show", "cli": {"args": ["book", "show", "1"], "expect": [{"pointer": "/title", "equals_saved": "title"}]}}
]}"#;

fn saved_home(home: &Path) -> PathBuf {
    let app = home.join("source/app");
    std::fs::create_dir_all(app.join("Libraries/My library")).unwrap();
    std::fs::write(app.join("settings.json"), "{}").unwrap();
    let saved = crate::home::Saved {
        build: "0.9.0".into(),
        system: std::env::consts::OS.into(),
        date: "2026-12-19".into(),
        values: BTreeMap::from([("title".to_owned(), "A".to_owned())]),
        facts: BTreeMap::from([
            (
                "books".to_owned(),
                serde_json::json!([{"id": 1, "title": "A"}]),
            ),
            (
                "highlights".to_owned(),
                serde_json::json!([{"text": "t", "note": "n"}]),
            ),
            (
                "book show 1".to_owned(),
                serde_json::json!({"progress": 12.5}),
            ),
        ]),
    };
    let to = home.join("saved");
    crate::home::save(&app, &saved, &to).unwrap();
    to
}

fn on_home_answers(fake: Fake, highlights: &str) -> Fake {
    fake.answer(r#"{"title": "A"}"#)
        .answer(r#"[{"id": 1, "title": "A", "last_read": "now"}]"#)
        .answer(highlights)
        .answer("[]")
        .answer("[]")
        .answer(r#"{"progress": 12.5, "time_read_seconds": 99}"#)
}

fn run_on_home(fake: &mut Fake, home: &Path, homes: &Homes) -> (Outcome, String) {
    let journey = Journey::parse(ON_HOME).unwrap();
    let mut record = Record::new(&home.join("record")).unwrap();
    let outcome = run(fake, &journey, "en", None, &mut record, short(), homes);
    let steps = std::fs::read_to_string(record.file("steps.md")).unwrap();
    (outcome, steps)
}

#[test]
fn a_journey_on_a_saved_home_reads_its_values_and_fails_on_a_lost_fact() {
    let home = tempfile::tempdir().unwrap();
    let homes = Homes {
        load: Some(saved_home(home.path())),
        save: None,
    };
    let mut fake = on_home_answers(Fake::new(home.path()), r#"[{"text": "t", "note": "n"}]"#);
    let (outcome, steps) = run_on_home(&mut fake, home.path(), &homes);
    assert_eq!(outcome.verdict, Verdict::Pass, "{steps}");
    assert!(
        steps.contains("ok: the home of build 0.9.0, 0 books"),
        "{steps}"
    );
    assert!(steps.contains("the 3 facts of build 0.9.0 hold"), "{steps}");
    assert!(fake.folders.app.join("settings.json").exists());

    let other = tempfile::tempdir().unwrap();
    let mut fake = on_home_answers(Fake::new(other.path()), r#"[{"text": "t"}]"#);
    let (outcome, steps) = run_on_home(&mut fake, other.path(), &homes);
    assert_eq!(outcome.verdict, Verdict::Fail, "{steps}");
    let (step, reason) = outcome.failure.unwrap();
    assert_eq!(step, "the data of the saved home");
    assert!(
        reason.contains("1 facts of build 0.9.0 differ: highlights /0/note: saved \"n\", now gone"),
        "{reason}"
    );
}

#[test]
fn a_damaged_saved_home_fails_the_run_and_is_never_not_run() {
    let home = tempfile::tempdir().unwrap();
    let folder = saved_home(home.path());
    let archive = folder.join(crate::home::ARCHIVE);
    let bytes = std::fs::read(&archive).unwrap();
    std::fs::write(&archive, &bytes[..bytes.len() / 2]).unwrap();
    let homes = Homes {
        load: Some(folder),
        save: None,
    };
    let mut fake = Fake::new(home.path());
    let (outcome, steps) = run_on_home(&mut fake, home.path(), &homes);
    assert_eq!(outcome.verdict, Verdict::Fail, "{steps}");
    assert_eq!(outcome.failure.unwrap().0, "empty home and books");
    let mut fake = Fake::new(home.path());
    let (outcome, _) = run_on_home(&mut fake, home.path(), &Homes::default());
    assert_eq!(outcome.verdict, Verdict::NotRun);
}

#[test]
fn a_run_that_saves_the_home_stops_the_command_host_and_writes_the_archive_and_the_record() {
    let home = tempfile::tempdir().unwrap();
    let to = home.path().join("record/home");
    let homes = Homes {
        load: None,
        save: Some(to.clone()),
    };
    let journey = Journey::parse(
        r#"{"id": "s", "about": "A test.", "steps": [{"name": "books", "cli": {"args": ["books"]}}]}"#,
    )
    .unwrap();
    let mut fake = Fake::new(home.path())
        .answer("[]")
        .answer(r#"[{"id": 1, "title": "A"}]"#)
        .answer("[]")
        .answer("[]")
        .answer("[]")
        .answer(r#"{"title": "A", "progress": 12.5}"#)
        .answer(r#"{"version": "0.9.0"}"#);
    let mut record = Record::new(&home.path().join("record")).unwrap();
    let outcome = run(
        &mut fake,
        &journey,
        "en",
        None,
        &mut record,
        short(),
        &homes,
    );
    assert_eq!(outcome.verdict, Verdict::Pass, "{outcome:?}");
    assert_eq!(
        fake.calls.last().unwrap(),
        &["host".to_owned(), "stop".to_owned()]
    );
    assert!(to.join(crate::home::ARCHIVE).exists());
    let saved: crate::home::Saved =
        serde_json::from_str(&std::fs::read_to_string(to.join(crate::home::RECORD)).unwrap())
            .unwrap();
    assert_eq!(saved.build, "0.9.0");
    assert_eq!(
        saved.facts["book show 1"],
        serde_json::json!({"title": "A", "progress": 12.5})
    );
}

#[test]
fn a_command_host_that_does_not_stop_fails_the_save_of_the_home_and_leaves_no_archive() {
    let home = tempfile::tempdir().unwrap();
    let to = home.path().join("record/home");
    let homes = Homes {
        load: None,
        save: Some(to.clone()),
    };
    let journey = Journey::parse(
        r#"{"id": "s", "about": "A test.", "steps": [{"name": "books", "cli": {"args": ["books"]}}]}"#,
    )
    .unwrap();
    let mut fake = Fake::new(home.path())
        .answer("[]")
        .answer("[]")
        .answer("[]")
        .answer("[]")
        .answer("[]")
        .answer(r#"{"version": "0.9.0"}"#);
    fake.answers.push_back(CliAnswer {
        status: 1,
        stderr: "the command host 7 did not give up the libraries within 20 s".to_owned(),
        ..CliAnswer::default()
    });
    let mut record = Record::new(&home.path().join("record")).unwrap();
    let outcome = run(
        &mut fake,
        &journey,
        "en",
        None,
        &mut record,
        short(),
        &homes,
    );
    assert_eq!(outcome.verdict, Verdict::Fail, "{outcome:?}");
    let (step, reason) = outcome.failure.unwrap();
    assert_eq!(step, "save the home");
    assert!(
        reason.contains("host stop") && reason.contains("did not give up the libraries"),
        "{reason}"
    );
    assert!(!to.join(crate::home::ARCHIVE).exists());
}

#[test]
fn a_reason_of_more_lines_keeps_the_verdict_the_journey_and_the_step_in_the_shown_line() {
    let outcome = Outcome {
        verdict: Verdict::Fail,
        failure: Some((
            "empty home and books".into(),
            "tar: gzip: stdin: not in gzip format\ntar: Child returned status 1\n\
             tar: Error is not recoverable: exiting now"
                .into(),
        )),
        took: Duration::from_secs(1),
    };
    let summary = outcome.summary("old-data", None);
    let shown = crate::host::Tally::shown("old-data-0.1.0-1", &summary);
    let lines = ryn_land::journey::journey_lines(&shown);
    assert_eq!(lines.len(), 1, "{shown}");
    assert_eq!(lines[0].id, "old-data");
    assert_eq!(lines[0].verdict, ryn_land::journey::Verdict::Fail);
    assert_eq!(
        summary,
        "FAIL old-data at step \"empty home and books\" in 1.0 s: \
         tar: gzip: stdin: not in gzip format; tar: Child returned status 1; \
         tar: Error is not recoverable: exiting now"
    );
}

#[test]
fn the_books_that_load_between_the_search_and_the_press_do_not_stop_add_books() {
    for (id, add) in [
        ("gate", "add books"),
        ("first-books", "add books for the EPUB"),
        ("libraries-many", "add books"),
    ] {
        let path = crate::journeys_folder().join(format!("{id}.json"));
        let mut journey = Journey::read(&path).unwrap();
        journey.books.clear();
        let end = journey.steps.iter().position(|s| s.name == add).unwrap();
        journey.steps.truncate(end + 1);
        let opens = journey
            .steps
            .iter()
            .rposition(|s| matches!(s.verb, Verb::Start {}) || s.name == "open the new library")
            .unwrap();
        let start = journey
            .steps
            .iter()
            .find(|s| matches!(s.verb, Verb::Start {}))
            .cloned()
            .unwrap();
        journey.steps.drain(..opens);
        if !matches!(journey.steps[0].verb, Verb::Start {}) {
            journey.steps.insert(0, start);
        }
        let run_steps = |journey: &Journey| {
            let home = tempfile::tempdir().unwrap();
            let mut fake = Fake::new(home.path());
            fake.loading_reads = Some(10);
            let limits = Limits {
                step: Duration::from_secs(10),
                ..short()
            };
            let mut record = Record::new(&home.path().join("record")).unwrap();
            let homes = Homes::default();
            run(&mut fake, journey, "en", None, &mut record, limits, &homes)
        };
        let outcome = run_steps(&journey);
        assert_eq!(outcome.verdict, Verdict::Pass, "{id}: {outcome:?}");

        journey.steps.remove(journey.steps.len() - 2);
        let (step, reason) = run_steps(&journey).failure.expect(id);
        assert_eq!(step, add, "{id}: {reason}");
        assert!(reason.contains("the toolbar left"), "{id}: {reason}");
    }
}
