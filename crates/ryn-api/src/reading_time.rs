//! The time left to read, at the reading speed of the user, and the time that an average
//! reader takes for a book. `docs/reading/time.md` gives the model.

use serde::{Deserialize, Serialize};

use crate::{BookDetail, ReadingStatus};

/// The time to read the rest of a chapter and the rest of the book from a reading
/// position, for the line under the pages of the reader: "18 min left in chapter".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TimeLeft {
    /// The time to the next entry of the table of contents, or to the end of the
    /// chapter file if the book has no table of contents. `None` if the backend does not
    /// know.
    pub chapter_seconds: Option<u64>,
    pub book_seconds: Option<u64>,
    /// The reading speed that the times use, in words per minute. 0 if the backend does
    /// not know.
    pub words_per_minute: u32,
}

/// The words of one page, for a book without a page count: the estimate of the page count
/// from a word count (`ryn_formats::estimate_pages`), and the time of a book without a word
/// count ([`average_reader_seconds`]).
pub const WORDS_PER_PAGE: u64 = 250;

/// The speed without a history, in words per minute.
pub const DEFAULT_WORDS_PER_MINUTE: f64 = 250.0;
/// The default speed counts as this many minutes of reading in the average, so a short
/// history moves the speed a little and a long one decides it.
pub const DEFAULT_WEIGHT_MINUTES: f64 = 10.0;
/// The speed of a comic without a history, in pages per minute (`docs/reading/comics.md`).
pub const DEFAULT_PAGES_PER_MINUTE: f64 = 2.0;
/// The reading speed in words per minute: the measured words and time, averaged with the
/// default speed weighted as [`DEFAULT_WEIGHT_MINUTES`] of reading.
pub fn words_per_minute(sample_words: u64, sample_seconds: u64) -> f64 {
    (sample_words as f64 + DEFAULT_WORDS_PER_MINUTE * DEFAULT_WEIGHT_MINUTES)
        / (sample_seconds as f64 / 60.0 + DEFAULT_WEIGHT_MINUTES)
}

/// The reading speed of comics in pages per minute: the measured pages and time, averaged
/// with the default speed weighted as [`DEFAULT_WEIGHT_MINUTES`] of reading.
pub fn pages_per_minute(sample_pages: u64, sample_seconds: u64) -> f64 {
    (sample_pages as f64 + DEFAULT_PAGES_PER_MINUTE * DEFAULT_WEIGHT_MINUTES)
        / (sample_seconds as f64 / 60.0 + DEFAULT_WEIGHT_MINUTES)
}

/// The seconds to read the rest of a comic: its pages that are not read yet, at `ppm`.
/// `None` for a finished comic.
pub fn comic_time_left(detail: &BookDetail, ppm: f64) -> Option<u64> {
    let percent = detail.row.percent_read.unwrap_or(0.0);
    if detail.row.status == Some(ReadingStatus::Read) || percent >= 100.0 {
        return None;
    }
    let pages = detail.page_count? as f64;
    let rest = (pages * (100.0 - percent as f64) / 100.0).round();
    Some((rest * 60.0 / ppm).ceil() as u64)
}

/// The seconds to read `words` at `wpm`, rounded up.
pub fn seconds_for(words: u64, wpm: f64) -> u64 {
    (words as f64 * 60.0 / wpm).ceil() as u64
}

/// The seconds that an average reader takes for a whole book: its words at
/// [`DEFAULT_WORDS_PER_MINUTE`], or its pages of [`WORDS_PER_PAGE`] words if
/// it has no word count. A comic counts its pages at [`DEFAULT_PAGES_PER_MINUTE`]. A book
/// without words and without pages gives 0. Year in review adds it for each book finished:
/// a book finished twice adds its time twice.
pub fn average_reader_seconds(words: Option<u64>, pages: Option<u32>, comic: bool) -> u64 {
    let pages = u64::from(pages.unwrap_or(0));
    if comic {
        return (pages as f64 * 60.0 / DEFAULT_PAGES_PER_MINUTE).ceil() as u64;
    }
    let words = match words.filter(|w| *w > 0) {
        Some(words) => words,
        None => pages.saturating_mul(WORDS_PER_PAGE),
    };
    seconds_for(words, DEFAULT_WORDS_PER_MINUTE)
}

/// The time to read the rest of a book, for the book screen: the word count of the book
/// (`docs/features.md` row 6) times the share not read yet (`100 − percent read`), at
/// `wpm`, the speed of the library. If the book has no word count, the estimate of the
/// device ([`BookDetail::rest_of_book_estimate_seconds`]). `None` for a finished book.
pub fn book_time_left(detail: &BookDetail, wpm: f64) -> Option<u64> {
    let percent = detail.row.percent_read.unwrap_or(0.0);
    if detail.row.status == Some(ReadingStatus::Read) || percent >= 100.0 {
        return None;
    }
    match detail.word_count {
        Some(words) => {
            let rest = (words as f64 * (100.0 - percent as f64) / 100.0).round() as u64;
            Some(seconds_for(rest, wpm))
        }
        None => detail.rest_of_book_estimate_seconds,
    }
}

#[cfg(test)]
#[path = "reading_time_tests.rs"]
mod tests;
