// The kept bytes of a dictionary go on only with an answer 206 whose `Content-Range` starts
// at their end. Any other answer to the range request starts the download again from the
// first byte (`docs/security.md`).

use super::*;

use std::time::SystemTime;

use ryn_http::{Download, HttpError, Response};

const DATA: &[u8] = b"the whole file of the dictionary";
const KEPT: &[u8] = b"junk";

/// A host that answers a range request with `status` and `range`, and a request without a
/// range with the whole file. It records the `Range` header of each request.
struct Host {
    status: u16,
    range: Option<String>,
    calls: Mutex<Vec<Option<String>>>,
}

impl HttpClient for Host {
    fn send(&self, _request: &Request) -> Result<Response, HttpError> {
        Ok(Response::new(404, "no route"))
    }

    fn download(&self, request: &Request) -> Result<Download, HttpError> {
        // A redirect of the file stays on the host of its address.
        assert_eq!(request.redirects, ryn_http::Redirects::Within(Vec::new()));
        let range = request.header_value("Range").map(str::to_owned);
        self.calls.lock().push(range.clone());
        Ok(if range.is_some() {
            let body = if self.status == 206 {
                DATA.to_vec()
            } else {
                Vec::new()
            };
            Download {
                status: self.status,
                length: Some(body.len() as u64),
                content_range: self.range.clone(),
                body: Box::new(io::Cursor::new(body)),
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

/// A dictionary that keeps the bytes that its install reads.
struct Kept {
    urls: Vec<String>,
    partial: PathBuf,
    installed: Arc<Mutex<Vec<u8>>>,
}

impl Offline for Kept {
    fn urls(&self) -> Vec<String> {
        self.urls.clone()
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
        let mut all = Vec::new();
        data.read_to_end(&mut all).map_err(|e| e.to_string())?;
        *self.installed.lock() = all;
        Ok(())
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

/// Runs a download with the kept bytes [`KEPT`] against a host that answers the range
/// request with `status` and `range`. Gives the installed bytes and the requests.
fn resume(status: u16, range: Option<&str>) -> (Vec<u8>, Vec<Option<String>>) {
    resume_from(KEPT, status, range)
}

/// [`resume`] with the kept bytes `kept`.
fn resume_from(kept: &[u8], status: u16, range: Option<&str>) -> (Vec<u8>, Vec<Option<String>>) {
    let dir = tempfile::tempdir().expect("dir");
    let partial = dir.path().join("dictionary.partial");
    fs::write(&partial, kept).expect("kept");
    let installed = Arc::new(Mutex::new(Vec::new()));
    let offline = Kept {
        urls: vec!["https://example.test/dictionary.bin".to_owned()],
        partial,
        installed: installed.clone(),
    };
    let job = job();
    let host = Host {
        status,
        range: range.map(str::to_owned),
        calls: Mutex::new(Vec::new()),
    };
    let end = run(&host, &offline, &job);
    assert!(
        matches!(end, Ok(End::Done)),
        "{status} {range:?}: {:?}",
        end.err()
    );
    let installed = installed.lock().clone();
    (installed, host.calls.lock().clone())
}

#[test]
fn sec_a_206_that_does_not_start_at_the_kept_bytes_starts_again_from_the_first_byte() {
    for range in [
        None,
        Some("bytes 0-31/32"),
        Some("bytes 3-31/32"),
        Some("nonsense"),
    ] {
        let (installed, calls) = resume(206, range);
        assert_eq!(installed, DATA, "{range:?}");
        assert_eq!(calls, [Some("bytes=4-".to_owned()), None], "{range:?}");
    }
}

#[test]
fn sec_a_416_starts_the_download_again_from_the_first_byte() {
    for range in [
        None,
        Some("bytes */32"),
        Some("bytes */3"),
        Some("bytes */*"),
    ] {
        let (installed, calls) = resume(416, range);
        assert_eq!(installed, DATA, "{range:?}");
        assert_eq!(calls, [Some("bytes=4-".to_owned()), None], "{range:?}");
    }
}

/// A full disk stopped the build, and the file of the download stayed whole. The next
/// download asks for the bytes after it: the server has none, and its 416 gives the length
/// of the kept bytes as the length of the whole file.
#[test]
fn a_416_for_the_whole_kept_file_builds_the_index_and_downloads_nothing_again() {
    let (installed, calls) = resume_from(DATA, 416, Some("bytes */32"));
    assert_eq!(installed, DATA);
    assert_eq!(calls, [Some("bytes=32-".to_owned())]);
}

/// The app cannot reach the first host, or the first host has the file no more (`gone`). The
/// second host has the file, and would go on from any byte.
struct SecondHost {
    gone: bool,
    calls: Mutex<Vec<Option<String>>>,
}

impl HttpClient for SecondHost {
    fn send(&self, _request: &Request) -> Result<Response, HttpError> {
        Ok(Response::new(404, "no route"))
    }

    fn download(&self, request: &Request) -> Result<Download, HttpError> {
        let range = request.header_value("Range").map(str::to_owned);
        self.calls.lock().push(range.clone());
        let answer = |status, content_range, body: &[u8]| Download {
            status,
            length: Some(body.len() as u64),
            content_range,
            body: Box::new(io::Cursor::new(body.to_vec())),
        };
        if request.url.starts_with("https://first.test/") {
            return match self.gone {
                true => Ok(answer(404, None, b"")),
                false => Err(HttpError::Transport("no route to the host".into())),
            };
        }
        Ok(match range {
            Some(_) => answer(206, Some("bytes 4-31/32".into()), &DATA[4..]),
            None => answer(200, None, DATA),
        })
    }
}

/// The kept bytes came from the first address. The second address starts from the first
/// byte: the bytes of two addresses never mix.
#[test]
fn sec_the_second_address_starts_from_the_first_byte() {
    for gone in [false, true] {
        let dir = tempfile::tempdir().expect("dir");
        let partial = dir.path().join("dictionary.partial");
        fs::write(&partial, KEPT).expect("kept");
        let installed = Arc::new(Mutex::new(Vec::new()));
        let offline = Kept {
            urls: vec![
                "https://first.test/dictionary.bin".to_owned(),
                "https://second.test/dictionary.bin".to_owned(),
            ],
            partial,
            installed: installed.clone(),
        };
        let host = SecondHost {
            gone,
            calls: Mutex::new(Vec::new()),
        };
        let end = run(&host, &offline, &job());
        assert!(matches!(end, Ok(End::Done)), "gone {gone}: {:?}", end.err());
        assert_eq!(*installed.lock(), DATA, "gone {gone}");
        assert_eq!(
            *host.calls.lock(),
            [Some("bytes=4-".to_owned()), None],
            "gone {gone}"
        );
    }
}
