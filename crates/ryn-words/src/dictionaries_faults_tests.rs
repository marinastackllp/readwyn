use super::*;

use std::time::SystemTime;

use ryn_http::{HttpError, Response};

const DATA: &[u8] = b"the whole file of the dictionary";

struct Host;

impl HttpClient for Host {
    fn send(&self, _request: &Request) -> Result<Response, HttpError> {
        Ok(Response::ok(DATA))
    }
}

struct Plain {
    partial: PathBuf,
    fails: Option<String>,
}

impl Offline for Plain {
    fn urls(&self) -> Vec<String> {
        vec!["https://example.test/dictionary.bin".to_owned()]
    }

    fn download_size(&self) -> u64 {
        DATA.len() as u64
    }

    fn disk_size(&self) -> u64 {
        DATA.len() as u64
    }

    fn partial_path(&self) -> PathBuf {
        self.partial.clone()
    }

    fn installed_at(&self) -> Option<SystemTime> {
        None
    }

    fn install(&self, data: &mut dyn Read) -> Result<(), String> {
        io::copy(data, &mut io::sink()).map_err(|e| e.to_string())?;
        self.fails.clone().map_or(Ok(()), Err)
    }

    fn remove(&self) -> io::Result<()> {
        Ok(())
    }
}

fn job() -> Job {
    Job {
        stop: Arc::new(AtomicBool::new(false)),
        progress: Arc::new(Mutex::new(Progress {
            phase: Phase::Downloading {
                done: 0,
                total: None,
            },
            started: Instant::now(),
            from: 0,
        })),
    }
}

#[test]
fn a_download_into_an_app_folder_that_is_gone_makes_no_folder() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let app = dir.path().join("readwyn");
    let offline = Plain {
        partial: app.join("Dictionaries/WordNet/download.part"),
        fails: None,
    };
    let end = run(&Host, &offline, &job());
    assert_eq!(end.err(), Some(Fault::FolderGone.message()));
    assert!(!app.exists(), "the download made the app folder again");
}

#[test]
fn a_download_makes_the_folder_of_the_dictionaries_in_the_app_folder() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let folder = dir.path().join("Dictionaries/WordNet");
    let offline = Plain {
        partial: folder.join("download.part"),
        fails: None,
    };
    assert!(matches!(run(&Host, &offline, &job()), Ok(End::Done)));
    assert!(folder.is_dir());
    assert!(!offline.partial.exists(), "the file of the download stays");
}

#[test]
fn a_build_that_the_disk_stopped_keeps_the_message_of_the_fault() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let offline = Plain {
        partial: dir.path().join("Dictionaries/WordNet/download.part"),
        fails: Some(Fault::DiskFull.message()),
    };
    let end = run(&Host, &offline, &job());
    assert_eq!(end.err(), Some(Fault::DiskFull.message()));
}

#[test]
fn a_build_that_a_fault_stopped_keeps_the_download() {
    for fault in [
        Fault::DiskFull,
        Fault::DiskError,
        Fault::NoAccess,
        Fault::ReadOnly,
        Fault::FileInUse,
        Fault::LowMemory,
    ] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let partial = dir.path().join("Dictionaries/WordNet/download.part");
        let offline = Plain {
            partial: partial.clone(),
            fails: Some(fault.message()),
        };
        let end = run(&Host, &offline, &job());
        assert_eq!(end.err(), Some(fault.message()));
        assert_eq!(fs::read(&partial).ok().as_deref(), Some(DATA), "{fault:?}");
        assert!(url_file(&partial).exists(), "{fault:?}");
    }
}

#[test]
fn a_build_that_the_file_failed_deletes_the_download() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let partial = dir.path().join("Dictionaries/WordNet/download.part");
    let offline = Plain {
        partial: partial.clone(),
        fails: Some("The file has no English entries.".to_owned()),
    };
    let end = run(&Host, &offline, &job());
    assert_eq!(
        end.err().as_deref(),
        Some("The file has no English entries.")
    );
    assert!(!partial.exists());
    assert!(!url_file(&partial).exists());
}

struct StopsOnAnswer(Arc<AtomicBool>);

impl HttpClient for StopsOnAnswer {
    fn send(&self, _request: &Request) -> Result<Response, HttpError> {
        self.0.store(true, Ordering::SeqCst);
        Ok(Response::ok(DATA))
    }
}

#[test]
fn a_stop_during_the_request_keeps_the_bytes_and_writes_nothing() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let folder = dir.path().join("Dictionaries/WordNet");
    fs::create_dir_all(&folder).expect("the folder");
    let partial = folder.join("download.part");
    fs::write(&partial, &DATA[..4]).expect("the kept bytes");
    let offline = Plain {
        partial: partial.clone(),
        fails: None,
    };
    let job = job();
    let end = run(&StopsOnAnswer(job.stop.clone()), &offline, &job);
    assert!(matches!(end, Ok(End::Stopped)));
    assert_eq!(fs::read(&partial).expect("the kept bytes"), &DATA[..4]);
    assert!(!url_file(&partial).exists());
}
