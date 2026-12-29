#![cfg(target_os = "linux")]

use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::{BookQuery, Day, ReadingPosition, StatsQuery, StatsRange, StatsScope, Timestamp};
use ryn_client::{Client, Host, Identity, NoAgent};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_server::{LibraryLock, Server, ServerConfig};
use ryn_store::StepClock;

#[test]
fn stats_count_in_the_local_time_of_a_copied_zone_file() {
    ryn_test_rules::own_process!();
    let dir = tempfile::tempdir().unwrap();
    // In 2021 this zone had summer time, and the rule at the end of its file has none.
    let zone = dir.path().join("localtime");
    std::fs::copy("/usr/share/zoneinfo/America/Mexico_City", &zone).unwrap();
    // SAFETY: the test has a process of its own, and no other thread reads the environment while
    // it changes.
    unsafe { std::env::set_var("TZ", &zone) };

    let evening_of_30_june = Timestamp::parse_rfc3339("2021-07-01T04:30:00Z").unwrap();
    let clock = StepClock::at(evening_of_30_june.0, 1);
    let paths = Paths::for_home(&dir.path().join("home"));
    ServerConfig {
        port: 0,
        ..ServerConfig::default()
    }
    .save(&paths.app_support)
    .unwrap();
    let http = Arc::new(ryn_http::FakeHttp::new());
    let secrets = Arc::new(MemorySecrets::default());
    let core = Arc::new(
        Core::new(
            paths.clone(),
            Services {
                clock: clock.clone(),
                secrets: secrets.clone(),
                http: http.clone(),
                metadata_sources: Vec::new(),
                sync_services: ryn_core::default_sync_services(
                    http,
                    ryn_sync::DeveloperKey {
                        key: "k".into(),
                        secret: "s".into(),
                    },
                ),
                dictionaries: ryn_dict::Dictionaries::default(),
                speaker: Arc::new(ryn_speech::Silent),
            },
        )
        .unwrap(),
    );
    let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
    let server = Server::with_lock(core.clone(), clock.clone(), lock, "Desktop".into()).unwrap();
    let identity = Identity {
        mac_id: core.device_id().to_owned(),
        mac_name: "Desktop".into(),
    };
    let client = Client::new(
        core,
        Host::InProcess(server),
        identity,
        secrets,
        Arc::new(NoAgent),
    );

    let library = client.libraries().unwrap()[0].id.clone();
    let file = dir.path().join("emma.epub");
    let spec = ryn_fixtures::books::BookSpec::new("Emma", "Jane Austen");
    std::fs::write(&file, ryn_fixtures::books::epub(&spec)).unwrap();
    client.add_books(&library, &[file]).unwrap();
    let book = client.list_books(&library, &BookQuery::default()).unwrap()[0].id;
    let chapter = client.open_reader(&library, book).unwrap().chapters[0].clone();
    for offset in 1..=6 {
        clock.advance(60);
        let position = ReadingPosition {
            chapter: chapter.clone(),
            offset,
        };
        client
            .set_reading_position(&library, book, &position)
            .unwrap();
    }
    client.close_reader(&library, book).unwrap();

    let stats = client
        .reading_stats(&StatsQuery {
            scope: StatsScope::Library(library),
            range: StatsRange::Month,
            day: None,
            zone: None,
            years_of: None,
        })
        .unwrap();
    assert!(stats.seconds >= 360, "setup: {} seconds", stats.seconds);
    assert_eq!(stats.today, Day::new(2021, 6, 30));
    assert_eq!(stats.by_hour[23], stats.seconds, "{:?}", stats.by_hour);
}
