use ryn_api::fault::Fault;
use ryn_http::{HttpError, Response};

use super::*;

struct Sends(Vec<u8>);

impl ryn_http::HttpClient for Sends {
    fn send(&self, _request: &Request) -> Result<Response, HttpError> {
        Ok(Response::new(200, self.0.clone()))
    }
}

fn job() -> Job {
    Job {
        stop: Arc::new(AtomicBool::new(false)),
        state: Arc::new(Mutex::new(DictionaryState::NotDownloaded)),
    }
}

const WORDS: Words = Words {
    gone: || "gone",
    what: "file",
    levels: 2,
};

#[test]
fn a_full_disk_gives_the_message_of_the_fault() {
    let error = io::Error::from(io::ErrorKind::StorageFull);
    let message = disk(Path::new("/tmp/a.bin.part"), &error, || {
        text!("core-download-not-written").to_owned()
    });
    assert_eq!(message, Fault::DiskFull.message());
}

#[test]
fn an_error_that_is_no_fault_gives_the_words_of_the_download_without_the_error() {
    let error = io::Error::other("a strange error");
    let message = disk(Path::new("/tmp/a.bin.part"), &error, || {
        text!("core-download-not-written").to_owned()
    });
    assert!(!message.contains("a strange error"), "{message}");
    assert!(
        message.contains(text!("core-download-not-written")),
        "{message}"
    );
}

#[test]
fn a_download_into_an_app_folder_that_is_gone_makes_no_folder() {
    let dir = tempfile::tempdir().expect("dir");
    let app = dir.path().join("readwyn");
    let folder = app.join("Voices").join("pack");
    let body = b"the data".to_vec();
    let file = Wanted {
        name: "a.bin".to_owned(),
        url: "https://example.test/a".to_owned(),
        size: body.len() as u64,
        sha256: ryn_hash::sha256_hex(&body),
    };
    let end = download(&Sends(body), &[file], &folder, &job(), &WORDS);
    assert_eq!(end, Err(Fault::FolderGone.message()));
    assert!(!app.exists());
}

#[test]
fn a_file_that_another_program_holds_for_a_moment_is_replaced() {
    let dir = tempfile::tempdir().expect("dir");
    let folder = dir.path().join("Voices");
    let body = b"the data".to_vec();
    let file = Wanted {
        name: "a.bin".to_owned(),
        url: "https://example.test/a".to_owned(),
        size: body.len() as u64,
        sha256: ryn_hash::sha256_hex(&body),
    };
    let hold = ryn_api::fs_retry::test_holds::hold(&folder.join("a.bin"), 2);
    let end = download(&Sends(body.clone()), &[file], &folder, &job(), &WORDS);
    assert_eq!(end, Ok(End::Done));
    assert!(hold.has_ended());
    assert_eq!(fs::read(folder.join("a.bin")).expect("a"), body);
}

#[test]
fn a_download_makes_its_own_folders_under_the_app_folder() {
    let dir = tempfile::tempdir().expect("dir");
    let folder = dir.path().join("Voices").join("pack");
    let body = b"the data".to_vec();
    let file = Wanted {
        name: "inner/a.bin".to_owned(),
        url: "https://example.test/a".to_owned(),
        size: body.len() as u64,
        sha256: ryn_hash::sha256_hex(&body),
    };
    let end = download(&Sends(body.clone()), &[file], &folder, &job(), &WORDS);
    assert_eq!(end, Ok(End::Done));
    assert_eq!(fs::read(folder.join("inner/a.bin")).expect("a"), body);
}

#[test]
fn a_web_page_instead_of_the_file_gives_the_message_of_the_portal() {
    let dir = tempfile::tempdir().expect("dir");
    let folder = dir.path().join("pack");
    let body = b"the data of the file, which is long".to_vec();
    let file = Wanted {
        name: "a.bin".to_owned(),
        url: "https://example.test/a".to_owned(),
        size: body.len() as u64,
        sha256: ryn_hash::sha256_hex(&body),
    };
    let page = b"<!DOCTYPE html><html><body>Sign in</body></html>".to_vec();
    let end = download(&Sends(page), &[file], &folder, &job(), &WORDS);
    assert_eq!(end, Err(Fault::NetworkPortal.message()));
    assert!(!folder.join("a.bin.part").exists());
    assert!(!folder.join("a.bin").exists());
}

struct GoesAway {
    body: io::Cursor<Vec<u8>>,
    folder: PathBuf,
}

impl Read for GoesAway {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let n = self.body.read(buffer)?;
        if n == 0 && self.folder.exists() {
            fs::remove_dir_all(&self.folder)?;
        }
        Ok(n)
    }
}

struct SendsThenRemoves {
    body: Vec<u8>,
    folder: PathBuf,
}

impl ryn_http::HttpClient for SendsThenRemoves {
    fn send(&self, _request: &Request) -> Result<Response, HttpError> {
        Ok(Response::new(404, Vec::new()))
    }

