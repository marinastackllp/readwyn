use std::cell::Cell;
use std::time::Duration;

use ryn_api::{
    ApiError, ApiResult, DictionaryState, ErrorKind, Job, JobId, JobKind, JobState, LibraryId,
    VoicePack, VoiceQuality,
};

use super::{wait_for_import, wait_for_voice};

fn natural(state: DictionaryState) -> VoicePack {
    VoicePack {
        id: "natural".into(),
        quality: VoiceQuality::Natural,
        languages: vec!["en".into()],
        size: 100,
        state,
        kept: 0,
    }
}

fn voice_after(states: &[DictionaryState]) -> (ApiResult<DictionaryState>, usize) {
    let polls = Cell::new(0);
    let result = wait_for_voice("natural", Duration::ZERO, || {
        let state = states[polls.get().min(states.len() - 1)].clone();
        polls.set(polls.get() + 1);
        Ok(vec![natural(state)])
    });
    (result, polls.get())
}

fn downloading() -> DictionaryState {
    DictionaryState::Downloading {
        done: 1,
        total: Some(100),
        seconds_left: None,
    }
}

#[test]
fn a_failed_download_of_a_voice_is_an_error_at_once() {
    let failed = DictionaryState::Failed {
        message: "no network".into(),
    };
    let (result, polls) = voice_after(&[downloading(), failed]);
    assert_eq!(result, Err(ApiError::other("no network")));
    assert_eq!(polls, 2);
}

#[test]
fn a_stopped_download_of_a_voice_is_an_error_at_once() {
    let (result, polls) = voice_after(&[downloading(), DictionaryState::NotDownloaded]);
    assert!(result.is_err(), "{result:?}");
    assert_eq!(polls, 2);
}

#[test]
fn a_download_of_a_voice_that_still_runs_at_the_limit_is_an_error() {
    let (result, _) = voice_after(&[downloading()]);
    assert!(result.is_err(), "{result:?}");
}

#[test]
fn a_downloaded_voice_is_ready() {
    let (result, polls) = voice_after(&[downloading(), DictionaryState::Ready]);
    assert_eq!(result, Ok(DictionaryState::Ready));
    assert_eq!(polls, 2);
}

fn import() -> Job {
    Job::running(
        JobId(7),
        JobKind::Import,
        &LibraryId("my-library".into()),
        3,
    )
}

fn import_after(state: JobState, message: Option<&str>) -> ApiResult<Job> {
    let mut end = import();
    end.end(state, message.map(str::to_owned));
    let polls = Cell::new(0);
    wait_for_import(&import(), Duration::ZERO, || {
        polls.set(polls.get() + 1);
        Ok(vec![if polls.get() > 1 {
            end.clone()
        } else {
            import()
        }])
    })
}

#[test]
fn a_failed_import_is_an_error_with_its_message() {
    assert_eq!(
        import_after(JobState::Failed, Some("disk full")),
        Err(ApiError::other("disk full"))
    );
}

#[test]
fn a_stopped_import_is_an_error() {
    let result = import_after(JobState::Stopped, None);
    assert!(result.is_err(), "{result:?}");
}

#[test]
fn an_import_that_still_runs_at_the_limit_is_an_error() {
    let result = wait_for_import(&import(), Duration::ZERO, || Ok(vec![import()]));
    assert!(result.is_err(), "{result:?}");
}

#[test]
fn an_import_that_left_the_list_of_jobs_is_an_error() {
    let error = wait_for_import(&import(), Duration::ZERO, || Ok(Vec::new())).unwrap_err();
    assert_eq!(error.kind, ErrorKind::NotFound);
}

#[test]
fn a_finished_import_is_ok() {
    assert_eq!(
        import_after(JobState::Done, None).unwrap().state,
        JobState::Done
    );
}
