//! Reading stats and year in review: the figures of the reading of a range of days, and the
//! cards of the story of one year. `docs/reading/stats.md` gives the rules.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{BookId, BookRow, LibraryId};

/// A calendar day in the time zone of the stats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Day {
    pub year: i32,
    /// 1 to 12.
    pub month: u8,
    /// 1 to 31.
    pub day: u8,
}

impl Day {
    pub const fn new(year: i32, month: u8, day: u8) -> Day {
        Day { year, month, day }
    }

    /// The number of days since 1970-01-01 (negative before).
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

    /// The day `n` days later (earlier for a negative `n`).
    pub fn plus(self, n: i64) -> Day {
        Day::from_epoch_days(self.days_from_epoch() + n)
    }

    /// 0 for Monday to 6 for Sunday.
    pub fn weekday(self) -> u8 {
        // 1970-01-01 was a Thursday.
        ((self.days_from_epoch() + 3).rem_euclid(7)) as u8
    }

    /// The number of days of the month of this day, in the proleptic Gregorian calendar.
    /// A day of a client can have any year and any month: the count never adds to them,
    /// so it cannot overflow. A month outside 1 to 12 has 31 days (docs/security.md).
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
    /// Monday to Sunday.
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

/// The libraries that the stats add together.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StatsScope {
    Library(LibraryId),
    All,
}

/// What [`crate::calls::StatsCalls::reading_stats`] counts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatsQuery {
    pub scope: StatsScope,
    pub range: StatsRange,
    /// A day of the range. `None`: today.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day: Option<Day>,
    /// The time zone of the days, by its IANA name ("Europe/Berlin"). `None`: the time
    /// zone of the Mac that counts. The client of another Mac sends its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zone: Option<String>,
    /// In the scope [`StatsScope::All`], the library whose years [`ReadingStats::review_years`]
    /// lists: a click on a year opens the story of that library, so a year of the list never
    /// opens a story without cards. `None`: the years of the scope.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub years_of: Option<LibraryId>,
}

/// One bar of the chart of the time read: a day (Week, Month) or a month (Year, All
/// time).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatsBar {
    /// The day, or the first day of the month.
    pub first: Day,
    pub seconds: u64,
}

/// A run of days in a row with at least [`STREAK_SECONDS`] read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Streak {
    pub days: u32,
    pub first: Day,
    pub last: Day,
}

/// The time read that makes a day of a streak: 5 minutes.
pub const STREAK_SECONDS: u64 = 300;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FinishedBook {
    pub library: LibraryId,
    pub row: BookRow,
    pub finished: Day,
    /// The rating of the read in quarter stars.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rating: Option<u8>,
    /// The page count of the book, if it has one: a screen reader says the length of each
    /// book finished.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pages: Option<u32>,
}

/// One author, genre, or series of the top lists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TopEntry {
    /// The name that the library filter takes: the author, the series, or the ID of the
    /// genre (`Genre::id`).
    pub key: String,
    /// The name that the screen shows.
    pub name: String,
    pub seconds: u64,
    /// The books finished in the range.
    pub books: u32,
}

/// The top entries of one kind, in both orders.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TopLists {
    /// By time read, then by books finished. At most [`TOP_ENTRIES`].
    pub by_time: Vec<TopEntry>,
    /// By books finished, then by time read. At most [`TOP_ENTRIES`].
    pub by_books: Vec<TopEntry>,
}

pub const TOP_ENTRIES: usize = 5;

/// The most finished books that [`ReadingStats::finished`] holds.
pub const FINISHED_SHOWN: usize = 48;

/// The most covers of the summary card of year in review: distinct finished books, the latest
/// finished first: 3 rows of 9. A book read twice in the year shows once, at its latest finish.
pub const SUMMARY_COVERS: usize = 27;

/// The most covers of the card of the top author and of the card of the highest rated books:
/// distinct books, 2 rows of 6. The card of the highest rated books has its book and up to 11 other
/// books. Each book shows once.
pub const CARD_GRID_COVERS: usize = 12;

