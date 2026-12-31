use super::*;

#[test]
fn the_id_comes_from_the_detector_the_name_and_the_system() {
    assert_eq!(
        id_of("journeys", "read-continue", "macos", Kind::Fault),
        "journeys-read-continue-macos"
    );
    assert_eq!(
        id_of(
            "gate",
            "ryn-sync::checks goodreads::caps",
            "linux",
            Kind::Unstable
        ),
        "gate-ryn-sync-checks-goodreads-caps-linux"
    );
    assert_eq!(
        id_of("journeys", "run", "macos", Kind::NotRun),
        "journeys-run-macos-not-run"
    );
}

#[test]
fn a_long_id_keeps_its_start_and_gets_a_hash_of_the_whole() {
    let a = id_of(
        "gate",
        &"a_very_long_test_name_".repeat(6),
        "linux",
        Kind::Fault,
    );
    let b = id_of(
        "gate",
        &"a_very_long_test_name_".repeat(7),
        "linux",
        Kind::Fault,
    );
    assert!(a.len() <= ID_LENGTH + 9, "{a}");
    assert_ne!(a, b);
    assert_eq!(a[..40], b[..40]);
}

#[test]
fn the_record_reads_back_with_its_state_words() {
    let finding = Finding {
        id: "owner-slow-start-any".into(),
        detector: "owner".into(),
        kind: Kind::Fault,
        system: "any".into(),
        name: "slow-start".into(),
        main: "0123".into(),
        command: "none".into(),
        output: vec!["The app starts slowly.".into()],
        cause: Some(Cause::Machine),
        alone: Vec::new(),
        found: 1,
        first_found: "t".into(),
        last_found: "t".into(),
        last_passed: None,
        state: State::InRepair,
        attempts: Vec::new(),
        landing: None,
        question: None,
        options: Vec::new(),
        answer: None,
        asked: None,
        issue: None,
        notes: Vec::new(),
    };
    let text = serde_json::to_string(&finding).expect("json");
    assert!(text.contains("\"state\":\"in repair\""), "{text}");
    assert!(text.contains("\"kind\":\"fault\""), "{text}");
    assert!(text.contains("\"cause\":\"machine\""), "{text}");
    assert_eq!(
        serde_json::from_str::<Finding>(&text).expect("read"),
        finding
    );
}

#[test]
fn last_lines_drops_the_empty_end() {
    assert_eq!(last_lines("a\nb\nc\n\n", 2), ["b", "c"]);
}

#[test]
fn the_result_of_an_answer_is_repair_keep_landed_commit_or_carried_id() {
    let words =
        |text: &str| -> Vec<String> { text.split_whitespace().map(str::to_owned).collect() };
    assert_eq!(Decision::parse(&words("repair")), Ok(Decision::Repair));
    assert_eq!(Decision::parse(&words("keep")), Ok(Decision::Keep));
    assert_eq!(
        Decision::parse(&words("landed cc9637a70")),
        Ok(Decision::Landed("cc9637a70".into()))
    );
    assert_eq!(
        Decision::parse(&words("carried owner-x-any")),
        Ok(Decision::Carried("owner-x-any".into()))
    );
    for wrong in [
        "",
        "landed",
        "carried",
        "carried a b",
        "by owner-x-any",
        "repair now",
        "keep it",
        "close",
        "landed a b",
    ] {
        let refused = Decision::parse(&words(wrong)).expect_err(wrong);
        assert!(
            refused.contains("repair, landed COMMIT, keep, or carried ID"),
            "{wrong}: {refused}"
        );
    }
    for decision in [
        Decision::Repair,
        Decision::Keep,
        Decision::Landed("c1".into()),
        Decision::Carried("owner-x-any".into()),
    ] {
        assert_eq!(
            Decision::parse(&words(&decision.word())),
            Ok(decision.clone())
        );
    }
}

#[test]
fn an_answer_writes_its_time_its_result_and_what_the_owner_saw_only_for_keep() {
    let landed = Answer {
        at: "2026-12-20T15:00:00Z".into(),
        decision: Decision::Landed("c1".into()),
        saw: Vec::new(),
        cause: None,
    };
    assert_eq!(
        serde_json::to_string(&landed).expect("json"),
        r#"{"at":"2026-12-20T15:00:00Z","decision":{"landed":"c1"}}"#
    );
    let keep = Answer {
        at: "t".into(),
        decision: Decision::Keep,
        saw: vec!["FAIL".into()],
        cause: None,
    };
    assert_eq!(
        serde_json::to_string(&keep).expect("json"),
        r#"{"at":"t","decision":"keep","saw":["FAIL"]}"#
    );
}

