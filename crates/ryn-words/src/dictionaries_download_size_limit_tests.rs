// A server that sends a body without a Content-Length and far larger than
// `Offline::download_size` must not fill the disk. The download stops at a limit derived
// from `download_size` and fails; the large body is not installed.

use super::*;

use std::sync::atomic::AtomicU64;
use std::sync::mpsc;
use std::time::{Duration, SystemTime};

use ryn_http::{Download, HttpError, Response};

/// The size that the fake dictionary gives for its download.
const ABOUT: u64 = 1 << 20;
/// The body that the server sends: 64 times the size of the download.
const BODY: u64 = 64 << 20;

/// A body without an end, cut at `left` bytes so that a failing test does not fill the
/// disk.
struct Endless {
    left: u64,
}

impl Read for Endless {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = (buf.len() as u64).min(self.left) as usize;
        buf[..n].fill(b'x');
        self.left -= n as u64;
        Ok(n)
    }
}

/// A server that answers 200 with chunked transfer encoding: no length.
struct Flood;

impl HttpClient for Flood {
    fn send(&self, _request: &Request) -> Result<Response, HttpError> {
        Err(HttpError::Transport("only downloads".to_owned()))
    }

    fn download(&self, _request: &Request) -> Result<Download, HttpError> {
        Ok(Download {
            status: 200,
            length: None,
            content_range: None,
            body: Box::new(Endless { left: BODY }),
        })
    }
}

struct Small {
    partial: PathBuf,
    installed: Arc<AtomicU64>,
}

impl Offline for Small {
    fn urls(&self) -> Vec<String> {
        vec!["http://127.0.0.1:9/dictionary.jsonl.gz".to_owned()]
    }

    fn download_size(&self) -> u64 {
        ABOUT
    }

    fn disk_size(&self) -> u64 {
        ABOUT
    }

    fn partial_path(&self) -> PathBuf {
        self.partial.clone()
    }

    fn installed_at(&self) -> Option<SystemTime> {
        None
    }

    fn install(&self, data: &mut dyn Read) -> Result<(), String> {
        let n = io::copy(data, &mut io::sink()).map_err(|e| e.to_string())?;
        self.installed.store(n, Ordering::SeqCst);
        Ok(())
    }

    fn remove(&self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn sec_dictionary_download_stops_at_a_limit_of_its_size() {
    let folder = std::env::temp_dir().join(format!(
        "ryn-hardening-{}-sec_dictionary_download_stops_at_a_limit_of_its_size",
        std::process::id()
    ));
    fs::create_dir_all(&folder).unwrap();
    let partial = folder.join("dictionary.partial");
    // The server answers 200, so a file of an earlier run starts again.
    let installed = Arc::new(AtomicU64::new(0));
    let offline = Small {
        partial: partial.clone(),
        installed: installed.clone(),
    };
    let job = Job {
        stop: Arc::new(AtomicBool::new(false)),
        progress: Arc::new(Mutex::new(Progress {
            phase: Phase::Downloading {
                done: 0,
                total: None,
            },
            started: Instant::now(),
            from: 0,
        })),
    };

    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        let result = run(&Flood, &offline, &job);
        let _ = send.send(result.map(|end| matches!(end, End::Done)));
    });
    let result = receive
        .recv_timeout(Duration::from_secs(10))
        .expect("the download of a body without an end does not stop");

    let written = file_len(&partial);
    assert!(
        result.is_err(),
        "a body of {BODY} bytes for a download of about {ABOUT} bytes did not fail \
         (done: {result:?}); the partial file has {written} bytes and the install read {} bytes",
        installed.load(Ordering::SeqCst)
    );
    assert!(
        installed.load(Ordering::SeqCst) < BODY,
        "the whole body of {BODY} bytes was installed"
    );
    assert!(
        written < BODY,
        "the partial file kept the whole body of {BODY} bytes"
    );
}
