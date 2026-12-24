use super::*;
use crate::finding::{Decision, Observation, State};
use crate::store::{Changes, Repo, Run, Store};

struct NoRepo;

impl Repo for NoRepo {
    fn on_main(&self, commit: &str) -> Result<String, String> {
        Err(commit.to_owned())
    }

    fn holds(&self, _of: &str, _commit: &str) -> bool {
        false
    }

    fn changes(&self, commit: &str) -> Result<Changes, String> {
        Err(commit.to_owned())
    }
}

pub(crate) fn kept_then(saw: &Observation, again: &Observation) -> Finding {
    let dir = tempfile::tempdir().expect("temp");
    let store = Store::open(dir.path()).expect("store");
    let id = saw.id();
    let run = |seen: &Observation| Run {
        main: "c".into(),
        now: "t".into(),
        found: vec![seen.clone()],
        passed: vec![],
    };
    store.record(&run(saw), &|_, _| false).expect("found");
    store.escalate(&id, "Keep it?", &[], "t").expect("escalate");
    store
        .answer(&id, &Decision::Keep, "keep", "t", &NoRepo)
        .expect("keep");
    store.record(&run(again), &|_, _| false).expect("again");
    store.need(&id).expect("get")
}

pub(crate) fn asked(finding: &Finding) -> &str {
    assert_eq!(finding.state, State::Escalated, "{:?}", finding.output);
    finding.question.as_deref().expect("question")
}

#[test]
fn an_output_without_the_numbers_of_its_rule_falls_back_to_the_common_rule() {
    for (detector, name) in [("host-disk", "free-space"), ("co-change", "wide-share")] {
        let seen = |line: &str| {
            Observation::new(detector, Kind::Fault, "any", name, "none")
                .with_output(vec![line.to_owned()])
        };
        let same = kept_then(&seen("a text"), &seen("a text"));
        assert_eq!(same.state, State::Kept, "{detector}");
        let other = kept_then(&seen("a text"), &seen("another text"));
        assert!(
            asked(&other).contains("before: a text; now: another text."),
            "{other:?}"
        );
    }
}
