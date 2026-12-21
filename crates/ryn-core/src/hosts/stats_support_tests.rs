use std::sync::Arc;

use ryn_store::StepClock;

use crate::Core;

pub fn core(home: &std::path::Path, clock: Arc<StepClock>) -> Core {
    let http = Arc::new(ryn_http::FakeHttp::new());
    Core::new(
        crate::config::Paths::for_home(home),
        crate::Services {
            clock,
            secrets: Arc::new(crate::MemorySecrets::default()),
            http: http.clone(),
            metadata_sources: crate::default_metadata_sources(http.clone(), None),
            sync_services: crate::default_sync_services(
                http,
                ryn_sync::DeveloperKey {
                    key: "test-key".into(),
                    secret: "test-secret".into(),
                },
            ),
            dictionaries: Default::default(),
            speaker: Arc::new(ryn_speech::Silent),
        },
    )
    .unwrap()
}
