//! The area trait `StatsCalls` of [`ryn_api::Backend`] for [`Core`].

use crate::*;

impl StatsCalls for Core {
    fn reading_stats(&self, query: &ryn_api::StatsQuery) -> ApiResult<ryn_api::ReadingStats> {
        self.as_stats().reading_stats_of(query)
    }

    fn year_review(
        &self,
        query: &ryn_api::StatsQuery,
        year: i32,
    ) -> ApiResult<ryn_api::YearReview> {
        self.as_stats().year_review_of(query, year)
    }

    fn year_review_card(
        &self,
        library: &ryn_api::LibraryId,
    ) -> ApiResult<Option<ryn_api::ReviewTeaser>> {
        self.as_stats().year_review_card_of(library)
    }

    fn close_year_review_card(&self, library: &ryn_api::LibraryId, year: i32) -> ApiResult<()> {
        self.as_stats().close_year_review_card_of(library, year)
    }
}
