// A host that answers 200 with a chunked body (no Content-Length) that does not end must
// not fill the partial file in the data folder. The download stops writing long before
// the body passes the announced size of the dictionary by a large factor.

use super::*;

use std::sync::atomic::AtomicU64;
use std::time::SystemTime;

use ryn_http::{Download, HttpError, Response};

const ANNOUNCED: u64 = 1000;
/// The bytes that the hostile host sends: far more than the announced size.
const SENT: u64 = 128 * 1024 * 1024;
/// The most bytes that a safe download keeps for an announced size of 1000 bytes.
const BOUND: u64 = 16 * 1024 * 1024;

/// A body that sends `left` bytes and then ends. It stands for a body without end, with a
/// cap so that a failing test does not fill the disk.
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

/// A host that answers every download with 200, no length, and the endless body.
struct HostileHost;

impl HttpClient for HostileHost {
    fn send(&self, _request: &Request) -> Result<Response, HttpError> {
        Ok(Response::new(404, "no route"))
    }

    fn download(&self, _request: &Request) -> Result<Download, HttpError> {
        Ok(Download {
            status: 200,
            length: None,
            content_range: None,
            body: Box::new(Endless { left: SENT }),
        })
    }
}

/// A dictionary that counts the bytes that its install reads.
struct Small {
    partial: PathBuf,
    installed: Arc<AtomicU64>,
}

impl Offline for Small {
    fn urls(&self) -> Vec<String> {
        vec!["http://127.0.0.1:9/dictionary.bin".to_owned()]
    }

    fn download_size(&self) -> u64 {
        ANNOUNCED
    }

    fn disk_size(&self) -> u64 {
        ANNOUNCED
    }

    fn partial_path(&self) -> PathBuf {
        self.partial.clone()
    }

    fn installed_at(&self) -> Option<SystemTime> {
        None
    }

    fn install(&self, data: &mut dyn Read) -> Result<(), String> {
        let mut buffer = vec![0u8; 1 << 16];
        loop {
            match data.read(&mut buffer) {
                Ok(0) => return Ok(()),
                Ok(n) => {
                    self.installed.fetch_add(n as u64, Ordering::SeqCst);
                }
                Err(error) => return Err(error.to_string()),
            }
        }
    }

    fn remove(&self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn sec_download_body_stops_far_past_the_announced_size() {
    let folder = std::env::temp_dir().join(format!(
        "ryn-hardening-sec-s27-2-{}-download-body",
        std::process::id()
    ));
    fs::create_dir_all(&folder).unwrap();
    let partial = folder.join("dictionary.partial");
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

    let result = run(&HostileHost, &offline, &job);

    let kept = file_len(&partial);
    let installed = installed.load(Ordering::SeqCst);
    let outcome = match &result {
        Ok(End::Done) => "done".to_owned(),
        Ok(End::Stopped) => "stopped".to_owned(),
        Err(message) => message.clone(),
    };
    assert!(
        kept <= BOUND && installed <= BOUND,
        "a dictionary of about {ANNOUNCED} bytes took {} bytes from the host \
         (partial file {kept} bytes, install read {installed} bytes, outcome: {outcome}); \
         the download must stop long before the body passes the announced size",
        kept.max(installed)
    );
}
