#[path = "../support/mod.rs"]
mod support;

use std::io::Write;
use std::sync::Arc;
use std::time::{Duration, Instant};

use flate2::Compression;
use flate2::write::GzEncoder;
use ryn_api::DictionaryState;
use ryn_api::calls::*;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_dict::Dictionaries;
use ryn_dict::wordnet::{NAME, URLS, WordNet};
use ryn_http::{FakeHttp, Method, Response};
use ryn_store::StepClock;
use support::START;

const UNKNOWN: &str = "Wiktionary";

fn file() -> Vec<u8> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../ryn-dict/tests/fixtures/wordnet.xml"
    );
    let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(&std::fs::read(path).unwrap()).unwrap();
    encoder.finish().unwrap()
}

fn state(core: &Core) -> DictionaryState {
    core.dictionaries()
        .unwrap()
        .into_iter()
        .find(|d| d.name == NAME)
        .expect("Open English WordNet is offered")
        .state
}

#[test]
fn an_unknown_name_in_the_order_and_an_unknown_folder_change_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let paths = ryn_core::config::Paths::for_home(&dir.path().join("home"));
    let folder = paths.dictionaries_folder();
    std::fs::create_dir_all(folder.join(UNKNOWN)).unwrap();
    std::fs::write(folder.join(UNKNOWN).join("index.db"), b"an index").unwrap();
    std::fs::write(folder.join(format!("{UNKNOWN}.download.lock")), b"").unwrap();
    std::fs::create_dir_all(paths.settings_file().parent().unwrap()).unwrap();
    std::fs::write(
        paths.settings_file(),
        format!(r#"{{"dictionary_order": ["{UNKNOWN}", "{NAME}"]}}"#),
    )
    .unwrap();

    let http = Arc::new(FakeHttp::new());
    http.on(Method::Get, URLS[0], Response::ok(file()));
    let dictionaries = Dictionaries::new(vec![Arc::new(WordNet::new(&folder))]);
    let core = Core::new(
        paths.clone(),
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
    .unwrap();

    assert!(folder.join(UNKNOWN).join("index.db").is_file());
    assert!(folder.join(format!("{UNKNOWN}.download.lock")).is_file());
    let order = ryn_core::config::Settings::load(&paths).dictionary_order;
    assert_eq!(order, [UNKNOWN, NAME]);

    let names: Vec<String> = core
        .dictionaries()
        .unwrap()
        .into_iter()
        .map(|d| d.name)
        .collect();
    assert_eq!(names, [NAME]);
    assert_eq!(state(&core), DictionaryState::NotDownloaded);
    let before = core.look_up("give", 1).unwrap().expect("a word");
    assert!(before.no_dictionary());

    core.download_dictionary(NAME).unwrap();
    let start = Instant::now();
    while state(&core) != DictionaryState::Ready {
        assert!(
            start.elapsed() < Duration::from_secs(30),
            "{:?}",
            state(&core)
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    let lookup = core.look_up("give", 1).unwrap().expect("a word");
    assert_eq!(lookup.source, NAME);
    assert_eq!(lookup.sources, [NAME]);

    core.set_dictionary_order(&[UNKNOWN.to_owned(), NAME.to_owned()])
        .unwrap();
    let order = ryn_core::config::Settings::load(&paths).dictionary_order;
    assert_eq!(order, [NAME]);
}
