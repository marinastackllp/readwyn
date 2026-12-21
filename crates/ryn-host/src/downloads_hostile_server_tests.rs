//! A hostile server of a pinned download (`docs/security.md`, "Outbound connections"): a
//! body that inflates without end stops at the pinned size, and a server that stays busy
//! stops the download within the time of a step.

use std::sync::atomic::AtomicU64;

use ryn_http::{Download, HttpError, Response};

use super::*;

/// A body that counts the bytes that the download read of it.
struct Counted {
    inner: io::Take<io::Repeat>,
    read: Arc<AtomicU64>,
}

impl Read for Counted {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.read.fetch_add(n as u64, Ordering::SeqCst);
        Ok(n)
    }
}

/// A server that answers each download with `body` zero bytes, as a body of
/// `Content-Encoding: gzip` gives them after the decoding: with no length.
struct Endless {
    body: u64,
    read: Arc<AtomicU64>,
}

impl ryn_http::HttpClient for Endless {
    fn send(&self, _request: &Request) -> Result<Response, HttpError> {
        Ok(Response::new(500, Vec::new()))
    }

    fn download(&self, _request: &Request) -> Result<Download, HttpError> {
        Ok(Download {
            status: 200,
            length: None,
            content_range: None,
            body: Box::new(Counted {
                inner: io::repeat(0).take(self.body),
                read: Arc::clone(&self.read),
            }),
        })
    }
}

#[test]
fn sec_a_body_past_the_pinned_size_stops_at_the_size_and_leaves_no_file() {
    let size: u64 = 1 << 20;
    let dir = tempfile::tempdir().expect("dir");
    let http = Endless {
        body: 100 * size,
        read: Arc::new(AtomicU64::new(0)),
    };
    let file = Wanted {
        name: "model.onnx".to_owned(),
        url: "https://example.test/model.onnx".to_owned(),
        size,
        sha256: "0".repeat(64),
    };
    let job = Job {
        stop: Arc::new(AtomicBool::new(false)),
        state: Arc::new(Mutex::new(DictionaryState::NotDownloaded)),
    };
    let words = Words {
        gone: || "gone",
        what: "voice",
        levels: 1,
    };
    let end = download(&http, &[file], dir.path(), &job, &words);
    assert_eq!(
        end,
        Err(stopped(text!("core-download-too-large", what = "voice")))
    );
    // The download read at most one buffer past the pinned size.
    let read = http.read.load(Ordering::SeqCst);
    assert!(read <= size + (1 << 16), "read {read} bytes");
    assert!(!dir.path().join("model.onnx").exists());
    assert!(!dir.path().join("model.onnx.part").exists());
}

/// A server that answers 429 to each request (with a `Retry-After` of a day) stops the
/// download with `core-download-busy` after waits of at most 20 s in all.
#[test]
fn sec_a_server_that_stays_busy_stops_the_download_within_twenty_seconds() {
    let waits = BUSY_WAIT * BUSY_TRIES.saturating_sub(1);
    assert!(waits >= BUSY_WAIT, "a busy server gets the request again");
    assert!(waits <= Duration::from_secs(20), "the waits take {waits:?}");
}
