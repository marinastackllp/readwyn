use super::*;

use crate::host::run_options;

fn two_journeys() -> Vec<(Journey, PathBuf)> {
    let files = crate::journey_files().unwrap();
    files
        .iter()
        .take(2)
        .map(|path| (Journey::read(path).unwrap(), path.clone()))
        .collect()
}

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_owned).collect()
}

fn holds(
    repeat: u32,
    mut answer: impl FnMut(&Part, usize) -> Result<Answer>,
) -> (Result<Verdict>, Vec<String>) {
    let journeys = two_journeys();
    let ids: Vec<&str> = journeys.iter().map(|(j, _)| j.id.as_str()).collect();
    let options = run_options(&words(&format!(
        "macos {} {} --repeat {repeat}",
        ids[0], ids[1]
    )))
    .unwrap();
    let run = std::env::temp_dir();
    let mut seen = Vec::new();
    let verdict = batch(&options, &journeys, &[], &run, &mut |part: &Part| {
        seen.push(part.word());
        answer(part, seen.len())
    });
    (verdict, seen)
}

#[test]
fn a_batch_builds_once_and_takes_one_hold_for_each_run() {
    let journeys = two_journeys();
    let (a, b) = (&journeys[0].0.id, &journeys[1].0.id);
    let (verdict, seen) = holds(2, |part, _| {
        Ok(match part {
            Part::Build => Answer::Built,
            Part::Run { .. } => Answer::Ran(Verdict::Pass),
        })
    });
    assert_eq!(verdict, Ok(Verdict::Pass));
    assert_eq!(
        seen,
        vec![
            "build".to_owned(),
            format!("1:{a}"),
            format!("1:{b}"),
            format!("2:{a}"),
            format!("2:{b}"),
        ]
    );
}

#[test]
fn an_app_that_another_holder_replaced_is_built_again_before_the_run() {
    let journeys = two_journeys();
    let a = &journeys[0].0.id;
    let (verdict, seen) = holds(1, |part, n| {
        Ok(match part {
            Part::Build => Answer::Built,
            Part::Run { .. } if n == 2 => Answer::Stale,
            Part::Run { .. } => Answer::Ran(Verdict::Pass),
        })
    });
    assert_eq!(verdict, Ok(Verdict::Pass));
    assert_eq!(
        seen[..4],
        ["build", &format!("1:{a}"), "build", &format!("1:{a}")]
    );
    assert_eq!(seen.len(), 5);
}

#[test]
fn an_app_that_stays_stale_gives_not_run_and_no_endless_builds() {
    let (verdict, seen) = holds(1, |part, _| {
        Ok(match part {
            Part::Build => Answer::Built,
            Part::Run { .. } => Answer::Stale,
        })
    });
    assert_eq!(verdict, Ok(Verdict::NotRun));
    let builds = seen.iter().filter(|p| *p == "build").count();
    assert!(builds <= 2 * (1 + REBUILDS as usize), "{seen:?}");
}

#[test]
fn a_run_that_stops_the_machine_ends_the_batch_and_keeps_the_finished_runs() {
    let (verdict, seen) = holds(2, |part, n| {
        Ok(match part {
            Part::Build => Answer::Built,
            Part::Run { .. } if n == 3 => Answer::Stop,
            Part::Run { .. } => Answer::Ran(Verdict::Pass),
        })
    });
    assert_eq!(verdict, Ok(Verdict::NotRun));
    assert_eq!(seen.len(), 3);
}

#[test]
fn a_failed_run_fails_the_batch_and_the_other_runs_still_run() {
    let (verdict, seen) = holds(1, |part, n| {
        Ok(match part {
            Part::Build => Answer::Built,
            Part::Run { .. } if n == 2 => Answer::Ran(Verdict::Fail),
            Part::Run { .. } => Answer::Ran(Verdict::Pass),
        })
    });
    assert_eq!(verdict, Ok(Verdict::Fail));
    assert_eq!(seen.len(), 3);
}

