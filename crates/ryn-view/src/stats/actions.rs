//! The backend calls of Reading stats and year in review.

use ryn_api::{ApiResult, Backend, LibraryId, ReadingStats, ReviewTeaser, YearReview};

use super::{StatsRequest, StoryRequest};

/// Counts the figures of Stats.
pub fn load_stats(backend: &dyn Backend, request: &StatsRequest) -> ApiResult<ReadingStats> {
    backend.reading_stats(&request.query)
}

/// Reads the cards of the story of a year.
pub fn open_story(backend: &dyn Backend, request: &StoryRequest) -> ApiResult<YearReview> {
    backend.year_review(&request.query, request.year)
}

/// Reads the card of `library`. The backend decides the season.
pub fn load_review_card(
    backend: &dyn Backend,
    library: &LibraryId,
) -> ApiResult<Option<ReviewTeaser>> {
    backend.year_review_card(library)
}

/// Closes the card of `year` of `library` for the season.
pub fn close_review_card(backend: &dyn Backend, library: &LibraryId, year: i32) -> ApiResult<()> {
    backend.close_year_review_card(library, year)
}
