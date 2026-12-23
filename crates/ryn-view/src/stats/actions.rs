use ryn_api::{ApiResult, Backend, LibraryId, ReadingStats, ReviewTeaser, YearReview};

use super::{StatsRequest, StoryRequest};

pub fn load_stats(backend: &dyn Backend, request: &StatsRequest) -> ApiResult<ReadingStats> {
    backend.reading_stats(&request.query)
}

pub fn open_story(backend: &dyn Backend, request: &StoryRequest) -> ApiResult<YearReview> {
    backend.year_review(&request.query, request.year)
}

pub fn load_review_card(
    backend: &dyn Backend,
    library: &LibraryId,
) -> ApiResult<Option<ReviewTeaser>> {
    backend.year_review_card(library)
}

pub fn close_review_card(backend: &dyn Backend, library: &LibraryId, year: i32) -> ApiResult<()> {
    backend.close_year_review_card(library, year)
}
