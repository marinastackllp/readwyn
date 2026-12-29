use super::test_offline::{Plain, job};
use super::*;

use ryn_http::{Download, HttpError, Response};

const DATA: &[u8] = b"the whole file of the dictionary";
const KEPT: &[u8] = b"junk";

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

fn resume(status: u16, range: Option<&str>) -> (Vec<u8>, Vec<Option<String>>) {
    resume_from(KEPT, status, range)
}

fn resume_from(kept: &[u8], status: u16, range: Option<&str>) -> (Vec<u8>, Vec<Option<String>>) {
    let dir = tempfile::tempdir().expect("dir");
    let partial = dir.path().join("dictionary.partial");
    fs::write(&partial, kept).expect("kept");
    let offline = Plain::new(&partial);
    let host = Host {
        status,
        range: range.map(str::to_owned),
        calls: Mutex::new(Vec::new()),
    };
    let end = run(&host, &offline, &job());
    assert!(
        matches!(end, Ok(End::Done)),
        "{status} {range:?}: {:?}",
        end.err()
    );
    let installed = offline.installed.lock().take().expect("an installed file");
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

#[test]
fn a_416_for_the_whole_kept_file_builds_the_index_and_downloads_nothing_again() {
    let (installed, calls) = resume_from(DATA, 416, Some("bytes */32"));
    assert_eq!(installed, DATA);
    assert_eq!(calls, [Some("bytes=32-".to_owned())]);
}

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

#[test]
fn sec_the_second_address_starts_from_the_first_byte() {
    for gone in [false, true] {
        let dir = tempfile::tempdir().expect("dir");
        let partial = dir.path().join("dictionary.partial");
        fs::write(&partial, KEPT).expect("kept");
        let offline = Plain {
            urls: vec![
                "https://first.test/dictionary.bin".to_owned(),
                "https://second.test/dictionary.bin".to_owned(),
            ],
            ..Plain::new(&partial)
        };
        let host = SecondHost {
            gone,
            calls: Mutex::new(Vec::new()),
        };
        let end = run(&host, &offline, &job());
        assert!(matches!(end, Ok(End::Done)), "gone {gone}: {:?}", end.err());
        assert_eq!(
            offline.installed.lock().as_deref(),
            Some(DATA),
            "gone {gone}"
        );
        assert_eq!(
            *host.calls.lock(),
            [Some("bytes=4-".to_owned()), None],
            "gone {gone}"
        );
    }
}
