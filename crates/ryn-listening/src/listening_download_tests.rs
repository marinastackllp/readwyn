use ryn_http::{FakeHttp, Method, Response};
use ryn_tts::catalog::PackFile;

use super::*;

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn sha(bytes: &[u8]) -> &'static str {
    leak(ryn_hash::sha256_hex(bytes))
}

/// A pack of two files served by `http`.
fn pack(http: &FakeHttp, first: &[u8], second: &[u8], second_sha: &'static str) -> Pack {
    http.on(
        Method::Get,
        "https://example.test/a",
        Response::new(200, first.to_vec()),
    );
    http.on(
        Method::Get,
        "https://example.test/b",
        Response::new(200, second.to_vec()),
    );
    let files: &'static [PackFile] = Box::leak(Box::new([
        PackFile {
            name: "a.bin",
            url: "https://example.test/a",
            size: first.len() as u64,
            sha256: sha(first),
        },
        PackFile {
            name: "b.bin",
            url: "https://example.test/b",
            size: second.len() as u64,
            sha256: second_sha,
        },
    ]));
    // Pocket TTS: a pack without the data of espeak-ng, so that only these files load.
    Pack {
        id: "test",
        engine: Engine::Pocket,
        model: "test model",
        revision: "rev",
        languages: &["en"],
        files,
        credits: &[],
    }
}

fn job() -> PackJob {
    PackJob {
        stop: Arc::new(AtomicBool::new(false)),
        state: Arc::new(Mutex::new(DictionaryState::NotDownloaded)),
    }
}

#[test]
fn a_download_checks_each_file_and_marks_the_pack_ready() {
    let dir = tempfile::tempdir().expect("dir");
    let http = FakeHttp::new();
    let pack = pack(&http, b"first file", b"second", sha(b"second"));
    let job = job();
    let end = download_pack(&http, &pack, dir.path(), &job, || {}).expect("download");
    assert!(matches!(end, End::Done));
    assert_eq!(
        fs::read(dir.path().join("a.bin")).expect("a"),
        b"first file"
    );
    assert_eq!(
        fs::read_to_string(dir.path().join(READY)).expect("ready"),
        pack.stamp()
    );
    assert!(!part_of(&dir.path().join("b.bin")).exists());
}

#[test]
fn a_file_in_a_folder_of_the_pack_gets_its_folder() {
    let dir = tempfile::tempdir().expect("dir");
    let http = FakeHttp::new();
    http.on(
        Method::Get,
        "https://example.test/cs",
        Response::new(200, b"czech".to_vec()),
    );
    let files: &'static [PackFile] = Box::leak(Box::new([PackFile {
        name: "espeak-ng-data/lang/zlw/cs",
        url: "https://example.test/cs",
        size: 5,
        sha256: sha(b"czech"),
    }]));
    let pack = Pack {
        id: "test",
        engine: Engine::Pocket,
        model: "test model",
        revision: "rev",
        languages: &["cs"],
        files,
        credits: &[],
    };
    let end = download_pack(&http, &pack, dir.path(), &job(), || {}).expect("download");
    assert!(matches!(end, End::Done));
    assert_eq!(
        fs::read(dir.path().join("espeak-ng-data/lang/zlw/cs")).expect("file"),
        b"czech"
    );
}

#[test]
fn a_file_with_another_hash_fails_and_its_bytes_go() {
    let dir = tempfile::tempdir().expect("dir");
    let http = FakeHttp::new();
    let pack = pack(&http, b"first file", b"second", sha(b"something else"));
    let error = match download_pack(&http, &pack, dir.path(), &job(), || {}) {
        Err(e) => e,
        Ok(_) => panic!("the download passed"),
    };
    assert!(error.contains("not the expected one"), "{error}");
    assert!(!dir.path().join(READY).exists());
    assert!(!part_of(&dir.path().join("b.bin")).exists());
    // The checked file stays: a new download goes on from it.
    assert!(dir.path().join("a.bin").is_file());
}

#[test]
fn a_new_download_skips_the_files_that_are_there() {
    let dir = tempfile::tempdir().expect("dir");
    let http = FakeHttp::new();
    let pack = pack(&http, b"first file", b"second", sha(b"second"));
    fs::write(dir.path().join("a.bin"), b"first file").expect("write");
    download_pack(&http, &pack, dir.path(), &job(), || {}).expect("download");
    let asked: Vec<String> = http.requests().iter().map(|r| r.url.clone()).collect();
    assert_eq!(asked, ["https://example.test/b"]);
}

/// A stop before the download begins writes no marker. A stop before the start makes no
/// folder, and a stop during the request keeps the bytes (`downloads_faults_tests`).
#[test]
fn a_stop_before_the_start_writes_no_marker() {
    let dir = tempfile::tempdir().expect("dir");
    let http = FakeHttp::new();
    let pack = pack(&http, b"first file", b"second", sha(b"second"));
    let job = job();
    job.stop.store(true, Ordering::SeqCst);
    let end = download_pack(&http, &pack, dir.path(), &job, || {}).expect("download");
    assert!(matches!(end, End::Stopped));
    assert!(!dir.path().join(READY).exists());
}

#[test]
fn the_language_of_a_book_is_its_two_letter_primary_tag() {
    assert_eq!(primary_language("eng"), "en");
    assert_eq!(primary_language("en-GB"), "en");
    assert_eq!(primary_language("fra"), "fr");
    assert_eq!(primary_language("pt_BR"), "pt");
}
