use super::test_offline::{Plain, job};
use super::*;

use std::sync::atomic::AtomicUsize;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, SystemTime};

use ryn_http::{Download, HttpError, Response};

const DATA: &[u8] = b"the whole file of the dictionary";
const LONG: Duration = Duration::from_secs(10);

struct Gated {
    starts: Sender<()>,
    go_on: Mutex<Option<Receiver<()>>>,
    downloads: AtomicUsize,
}

struct GatedBody {
    go_on: Option<Receiver<()>>,
    data: io::Cursor<&'static [u8]>,
}

impl Read for GatedBody {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if let Some(go_on) = self.go_on.take() {
            go_on.recv_timeout(LONG).map_err(io::Error::other)?;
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
        let _ = self.starts.send(());
        Ok(Download {
            status: 200,
            length: Some(DATA.len() as u64),
            content_range: None,
            body: Box::new(GatedBody {
                go_on: self.go_on.lock().take(),
                data: io::Cursor::new(DATA),
            }),
        })
    }
}

struct Second {
    plain: Plain,
    asks: Sender<()>,
}

impl Offline for Second {
    fn urls(&self) -> Vec<String> {
        self.plain.urls()
    }

    fn download_size(&self) -> u64 {
        self.plain.download_size()
    }

    fn disk_size(&self) -> u64 {
        self.plain.disk_size()
    }

    fn partial_path(&self) -> PathBuf {
        let _ = self.asks.send(());
        self.plain.partial_path()
    }

    fn installed_at(&self) -> Option<SystemTime> {
        self.plain.installed_at()
    }

    fn install(&self, data: &mut dyn Read) -> Result<(), String> {
        self.plain.install(data)
    }

    fn remove(&self) -> io::Result<()> {
        self.plain.remove()
    }
}

#[test]
fn a_second_download_at_once_waits_and_finds_the_dictionary_of_the_first() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let first = Plain::new(&dir.path().join("Dictionaries/WordNet/download.part"));
    let (asks, asked) = channel();
    let second = Second {
        plain: Plain {
            installed: first.installed.clone(),
            ..Plain::new(&first.partial)
        },
        asks,
    };
    let (starts, started) = channel();
    let (open, go_on) = channel();
    let host = Gated {
        starts,
        go_on: Mutex::new(Some(go_on)),
        downloads: AtomicUsize::new(0),
    };
    let (a, b, early) = std::thread::scope(|scope| {
        let a = scope.spawn(|| run(&host, &first, &job()));
        started.recv_timeout(LONG).expect("the first download");
        let b = scope.spawn(|| run(&host, &second, &job()));
        // `run` asks for the path two times before it takes the lock, and the third time after that.
        for _ in 0..2 {
            asked.recv_timeout(LONG).expect("the second download");
        }
        let early = asked.recv_timeout(Duration::from_millis(100)).is_ok();
        open.send(()).expect("the first download waits");
        (
            a.join().expect("the first download ends"),
            b.join().expect("the second download ends"),
            early,
        )
    });
    assert!(!early, "the second download went on beside the first");
    assert!(matches!(a, Ok(End::Done)), "{:?}", a.err());
    assert!(matches!(b, Ok(End::Done)), "{:?}", b.err());
    assert_eq!(host.downloads.load(Ordering::SeqCst), 1);
    assert_eq!(first.installed.lock().as_deref(), Some(DATA));
    assert!(!first.partial.exists(), "the file of the download stays");
}
