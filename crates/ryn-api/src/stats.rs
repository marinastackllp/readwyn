use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{BookId, BookRow, LibraryId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Day {
    pub year: i32,
    pub month: u8,
    pub day: u8,
}

impl Day {
    pub const fn new(year: i32, month: u8, day: u8) -> Day {
        Day { year, month, day }
    }

    pub fn days_from_epoch(self) -> i64 {
        // The algorithm of Howard Hinnant, "days_from_civil".
        let y = i64::from(self.year) - i64::from(self.month <= 2);
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let m = i64::from(self.month);
        let mp = (m + 9) % 12;
        let doy = (153 * mp + 2) / 5 + i64::from(self.day) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    pub fn from_epoch_days(days: i64) -> Day {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
        let year = (yoe + era * 400 + i64::from(month <= 2)) as i32;
        Day { year, month, day }
    }

    pub fn plus(self, n: i64) -> Day {
        Day::from_epoch_days(self.days_from_epoch() + n)
    }

    /// 0 for Monday to 6 for Sunday.
    pub fn weekday(self) -> u8 {
        // 1970-01-01 was a Thursday.
        ((self.days_from_epoch() + 3).rem_euclid(7)) as u8
    }

    /// A day of a client can have any year and any month. The count never adds to them, so it
    /// cannot overflow.
    pub fn days_in_month(self) -> u8 {
        match self.month {
            4 | 6 | 9 | 11 => 30,
            2 => {
                let leap = self.year % 4 == 0 && (self.year % 100 != 0 || self.year % 400 == 0);
                if leap { 29 } else { 28 }
            }
            _ => 31,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StatsRange {
    Week,
    #[default]
    Month,
    Year,
    AllTime,
}

impl StatsRange {
    pub const ALL: [StatsRange; 4] = [
        StatsRange::Week,
        StatsRange::Month,
        StatsRange::Year,
        StatsRange::AllTime,
    ];

    pub fn label(self) -> &'static str {
        match self {
            StatsRange::Week => ryn_text::text!("stats-range-week"),
            StatsRange::Month => ryn_text::text!("stats-range-month"),
            StatsRange::Year => ryn_text::text!("stats-range-year"),
            StatsRange::AllTime => ryn_text::text!("stats-range-all-time"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StatsScope {
    Library(LibraryId),
    All,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatsQuery {
    pub scope: StatsScope,
    pub range: StatsRange,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day: Option<Day>,
    /// An IANA name ("Europe/Berlin") or a POSIX rule ("PST8PDT,M3.2.0,M11.1.0"). `None`: the time
    /// zone of the Mac that counts, so the client of another Mac sends its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zone: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub years_of: Option<LibraryId>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatsBar {
    pub first: Day,
    pub seconds: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Streak {
    pub days: u32,
    pub first: Day,
    pub last: Day,
}

pub const STREAK_SECONDS: u64 = 300;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FinishedBook {
    pub library: LibraryId,
    pub row: BookRow,
    pub finished: Day,
    /// In quarter stars.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pages: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TopEntry {
    /// What the library filter takes: the author, the series, or the ID of the genre (`Genre::id`).
    pub key: String,
    pub name: String,
    pub seconds: u64,
    pub books: u32,
    /// The libraries that the count found it in, the one with the most time first.
    #[serde(default)]
    pub libraries: Vec<LibraryId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TopLists {
    pub by_time: Vec<TopEntry>,
    pub by_books: Vec<TopEntry>,
}

pub const TOP_ENTRIES: usize = 5;

pub const FINISHED_SHOWN: usize = 48;

/// 3 rows of 9.
pub const SUMMARY_COVERS: usize = 27;

/// 2 rows of 6.
pub const CARD_GRID_COVERS: usize = 12;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReadingStats {
    pub range: StatsRange,
    pub first: Day,
    pub last: Day,
    pub previous: Option<Day>,
    pub next: Option<Day>,
    pub today: Day,
    pub elapsed_days: u32,
    pub seconds: u64,
    /// A Kobo sets the time read of a book without dates. Only All time adds it to `total_seconds`.
    pub undated_seconds: u64,
    pub bars: Vec<StatsBar>,
    pub finished: Vec<FinishedBook>,
    pub finished_count: u32,
    /// The library with the most finished books of the range is first.
    #[serde(default)]
    pub finished_libraries: Vec<LibraryId>,
    pub finished_before: Option<u32>,
    pub pages: u64,
    pub paged_books: u32,
    pub words: u64,
    pub counted_books: u32,
    pub current_streak: u32,
    pub longest_streak: Option<Streak>,
    pub words_per_minute: Option<u32>,
    pub by_hour: Vec<u64>,
    pub by_weekday: Vec<u64>,
    #[serde(default)]
    pub total_seconds: u64,
    #[serde(default)]
    pub average_seconds: Option<u64>,
    #[serde(default)]
    pub busiest_hour: Option<u8>,
    #[serde(default)]
    pub busiest_weekday: Option<u8>,
    pub authors: TopLists,
    pub genres: TopLists,
    pub series: TopLists,
    /// The average is in stars (1.0 to 5.0).
    pub average_rating: Option<f32>,
    pub rated_books: u32,
    pub review_years: Vec<i32>,
}

impl ReadingStats {
    pub fn day_to_hold(&self) -> Option<Day> {
        (self.range != StatsRange::AllTime && !(self.first..=self.last).contains(&self.today))
            .then_some(self.first)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewBook {
    pub library: LibraryId,
    pub book: BookId,
    pub title: String,
    pub authors: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finished: Option<Day>,
}

/// This enum crosses the wire and has no variant for an unknown card, so add no variant. Add a
/// field with `#[serde(default)]` to [`YearReview`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "card", rename_all = "kebab-case")]
pub enum ReviewCard {
    /// `seconds` is the time of an average reader for the books finished.
    Totals {
        seconds: u64,
        finished: u32,
        pages: u64,
        covers: Vec<ReviewBook>,
    },
    FirstLast {
        first: ReviewBook,
        last: ReviewBook,
    },
    TopAuthor {
        name: String,
        seconds: u64,
        books: u32,
        covers: Vec<ReviewBook>,
    },
    TopGenre {
        name: String,
        seconds: u64,
        books: u32,
        share: u32,
        top: Vec<TopEntry>,
    },
    LongestBook {
        book: ReviewBook,
        pages: u32,
    },
    FastestFinish {
        book: ReviewBook,
        days: u32,
        started: Day,
        pages: Option<u32>,
    },
    HighestRated {
        book: ReviewBook,
        /// In quarter stars.
        rating: u8,
        others: u32,
        covers: Vec<ReviewBook>,
    },
    MostHighlighted {
        book: ReviewBook,
        highlights: u32,
        quote: String,
        made: Day,
    },
    LongestStreak {
        streak: Streak,
    },
    When {
        busiest_month: u8,
        month_seconds: Vec<u64>,
        favourite_hour: u8,
        by_hour: Vec<u64>,
    },
    WordsSaved {
        count: u32,
        first: String,
        first_book: Option<String>,
        sample: Vec<String>,
    },
    Summary {
        seconds: u64,
        finished: u32,
        pages: u64,
        longest_streak: Option<u32>,
        top_author: Option<String>,
        top_genre: Option<String>,
        covers: Vec<ReviewBook>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct YearReview {
    pub year: i32,
    pub cards: Vec<ReviewCard>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shelf: Vec<ShelfMonth>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authors: Option<ReviewAuthors>,
}

pub const REVIEW_AUTHOR_NAMES: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewAuthors {
    pub count: u32,
    pub names: Vec<String>,
}

pub const SHELF_MONTH_BOOKS: usize = 10;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShelfMonth {
    pub month: u8,
    pub books: Vec<ReviewBook>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub more: u32,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

pub fn each_review_book(review: &YearReview, f: &mut dyn FnMut(&ReviewBook)) {
    for card in &review.cards {
        each_book(card, f);
    }
    for month in &review.shelf {
        month.books.iter().for_each(&mut *f);
    }
}

pub fn each_review_book_mut(review: &mut YearReview, f: &mut dyn FnMut(&mut ReviewBook)) {
    for card in &mut review.cards {
        each_book_mut(card, f);
    }
    for month in &mut review.shelf {
        month.books.iter_mut().for_each(&mut *f);
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewTeaser {
    pub year: i32,
    pub seconds: u64,
    pub finished: u32,
    pub top_author: Option<String>,
    #[serde(default)]
    pub closed: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub covers: Vec<ReviewBook>,
}

pub const ROW_COVERS: usize = 3;

pub fn has_review(seconds: u64, finished: u32) -> bool {
    seconds > 0 || finished > 0
}

pub fn teaser_of(review: &YearReview, closed: bool) -> Option<ReviewTeaser> {
    review.cards.iter().find_map(|card| match card {
        ReviewCard::Summary {
            seconds,
            finished,
            top_author,
            covers,
            ..
        } => Some(ReviewTeaser {
            year: review.year,
            seconds: *seconds,
            finished: *finished,
            closed,
            top_author: top_author.clone(),
            covers: covers.iter().take(ROW_COVERS).cloned().collect(),
        }),
        _ => None,
    })
}

pub fn each_book(card: &ReviewCard, f: &mut dyn FnMut(&ReviewBook)) {
    use ReviewCard::*;
    match card {
        Totals { covers, .. } | TopAuthor { covers, .. } | Summary { covers, .. } => {
            covers.iter().for_each(f)
        }
        FirstLast { first, last } => {
            f(first);
            f(last);
        }
        LongestBook { book, .. } | FastestFinish { book, .. } | MostHighlighted { book, .. } => {
            f(book)
        }
        HighestRated { book, covers, .. } => {
            f(book);
            covers.iter().for_each(f);
        }
        TopGenre { .. } | LongestStreak { .. } | When { .. } | WordsSaved { .. } => {}
    }
}

pub fn each_book_mut(card: &mut ReviewCard, f: &mut dyn FnMut(&mut ReviewBook)) {
    use ReviewCard::*;
    match card {
        Totals { covers, .. } | TopAuthor { covers, .. } | Summary { covers, .. } => {
            covers.iter_mut().for_each(f)
        }
        FirstLast { first, last } => {
            f(first);
            f(last);
        }
        LongestBook { book, .. } | FastestFinish { book, .. } | MostHighlighted { book, .. } => {
            f(book)
        }
        HighestRated { book, covers, .. } => {
            f(book);
            covers.iter_mut().for_each(f);
        }
        TopGenre { .. } | LongestStreak { .. } | When { .. } | WordsSaved { .. } => {}
    }
}

#[cfg(test)]
#[path = "stats_tests.rs"]
mod tests;
