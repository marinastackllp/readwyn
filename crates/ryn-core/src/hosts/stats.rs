use ryn_api::{ApiResult, Filter, LibraryId, LibraryInfo};
use ryn_covers::KnownThumbs;
use ryn_stats::{StatsFields, StatsHost};
use ryn_store::{SmartSql, StoredWord};

use crate::Core;

impl StatsHost for Core {
    fn stats_fields(&self) -> &StatsFields {
        &self.stats_fields
    }

    fn known_thumbs(&self) -> &KnownThumbs {
        &self.known_thumbs
    }

    fn libraries(&self) -> ApiResult<Vec<LibraryInfo>> {
        ryn_api::calls::LibraryCalls::libraries(self)
    }

    fn chosen_smart_sql(
        &self,
        library: &LibraryId,
        filter: &Filter,
    ) -> ApiResult<Option<SmartSql>> {
        self.as_library_list().chosen_smart_sql(library, filter)
    }

    fn stored_words(&self, of: Option<&LibraryId>) -> ApiResult<Vec<StoredWord>> {
        self.as_words().stored_words(of)
    }
}

impl Core {
    pub(crate) fn as_stats(&self) -> &dyn StatsHost {
        self
    }

    pub fn review_season(&self, library: &LibraryId) -> ApiResult<Option<(i32, bool)>> {
        self.as_stats().review_season(library)
    }
}

#[cfg(test)]
#[path = "stats_support_tests.rs"]
mod support;

#[cfg(test)]
#[path = "stats_kept_tests.rs"]
mod kept;

#[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
#[path = "stats_speed_tests.rs"]
mod speed;
