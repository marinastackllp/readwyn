use crate::support;

use std::io::{self, Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::support::START;
use flate2::Compression;
use flate2::write::GzEncoder;
use ryn_api::calls::*;
use ryn_api::{DictionaryInfo, DictionaryState};
use ryn_core::{Core, MemorySecrets, Services};
use ryn_dict::wordnet::{DISK_SIZE, DOWNLOAD_SIZE, NAME, URLS, WordNet};
use ryn_dict::{Dictionaries, Dictionary};
use ryn_http::{Download, FakeHttp, HttpClient, HttpError, Method, Request, Response};
use ryn_store::StepClock;

const LONG: Duration = Duration::from_secs(30);

fn file() -> Vec<u8> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../ryn-dict/tests/fixtures/wordnet.xml"
    );
    let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(&std::fs::read(path).unwrap()).unwrap();
    encoder.finish().unwrap()
}

struct Mac {
    _dir: tempfile::TempDir,
    folder: std::path::PathBuf,
    core: Core,
}

fn mac(http: Arc<dyn HttpClient>) -> Mac {
    mac_in(tempfile::tempdir().unwrap(), http)
}

fn mac_in(dir: tempfile::TempDir, http: Arc<dyn HttpClient>) -> Mac {
    let core = core_in(&dir, http);
    let folder = core.paths().dictionaries_folder();
    Mac {
        _dir: dir,
        folder,
        core,
    }
}

fn core_in(dir: &tempfile::TempDir, http: Arc<dyn HttpClient>) -> Core {
    let paths = ryn_core::config::Paths::for_home(&dir.path().join("home"));
    let folder = paths.dictionaries_folder();
    let dictionaries = Dictionaries::new(vec![Arc::new(WordNet::new(&folder))]);
    Core::new(
        paths,
        Services {
            clock: StepClock::at(START, 1000),
            secrets: Arc::new(MemorySecrets::default()),
            http,
            metadata_sources: Vec::new(),
            sync_services: Vec::new(),
            dictionaries,
            speaker: Arc::new(ryn_speech::Silent),
        },
    )
    .unwrap()
}

fn wordnet(core: &Core) -> DictionaryInfo {
    core.dictionaries()
        .unwrap()
        .into_iter()
        .find(|d| d.name == NAME)
        .expect("Open English WordNet is listed")
}

fn wait(core: &Core, done: impl Fn(&DictionaryInfo) -> bool) -> DictionaryInfo {
    let start = Instant::now();
    loop {
        let info = wordnet(core);
        if done(&info) {
            return info;
        }
        assert!(start.elapsed() < LONG, "still {:?}", info.state);
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn settled(info: &DictionaryInfo) -> bool {
    matches!(
        info.state,
        DictionaryState::Ready | DictionaryState::Failed { .. } | DictionaryState::NotDownloaded
    )
}

fn source_of(core: &Core, text: &str) -> Option<String> {
    let lookup = core.look_up(text, 1).unwrap().expect("a word");
    (!lookup.no_dictionary()).then_some(lookup.source)
}

#[test]
fn wordnet_downloads_and_then_answers_lookups() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, URLS[0], Response::ok(file()));
    let mac = mac(http.clone());
    let before = wordnet(&mac.core);
    assert_eq!(before.state, DictionaryState::NotDownloaded);
    assert!(before.downloadable);
    assert_eq!(before.download_size, Some(DOWNLOAD_SIZE));
    assert_eq!(before.disk_size, Some(DISK_SIZE));
    assert_eq!((before.kept, before.installed_at), (0, None));
    assert_eq!(before.language.as_deref(), Some("English"));
    let attribution = before.attribution.expect("an attribution");
    assert_eq!(attribution.licence, "CC BY 4.0");
    assert!(attribution.text.contains(NAME));
    assert_eq!(source_of(&mac.core, "give"), None);

    mac.core.download_dictionary(NAME).unwrap();
    let after = wait(&mac.core, settled);
    assert_eq!(after.state, DictionaryState::Ready);
    assert!(after.installed_at.is_some());
    assert_eq!(after.kept, 0);
    assert!(after.disk_size.unwrap() < 10_000_000);
    assert_eq!(source_of(&mac.core, "give"), Some(NAME.to_owned()));
    let mut names: Vec<String> = std::fs::read_dir(mac.folder.join("WordNet"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names, ["WNDB_License.txt", "wordnet.db"]);
    assert!(mac.folder.join("WordNet.download.lock").is_file());
    mac.core.download_dictionary(NAME).unwrap();
    assert_eq!(http.requests_to(Method::Get, "github.com").len(), 1);

    mac.core.remove_dictionary(NAME).unwrap();
    let removed = wordnet(&mac.core);
    assert_eq!(
        (removed.state, removed.installed_at),
        (DictionaryState::NotDownloaded, None)
    );
    assert_eq!(source_of(&mac.core, "give"), None);
}

#[test]
fn the_second_address_serves_when_the_first_is_gone() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, URLS[1], Response::ok(file()));
    let mac = mac(http.clone());
    mac.core.download_dictionary(NAME).unwrap();
    assert_eq!(wait(&mac.core, settled).state, DictionaryState::Ready);
    assert_eq!(http.requests().len(), 2);
}

