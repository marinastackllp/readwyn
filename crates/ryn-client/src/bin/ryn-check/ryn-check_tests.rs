use std::cell::Cell;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use ryn_api::calls::*;
use ryn_api::{
    ApiError, ApiResult, DictionaryState, ErrorKind, Job, JobId, JobKind, JobState, Level,
    LibraryId, VoicePack, VoiceQuality,
};
use ryn_client::{Client, Host, Identity, NoAgent};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_fixtures::books::{BookSpec, epub};
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;
use serde_json::{Value, json};

use super::{run, wait_for_import, wait_for_voice};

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

fn mac(home: &Path, name: &str) -> (Arc<Server>, Client) {
    let paths = Paths::for_home(home);
    let config = ServerConfig {
        enabled: true,
        port: 0,
        ..ServerConfig::default()
    };
    config.save(&paths.app_support).unwrap();
    let clock = StepClock::at(1_800_000_000_000, 1);
    let secrets = Arc::new(MemorySecrets::default());
    let services = Services {
        clock: clock.clone(),
        secrets: secrets.clone(),
        http: Arc::new(ryn_http::FakeHttp::new()),
        metadata_sources: Vec::new(),
        sync_services: Vec::new(),
        dictionaries: ryn_dict::Dictionaries::default(),
        speaker: Arc::new(ryn_speech::Silent),
    };
    let core = Arc::new(Core::new(paths.clone(), services).unwrap());
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    let server = Server::with_lock(core.clone(), clock, lock, name.into()).unwrap();
    server.start().unwrap();
    let identity = Identity {
        mac_id: core.device_id().to_owned(),
        mac_name: name.into(),
    };
    let host = Host::InProcess(server.clone());
    let client = Client::new(core, host, identity, secrets, Arc::new(NoAgent));
    (server, client)
}

fn check(client: &Client, command: &str, args: &[&str]) -> ApiResult<Value> {
    let mut args = args.iter();
    run(client, command, &mut || (*args.next().unwrap()).to_owned())
}

fn queued(home: &Path) -> Vec<Value> {
    let offline = Paths::for_home(home).app_support.join("Offline");
    std::fs::read_dir(offline)
        .unwrap()
        .flatten()
        .filter_map(|entry| std::fs::read_to_string(entry.path().join("queue.jsonl")).ok())
        .flat_map(|text| {
            text.lines()
                .map(|line| serde_json::from_str(line).unwrap())
                .collect::<Vec<Value>>()
        })
        .collect()
}

#[test]
fn a_change_without_the_network_goes_to_the_library_with_the_books() {
    let dir = tempfile::tempdir().unwrap();
    let (server, a) = mac(&dir.path().join("a"), "Mac A");
    let file = dir.path().join("moby.epub");
    std::fs::write(&file, epub(&BookSpec::new("Moby-Dick", "Herman Melville"))).unwrap();
    let library = a.create_library("Imported").unwrap().id;
    let book = a.add_books(&library, &[file]).unwrap().added[0];
    let id = book.0.to_string();
    let libraries = a.libraries().unwrap();
    assert_eq!(libraries.len(), 2);
    assert_ne!(libraries[0].id, library);

    let home = dir.path().join("b");
    let (_server, b) = mac(&home, "Mac B");
    let address = server.tcp_address().unwrap().to_string();
    let code = a.new_pairing_code(Level::Reading).unwrap().code;
    check(&b, "connect", &[&address]).unwrap();
    check(&b, "pair", &[&code]).unwrap();
    assert_eq!(check(&b, "offline", &[&id, "on"]).unwrap(), json!([book.0]));
    server.release();

    check(&b, "set-status", &[&id, "read"]).unwrap();
    check(&b, "progress", &[&id, "50"]).unwrap();
    let queued = queued(&home);
    assert_eq!(queued.len(), 2, "{queued:?}");
    for change in queued {
        assert_eq!(change["library"], library.0.as_str(), "{change}");
    }
}

#[test]
fn a_change_without_the_network_fails_if_the_library_is_not_known() {
    let dir = tempfile::tempdir().unwrap();
    let (server, a) = mac(&dir.path().join("a"), "Mac A");
    let home = dir.path().join("b");
    let (_server, b) = mac(&home, "Mac B");
    let address = server.tcp_address().unwrap().to_string();
    let code = a.new_pairing_code(Level::Reading).unwrap().code;
    check(&b, "connect", &[&address]).unwrap();
    check(&b, "pair", &[&code]).unwrap();
    check(&b, "libraries", &[]).unwrap();
    server.release();

    let error = check(&b, "set-status", &["3", "read"]).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Network);
    assert_eq!(queued(&home), Vec::<Value>::new());
}
