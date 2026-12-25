use std::path::Path;

use ryn_api::{JobId, JobKind, LibraryId};
use ryn_store::StepClock;

use super::*;

const HOUR: i64 = 60 * 60 * 1000;
const START: i64 = 1_800_000_000_000;

fn at(file: &Path, hours: i64) -> EndedJobs {
    EndedJobs::new(file.to_owned(), StepClock::at(START + hours * HOUR, 0))
}

fn ended(id: u64) -> Job {
    let mut job = Job::running(JobId(id), JobKind::Compact, &LibraryId("lib".into()), 1);
    job.end(JobState::Done, None);
    job
}

fn ids(jobs: &EndedJobs) -> Vec<u64> {
    let kept = jobs.take_over::<String>();
    kept.iter().map(|ended| ended.job.id.0).collect()
}

#[test]
fn a_job_waits_until_the_process_holds_the_libraries() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("ended-jobs.json");
    let jobs = at(&file, 0);
    jobs.add(&ended(1), Some("found".to_owned()));
    assert!(!file.exists());

    let kept = jobs.take_over::<String>();
    assert_eq!(kept[0].work.as_deref(), Some("found"));
    jobs.add(&ended(2), None::<String>);
    jobs.hand_over();
    jobs.add(&ended(3), None::<String>);
    assert_eq!(ids(&at(&file, 11)), [1, 2]);
    assert_eq!(ids(&at(&file, 12)), [0; 0]);
}

#[test]
fn an_end_in_the_future_goes_too() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("ended-jobs.json");
    let jobs = at(&file, 48);
    jobs.add(&ended(1), None::<String>);
    jobs.hand_over();
    assert_eq!(ids(&at(&file, 0)), [0; 0]);
}

#[test]
fn an_entry_of_a_newer_version_stays_in_the_file() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("ended-jobs.json");
    let newer = format!(r#"[{{"at":{START},"job":{{"id":7,"kind":"new"}},"work":null}}]"#);
    std::fs::write(&file, newer).unwrap();
    let jobs = at(&file, 1);
    assert_eq!(ids(&jobs), [0; 0]);
    jobs.add(&ended(8), None::<String>);
    assert_eq!(ids(&jobs), [8]);
    assert!(std::fs::read_to_string(&file).unwrap().contains(r#""new""#));
}

#[test]
fn a_damaged_file_starts_again() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("ended-jobs.json");
    std::fs::write(&file, "[{").unwrap();
    let jobs = at(&file, 0);
    assert_eq!(ids(&jobs), [0; 0]);
    jobs.add(&ended(1), None::<String>);
    assert_eq!(ids(&at(&file, 1)), [1]);
}