#[test]
fn a_record_without_the_newer_fields_reads_and_writes_no_field_answer() {
    let text = r#"{"id":"x","detector":"owner","kind":"fault","system":"any","name":"x",
        "main":"m","command":"c","output":[],"cause":null,"found":1,"first_found":"t",
        "last_found":"t","state":"open"}"#;
    let finding: Finding = serde_json::from_str(text).expect("read");
    assert_eq!(finding.answer, None);
    assert!(finding.alone.is_empty() && finding.attempts.is_empty());
    let written = serde_json::to_string(&finding).expect("json");
    assert!(!written.contains("answer"), "{written}");
}

fn answered(id: &str, state: State, decision: Option<Decision>) -> Finding {
    Finding {
        id: id.into(),
        detector: "journeys".into(),
        kind: Kind::Fault,
        system: "macos".into(),
        name: id.into(),
        main: "m".into(),
        command: "c".into(),
        output: Vec::new(),
        cause: None,
        alone: Vec::new(),
        found: 2,
        first_found: "t1".into(),
        last_found: "t2".into(),
        last_passed: None,
        state,
        attempts: Vec::new(),
        landing: None,
        question: Some("Which?".into()),
        options: Vec::new(),
        answer: decision.map(|decision| Answer {
            at: "t9".into(),
            decision,
            saw: Vec::new(),
            cause: None,
        }),
        asked: None,
        issue: None,
        notes: Vec::new(),
    }
}

#[test]
fn the_row_of_a_carried_finding_names_its_carrier_and_the_state_of_the_carrier() {
    let kobo = answered(
        "journeys-kobo-sync-macos",
        State::Escalated,
        Some(Decision::Carried("owner-q-any".into())),
    );
    let start = "journeys-kobo-sync-macos\tjourneys\tmacos\tescalated\tfound 2\tattempts 0\t";
    for (state, word) in [
        (State::Open, "open"),
        (State::InRepair, "in repair"),
        (State::Landed, "landed"),
        (State::Escalated, "escalated"),
    ] {
        let carrier = answered("owner-q-any", state, None);
        assert_eq!(
            kobo.row(Some(&carrier)),
            format!("{start}answered by the owner at t9: carried by owner-q-any ({word})")
        );
    }
    assert_eq!(
        kobo.row(None),
        format!("{start}answered by the owner at t9: carried by owner-q-any (no record)")
    );
}

fn end_of(finding: &Finding) -> String {
    let row = finding.row(None);
    row.rsplit('\t').next().expect("end").to_owned()
}

#[test]
fn the_row_never_gives_a_landing_that_did_not_fix_the_fault() {
    let mut finding = answered("a", State::Escalated, None);
    finding.landing = Some("c1".into());
    finding.attempts = vec![Attempt {
        started: "t".into(),
        branch: "repair/a".into(),
        result: Some("landed c1; failed: found again on c2".into()),
    }];
    assert_eq!(end_of(&finding), "Which?");
    for state in [State::Open, State::InRepair, State::Confirmed] {
        finding.state = state;
        finding.question = None;
        assert_eq!(end_of(&finding), "", "{state:?}");
    }
    finding.attempts[0].result = Some("landed c1".into());
    for state in [State::Landed, State::Confirmed] {
        finding.state = state;
        assert_eq!(end_of(&finding), "c1", "{state:?}");
    }
    finding.attempts[0].result = Some("failed: no fix".into());
    finding.answer = answered("a", State::Landed, Some(Decision::Landed("c1".into()))).answer;
    assert_eq!(end_of(&finding), "c1");
}

#[test]
fn the_row_gives_the_answer_of_the_owner_else_the_landing_else_the_question() {
    let end = |finding: &Finding| finding.row(None).rsplit('\t').next().map(str::to_owned);
    for (state, decision, word) in [
        (State::Kept, Decision::Keep, "keep"),
        (State::Open, Decision::Repair, "repair"),
        (State::InRepair, Decision::Repair, "repair"),
    ] {
        let finding = answered("a", state, Some(decision));
        assert_eq!(
            end(&finding).as_deref(),
            Some(format!("answered by the owner at t9: {word}").as_str())
        );
    }
    let mut landed = answered("a", State::Landed, Some(Decision::Landed("c1".into())));
    landed.landing = Some("c1".into());
    assert_eq!(end(&landed).as_deref(), Some("c1"));
    let asked = answered("a", State::Escalated, None);
    assert_eq!(end(&asked).as_deref(), Some("Which?"));
}