#[test]
fn a_first_build_that_fails_gives_not_run_and_no_run() {
    let (verdict, seen) = holds(3, |part, _| {
        Ok(match part {
            Part::Build => Answer::Stop,
            Part::Run { .. } => Answer::Ran(Verdict::Pass),
        })
    });
    assert_eq!(verdict, Ok(Verdict::NotRun));
    assert_eq!(seen, vec!["build".to_owned()]);
    let (verdict, _) = holds(1, |_, _| Err("dc-lease: no such file".to_owned()));
    assert!(verdict.is_err());
}

#[test]
fn a_part_and_an_answer_read_back_from_their_words() {
    for part in [
        Part::Build,
        Part::Run {
            round: 3,
            id: "read-continue".into(),
        },
    ] {
        assert_eq!(Part::parse(&part.word()), Ok(part));
    }
    assert!(Part::parse("x:read").is_err());
    assert!(Part::parse("0:read").is_err());
    for answer in [
        Answer::Built,
        Answer::BuildFailed,
        Answer::Stale,
        Answer::Stop,
        Answer::Closed,
        Answer::Ran(Verdict::Pass),
        Answer::Ran(Verdict::Fail),
        Answer::Ran(Verdict::NotRun),
    ] {
        assert_eq!(Answer::parse(answer.word()), Some(answer));
    }
}

#[test]
fn a_part_covers_only_its_own_run() {
    let part = Part::Run {
        round: 2,
        id: "a".into(),
    };
    assert!(part.covers(2, "a"));
    assert!(!part.covers(1, "a"));
    assert!(!part.covers(2, "b"));
    assert!(!Part::Build.covers(1, "a"));
}

#[test]
fn the_stamp_is_the_same_only_for_the_same_install() {
    let run = std::env::temp_dir().join(format!("ryn-journeys-stamp-{}", std::process::id()));
    std::fs::create_dir_all(&run).unwrap();
    assert!(!same_stamp(&run, b"abc  -\n"));
    keep_stamp(&run, b"abc  -\n").unwrap();
    assert!(same_stamp(&run, b"abc  -\n"));
    assert!(!same_stamp(&run, b"abd  -\n"));
    assert!(!same_stamp(&run, b""));
    let _ = std::fs::remove_dir_all(&run);
}

#[test]
fn a_run_without_an_answer_prints_the_line_that_the_repair_tool_reads() {
    assert_eq!(
        not_run_line("first-books-2", "first-books", "the VM did not answer"),
        "first-books-2: NOT RUN first-books (the VM did not answer)"
    );
}

#[test]
fn no_call_under_a_deadline_ends_after_it() {
    use std::time::Duration;
    let limit = Duration::from_secs(600);
    let deadline = Deadline::after(Duration::from_secs(1));
    assert!(deadline.left(limit) <= Duration::from_secs(1));
    assert!(deadline.left(Duration::from_millis(10)) <= Duration::from_millis(10));
    let passed = Deadline::after(Duration::ZERO);
    std::thread::sleep(Duration::from_millis(5));
    assert_eq!(passed.left(limit), Duration::ZERO);
    assert_eq!(Deadline::NONE.left(limit), limit);
}

fn lines_of(
    repeat: u32,
    mut answer: impl FnMut(&Part, usize) -> Result<Answer>,
) -> (Result<Verdict>, Vec<String>) {
    let journeys = two_journeys();
    let ids: Vec<&str> = journeys.iter().map(|(j, _)| j.id.as_str()).collect();
    let options = run_options(&words(&format!(
        "macos {} {} --repeat {repeat}",
        ids[0], ids[1]
    )))
    .unwrap();
    let run = tempfile::tempdir().unwrap();
    let mut count = 0;
    let mut lines = Vec::new();
    let verdict = batch_to(
        &options,
        &journeys,
        run.path(),
        Tally::default(),
        &mut |part: &Part| {
            count += 1;
            answer(part, count)
        },
        &mut |line| lines.push(line.to_owned()),
    );
    (verdict, lines)
}