fn no_network() -> HttpError {
    HttpError::Transport("no route to the host".into())
}

#[test]
fn the_second_address_serves_when_the_first_cannot_be_reached() {
    let http = Arc::new(FakeHttp::new());
    http.fail(Method::Get, URLS[0], no_network());
    http.on(Method::Get, URLS[1], Response::ok(file()));
    let mac = mac(http.clone());
    mac.core.download_dictionary(NAME).unwrap();
    assert_eq!(wait(&mac.core, settled).state, DictionaryState::Ready);
    let asked: Vec<String> = http.requests().into_iter().map(|r| r.url).collect();
    assert_eq!(asked, URLS);
    assert_eq!(source_of(&mac.core, "give"), Some(NAME.to_owned()));
}

#[test]
fn the_second_address_has_the_checks_of_the_first() {
    let http = Arc::new(FakeHttp::new());
    http.fail(Method::Get, URLS[0], no_network());
    http.on(Method::Get, URLS[1], Response::ok("<html>Sign in</html>"));
    let mac = mac(http.clone());
    mac.core.download_dictionary(NAME).unwrap();
    let info = wait(&mac.core, settled);
    assert!(
        matches!(info.state, DictionaryState::Failed { .. }),
        "{:?}",
        info.state
    );
    assert_eq!(info.kept, 0);
    assert_eq!(source_of(&mac.core, "give"), None);
}

#[test]
fn without_a_network_the_download_says_that_it_did_not_reach_the_server() {
    let http = Arc::new(FakeHttp::new());
    http.fail(Method::Get, URLS[0], no_network());
    let mac = mac(http.clone());
    for second_fails in [false, true] {
        if second_fails {
            http.fail(Method::Get, URLS[1], no_network());
        }
        mac.core.download_dictionary(NAME).unwrap();
        let DictionaryState::Failed { message } = wait(&mac.core, settled).state else {
            panic!("not failed");
        };
        assert!(message.contains("could not reach the server"), "{message}");
    }
    assert_eq!(http.requests().len(), 4);
}

#[test]
fn a_dictionary_whose_folder_comes_back_is_ready_also_after_a_failed_download() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, URLS[0], Response::ok(file()));
    let first = mac(http.clone());
    first.core.download_dictionary(NAME).unwrap();
    assert_eq!(wait(&first.core, settled).state, DictionaryState::Ready);
    let Mac { _dir, folder, core } = first;
    drop(core);
    let (here, away) = (folder.join("WordNet"), folder.join("away"));
    std::fs::rename(&here, &away).unwrap();

    http.fail(Method::Get, URLS[0], no_network());
    http.fail(Method::Get, URLS[1], no_network());
    let mac = mac_in(_dir, http);
    mac.core.download_dictionary(NAME).unwrap();
    let failed = wait(&mac.core, settled).state;
    assert!(
        matches!(failed, DictionaryState::Failed { .. }),
        "{failed:?}"
    );
    let _ = std::fs::remove_dir_all(&here);
    std::fs::rename(&away, &here).unwrap();
    mac.core.download_dictionary(NAME).unwrap();
    assert_eq!(wordnet(&mac.core).state, DictionaryState::Ready);
}

#[test]
fn a_download_that_is_not_a_wordnet_file_fails_and_keeps_nothing() {
    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, URLS[0], Response::ok("<html>not here</html>"));
    let mac = mac(http);
    mac.core.download_dictionary(NAME).unwrap();
    let info = wait(&mac.core, settled);
    assert!(
        matches!(info.state, DictionaryState::Failed { .. }),
        "{:?}",
        info.state
    );
    assert_eq!(info.kept, 0);
    let unknown = mac.core.download_dictionary("Gone");
    assert!(unknown.is_err());
}

struct Flaky {
    data: Vec<u8>,
    cut: usize,
    calls: Mutex<Vec<Option<String>>>,
}

struct Broken(io::Cursor<Vec<u8>>);

impl Read for Broken {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self.0.read(buf)? {
            0 => Err(io::Error::new(
                io::ErrorKind::ConnectionReset,
                "connection lost",
            )),
            n => Ok(n),
        }
    }
}

impl HttpClient for Flaky {
    fn send(&self, _request: &Request) -> Result<Response, HttpError> {
        Ok(Response::new(404, ""))
    }

