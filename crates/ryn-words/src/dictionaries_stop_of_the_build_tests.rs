use super::*;

use std::io::Write;
use std::sync::mpsc;
use std::time::{Duration, SystemTime};

use flate2::Compression;
use flate2::write::GzEncoder;
use ryn_dict::wordnet::WordNet;
use ryn_http::{Download, HttpError, Response};

const WORDNET: &str = include_str!("../../ryn-dict/tests/fixtures/wordnet.xml");

/// The build reads 1 MiB at a time, so only a longer file has a read after the stop.
fn long_file() -> Vec<u8> {
    let (head, rest) = WORDNET.split_once("<LexicalResource").expect("the root");
    let padding = "<!-- the build reads on -->\n".repeat(120_000);
    format!("{head}{padding}<LexicalResource{rest}").into_bytes()
}

struct Host(Vec<u8>);

impl HttpClient for Host {
    fn send(&self, _request: &Request) -> Result<Response, HttpError> {
        Ok(Response::new(404, "no route"))
    }

    fn download(&self, _request: &Request) -> Result<Download, HttpError> {
        Ok(Download {
            status: 200,
            length: Some(self.0.len() as u64),
            content_range: None,
            body: Box::new(io::Cursor::new(self.0.clone())),
        })
    }
}

struct StopsAfterARead<'a> {
    data: &'a mut dyn Read,
    job: &'a Job,
}

impl Read for StopsAfterARead<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let read = self.data.read(buf);
        self.job.stop.store(true, Ordering::SeqCst);
        read
    }
}

struct Stopped {
    wordnet: WordNet,
    job: Job,
}

impl Stopped {
    fn offline(&self) -> &dyn Offline {
        self.wordnet.offline().expect("a dictionary to download")
    }
}

impl Offline for Stopped {
    fn urls(&self) -> Vec<String> {
        self.offline().urls()
    }

    fn download_size(&self) -> u64 {
        self.offline().download_size()
    }

    fn disk_size(&self) -> u64 {
        self.offline().disk_size()
    }

    fn partial_path(&self) -> PathBuf {
        self.offline().partial_path()
    }

    fn installed_at(&self) -> Option<SystemTime> {
        self.offline().installed_at()
    }

    fn install(&self, data: &mut dyn Read) -> Result<(), String> {
        self.offline().install(&mut StopsAfterARead {
            data,
            job: &self.job,
        })
    }

    fn remove(&self) -> io::Result<()> {
        self.offline().remove()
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

/// Not a scoped thread: a build without an end must fail the test, not hold it.
fn within_a_minute<T: Send + 'static>(what: &str, work: impl FnOnce() -> T + Send + 'static) -> T {
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = send.send(work());
    });
    receive
        .recv_timeout(Duration::from_secs(60))
        .unwrap_or_else(|_| panic!("{what} does not end"))
}

fn a_stop_ends_the_build_and_the_next_download_makes_the_dictionary(file: Vec<u8>) {
    assert!(file.len() > 2 << 20, "{} bytes", file.len());
    let dir = tempfile::tempdir().expect("a temporary folder");
    let folder = dir.path().join("Dictionaries");
    let stopped = Stopped {
        wordnet: WordNet::new(&folder),
        job: job(),
    };
    let progress = stopped.job.progress.clone();
    let host = Host(file.clone());
    let end = within_a_minute("the stopped build", move || {
        run(&host, &stopped, &stopped.job)
    });
    assert!(matches!(end, Ok(End::Stopped)), "{:?}", end.err());
    let state = progress.lock().state();
    assert!(
        matches!(state, DictionaryState::Finishing { done, .. } if done > 0),
        "{state:?}"
    );

    let wordnet = WordNet::new(&folder);
    let host = Host(file);
    let (end, installed) = within_a_minute("the next download", move || {
        let offline = wordnet.offline().expect("a dictionary to download");
        (
            run(&host, offline, &job()),
            offline.installed_at().is_some(),
        )
    });
    assert!(matches!(end, Ok(End::Done)), "{:?}", end.err());
    assert!(installed);
}

#[test]
fn a_stop_of_the_build_of_a_plain_file_ends_it() {
    a_stop_ends_the_build_and_the_next_download_makes_the_dictionary(long_file());
}

#[test]
fn a_stop_of_the_build_of_a_gzip_file_ends_it() {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::none());
    encoder.write_all(&long_file()).expect("the file");
    let file = encoder.finish().expect("the file");
    a_stop_ends_the_build_and_the_next_download_makes_the_dictionary(file);
}
