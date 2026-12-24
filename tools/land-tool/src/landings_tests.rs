use super::*;

fn check(name: &str, outcome: Outcome, note: Option<&str>) -> Check {
    Check {
        name: name.to_owned(),
        outcome,
        seconds: Some(1),
        note: note.map(str::to_owned),
    }
}

#[test]
fn a_line_names_the_failed_tests_and_why_macos_was_not_checked() {
    let checks = [
        check("fmt", Outcome::Pass, None),
        check("nextest", Outcome::Fail, None),
        check(
            "macos",
            Outcome::NotChecked,
            Some("the macOS VM did not answer"),
        ),
    ];
    let tests = |name: &str| {
        assert_eq!(name, "nextest");
        ["ryn-a::checks t", "ryn-b u"]
            .map(|name| FailedTest {
                name: name.to_owned(),
                text: vec!["left:\t1".to_owned(), "right: 2".to_owned()],
            })
            .into()
    };
    assert_eq!(
        line("2026-12-18T10:00:00Z", "sid/x", "abc", &checks, &tests),
        "2026-12-18T10:00:00Z\tsid/x\tabc\tfail\tnextest\tryn-a::checks t;ryn-b u\t\
         not-checked: the macOS VM did not answer\t-\t\
         [[\"left:\\t1\",\"right: 2\"],[\"left:\\t1\",\"right: 2\"]]"
    );
}

#[test]
fn a_line_of_a_passed_landing_has_empty_lists() {
    let checks = [
        check("fmt", Outcome::Pass, None),
        check("macos", Outcome::Pass, None),
    ];
    assert_eq!(
        line("t", "sid/x", "abc", &checks, &|_| Vec::new()),
        "t\tsid/x\tabc\tpass\t-\t-\tpass\t-"
    );
}

#[test]
fn a_line_gives_the_journey_with_its_note() {
    let passed_late = "passed at the second run; the first run: gate-1: FAIL gate at step \
                       \"see the same page\"";
    for (journey, field) in [
        (
            check("journey", Outcome::Pass, None),
            "pass\t-\t-\tpass\tpass",
        ),
        (
            check("journey", Outcome::Pass, Some(passed_late)),
            &format!("pass\t-\t-\tpass\tpass: {passed_late}"),
        ),
        (
            check("journey", Outcome::Fail, Some("gate-2: FAIL gate")),
            "fail\tjourney\t-\tpass\tfail: gate-2: FAIL gate",
        ),
        (
            check("journey", Outcome::NotChecked, Some("no free slot")),
            "pass\t-\t-\tpass\tnot-checked: no free slot",
        ),
        (
            check("journey", Outcome::Skipped, Some("documents only")),
            "pass\t-\t-\tpass\tskipped",
        ),
    ] {
        let checks = [check("macos", Outcome::Pass, None), journey];
        assert_eq!(
            line("t", "sid/x", "abc", &checks, &|_| Vec::new()),
            format!("t\tsid/x\tabc\t{field}")
        );
    }
}

#[test]
fn a_failed_test_of_a_log_has_its_failure_text() {
    let log = "\
        FAIL [   0.029s] (1/2) ryn-a::checks t
  stderr ───

    thread 't' (11) panicked at crates/ryn-a/tests/a.rs:4:5:
    no page
        PASS [   0.020s] (2/2) ryn-a::checks u
";
    let failed = failed_tests(log);
    assert_eq!(failed.len(), 1);
    assert_eq!(failed[0].name, "ryn-a::checks t");
    assert_eq!(
        failed[0].text,
        [
            "FAIL [   0.029s] (1/2) ryn-a::checks t",
            "  stderr ───",
            "    thread 't' (11) panicked at crates/ryn-a/tests/a.rs:4:5:",
            "    no page",
        ]
    );
}
