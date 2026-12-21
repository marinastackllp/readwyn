//! A job keeps at most `MAX_JOB_WARNINGS` warnings and gives the count of the rest when it
//! ends (`docs/security.md`): a crafted calibre library can give a warning for each of
//! 100,000 rows.

use super::*;

#[test]
fn a_job_keeps_a_bounded_list_of_warnings_and_the_count_of_the_rest() {
    let jobs = Jobs::default();
    let slot = jobs
        .add(JobKind::Import, &LibraryId("lib".into()), 1)
        .unwrap();
    slot.warn((0..MAX_JOB_WARNINGS).map(|n| format!("warning {n}")));
    slot.warn(["one more".to_owned(), "and another".to_owned()]);
    assert_eq!(slot.snapshot().warnings.len(), MAX_JOB_WARNINGS);
    slot.finish(JobState::Done, None);
    let warnings = slot.snapshot().warnings;
    assert_eq!(warnings.len(), MAX_JOB_WARNINGS + 1);
    assert_eq!(warnings[0], "warning 0");
    let last = warnings.last().unwrap();
    assert!(last.contains("2 more warnings"), "{last}");
}

#[test]
fn a_job_within_the_limit_keeps_each_warning() {
    let jobs = Jobs::default();
    let slot = jobs
        .add(JobKind::Import, &LibraryId("lib".into()), 1)
        .unwrap();
    slot.warn(["a".to_owned(), "b".to_owned()]);
    slot.finish(JobState::Done, None);
    assert_eq!(slot.snapshot().warnings, ["a", "b"]);
}
