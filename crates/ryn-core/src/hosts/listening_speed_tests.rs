//! The speed of listening is stored when the user chooses it.

use std::path::Path;
use std::sync::Arc;

use ryn_api::ListenControl;

use crate::Core;
use crate::config::{Paths, Settings};

fn core(home: &Path) -> Core {
    let http = Arc::new(ryn_http::FakeHttp::new());
    Core::new(
        Paths::for_home(home),
        crate::Services {
            clock: Arc::new(ryn_store::SystemClock),
            secrets: Arc::new(crate::MemorySecrets::default()),
            http: http.clone(),
            metadata_sources: crate::default_metadata_sources(http.clone(), None),
            sync_services: crate::default_sync_services(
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
    .unwrap()
}

/// The speed is stored at once, also while nothing plays.
#[test]
fn a_chosen_speed_is_stored_at_once() {
    let home = tempfile::tempdir().unwrap();
    let core = core(home.path());
    core.listening
        .control_listening(&core, &ListenControl::Speed(1.5))
        .unwrap();
    assert_eq!(
        Settings::load(&Paths::for_home(home.path())).listen_speed,
        Some(1.5)
    );
}

#[test]
fn a_stored_speed_is_within_the_range_of_the_menu() {
    let home = tempfile::tempdir().unwrap();
    let core = core(home.path());
    core.listening
        .control_listening(&core, &ListenControl::Speed(9.0))
        .unwrap();
    assert_eq!(
        Settings::load(&Paths::for_home(home.path())).listen_speed,
        Some(3.0)
    );
}
