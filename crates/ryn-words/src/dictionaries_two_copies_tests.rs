// Two copies of the app download the same dictionary at once. One download runs at a time
// on this computer: the second copy waits for the lock of the first, then finds the
// dictionary that the first copy installed, and answers that it is ready. It never reads
// a file of a download that the other copy deleted (`docs/reading/dictionaries.md`, "Two copies
// of the app").

use super::*;

use std::sync::atomic::AtomicUsize;
use std::time::{Duration, SystemTime};

use ryn_http::{Download, HttpError, Response};

const DATA: &[u8] = b"the whole file of the dictionary";

/// A host whose answers wait until the test opens the gate. It counts the downloads.
#[derive(Default)]
struct Gated {
    open: Arc<AtomicBool>,
    downloads: AtomicUsize,
}

/// A body that gives [`DATA`] once the gate is open.
struct GatedBody {
    open: Arc<AtomicBool>,
    data: io::Cursor<Vec<u8>>,
}

impl Read for GatedBody {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        while !self.open.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(10));
        }
        self.data.read(buf)
    }
}

impl HttpClient for Gated {
    fn send(&self, _request: &Request) -> Result<Response, HttpError> {
        Ok(Response::new(404, "no route"))
    }

    fn download(&self, _request: &Request) -> Result<Download, HttpError> {
        self.downloads.fetch_add(1, Ordering::SeqCst);
        Ok(Download {
            status: 200,
            length: Some(DATA.len() as u64),
            content_range: None,
            body: Box::new(GatedBody {
                open: self.open.clone(),
                data: io::Cursor::new(DATA.to_vec()),
            }),
        })
    }
}

/// One copy of a dictionary. The copies share `installed`, as two copies of the app
/// share the disk.
struct Copy {
    partial: PathBuf,
    installed: Arc<Mutex<Option<SystemTime>>>,
    installs: Arc<AtomicUsize>,
}

impl Offline for Copy {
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
        *self.installed.lock()
    }

    fn install(&self, data: &mut dyn Read) -> Result<(), String> {
        let mut bytes = Vec::new();
        data.read_to_end(&mut bytes).map_err(|e| e.to_string())?;
        if bytes != DATA {
            return Err(format!("the install read {} bytes", bytes.len()));
        }
        self.installs.fetch_add(1, Ordering::SeqCst);
        *self.installed.lock() = Some(SystemTime::now());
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

#[test]
fn a_second_download_at_once_waits_and_finds_the_dictionary_of_the_first() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let partial = dir.path().join("Dictionaries/WordNet/download.part");
    let installed = Arc::new(Mutex::new(None));
    let installs = Arc::new(AtomicUsize::new(0));
    let copy = || Copy {
        partial: partial.clone(),
        installed: installed.clone(),
        installs: installs.clone(),
    };
    let (first, second) = (copy(), copy());
    let host = Gated::default();
    let (a, b) = std::thread::scope(|scope| {
        let a = scope.spawn(|| run(&host, &first, &job()));
        // The first copy holds the lock once its download asks the host.
        let deadline = Instant::now() + Duration::from_secs(10);
        while host.downloads.load(Ordering::SeqCst) == 0 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(10));
        }
        let b = scope.spawn(|| run(&host, &second, &job()));
        std::thread::sleep(Duration::from_millis(300));
        host.open.store(true, Ordering::SeqCst);
        (
            a.join().expect("the first download ends"),
            b.join().expect("the second download ends"),
        )
    });
    assert!(matches!(a, Ok(End::Done)), "{:?}", a.err());
    assert!(matches!(b, Ok(End::Done)), "{:?}", b.err());
    assert_eq!(host.downloads.load(Ordering::SeqCst), 1);
    assert_eq!(installs.load(Ordering::SeqCst), 1);
    assert!(!partial.exists(), "the file of the download stays");
}
