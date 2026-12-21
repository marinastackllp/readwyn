// The kept bytes of a `.part` file go on only with an answer 206 whose `Content-Range`
// starts at their end. Any other answer to the range request starts the file again from
// the first byte, and its body never goes into the `.part` file (`docs/security.md`,
// "Outbound connections").

use ryn_http::{Download, HttpError, Response};

use super::*;

const DATA: &[u8] = b"the whole file of the voice";

/// A host that answers a range request with `status`, `range`, and `body`, and a request
/// without a range with [`DATA`]. It records the `Range` header of each request.
struct Host {
    status: u16,
    range: Option<String>,
    body: Vec<u8>,
    calls: Mutex<Vec<Option<String>>>,
}

impl ryn_http::HttpClient for Host {
    fn send(&self, _request: &Request) -> Result<Response, HttpError> {
        Ok(Response::new(404, "no route"))
    }

    fn download(&self, request: &Request) -> Result<Download, HttpError> {
        let range = request.header_value("Range").map(str::to_owned);
        self.calls.lock().push(range.clone());
        Ok(if range.is_some() {
            Download {
                status: self.status,
                length: Some(self.body.len() as u64),
                content_range: self.range.clone(),
                body: Box::new(io::Cursor::new(self.body.clone())),
            }
        } else {
            Download {
                status: 200,
                length: Some(DATA.len() as u64),
                content_range: None,
                body: Box::new(io::Cursor::new(DATA.to_vec())),
            }
        })
    }
}

const WORDS: Words = Words {
    gone: || "gone",
    what: "voice",
    levels: 1,
};

/// The end of a download, the file, and the `Range` header of each request.
type Resumed = (Result<End, String>, Option<Vec<u8>>, Vec<Option<String>>);

/// Downloads [`DATA`] into a folder whose `.part` file holds `kept`, from a host that
/// answers the range request with `status`, `range`, and `body`. Gives the end, the file,
/// and the requests.
fn resume(kept: &[u8], status: u16, range: Option<&str>, body: &[u8]) -> Resumed {
    let dir = tempfile::tempdir().expect("dir");
    let path = dir.path().join("voice.bin");
    fs::write(part_of(&path), kept).expect("kept");
    let wanted = Wanted {
        name: "voice.bin".to_owned(),
        url: "https://example.test/voice.bin".to_owned(),
        size: DATA.len() as u64,
        sha256: ryn_hash::sha256_hex(DATA),
    };
    let job = Job {
        stop: Arc::new(AtomicBool::new(false)),
        state: Arc::new(Mutex::new(DictionaryState::NotDownloaded)),
    };
    let host = Host {
        status,
        range: range.map(str::to_owned),
        body: body.to_vec(),
        calls: Mutex::new(Vec::new()),
    };
    let end = download(&host, &[wanted], dir.path(), &job, &WORDS);
    let file = fs::read(&path).ok();
    let calls = host.calls.lock().clone();
    (end, file, calls)
}

#[test]
fn sec_the_body_of_a_416_does_not_go_into_the_part_file() {
    for range in [
        None,
        Some("bytes */4"),
        Some("bytes */27"),
        Some("bytes */99"),
    ] {
        let (end, file, calls) = resume(b"the ", 416, range, b"<html>Range Not Satisfiable</html>");
        assert_eq!(end, Ok(End::Done), "{range:?}");
        assert_eq!(file.as_deref(), Some(DATA), "{range:?}");
        assert_eq!(calls, [Some("bytes=4-".to_owned()), None], "{range:?}");
    }
}

#[test]
fn sec_a_416_with_a_body_of_the_right_length_does_not_go_into_the_part_file() {
    // Before the fix, these bytes made a `.part` file of the pinned size with other bytes.
    let rest = vec![b'x'; DATA.len() - 4];
    let (end, file, calls) = resume(b"the ", 416, None, &rest);
    assert_eq!(end, Ok(End::Done));
    assert_eq!(file.as_deref(), Some(DATA));
    assert_eq!(calls, [Some("bytes=4-".to_owned()), None]);
}

#[test]
fn sec_a_206_that_does_not_start_at_the_kept_bytes_starts_again_from_the_first_byte() {
    for range in [
        None,
        Some("bytes 0-26/27"),
        Some("bytes 3-26/27"),
        Some("nonsense"),
    ] {
        let (end, file, calls) = resume(b"the ", 206, range, &DATA[3..]);
        assert_eq!(end, Ok(End::Done), "{range:?}");
        assert_eq!(file.as_deref(), Some(DATA), "{range:?}");
        assert_eq!(calls, [Some("bytes=4-".to_owned()), None], "{range:?}");
    }
}

#[test]
fn a_206_that_starts_at_the_kept_bytes_goes_on_from_them() {
    let (end, file, calls) = resume(b"the ", 206, Some("bytes 4-26/27"), &DATA[4..]);
    assert_eq!(end, Ok(End::Done));
    assert_eq!(file.as_deref(), Some(DATA));
    assert_eq!(calls, [Some("bytes=4-".to_owned())]);
}
