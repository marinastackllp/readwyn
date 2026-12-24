use super::*;

const ONE: &str = r#"[
  {
    "id": "where-am-i-stays-with-orca",
    "task": "details-07",
    "cause": "KP_Enter reached the app (details-07 step 26 of run 4)",
    "steps": [
      { "key": ["Tab", "Tab"] },
      { "type": "Great" },
      { "wait": 2 },
      { "key": ["KP_Enter"], "says": ["Read Great Expectations"], "not": ["Opening the book"], "once": ["push button"] }
    ]
  }
]"#;

#[test]
fn a_check_has_its_task_and_its_steps_with_their_expectations() {
    let checks = parse(ONE).expect("parse");
    assert_eq!(checks.len(), 1);
    let check = &checks[0];
    assert_eq!(check.id, "where-am-i-stays-with-orca");
    assert_eq!(check.task, "details-07");
    assert_eq!(check.steps.len(), 4);
    assert_eq!(
        check.steps[0].action,
        Action::Key(vec!["Tab".into(), "Tab".into()])
    );
    assert_eq!(check.steps[1].action, Action::Type("Great".into()));
    assert_eq!(check.steps[2].action, Action::Wait(2));
    let last = &check.steps[3];
    assert_eq!(last.says, vec!["Read Great Expectations".to_owned()]);
    assert_eq!(last.not, vec!["Opening the book".to_owned()]);
    assert_eq!(last.once, vec!["push button".to_owned()]);
}

#[test]
fn a_check_without_a_step_or_with_two_actions_in_a_step_is_refused() {
    assert!(parse(r#"[{"id": "a", "task": "t", "cause": "c", "steps": []}]"#).is_err());
    assert!(
        parse(
            r#"[{"id": "a", "task": "t", "cause": "c", "steps": [{"key": ["Tab"], "wait": 1}]}]"#
        )
        .is_err()
    );
    assert!(
        parse(r#"[{"id": "a", "task": "t", "cause": "c", "steps": [{"says": ["x"]}]}]"#).is_err()
    );
}

#[test]
fn two_checks_with_one_id_are_refused() {
    let twice = r#"[
      {"id": "a", "task": "t", "cause": "c", "steps": [{"wait": 1}]},
      {"id": "a", "task": "t", "cause": "c", "steps": [{"wait": 1}]}
    ]"#;
    assert!(parse(twice).is_err());
}

#[test]
fn a_step_passes_when_orca_says_what_it_must_and_nothing_that_it_must_not() {
    let checks = parse(ONE).expect("parse");
    let step = &checks[0].steps[3];
    let said = vec!["Read Great Expectations push button.".to_owned()];
    assert!(judge(step, &said).is_empty());
}

#[test]
fn a_step_names_each_text_that_is_missing_forbidden_or_repeated() {
    let checks = parse(ONE).expect("parse");
    let step = &checks[0].steps[3];
    let said = vec![
        "Readwyn frame.".to_owned(),
        "push button".to_owned(),
        "Opening the book…".to_owned(),
        "Back push button".to_owned(),
    ];
    let faults = judge(step, &said);
    assert_eq!(
        faults,
        vec![
            "missing: Read Great Expectations".to_owned(),
            "said: Opening the book".to_owned(),
            "said 2 times: push button".to_owned(),
        ]
    );
}

#[test]
fn a_step_without_expectations_always_passes() {
    let checks = parse(ONE).expect("parse");
    assert!(judge(&checks[0].steps[0], &[]).is_empty());
}

#[test]
fn each_check_of_the_repository_parses_and_starts_from_a_task() {
    let checks = parse(include_str!("../../speech/checks.json")).expect("parse");
    let tasks = super::super::tasks::parse(include_str!("../../speech/tasks.json")).expect("tasks");
    for check in &checks {
        assert!(
            tasks.iter().any(|t| t.id == check.task),
            "check {} starts from no task {}",
            check.id,
            check.task
        );
    }
}

#[test]
fn a_seek_step_presses_its_key_until_orca_says_its_target() {
    let json = r#"[{"id": "a", "task": "t", "cause": "c", "steps": [
      {"seek": "shift+Tab", "to": "Sync push button", "max": 12, "not": ["Readwyn frame"]},
      {"seek": "Tab", "to": "Eject device"}
    ]}]"#;
    let checks = parse(json).expect("parse");
    let steps = &checks[0].steps;
    assert_eq!(
        steps[0].action,
        Action::Seek {
            key: "shift+Tab".into(),
            to: "Sync push button".into(),
            max: 12,
        }
    );
    assert_eq!(steps[0].says, vec!["Sync push button".to_owned()]);
    assert_eq!(steps[0].not, vec!["Readwyn frame".to_owned()]);
    assert_eq!(
        steps[1].action,
        Action::Seek {
            key: "Tab".into(),
            to: "Eject device".into(),
            max: SEEK_MAX,
        }
    );
    assert!(
        parse(r#"[{"id": "a", "task": "t", "cause": "c", "steps": [{"seek": "Tab"}]}]"#).is_err(),
        "a seek step names its target"
    );
}