#[test]
fn a_first_hold_that_fails_gives_a_not_run_line_for_each_journey_and_round() {
    let journeys = two_journeys();
    let (a, b) = (&journeys[0].0.id, &journeys[1].0.id);
    let (verdict, lines) = lines_of(2, |_, _| Err("dc-lease: the claim failed".to_owned()));
    assert!(verdict.is_err());
    assert_eq!(lines.len(), 4, "{lines:?}");
    for (line, id) in lines.iter().zip([a, b, a, b]) {
        assert!(line.contains(&format!(": NOT RUN {id} (")), "{line}");
        assert!(line.contains("dc-lease: the claim failed"), "{line}");
    }
    let (verdict, lines) = lines_of(1, |_, _| Ok(Answer::Stop));
    assert_eq!(verdict, Ok(Verdict::NotRun));
    assert_eq!(lines.len(), 2, "{lines:?}");
}

#[test]
fn a_hold_that_ends_the_batch_gives_a_not_run_line_for_each_run_left() {
    let journeys = two_journeys();
    let (a, b) = (&journeys[0].0.id, &journeys[1].0.id);
    let (_, lines) = lines_of(2, |part, n| match part {
        Part::Build => Ok(Answer::Built),
        Part::Run { .. } if n == 2 => Ok(Answer::Ran(Verdict::Pass)),
        Part::Run { .. } => Err("the VM did not answer".to_owned()),
    });
    assert_eq!(lines.len(), 3, "{lines:?}");
    for (line, id) in lines.iter().zip([b, a, b]) {
        assert!(line.contains(&format!(": NOT RUN {id} (")), "{line}");
        assert!(line.contains("the VM did not answer"), "{line}");
    }
}

#[test]
fn a_later_build_that_fails_fails_the_batch_and_keeps_the_finished_runs() {
    let journeys = two_journeys();
    let (a, b) = (&journeys[0].0.id, &journeys[1].0.id);
    let (verdict, lines) = lines_of(2, |part, n| {
        Ok(match part {
            Part::Build if n == 1 => Answer::Built,
            Part::Build => Answer::BuildFailed,
            Part::Run { .. } if n == 2 => Answer::Ran(Verdict::Pass),
            Part::Run { .. } => Answer::Stale,
        })
    });
    assert_eq!(verdict, Ok(Verdict::Fail));
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].starts_with(&format!("build: FAIL {b} {a} at step")),
        "{lines:?}"
    );
}

#[test]
fn a_pool_closed_before_the_build_gives_not_run_with_the_note_of_the_owner_and_no_other_hold() {
    let journeys = two_journeys();
    let (a, b) = (&journeys[0].0.id, &journeys[1].0.id);
    let mut calls = 0;
    let (verdict, lines) = lines_of(2, |_, _| {
        calls += 1;
        Ok(Answer::Closed)
    });
    assert_eq!(verdict, Ok(Verdict::NotRun));
    assert_eq!(calls, 1, "a claim after the close");
    assert_eq!(lines.len(), 4, "{lines:?}");
    for (line, id) in lines.iter().zip([a, b, a, b]) {
        assert!(
            line.ends_with(&format!(": NOT RUN {id} (the owner closed the macOS VM)")),
            "{line}"
        );
    }
}

#[test]
fn a_pool_closed_during_a_batch_keeps_the_finished_runs_and_claims_no_more() {
    let journeys = two_journeys();
    let (a, b) = (&journeys[0].0.id, &journeys[1].0.id);
    let (verdict, seen) = holds(2, |part, n| match part {
        Part::Build => Ok(Answer::Built),
        Part::Run { .. } if n == 2 => Ok(Answer::Ran(Verdict::Pass)),
        Part::Run { .. } => Ok(Answer::Closed),
    });
    assert_eq!(verdict, Ok(Verdict::NotRun));
    assert_eq!(seen, ["build", &format!("1:{a}"), &format!("1:{b}")]);
    let (_, lines) = lines_of(2, |part, n| match part {
        Part::Build => Ok(Answer::Built),
        Part::Run { .. } if n == 2 => Ok(Answer::Ran(Verdict::Fail)),
        Part::Run { .. } => Ok(Answer::Closed),
    });
    assert_eq!(lines.len(), 3, "{lines:?}");
    for (line, id) in lines.iter().zip([b, a, b]) {
        assert!(
            line.ends_with(&format!(": NOT RUN {id} (the owner closed the macOS VM)")),
            "{line}"
        );
    }
}