    fn download(&self, _request: &Request) -> Result<ryn_http::Download, HttpError> {
        Ok(ryn_http::Download {
            status: 200,
            length: Some(self.body.len() as u64),
            content_range: None,
            body: Box::new(GoesAway {
                body: io::Cursor::new(self.body.clone()),
                folder: self.folder.clone(),
            }),
        })
    }
}

#[test]
fn a_folder_that_goes_away_in_the_middle_gives_the_message_of_the_fault() {
    let dir = tempfile::tempdir().expect("dir");
    let app = dir.path().join("readwyn");
    let folder = app.join("pack");
    fs::create_dir_all(&app).expect("app");
    let body = b"the data of the file".to_vec();
    let file = Wanted {
        name: "a.bin".to_owned(),
        url: "https://example.test/a".to_owned(),
        size: body.len() as u64,
        sha256: ryn_hash::sha256_hex(&body),
    };
    let http = SendsThenRemoves { body, folder: app };
    let end = download(&http, &[file], &folder, &job(), &WORDS);
    assert_eq!(end, Err(Fault::FolderGone.message()));
}

#[test]
fn a_second_download_into_the_same_folder_waits_for_the_first() {
    let dir = tempfile::tempdir().expect("dir");
    let lock = beside(&dir.path().join("pack"));
    let first = hold(&lock, &AtomicBool::new(false)).expect("first");
    assert!(first.is_some());
    let stop = Arc::new(AtomicBool::new(false));
    let stopper = {
        let stop = stop.clone();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(300));
            stop.store(true, Ordering::SeqCst);
        })
    };
    let second = hold(&lock, &stop).expect("second");
    stopper.join().expect("join");
    assert!(second.is_none(), "the second download did not wait");
    drop(first);
    assert!(
        hold(&lock, &AtomicBool::new(false))
            .expect("third")
            .is_some()
    );
}

#[test]
fn the_lock_of_a_download_is_beside_its_folder() {
    let dir = tempfile::tempdir().expect("dir");
    let folder = dir.path().join("pack");
    let body = b"the data".to_vec();
    let file = Wanted {
        name: "a.bin".to_owned(),
        url: "https://example.test/a".to_owned(),
        size: body.len() as u64,
        sha256: ryn_hash::sha256_hex(&body),
    };
    let end = download(&Sends(body), &[file], &folder, &job(), &WORDS);
    assert_eq!(end, Ok(End::Done));
    let names: Vec<String> = fs::read_dir(&folder)
        .expect("folder")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["a.bin"]);
    assert!(dir.path().join("pack.download.lock").is_file());
}

#[test]
fn a_removal_without_a_lock_file_makes_none() {
    let dir = tempfile::tempdir().expect("dir");
    let lock = beside(&dir.path().join("pack"));
    assert!(hold_for_removal(&lock).expect("hold").is_none());
    assert!(!lock.exists());
}

#[test]
fn a_removal_waits_for_a_download_at_most_its_limit() {
    let dir = tempfile::tempdir().expect("dir");
    let lock = beside(&dir.path().join("pack"));
    let download = hold(&lock, &AtomicBool::new(false)).expect("download");
    assert!(download.is_some());
    let started = std::time::Instant::now();
    let removal =
        hold_for_removal_within(&lock, std::time::Duration::from_millis(300)).expect("removal");
    assert!(removal.is_none(), "the removal took a held lock");
    assert!(started.elapsed() >= std::time::Duration::from_millis(300));
    drop(download);
    assert!(hold_for_removal(&lock).expect("free").is_some());
}

#[test]
fn a_stopped_download_makes_no_folder() {
    let dir = tempfile::tempdir().expect("dir");
    let folder = dir.path().join("pack");
    let job = job();
    job.stop.store(true, Ordering::SeqCst);
    let end = download(&Sends(b"the data".to_vec()), &[], &folder, &job, &WORDS);
    assert_eq!(end, Ok(End::Stopped));
    assert!(!folder.exists());
}

#[test]
fn the_work_after_a_download_holds_the_lock() {
    let dir = tempfile::tempdir().expect("dir");
    let folder = dir.path().join("pack");
    let lock = beside(&folder);
    let mut held = None;
    let end = download_then(
        &Sends(Vec::new()),
        &[],
        &folder,
        &lock,
        &job(),
        &WORDS,
        || {
            held = Some(
                hold_for_removal_within(&lock, std::time::Duration::from_millis(200))
                    .expect("removal")
                    .is_some(),
            );
            Ok(())
        },
    );
    assert_eq!(end, Ok(End::Done));
    assert_eq!(
        held,
        Some(false),
        "the removal took the lock while the work ran"
    );
}

struct StopsOnAnswer {
    body: Vec<u8>,
    stop: Arc<AtomicBool>,
}

