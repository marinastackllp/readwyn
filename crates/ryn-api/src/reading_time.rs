use serde::{Deserialize, Serialize};

use crate::{BookDetail, ReadingStatus};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TimeLeft {
    pub chapter_seconds: Option<u64>,
    pub book_seconds: Option<u64>,
    /// 0 if the backend does not know.
    pub words_per_minute: u32,
}

pub const WORDS_PER_PAGE: u64 = 250;

pub const DEFAULT_WORDS_PER_MINUTE: f64 = 250.0;
pub const DEFAULT_WEIGHT_MINUTES: f64 = 10.0;
pub const DEFAULT_PAGES_PER_MINUTE: f64 = 2.0;
pub fn words_per_minute(sample_words: u64, sample_seconds: u64) -> f64 {
    (sample_words as f64 + DEFAULT_WORDS_PER_MINUTE * DEFAULT_WEIGHT_MINUTES)
        / (sample_seconds as f64 / 60.0 + DEFAULT_WEIGHT_MINUTES)
}

pub fn pages_per_minute(sample_pages: u64, sample_seconds: u64) -> f64 {
    (sample_pages as f64 + DEFAULT_PAGES_PER_MINUTE * DEFAULT_WEIGHT_MINUTES)
        / (sample_seconds as f64 / 60.0 + DEFAULT_WEIGHT_MINUTES)
}

pub fn comic_time_left(detail: &BookDetail, ppm: f64) -> Option<u64> {
    let percent = detail.row.percent_read.unwrap_or(0.0);
    if detail.row.status == Some(ReadingStatus::Read) || percent >= 100.0 {
        return None;
    }
    let pages = detail.reading_pages()? as f64;
    let rest = (pages * (100.0 - percent as f64) / 100.0).round();
    Some((rest * 60.0 / ppm).ceil() as u64)
}

pub fn seconds_for(words: u64, wpm: f64) -> u64 {
    (words as f64 * 60.0 / wpm).ceil() as u64
}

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

pub fn book_time_left(detail: &BookDetail, wpm: f64) -> Option<u64> {
    let percent = detail.row.percent_read.unwrap_or(0.0);
    if detail.row.status == Some(ReadingStatus::Read) || percent >= 100.0 {
        return None;
    }
    match detail.word_count.filter(|w| *w > 0) {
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

#[cfg(test)]
#[path = "reading_time_left_tests.rs"]
mod left_tests;
