use std::sync::atomic::AtomicUsize;

use ryn_http::{HttpError, Response};

use super::*;

struct Busy {
    busy: usize,
    body: Vec<u8>,
    calls: AtomicUsize,
}

impl ryn_http::HttpClient for Busy {
    fn send(&self, _request: &Request) -> Result<Response, HttpError> {
        let call = self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(if call < self.busy {
            Response::new(429, Vec::new())
        } else {
            Response::new(200, self.body.clone())
        })
    }
}

pub(super) fn wanted(body: &[u8]) -> Wanted {
    Wanted {
        name: "a.bin".to_owned(),
        url: "https://example.test/a".to_owned(),
        size: body.len() as u64,
        sha256: ryn_hash::sha256_hex(body),
    }
}

pub(super) fn job() -> Job {
    Job {
        stop: Arc::new(AtomicBool::new(false)),
        state: Arc::new(Mutex::new(DictionaryState::NotDownloaded)),
    }
}

const WORDS: Words = Words {
    gone: || "gone",
    what: "file",
    levels: 1,
};

#[test]
fn a_busy_server_gets_the_request_again_after_a_wait() {
    let dir = tempfile::tempdir().expect("dir");
    let http = Busy {
        busy: 2,
        body: b"the data".to_vec(),
        calls: AtomicUsize::new(0),
    };
    let end = download(&http, &[wanted(b"the data")], dir.path(), &job(), &WORDS);
    assert_eq!(end, Ok(End::Done));
    assert_eq!(http.calls.load(Ordering::SeqCst), 3);
    assert_eq!(fs::read(dir.path().join("a.bin")).expect("a"), b"the data");
}

#[test]
fn a_server_that_stays_busy_stops_the_download() {
    let dir = tempfile::tempdir().expect("dir");
    let http = Busy {
        busy: usize::MAX,
        body: Vec::new(),
        calls: AtomicUsize::new(0),
    };
    let end = download(&http, &[wanted(b"the data")], dir.path(), &job(), &WORDS);
    assert_eq!(
        end,
        Err("The download stopped: the server is busy. Try again in a minute.".to_owned())
    );
    assert_eq!(http.calls.load(Ordering::SeqCst), BUSY_TRIES as usize);
}

#[test]
fn sec_a_file_of_the_pinned_size_with_other_bytes_is_downloaded_again() {
    let dir = tempfile::tempdir().expect("dir");
    fs::write(dir.path().join("a.bin"), b"old data").expect("old");
    let http = Busy {
        busy: 0,
        body: b"the data".to_vec(),
        calls: AtomicUsize::new(0),
    };
    let end = download(&http, &[wanted(b"the data")], dir.path(), &job(), &WORDS);
    assert_eq!(end, Ok(End::Done));
    assert_eq!(fs::read(dir.path().join("a.bin")).expect("a"), b"the data");
    assert_eq!(http.calls.load(Ordering::SeqCst), 1);
}

#[test]
fn a_file_with_the_pinned_bytes_is_not_downloaded_again() {
    let dir = tempfile::tempdir().expect("dir");
    fs::write(dir.path().join("a.bin"), b"the data").expect("kept");
    let http = Busy {
        busy: 0,
        body: b"other!!!".to_vec(),
        calls: AtomicUsize::new(0),
    };
    let end = download(&http, &[wanted(b"the data")], dir.path(), &job(), &WORDS);
    assert_eq!(end, Ok(End::Done));
    assert_eq!(http.calls.load(Ordering::SeqCst), 0);
    assert_eq!(fs::read(dir.path().join("a.bin")).expect("a"), b"the data");
}

#[test]
fn a_download_that_waits_for_the_lock_stops_when_the_user_stops_it() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let lock = dir.path().join(LOCK);
    let held = hold(&lock, &AtomicBool::new(false))
        .expect("the lock file opens")
        .expect("the lock is free");
    assert!(held._file.is_some(), "the file system has locks");
    let second = hold(&lock, &AtomicBool::new(true)).expect("the lock file opens");
    assert!(second.is_none(), "the stopped download did not stop");
    drop(held);
    let third = hold(&lock, &AtomicBool::new(false)).expect("the lock file opens");
    assert!(third.is_some(), "the lock is free after the first download");
}
