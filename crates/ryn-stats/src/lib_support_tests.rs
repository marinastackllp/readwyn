use std::sync::Arc;

use parking_lot::Mutex;
use ryn_api::{ApiResult, LibraryId, LibraryInfo};
use ryn_host::TestHost;
use ryn_store::StepClock;
use ryn_store::{SmartSql, StoredWord};

use super::*;

pub struct TestStatsHost {
    pub host: TestHost,
    fields: StatsFields,
    thumbs: covers::KnownThumbs,
    libraries: Mutex<Vec<LibraryInfo>>,
}

ryn_host::forward_host!(TestStatsHost, host);

impl TestStatsHost {
    pub fn add_library(&self, name: &str) -> LibraryId {
        let id = self.host.add_library(name);
        let info = self.host.library(&id).unwrap();
        self.libraries.lock().push(info);
        id
    }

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

    fn stored_words(&self, _of: Option<&LibraryId>) -> ApiResult<Vec<StoredWord>> {
        Ok(Vec::new())
    }
}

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
