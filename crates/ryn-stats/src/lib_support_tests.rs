use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{ApiResult, LibraryId, LibraryInfo};
use ryn_host::TestHost;
use ryn_store::StepClock;
use ryn_store::{SmartSql, StoredWord};

use super::*;

/// The host of the stats in a test: a [`TestHost`] with the state of the stats, the
/// libraries of [`TestStatsHost::add_library`], no smart shelf, and no word of My Words.
pub struct TestStatsHost {
    host: TestHost,
    fields: StatsFields,
    thumbs: covers::KnownThumbs,
    libraries: Mutex<Vec<LibraryInfo>>,
}

ryn_host::forward_host!(TestStatsHost, host);

impl TestStatsHost {
    /// Adds a library with the name `name` and an empty store.
    pub fn add_library(&self, name: &str) -> LibraryId {
        let id = self.host.add_library(name);
        let info = self.host.library(&id).unwrap();
        self.libraries.lock().push(info);
        id
    }

    /// The host as the stats see it.
    pub fn stats(&self) -> &dyn StatsHost {
        self
    }
}

impl StatsHost for TestStatsHost {
    fn stats_fields(&self) -> &StatsFields {
        &self.fields
    }

    fn known_thumbs(&self) -> &covers::KnownThumbs {
        &self.thumbs
    }

    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        Ok(self.libraries.lock().clone())
    }

    fn chosen_smart_sql(
        &self,
        _library: &LibraryId,
        _filter: &ryn_api::Filter,
    ) -> ApiResult<Option<SmartSql>> {
        Ok(None)
    }

    fn stored_words(&self) -> ApiResult<Vec<StoredWord>> {
        Ok(Vec::new())
    }
}

/// A host of the stats over a temporary home, with the clock `clock` for its stores.
pub fn host(clock: Arc<StepClock>) -> TestStatsHost {
    let mut host = TestHost::new();
    host.clock = clock;
    TestStatsHost {
        host,
        fields: StatsFields::default(),
        thumbs: covers::KnownThumbs::default(),
        libraries: Mutex::new(Vec::new()),
    }
}