    fn download(&self, request: &Request) -> Result<Download, HttpError> {
        let range = request.header_value("Range").map(str::to_owned);
        let mut calls = self.calls.lock().unwrap();
        calls.push(range.clone());
        if !request.url.starts_with(URLS[0]) {
            return Ok(Download {
                status: 404,
                length: None,
                content_range: None,
                body: Box::new(io::empty()),
            });
        }
        match (calls.len(), range) {
            (1, None) => Ok(Download {
                status: 200,
                length: Some(self.data.len() as u64),
                content_range: None,
                body: Box::new(Broken(io::Cursor::new(self.data[..self.cut].to_vec()))),
            }),
            (_, Some(range)) => {
                let from: usize = range
                    .strip_prefix("bytes=")
                    .and_then(|r| r.strip_suffix('-'))
                    .unwrap()
                    .parse()
                    .unwrap();
                let rest = self.data[from..].to_vec();
                Ok(Download {
                    status: 206,
                    length: Some(rest.len() as u64),
                    content_range: Some(format!(
                        "bytes {from}-{}/{}",
                        self.data.len() - 1,
                        self.data.len()
                    )),
                    body: Box::new(io::Cursor::new(rest)),
                })
            }
            _ => Err(HttpError::Transport("unexpected request".into())),
        }
    }
}

#[test]
fn a_failed_download_keeps_its_bytes_and_a_new_try_goes_on_from_them() {
    let data = file();
    let cut = data.len() / 2;
    let http = Arc::new(Flaky {
        data,
        cut,
        calls: Mutex::new(Vec::new()),
    });
    let mac = mac(http.clone());
    mac.core.download_dictionary(NAME).unwrap();
    let failed = wait(&mac.core, settled);
    let DictionaryState::Failed { message } = &failed.state else {
        panic!("not failed: {:?}", failed.state);
    };
    assert!(message.starts_with("The download stopped"), "{message}");
    assert_eq!(failed.kept, cut as u64);

    mac.core.download_dictionary(NAME).unwrap();
    assert_eq!(wait(&mac.core, settled).state, DictionaryState::Ready);
    assert_eq!(
        *http.calls.lock().unwrap(),
        [None, Some(format!("bytes={cut}-"))]
    );
    assert_eq!(source_of(&mac.core, "give"), Some(NAME.to_owned()));
}

struct Slow {
    data: Vec<u8>,
    first: usize,
    go_on: Arc<AtomicBool>,
}

struct SlowBody {
    data: io::Cursor<Vec<u8>>,
    first: usize,
    go_on: Arc<AtomicBool>,
}

impl Read for SlowBody {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let at = self.data.position() as usize;
        if at >= self.first {
            while !self.go_on.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        let room = if at < self.first {
            self.first - at
        } else {
            buf.len()
        };
        let n = room.min(buf.len());
        self.data.read(&mut buf[..n])
    }
}

impl HttpClient for Slow {
    fn send(&self, _request: &Request) -> Result<Response, HttpError> {
        Ok(Response::new(404, ""))
    }

    fn download(&self, request: &Request) -> Result<Download, HttpError> {
        let from: usize = request
            .header_value("Range")
            .and_then(|r| r.strip_prefix("bytes="))
            .and_then(|r| r.strip_suffix('-'))
            .map_or(0, |r| r.parse().unwrap());
        let rest = self.data[from..].to_vec();
        Ok(Download {
            status: if from > 0 { 206 } else { 200 },
            length: Some(rest.len() as u64),
            content_range: (from > 0)
                .then(|| format!("bytes {from}-{}/{}", self.data.len() - 1, self.data.len())),
            body: Box::new(SlowBody {
                data: io::Cursor::new(rest),
                first: if from > 0 { 0 } else { self.first },
                go_on: self.go_on.clone(),
            }),
        })
    }
}

#[test]
fn the_progress_shows_while_it_downloads_and_a_stop_keeps_the_bytes() {
    let data = file();
    let first = 1000.min(data.len() / 2);
    let total = data.len() as u64;
    let go_on = Arc::new(AtomicBool::new(false));
    let http = Arc::new(Slow {
        data,
        first,
        go_on: go_on.clone(),
    });
    let mac = mac(http);
    mac.core.download_dictionary(NAME).unwrap();
    let downloading = wait(
        &mac.core,
        |info| matches!(info.state, DictionaryState::Downloading { done, .. } if done == first as u64),
    );
    let DictionaryState::Downloading { total: shown, .. } = downloading.state else {
        unreachable!()
    };
    assert_eq!(shown, Some(total));
    mac.core.download_dictionary(NAME).unwrap();

    mac.core.stop_dictionary_download(NAME).unwrap();
    let stopped = wordnet(&mac.core);
    assert_eq!(stopped.state, DictionaryState::NotDownloaded);
    go_on.store(true, Ordering::SeqCst);
    let start = Instant::now();
    while Arc::strong_count(&go_on) > 2 {
        assert!(start.elapsed() < LONG, "the stopped download ends");
        std::thread::yield_now();
    }
    let stopped = wordnet(&mac.core);
    assert_eq!(
        (stopped.state, stopped.kept),
        (DictionaryState::NotDownloaded, first as u64)
    );

    mac.core.download_dictionary(NAME).unwrap();
    assert_eq!(wait(&mac.core, settled).state, DictionaryState::Ready);
}