impl ryn_http::HttpClient for StopsOnAnswer {
    fn send(&self, _request: &Request) -> Result<Response, HttpError> {
        Ok(Response::new(404, Vec::new()))
    }

    fn download(&self, _request: &Request) -> Result<ryn_http::Download, HttpError> {
        self.stop.store(true, Ordering::SeqCst);
        Ok(ryn_http::Download {
            status: 200,
            length: Some(self.body.len() as u64),
            content_range: None,
            body: Box::new(io::Cursor::new(self.body.clone())),
        })
    }
}

#[test]
fn a_stop_during_the_request_keeps_the_bytes() {
    let dir = tempfile::tempdir().expect("dir");
    let folder = dir.path().join("pack");
    fs::create_dir_all(&folder).expect("folder");
    let body = b"the data of the file".to_vec();
    fs::write(folder.join("a.bin.part"), &body[..4]).expect("part");
    let file = Wanted {
        name: "a.bin".to_owned(),
        url: "https://example.test/a".to_owned(),
        size: body.len() as u64,
        sha256: ryn_hash::sha256_hex(&body),
    };
    let job = job();
    let http = StopsOnAnswer {
        body: body.clone(),
        stop: job.stop.clone(),
    };
    let end = download(&http, &[file], &folder, &job, &WORDS);
    assert_eq!(end, Ok(End::Stopped));
    assert_eq!(
        fs::read(folder.join("a.bin.part")).expect("part"),
        &body[..4]
    );
}

#[test]
fn a_download_makes_its_folder_after_it_takes_the_lock() {
    let dir = tempfile::tempdir().expect("dir");
    let folder = dir.path().join("Voices").join("pack");
    fs::create_dir_all(&folder).expect("folder");
    let lock = beside(&folder);
    let removal = hold(&lock, &AtomicBool::new(false)).expect("removal");
    let renamed = dir.path().join("Voices").join(".pack.removed");
    let body = b"the data".to_vec();
    let file = Wanted {
        name: "a.bin".to_owned(),
        url: "https://example.test/a".to_owned(),
        size: body.len() as u64,
        sha256: ryn_hash::sha256_hex(&body),
    };
    let thread = {
        let folder = folder.clone();
        std::thread::spawn(move || download(&Sends(body), &[file], &folder, &job(), &WORDS))
    };
    std::thread::sleep(std::time::Duration::from_millis(300));
    fs::rename(&folder, &renamed).expect("the removal renames");
    drop(removal);
    assert_eq!(thread.join().expect("join"), Ok(End::Done));
    assert!(folder.join("a.bin").is_file());
}

struct Lost;

impl ryn_http::HttpClient for Lost {
    fn send(&self, _request: &Request) -> Result<Response, HttpError> {
        Err(HttpError::Transport("no route".to_owned()))
    }
}

/// The queue of the book downloads decides by the cause if it goes on with the next book.
#[test]
fn each_failure_of_a_download_has_its_cause() {
    let cause = |http: &dyn ryn_http::HttpClient| {
        let dir = tempfile::tempdir().expect("dir");
        let file = Wanted {
            name: "a.bin".to_owned(),
            url: "https://example.test/a".to_owned(),
            size: 8,
            sha256: ryn_hash::sha256_hex(b"the data"),
        };
        let end = transfer_or_cause(http, &[file], dir.path(), &job(), &WORDS);
        end.expect_err("a failure").cause
    };
    assert_eq!(cause(&Lost), Cause::Network);
    assert_eq!(cause(&Status(500)), Cause::Network);
    assert_eq!(cause(&Status(404)), Cause::Gone);
    assert_eq!(cause(&Status(410)), Cause::Gone);
    assert_eq!(cause(&Sends(b"the date".to_vec())), Cause::OtherFile);
    assert_eq!(cause(&Sends(b"the".to_vec())), Cause::OtherFile);
    assert_eq!(
        cause(&Sends(b"the data and more".to_vec())),
        Cause::OtherFile
    );
    assert_eq!(cause(&Sends(b"<!DOCTYPE html>".to_vec())), Cause::Network);
}

struct Status(u16);

impl ryn_http::HttpClient for Status {
    fn send(&self, _request: &Request) -> Result<Response, HttpError> {
        Ok(Response::new(self.0, Vec::new()))
    }
}

#[test]
fn a_file_that_the_disk_does_not_take_has_the_disk_as_its_cause() {
    let dir = tempfile::tempdir().expect("dir");
    let folder = dir.path().join("readwyn").join("Voices").join("pack");
    let file = Wanted {
        name: "a.bin".to_owned(),
        url: "https://example.test/a".to_owned(),
        size: 8,
        sha256: ryn_hash::sha256_hex(b"the data"),
    };
    let sends = Sends(b"the data".to_vec());
    let end = transfer_or_cause(&sends, &[file], &folder, &job(), &WORDS);
    let cause = end.expect_err("a failure").cause;
    assert_eq!(cause, Cause::Disk(Some(Fault::FolderGone)));
}