/// The figures of the reading of a range.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReadingStats {
    pub range: StatsRange,
    /// The first and the last day of the range. All time: the first day with reading data
    /// to today.
    pub first: Day,
    pub last: Day,
    /// A day of the range before and after; `None` at the edge (no range after today, no
    /// range before the first reading data).
    pub previous: Option<Day>,
    pub next: Option<Day>,
    pub today: Day,
    /// The days of the range up to today.
    pub elapsed_days: u32,
    /// The time read in the range, with a date: from the reader of Readwyn.
    pub seconds: u64,
    /// The time read of the books of the scope that has no date (a Kobo sets the time read
    /// of a book without dates). Each range gives it; only All time adds it to
    /// `total_seconds`.
    pub undated_seconds: u64,
    /// One bar for each day (Week, Month) or for each month (Year, All time). The bars of All
    /// time start at the month of the first time with a date.
    pub bars: Vec<StatsBar>,
    /// The finished reads of the range, the latest first, at most [`FINISHED_SHOWN`].
    pub finished: Vec<FinishedBook>,
    /// The finished reads of the range: a book finished twice counts twice.
    pub finished_count: u32,
    /// The finished reads of the range before. `None` for All time.
    pub finished_before: Option<u32>,
    /// The pages of the books finished in the range that have a page count, and the number
    /// of those books.
    pub pages: u64,
    pub paged_books: u32,
    /// The words of the books finished in the range that have a word count, and the number
    /// of those books.
    pub words: u64,
    pub counted_books: u32,
    /// The days in a row with at least [`STREAK_SECONDS`] read, up to today (or up to
    /// yesterday, while today has less than 5 minutes). It does not depend on the range.
    pub current_streak: u32,
    /// The longest streak inside the range, up to today.
    pub longest_streak: Option<Streak>,
    /// The reading speed (`docs/reading/time.md`) of the samples of the records that start
    /// in the range. A record of a comic has pages and no words: its time counts as time
    /// read, and its samples stay out of the speed. `None` without samples.
    pub words_per_minute: Option<u32>,
    /// The time read with a date in the range, by local hour of the day, 0 to 23.
    pub by_hour: Vec<u64>,
    /// The time read with a date in the range, by local day of the week, Monday first.
    pub by_weekday: Vec<u64>,
    /// The time read with the time without a date (All time adds `undated_seconds`).
    #[serde(default)]
    pub total_seconds: u64,
    /// The average time read for each day (Week, Month) or each month (Year, All time) up
    /// to today. `None` without time read.
    #[serde(default)]
    pub average_seconds: Option<u64>,
    /// The hour (0 to 23) and the day of the week (Monday = 0) with the most time read,
    /// the first on a tie. `None` without time read.
    #[serde(default)]
    pub busiest_hour: Option<u8>,
    #[serde(default)]
    pub busiest_weekday: Option<u8>,
    /// The time read of each book and its books finished, added to each author of the book
    /// (a book without an author, stored as "Unknown", adds to no author), its primary genre
    /// (Other is left out), and its series.
    pub authors: TopLists,
    pub genres: TopLists,
    pub series: TopLists,
    /// The average rating of the rated finished reads, in stars (1.0 to 5.0), and their
    /// number.
    pub average_rating: Option<f32>,
    pub rated_books: u32,
    /// The years with a review, the latest first.
    pub review_years: Vec<i32>,
}

impl ReadingStats {
    /// The first day to hold when the user chooses another range: the first day of this
    /// range, unless this range holds today or is All time.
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
    /// The small copy of the cover (`BookRow::thumb_path`), or the cover.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cover: Option<PathBuf>,
    /// The day the read finished, for a finished book.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finished: Option<Day>,
}

/// One card of year in review. A card without data is left out.
///
/// [`YearReview`] crosses the wire as JSON, and this enum has no variant for an unknown
/// card, so the core adds no variant of `ReviewCard`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "card", rename_all = "kebab-case")]
pub enum ReviewCard {
    /// The time of an average reader for the books finished, the books finished, and their
    /// pages, with 3 covers. It always shows.
    Totals {
        seconds: u64,
        finished: u32,
        pages: u64,
        covers: Vec<ReviewBook>,
    },
    /// The first and the last book finished in the year (at least two).
    FirstLast {
        first: ReviewBook,
        last: ReviewBook,
    },
    /// The author with the most time of an average reader, else with the most books
    /// finished. It shows if an author has a finished book.
    TopAuthor {
        name: String,
        seconds: u64,
        books: u32,
        /// Their books finished in the year, the latest first: at most [`CARD_GRID_COVERS`].
        covers: Vec<ReviewBook>,
    },
    /// The primary genre with the most time of an average reader. It shows if a primary
    /// genre has a finished book.
    TopGenre {
        name: String,
        seconds: u64,
        books: u32,
        /// The share of the time read (or of the books finished, without time), 0 to 100.
        share: u32,
        /// The top genres, this one first, at most 4.
        top: Vec<TopEntry>,
    },
    /// The finished book with the most pages.
    LongestBook {
        book: ReviewBook,
        pages: u32,
    },
    /// The finished read with the fewest days from its start to its finish, both days
    /// counted. It shows if a finished read has a start date.
    FastestFinish {
        book: ReviewBook,
        days: u32,
        started: Day,
        pages: Option<u32>,
    },
    /// The finished read with the highest rating.
    HighestRated {
        book: ReviewBook,
        /// In quarter stars.
        rating: u8,
        /// The other books with a finished read of the same rating: not `book`, and each
        /// book once.
        others: u32,
        /// The other books of `others`, the latest finished first: at most
        /// [`CARD_GRID_COVERS`] - 1, so that `book` and these fill the grid of the card.
        covers: Vec<ReviewBook>,
    },
    /// The book with the most highlights with text made in the year, and one of them. It
    /// shows if a highlight with text was made in the year.
    MostHighlighted {
        book: ReviewBook,
        highlights: u32,
        quote: String,
        made: Day,
    },
    LongestStreak {
        streak: Streak,
    },
    /// The busiest month and the favourite hour.
    When {
        /// 1 to 12.
        busiest_month: u8,
        month_seconds: Vec<u64>,
        /// 0 to 23.
        favourite_hour: u8,
        by_hour: Vec<u64>,
    },
    /// The terms saved to My Words in the year.
    WordsSaved {
        count: u32,
        /// The first term of the year and the title of its book.
        first: String,
        first_book: Option<String>,
        /// Up to 6 terms of the year, the first ones.
        sample: Vec<String>,
    },
    /// The summary that "Save as image" saves.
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

/// The story of one year.
///
/// It crosses the wire as JSON. An added field has `#[serde(default)]`: a Mac that does not
/// know it ignores it. [`ReviewCard`] gives the rule of the cards.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct YearReview {
    pub year: i32,
    pub cards: Vec<ReviewCard>,
    /// The months of the shelf of the story, January first: each month with a finished
    /// book. The view makes the card of the shelf from it. A field, not a card: a Mac that
    /// does not know the field ignores it, and a review without it has no shelf.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shelf: Vec<ShelfMonth>,
    /// The authors of the year, for the card "Authors". A field, not a card, as `shelf`.
    /// `None`: a year without an author, or a review of a core that does not count them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub authors: Option<ReviewAuthors>,
}