#[test]
fn remove_deletes_the_kept_bytes_of_a_download() {
    let data = file();
    let cut = data.len() / 2;
    let http = Arc::new(Flaky {
        data,
        cut,
        calls: Mutex::new(Vec::new()),
    });
    let mac = mac(http);
    mac.core.download_dictionary(NAME).unwrap();
    assert_eq!(wait(&mac.core, settled).kept, cut as u64);
    mac.core.remove_dictionary(NAME).unwrap();
    let removed = wordnet(&mac.core);
    assert_eq!(
        (removed.state, removed.kept),
        (DictionaryState::NotDownloaded, 0)
    );
}

#[test]
fn a_dictionary_that_is_always_on_the_mac_has_no_download() {
    struct Always;
    impl Dictionary for Always {
        fn name(&self) -> &str {
            "macOS Dictionary"
        }
        fn look_up(&self, _: &str, _: usize) -> Option<ryn_api::Lookup> {
            None
        }
        fn entry(&self, _: &str) -> Option<ryn_api::Entry> {
            None
        }
    }
    let env = support::Env::with_dictionaries(Dictionaries::new(vec![Arc::new(Always)]));
    let list = env.core.dictionaries().unwrap();
    assert_eq!(list.len(), 1);
    let mac_dictionary = &list[0];
    assert_eq!(mac_dictionary.state, DictionaryState::Ready);
    assert!(!mac_dictionary.downloadable);
    assert_eq!(
        (
            mac_dictionary.download_size,
            mac_dictionary.disk_size,
            mac_dictionary.kept
        ),
        (None, None, 0)
    );
    assert!(env.core.download_dictionary("macOS Dictionary").is_err());
    assert!(env.core.remove_dictionary("macOS Dictionary").is_err());
}

#[test]
fn the_dictionaries_of_this_mac_are_in_the_app_folder() {
    let paths = ryn_core::config::Paths::for_home(std::path::Path::new("/Users/someone"));
    assert_eq!(
        paths.dictionaries_folder(),
        paths.app_support.join("Dictionaries")
    );
}

fn held_download() -> (Arc<Slow>, Arc<AtomicBool>) {
    let go_on = Arc::new(AtomicBool::new(false));
    let http = Slow {
        data: file(),
        first: 1000,
        go_on: go_on.clone(),
    };
    (Arc::new(http), go_on)
}

fn downloads(info: &DictionaryInfo) -> bool {
    matches!(info.state, DictionaryState::Downloading { done: 1000, .. })
}

#[test]
fn another_process_shows_a_download_and_its_stop_ends_it() {
    let (http, go_on) = held_download();
    let mac = mac(http);
    let other = core_in(&mac._dir, Arc::new(FakeHttp::new()));
    mac.core.download_dictionary(NAME).unwrap();
    wait(&mac.core, downloads);
    wait(&other, downloads);
    other.download_dictionary(NAME).unwrap();
    assert!(downloads(&wordnet(&other)), "a second download started");

    other.stop_dictionary_download(NAME).unwrap();
    assert_eq!(wordnet(&other).state, DictionaryState::NotDownloaded);
    let stopped = wait(&mac.core, settled);
    assert_eq!(stopped.state, DictionaryState::NotDownloaded);
    go_on.store(true, Ordering::SeqCst);
    mac.core.download_dictionary(NAME).unwrap();
    assert_eq!(wait(&mac.core, settled).state, DictionaryState::Ready);
    assert_eq!(wait(&other, settled).state, DictionaryState::Ready);
}

#[test]
fn another_process_shows_the_failure_of_a_download_until_a_stop() {
    let mac = mac(Arc::new(FakeHttp::new()));
    mac.core.download_dictionary(NAME).unwrap();
    let failed = wait(&mac.core, settled).state;
    assert!(
        matches!(failed, DictionaryState::Failed { .. }),
        "{failed:?}"
    );
    let folder = mac._dir;
    drop(mac.core);
    let other = core_in(&folder, Arc::new(FakeHttp::new()));
    assert_eq!(wordnet(&other).state, failed);
    other.stop_dictionary_download(NAME).unwrap();
    assert_eq!(wordnet(&other).state, DictionaryState::NotDownloaded);
}
