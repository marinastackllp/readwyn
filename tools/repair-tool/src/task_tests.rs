use super::*;
use crate::finding::{Kind, State};

fn finding() -> Finding {
    Finding {
        id: "macos-tests-ryn-core-a-fails-macos".into(),
        detector: "macos-tests".into(),
        kind: Kind::Fault,
        system: "macos".into(),
        name: "ryn_core a::fails".into(),
        main: "0123".into(),
        command: "cargo test -p ryn-core".into(),
        output: vec!["a::fails failed".into()],
        cause: None,
        alone: Vec::new(),
        found: 1,
        first_found: "t".into(),
        last_found: "t".into(),
        last_passed: None,
        state: State::Open,
        attempts: Vec::new(),
        landing: None,
        question: None,
        options: Vec::new(),
        answer: None,
        asked: None,
        issue: None,
        notes: Vec::new(),
    }
}

#[test]
fn while_the_owner_closed_the_macos_vm_each_task_forbids_each_use_of_the_vm() {
    let path = Path::new("/state/open/x.json");
    for (role, _) in ROLES {
        let closed = task(role, &finding(), path, true).expect("task");
        assert!(closed.starts_with(MACOS_CLOSED_RULE), "{role}: {closed}");
        for word in [
            "dc-lease` of `readwyn-macos",
            "`orchard`",
            "`tart`",
            "`tools/readwyn-vm`",
            "`ryn-journeys run macos`",
            "`tools/land check --macos`",
            "'macOS not run: the owner closed the macOS VM'",
        ] {
            assert!(MACOS_CLOSED_RULE.contains(word), "{word}");
        }
        let open = task(role, &finding(), path, false).expect("task");
        assert!(!open.contains(MACOS_CLOSED_RULE), "{role}");
        assert!(closed.ends_with(&open), "{role}");
    }
}

#[test]
fn the_review_task_names_the_review_branch_that_the_cleanup_finds() {
    let text = task("review", &finding(), Path::new("/state/open/x.json"), false).expect("task");
    let branch = "repair/macos-tests-ryn-core-a-fails-macos-review";
    assert!(
        text.contains(&format!(
            "git cow add -b {branch} \
             ~/.worktrees/readwyn/macos-tests-ryn-core-a-fails-macos-review <head commit>"
        )),
        "{text}"
    );
    assert_eq!(
        review_branch("repair/macos-tests-ryn-core-a-fails-macos"),
        branch
    );
    assert!(!text.contains("{review_"), "{text}");
}

#[test]
fn no_task_leaves_a_build_of_altered_code_for_the_next_worktree() {
    let path = Path::new("/state/open/x.json");
    let review = task("review", &finding(), path, false).expect("review");
    assert!(
        review.contains(
            "git cow remove ~/.worktrees/readwyn/macos-tests-ryn-core-a-fails-macos-review`"
        ),
        "{review}"
    );
    assert!(!review.contains("git cow remove --warm"), "{review}");
    let repair = task("repair", &finding(), path, false).expect("repair");
    assert!(
        repair.contains("build again each crate that you built without the fix"),
        "{repair}"
    );
}

#[test]
fn each_task_names_the_rule_against_an_old_build_in_a_new_worktree() {
    for role in ["repair", "review"] {
        let text = task(role, &finding(), Path::new("/state/open/x.json"), false).expect(role);
        let (_, after) = text.split_once("`git cow add -b ").expect("a new worktree");
        assert!(
            after.contains(
                "Before the first `cargo` command there on the host, run the `touch` command of \
                 `docs/information/build-and-test.md`, \"A new worktree\""
            ),
            "{role}: {text}"
        );
    }
    let document = ryn_test_rules::tree::tool_root().join("docs/information/build-and-test.md");
    let document = std::fs::read_to_string(document).expect("the document");
    let (_, section) = document
        .split_once("\n## A new worktree\n")
        .expect("the section");
    let section = section.split("\n## ").next().expect("its text");
    assert!(
        section.contains("run `git ls-files -z | xargs -0 touch -c`"),
        "{section}"
    );
}

#[test]
fn each_task_asks_for_the_faults_outside_the_task_and_for_the_proof_of_a_group() {
    let finding = finding();
    for role in ["repair", "review"] {
        let text = task(role, &finding, Path::new("/state/open/x.json"), false).expect(role);
        for words in [
            "## Other faults",
            "under the heading \"Other faults\"",
            "- **Repair**: the fault can lose or change the data of a user",
            "\"data loss\" first",
            "- **Later**: each other fault",
            "No repair starts for it",
            "The orchestrator records each one as a finding",
            "other findings of the same cause (a group)",
        ] {
            assert!(text.contains(words), "{role}: {words}");
        }
    }
    let review = task("review", &finding, Path::new("/state/open/x.json"), false).expect("review");
    assert!(
        review.contains("at least 3 findings of the group"),
        "{review}"
    );
}

fn owner_finding() -> Finding {
    Finding {
        id: "owner-toast-covers-add-to-shelf-any".into(),
        detector: "owner".into(),
        command: "none: the owner wrote the fault in free text".into(),
        ..finding()
    }
}

#[test]
fn the_repair_task_of_a_finding_of_the_owner_states_the_test_and_the_cause() {
    let path = Path::new("/state/open/x.json");
    let text = task("repair", &owner_finding(), path, false).expect("task");
    for words in [
        "## A fault that a person found",
        "`docs/information/process.md`, \"Make a change\"",
        "Your landing commit needs a changed test file",
        "`tools/repair landed` refuses the landing without it",
        "Give the cause of the fault in the message of the commit",
    ] {
        assert!(text.contains(words), "{words}\n{text}");
    }
    assert!(!text.contains("{person_found}"), "{text}");
    let other = task("repair", &finding(), path, false).expect("task");
    assert!(!other.contains("A fault that a person found"), "{other}");
    assert!(!other.contains("{person_found}"), "{other}");
}

#[test]
fn the_review_task_of_a_finding_of_the_owner_checks_the_test_and_the_cause() {
    let path = Path::new("/state/open/x.json");
    let text = task("review", &owner_finding(), path, false).expect("task");
    for words in [
        "## A fault that a person found",
        "Check the rule in the diff: a changed test file",
        "If it is missing, the review fails",
        "gives the cause of the fault",
    ] {
        assert!(text.contains(words), "{words}\n{text}");
    }
    assert!(!text.contains("{person_found}"), "{text}");
    let other = task("review", &finding(), path, false).expect("task");
    assert!(!other.contains("A fault that a person found"), "{other}");
}