/// The most names of [`ReviewAuthors::names`].
pub const REVIEW_AUTHOR_NAMES: usize = 3;

/// The authors of the books read in a year, finished or not, for the card "Authors".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewAuthors {
    /// The number of the different authors. At least 1.
    pub count: u32,
    /// The authors with the most time read in the year, the most first, at most
    /// [`REVIEW_AUTHOR_NAMES`].
    pub names: Vec<String>,
}

/// The most books of one month of the shelf.
pub const SHELF_MONTH_BOOKS: usize = 10;

/// One month of the shelf of year in review.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShelfMonth {
    /// 1 to 12.
    pub month: u8,
    /// The books that mattered most of the month, at most [`SHELF_MONTH_BOOKS`]: the
    /// highest rating, then the most highlights, then the most time read. In the order of
    /// their finish, the first first, each with its finish day.
    pub books: Vec<ReviewBook>,
    /// The other books finished in the month.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub more: u32,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// Each book of `review`: of its cards and of its shelf.
pub fn each_review_book(review: &YearReview, f: &mut dyn FnMut(&ReviewBook)) {
    for card in &review.cards {
        each_book(card, f);
    }
    for month in &review.shelf {
        month.books.iter().for_each(&mut *f);
    }
}

/// [`each_review_book`], to change each book.
pub fn each_review_book_mut(review: &mut YearReview, f: &mut dyn FnMut(&mut ReviewBook)) {
    for card in &mut review.cards {
        each_book_mut(card, f);
    }
    for month in &mut review.shelf {
        month.books.iter_mut().for_each(&mut *f);
    }
}

/// The card "Your 2026 in books" of the library, in the season of year in review. The row
/// of the sidebar shows for the whole season, also after the user closed the card. Reason:
/// the row takes little room, and it is the way back to the story after the card closed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewTeaser {
    pub year: i32,
    pub seconds: u64,
    pub finished: u32,
    pub top_author: Option<String>,
    /// True if the user closed the card of this year of the library on this Mac
    /// (`Backend::close_year_review_card`): the library shows no card.
    #[serde(default)]
    pub closed: bool,
    /// The books finished last in the year, the latest first: the first [`ROW_COVERS`]
    /// covers of the summary card of the story ([`teaser_of`]), so the row and the story
    /// never disagree. A book finished twice shows once. The row of the sidebar stacks their
    /// covers, the latest in front.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub covers: Vec<ReviewBook>,
}

/// The covers of the row of the sidebar (`docs/reading/stats.md`, "The years").
pub const ROW_COVERS: usize = 3;

/// True if a year has a review: time read or a book finished.
pub fn has_review(seconds: u64, finished: u32) -> bool {
    seconds > 0 || finished > 0
}

/// The card of the library from the story of its year: the time, the books finished,
/// the top author, and the first [`ROW_COVERS`] covers of its summary card, so the card and
/// the story agree. The time is the estimate of the story: the time of an average reader.
/// `None` for a year without a review: its story has no cards. `closed`: the user closed the
/// card of the year.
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