#[test]
fn a_seek_stops_at_the_first_speech_with_its_target() {
    let said = |texts: &[&str]| texts.iter().map(|t| (*t).to_owned()).collect::<Vec<_>>();
    assert!(found(
        "Sync",
        &said(&["Library, 2 books", "Sync push button."])
    ));
    assert!(!found("Sync", &said(&["Library, 2 books"])));
}

#[test]
fn each_wait_of_the_repository_lasts_as_long_as_the_file_says() {
    let json = include_str!("../../speech/checks.json");
    let file: Value = serde_json::from_str(json).expect("json");
    for (check, item) in parse(json)
        .expect("parse")
        .iter()
        .zip(file.as_array().unwrap())
    {
        for (step, value) in check.steps.iter().zip(item["steps"].as_array().unwrap()) {
            if let Action::Wait(seconds) = step.action {
                assert_eq!(value["wait"], seconds, "check {}", check.id);
            }
        }
    }
}

#[test]
fn a_wait_or_a_seek_over_its_limit_is_refused() {
    let steps = |step: &str| {
        parse(&format!(
            r#"[{{"id": "a", "task": "t", "cause": "c", "steps": [{step}]}}]"#
        ))
        .map(|checks| checks[0].steps.len())
    };
    assert_eq!(steps(r#"{"wait": 300}"#), Ok(1));
    assert_eq!(
        steps(r#"{"wait": 301}"#),
        Err("check a: wait is not a number from 0 to 300".to_owned())
    );
    assert_eq!(steps(r#"{"seek": "Tab", "to": "x", "max": 60}"#), Ok(1));
    assert_eq!(
        steps(r#"{"seek": "Tab", "to": "x", "max": 61}"#),
        Err("check a: max is not a number from 0 to 60".to_owned())
    );
}

#[test]
fn a_forbidden_text_of_a_whole_line_is_found_at_each_place_of_a_step() {
    let json = r#"[{"id": "a", "task": "t", "cause": "c", "steps": [
      {"key": ["Right"], "not": ["\ng\n"]}
    ]}]"#;
    let checks = parse(json).expect("parse");
    let faults = |texts: &[&str]| {
        let said: Vec<String> = texts.iter().map(|t| (*t).to_owned()).collect();
        judge(&checks[0].steps[0], &said).len()
    };
    assert_eq!(faults(&["g", "Pages 3 to 4"]), 1);
    assert_eq!(faults(&["Pages 3 to 4", "g"]), 1);
    assert_eq!(faults(&["g"]), 1);
    assert_eq!(faults(&["Pages g to 4"]), 0);
    assert_eq!(faults(&[]), 0);
}
