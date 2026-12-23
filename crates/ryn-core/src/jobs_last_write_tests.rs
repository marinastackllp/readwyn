use std::sync::Weak;

use super::*;

#[test]
fn the_last_write_of_a_job_runs_while_the_job_still_shows_as_running() {
    let jobs = Jobs::default();
    let slot = jobs
        .add(JobKind::Import, &LibraryId("lib".into()), 1)
        .unwrap();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let (weak, record): (Weak<Slot>, _) = (Arc::downgrade(&slot), seen.clone());
    slot.at_end(move |_| {
        if let Some(slot) = weak.upgrade() {
            record.lock().push(slot.snapshot().state);
        }
        Ok(())
    });
    slot.finish(JobState::Done, None);
    assert_eq!(*seen.lock(), vec![JobState::Running]);
    assert_eq!(slot.snapshot().state, JobState::Done);
    slot.finish(JobState::Failed, None);
    assert_eq!(seen.lock().len(), 1);
}

#[test]
fn a_job_that_stops_for_the_hand_over_makes_no_last_write() {
    let jobs = Jobs::default();
    let slot = jobs
        .add(JobKind::Import, &LibraryId("lib".into()), 1)
        .unwrap();
    let ran = Arc::new(AtomicBool::new(false));
    let flag = ran.clone();
    slot.at_end(move |_| {
        flag.store(true, Ordering::SeqCst);
        Ok(())
    });
    slot.handed.store(true, Ordering::SeqCst);
    slot.finish(JobState::Stopped, None);
    assert!(!ran.load(Ordering::SeqCst));
    assert_eq!(slot.snapshot().state, JobState::Running);
}

#[test]
fn a_last_write_that_fails_fails_the_job_with_its_fault() {
    let jobs = Jobs::default();
    let slot = jobs
        .add(JobKind::Import, &LibraryId("lib".into()), 1)
        .unwrap();
    slot.at_end(|_| Err(ryn_api::fault::Fault::DiskFull.error()));
    slot.finish(JobState::Done, None);
    let job = slot.snapshot();
    assert_eq!(job.state, JobState::Failed);
    assert_eq!(job.message, Some(ryn_api::fault::Fault::DiskFull.message()));
}

#[test]
fn a_job_whose_thread_does_not_start_fails_with_a_message_of_the_ui() {
    let jobs = Jobs::default();
    let slot = jobs
        .add(JobKind::Import, &LibraryId("lib".into()), 1)
        .unwrap();
    let ran = Arc::new(AtomicBool::new(false));
    let flag = ran.clone();
    slot.at_end(move |_| {
        flag.store(true, Ordering::SeqCst);
        Ok(())
    });
    let error = not_started(&slot, &std::io::Error::other("no threads"));
    let message = text!("core-job-stopped-unexpectedly").to_owned();
    assert_eq!(error.message, message);
    let job = slot.snapshot();
    assert_eq!(job.state, JobState::Failed);
    assert_eq!(job.message, Some(message));
    assert!(ran.load(Ordering::SeqCst));
}

/// Unix only: the size of a stack on Windows is a reservation that the system can round.
#[cfg(unix)]
#[test]
fn a_spawn_whose_thread_does_not_start_fails_its_job() {
    let jobs = Jobs::default();
    let slot = jobs
        .add(JobKind::Import, &LibraryId("lib".into()), 1)
        .unwrap();
    let builder = std::thread::Builder::new().stack_size(usize::MAX);
    let error = spawn_with(builder, slot.clone(), |_| {}).unwrap_err();
    let message = text!("core-job-stopped-unexpectedly").to_owned();
    assert_eq!(error.message, message);
    assert_eq!(slot.snapshot().state, JobState::Failed);
}

#[test]
fn a_job_on_the_caller_that_panics_fails() {
    let jobs = Jobs::default();
    let slot = jobs
        .add(JobKind::Import, &LibraryId("lib".into()), 1)
        .unwrap();
    run_on_caller(&slot, |_| panic!("a defect of the import"));
    let job = slot.snapshot();
    assert_eq!(job.state, JobState::Failed);
    assert_eq!(
        job.message,
        Some(text!("core-job-stopped-unexpectedly").to_owned())
    );
}
