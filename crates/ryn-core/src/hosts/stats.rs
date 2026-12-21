//! The glue of `ryn-stats`: `impl StatsHost for Core`, `Core::as_stats`, and the `pub` methods of
//! `Core` that forward to the reading stats and year in review (`ryn_stats`).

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

    fn stored_words(&self) -> ApiResult<Vec<StoredWord>> {
        self.as_words().stored_words()
    }
}

impl Core {
    /// `Core` as the host of `ryn-stats`.
    pub(crate) fn as_stats(&self) -> &dyn StatsHost {
        self
    }

    /// The year of the card of `library` today, and true if the user closed that card.
    /// `None` outside the season.
    pub fn review_season(&self, library: &LibraryId) -> ApiResult<Option<(i32, bool)>> {
        self.as_stats().review_season(library)
    }
}

/// A core over a temporary home, with a clock that a test moves on.
#[cfg(test)]
#[path = "stats_support_tests.rs"]
mod support;

/// The facts of a library are counted again when the reader closes, if Stats counted
/// that library before (`recount_kept_facts` of `dyn ryn_stats::StatsHost`).
#[cfg(test)]
#[path = "stats_kept_tests.rs"]
mod kept;

#[cfg(all(test, any(target_os = "macos", target_os = "linux")))]
#[path = "stats_speed_tests.rs"]
mod speed;
