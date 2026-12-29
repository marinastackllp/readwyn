use ryn_api::{DictionaryInfo, DictionaryState, LibraryStats, PairedMac, ReaderApp, Timestamp};
use ryn_view::download_line::DownloadLine;
use ryn_view::settings::state::{
    device_seen_line, dictionary_line, library_compact_line, reader_app_seen_line,
};

fn at(text: &str) -> Timestamp {
    Timestamp::parse_rfc3339(text).unwrap()
}

fn lines(event: Timestamp, now: Timestamp) -> [String; 4] {
    let library = LibraryStats {
        compacted_at: Some(event),
        ..LibraryStats::default()
    };
    let dictionary = DictionaryInfo {
        name: "Open English WordNet".into(),
        state: DictionaryState::Ready,
        downloadable: true,
        download_size: None,
        disk_size: None,
        kept: 0,
        installed_at: Some(event),
        language: None,
        attribution: None,
    };
    let device = PairedMac {
        id: "a".into(),
        name: "Old MacBook Pro".into(),
        level: ryn_api::Level::Reading,
        connected: false,
        last_connected: Some(event),
        paired_at: Timestamp(0),
    };
    let app = ReaderApp {
        id: "a".into(),
        name: "KOReader".into(),
        user: "koreader".into(),
        added_at: Timestamp(0),
        last_connected: Some(event),
        currently_reading: false,
    };
    let DownloadLine::Plain(dictionary) = dictionary_line(&dictionary, now) else {
        panic!("a ready dictionary shows a plain line");
    };
    [
        library_compact_line(&library, now),
        dictionary,
        device_seen_line(&device, now),
        reader_app_seen_line(&app, now),
    ]
}

#[test]
fn settings_counts_the_days_of_this_computer() {
    ryn_test_rules::own_process!();
    // SAFETY: the test has a process of its own, and no other thread reads the environment while
    // it changes.
    unsafe { std::env::set_var("TZ", "America/Los_Angeles") };

    let afternoon = at("2026-12-22T15:00:00-08:00");
    let each_has = |now: &str, word: &str| {
        for line in lines(afternoon, at(now)) {
            assert!(line.ends_with(word), "at {now}: {line}");
        }
    };
    each_has("2026-12-22T17:00:00-08:00", "today");
    each_has("2026-12-23T00:30:00-08:00", "yesterday");
    each_has("2026-12-23T17:00:00-08:00", "yesterday");
}
