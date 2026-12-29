use super::test_offline::{Plain, job};
use super::*;

use std::sync::atomic::AtomicU64;

use ryn_http::{Download, HttpError, Response};

const SIZE: u64 = 1000;

struct Body {
    left: u64,
    sent: Arc<AtomicU64>,
}

impl Read for Body {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = (buf.len() as u64).min(self.left) as usize;
        buf[..n].fill(b'x');
        self.left -= n as u64;
        self.sent.fetch_add(n as u64, Ordering::SeqCst);
        Ok(n)
    }
}

struct Host {
    announced: Option<u64>,
    body: u64,
    sent: Arc<AtomicU64>,
}

impl HttpClient for Host {
    fn send(&self, _request: &Request) -> Result<Response, HttpError> {
        Ok(Response::new(404, "no route"))
    }

    fn download(&self, _request: &Request) -> Result<Download, HttpError> {
        Ok(Download {
            status: 200,
            length: self.announced,
            content_range: None,
            body: Box::new(Body {
                left: self.body,
                sent: self.sent.clone(),
            }),
        })
    }
}

#[test]
fn sec_a_download_far_over_the_size_of_the_dictionary_stops_and_leaves_no_file() {
    let far_over = 8 << 20;
    for (announced, body, most) in [(None, far_over, 2 << 20), (Some(far_over), far_over, 0)] {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let partial = dir.path().join("Dictionaries/WordNet/download.part");
        let offline = Plain {
            size: SIZE,
            ..Plain::new(&partial)
        };
        let host = Host {
            announced,
            body,
            sent: Arc::default(),
        };
        let end = run(&host, &offline, &job());
        assert_eq!(
            end.err().as_deref(),
            Some("The download stopped: the server sent more than the size of the dictionary."),
            "{announced:?}"
        );
        let sent = host.sent.load(Ordering::SeqCst);
        assert!(sent <= most, "{announced:?}: the host sent {sent} bytes");
        assert!(!partial.exists(), "{announced:?}");
        assert!(!url_file(&partial).exists(), "{announced:?}");
        assert_eq!(*offline.installed.lock(), None, "{announced:?}");
    }
}

#[test]
fn a_dictionary_that_grew_since_its_size_was_written_down_still_installs() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let offline = Plain {
        size: SIZE,
        ..Plain::new(&dir.path().join("Dictionaries/WordNet/download.part"))
    };
    let grown = 2 * SIZE;
    for announced in [None, Some(grown)] {
        let host = Host {
            announced,
            body: grown,
            sent: Arc::default(),
        };
        let end = run(&host, &offline, &job());
        assert!(matches!(end, Ok(End::Done)), "{:?}", end.err());
        let installed = offline.installed.lock().take().map(|file| file.len());
        assert_eq!(installed, Some(grown as usize), "{announced:?}");
    }
}
