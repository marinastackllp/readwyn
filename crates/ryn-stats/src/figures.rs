//! The figures of reading stats from the reading data: pure functions over [`Facts`], so
//! the tests give fixed records and check each figure.

use std::collections::{BTreeMap, HashMap};

use ryn_api::reading_time::{average_reader_seconds, words_per_minute};
use ryn_api::{
    BookId, Day, Genre, LibraryId, STREAK_SECONDS, StatsBar, StatsRange, Streak, TOP_ENTRIES,
    Timestamp, TopEntry, TopLists,
};

use super::zone::{Zone, day_of, read_day};

/// The reading data of the libraries of a scope. Stats stores nothing new in a library: the
/// figures come from these records of the log.
#[derive(Debug, Clone, Default)]
pub struct Facts {
    pub books: Vec<FactBook>,
    pub sessions: Vec<FactSession>,
    pub reads: Vec<FactRead>,
}

/// A book with reading data. Its index in [`Facts::books`] is its key.
#[derive(Debug, Clone, PartialEq)]
pub struct FactBook {
    pub library: LibraryId,
    pub id: BookId,
    pub title: String,
    pub authors: Vec<String>,
    pub series: Option<String>,
    /// The primary genre (`docs/library/3d.md`, "Genres"). `None` for Other.
    pub genre: Option<Genre>,
    pub pages: Option<u32>,
    pub words: Option<u64>,
    /// The book is a comic: it has a comic archive (`ryn_api::BookKind::of`). The
    /// estimate of a comic counts its pages, not its words.
    pub comic: bool,
    /// The time read of the book (`books.time_spent`), with the time that a Kobo set. A Kobo
    /// sync sets it without dates. The undated part of a book is this time minus its time
    /// with a date.
    pub time_spent: u64,
}

/// One `reading_time_recorded` record: the time read in the reader of Readwyn, with its
/// start, and the samples of the reading speed. Only this time has a day and an hour.
/// Private reading (`docs/features.md` row 21) records no time, so it counts nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FactSession {
    pub book: usize,
    pub started: Timestamp,
    pub seconds: u64,
    pub sample_words: u64,
    pub sample_seconds: u64,
    /// The pages read forward in the page reader of a comic. A record with pages has no
    /// words, and the speed in words leaves it out (`docs/reading/comics.md`, "Reading time").
    pub sample_pages: u64,
}

/// A finished read (`read_set` with a finish date), with its rating. The calibre importer and
/// Goodreads also give reads, so the books finished go back many years.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FactRead {
    pub book: usize,
    pub started: Option<Timestamp>,
    pub finished: Timestamp,
    pub rating: Option<u8>,
}

/// A highlight with its date.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FactHighlight {
    pub book: usize,
    pub created: Timestamp,
    pub text: String,
}

/// A term of My Words in the scope, with its date.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FactWord {
    pub term: String,
    pub saved_at: Timestamp,
    pub book_title: Option<String>,
}

impl Facts {
    pub fn join(parts: &[&Facts]) -> Facts {
        let mut all = Facts::default();
        for part in parts {
            let base = all.books.len();
            all.books.extend(part.books.iter().cloned());
            all.sessions
                .extend(part.sessions.iter().map(|s| FactSession {
                    book: s.book + base,
                    ..*s
                }));
            all.reads.extend(part.reads.iter().map(|r| FactRead {
                book: r.book + base,
                ..*r
            }));
        }
        all.sessions.sort_by_key(|s| s.started);
        all.reads.sort_by_key(|r| r.finished);
        all
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Finish {
    pub read: usize,
    pub book: usize,
    pub day: Day,
    pub started: Option<Day>,
    pub rating: Option<u8>,
}

/// The figures of one range, with the books as indices of [`Facts::books`].
#[derive(Debug, Clone, PartialEq)]
pub struct Figures {
    pub range: StatsRange,
    pub first: Day,
    pub last: Day,
    pub previous: Option<Day>,
    pub next: Option<Day>,
    pub today: Day,
    pub elapsed_days: u32,
    pub seconds: u64,
    pub undated_seconds: u64,
    pub bars: Vec<StatsBar>,
    /// Every finished read of the range, the latest first.
    pub finished: Vec<Finish>,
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
    /// The time read with the time without a date (All time only).
    pub total_seconds: u64,
    /// The average time read for each day (Week, Month) or each month (Year, All time) up
    /// to today. `None` without time read.
    pub average_seconds: Option<u64>,
    /// The hour and the weekday (Monday = 0) with the most time; the first on a tie.
    /// `None` without time read.
    pub busiest_hour: Option<u8>,
    pub busiest_weekday: Option<u8>,
    pub authors: TopLists,
    pub genres: TopLists,
    pub series: TopLists,
    pub average_rating: Option<f32>,
    pub rated_books: u32,
    pub review_years: Vec<i32>,
}

/// A part of a session inside one hour of one local day.
#[derive(Debug, Clone, Copy)]
struct Piece {
    day: i64,
    hour: u8,
    seconds: u64,
}

/// The parts of a session: its seconds from its start, cut at each local hour and at each
/// change of the clock. The time read is taken as one stretch from the start of the
/// record, so a record across midnight or across an hour splits into the two days or the
/// two hours. A part after a change of the clock takes the new offset, so no part falls into
/// an hour that the clock skips (02:00 to 03:00 in Berlin on the last Sunday of March). An
/// hour that comes twice gets both parts: in Santiago, the clock goes back from 24:00 to
/// 23:00, and the time stays on the Saturday.
fn pieces(zone: &dyn Zone, session: &FactSession, out: &mut Vec<Piece>) {
    out.clear();
    let mut utc = session.started.0.div_euclid(1000);
    // The cache caps a record at `MAX_SECONDS`, so the seconds fit in an `i64`.
    let mut left = session.seconds as i64;
    let mut change = zone.next_change(utc);
    while left > 0 {
        if change.is_some_and(|c| c <= utc) {
            change = zone.next_change(utc);
        }
        let local = utc + zone.offset(utc);
        let next_hour = (local.div_euclid(3600) + 1) * 3600;
        let mut take = left.min(next_hour - local);
        if let Some(c) = change {
            take = take.min(c - utc);
        }
        out.push(Piece {
            day: local.div_euclid(86_400),
            hour: (local.rem_euclid(86_400) / 3600) as u8,
            seconds: take as u64,
        });
        utc += take;
        left -= take;
    }
}

/// The index of the largest value, the first on a tie; `None` if all are 0.
pub(crate) fn busiest(values: &[u64]) -> Option<u8> {
    let max = *values.iter().max()?;
    if max == 0 {
        return None;
    }
    // The lists have one value for each hour or weekday.
    values.iter().position(|v| *v == max).map(|i| i as u8)
}

pub(crate) fn day_count(days: i64) -> u32 {
    u32::try_from(days.max(0)).unwrap_or(u32::MAX)
}

/// The first and the last year that the figures count. The day of a range comes from a
/// client (`StatsQuery::day`, the year of `Backend::year_review`). A day outside these
/// years is clamped to them: the calendar arithmetic of `Day` overflows near the ends of
/// `i32`, and the bars of a range must stay few. `docs/security.md` gives the rule.
pub(crate) const FIRST_YEAR: i32 = 1;
/// See [`FIRST_YEAR`].
pub(crate) const LAST_YEAR: i32 = 9999;

/// `day` with its year clamped to [`FIRST_YEAR`]..=[`LAST_YEAR`], its month to 1..=12,
/// and its day to 1..=31 (the ranges of [`Day`]). A day in range stays as it is.
pub(crate) fn plausible(day: Day) -> Day {
    if day.year < FIRST_YEAR {
        return Day::new(FIRST_YEAR, 1, 1);
    }
    if day.year > LAST_YEAR {
        return Day::new(LAST_YEAR, 12, 31);
    }
    Day::new(day.year, day.month.clamp(1, 12), day.day.clamp(1, 31))
}

/// The first and last day of the range of `kind` that holds `day`.
pub(crate) fn span(kind: StatsRange, day: Day) -> (Day, Day) {
    match kind {
        StatsRange::Week => {
            let first = day.plus(-i64::from(day.weekday()));
            (first, first.plus(6))
        }
        StatsRange::Month => (
            Day::new(day.year, day.month, 1),
            Day::new(day.year, day.month, day.days_in_month()),
        ),
        StatsRange::Year => (Day::new(day.year, 1, 1), Day::new(day.year, 12, 31)),
        StatsRange::AllTime => (day, day),
    }
}

/// The time read on each local day, by epoch day, over every session.
pub(crate) fn daily(zone: &dyn Zone, facts: &Facts) -> BTreeMap<i64, u64> {
    let mut days = BTreeMap::new();
    let mut parts = Vec::new();
    for session in &facts.sessions {
        pieces(zone, session, &mut parts);
        for piece in &parts {
            *days.entry(piece.day).or_insert(0) += piece.seconds;
        }
    }
    days
}

/// The years with a review: a finished read or time read in the year. Past years, and
/// the year of today in December.
pub(crate) fn review_years(
    zone: &dyn Zone,
    facts: &Facts,
    days: &BTreeMap<i64, u64>,
    today: Day,
) -> Vec<i32> {
    let mut years: Vec<i32> = days
        .iter()
        .filter(|(_, s)| **s > 0)
        .map(|(d, _)| Day::from_epoch_days(*d).year)
        .chain(facts.reads.iter().map(|r| read_day(zone, r.finished).year))
        .filter(|y| *y < today.year || (*y == today.year && today.month == 12))
        .collect();
    years.sort_unstable_by(|a, b| b.cmp(a));
    years.dedup();
    years
}

fn streaks_in(days: &BTreeMap<i64, u64>, first: i64, last: i64) -> Option<Streak> {
    let mut best: Option<(i64, i64)> = None;
    let mut run: Option<i64> = None;
    for d in first..=last + 1 {
        let read = d <= last && days.get(&d).copied().unwrap_or(0) >= STREAK_SECONDS;
        match (read, run) {
            (true, None) => run = Some(d),
            (false, Some(start)) => {
                if best.is_none_or(|(a, b)| d - 1 - start > b - a) {
                    best = Some((start, d - 1));
                }
                run = None;
            }
            _ => {}
        }
    }
    best.map(|(a, b)| Streak {
        days: (b - a + 1) as u32,
        first: Day::from_epoch_days(a),
        last: Day::from_epoch_days(b),
    })
}

fn current_streak(days: &BTreeMap<i64, u64>, today: i64) -> u32 {
    let read = |d: i64| days.get(&d).copied().unwrap_or(0) >= STREAK_SECONDS;
    let mut d = if read(today) { today } else { today - 1 };
    let mut n = 0;
    while read(d) {
        n += 1;
        d -= 1;
    }
    n
}

/// An author, a genre, or a series with its time and its books.
#[derive(Default)]
struct Tally {
    name: String,
    seconds: u64,
    books: u32,
}

/// The tallies of the authors, the genres, and the series of the books of a range.
#[derive(Default)]
struct Tallies {
    authors: HashMap<String, Tally>,
    genres: HashMap<String, Tally>,
    series: HashMap<String, Tally>,
}

impl Tallies {
    /// Adds `seconds` and `finished` reads of `book` to each of its authors, its primary
    /// genre (Other is left out: [`FactBook::genre`]), and its series. In the figures,
    /// `seconds` is the time of the book with a date in the range; All time takes the book
    /// total.
    fn add(&mut self, book: &FactBook, seconds: u64, finished: u32) {
        let add = |map: &mut HashMap<String, Tally>, key: &str, name: &str| {
            let t = map.entry(key.to_owned()).or_insert_with(|| Tally {
                name: name.to_owned(),
                ..Tally::default()
            });
            t.seconds = t.seconds.saturating_add(seconds);
            t.books = t.books.saturating_add(finished);
        };
        // "Unknown" is the stored name of a book without an author: no author to add to.
        for author in book
            .authors
            .iter()
            .filter(|a| !ryn_store::is_unknown_author(a))
        {
            add(&mut self.authors, author, author);
        }
        if let Some(genre) = book.genre {
            add(&mut self.genres, genre.id(), genre.label());
        }
        if let Some(name) = &book.series {
            add(&mut self.series, name, name);
        }
    }
}

/// The time that an average reader takes for the finished reads of a range, and the
/// authors and the genres by that time: the time of the story of year in review. Reason: a
/// user who reads on a Kobo or on paper reads little time in the reader of Readwyn, and a
/// story of "5 minutes" for 8 books says nothing about the year. The totals, the top author,
/// the top genre, the summary, and the card of the library use this time. The top author
/// and the top genre rank by it, then by the books finished, so only the authors and the
/// genres of the books finished take part.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Estimate {
    pub seconds: u64,
    pub authors: TopLists,
    pub genres: TopLists,
}

/// The estimate of `finished`: each read adds the time of an average reader for its book
/// (`average_reader_seconds`), so a book finished twice counts twice.
pub(crate) fn estimate(facts: &Facts, finished: &[Finish]) -> Estimate {
    let mut seconds: u64 = 0;
    let mut per_book: BTreeMap<usize, (u64, u32)> = BTreeMap::new();
    for finish in finished {
        let book = &facts.books[finish.book];
        let read = average_reader_seconds(book.words, book.pages, book.comic);
        seconds = seconds.saturating_add(read);
        let entry = per_book.entry(finish.book).or_default();
        entry.0 = entry.0.saturating_add(read);
        entry.1 = entry.1.saturating_add(1);
    }
    let mut tallies = Tallies::default();
    for (i, (read, done)) in per_book {
        tallies.add(&facts.books[i], read, done);
    }
    Estimate {
        seconds,
        authors: top_lists(tallies.authors),
        genres: top_lists(tallies.genres),
    }
}

fn top_lists(tallies: HashMap<String, Tally>) -> TopLists {
    let entries: Vec<TopEntry> = tallies
        .into_iter()
        .filter(|(_, t)| t.seconds > 0 || t.books > 0)
        .map(|(key, t)| TopEntry {
            key,
            name: t.name,
            seconds: t.seconds,
            books: t.books,
        })
        .collect();
    let mut by_time = entries.clone();
    by_time.sort_by(|a, b| {
        b.seconds
            .cmp(&a.seconds)
            .then(b.books.cmp(&a.books))
            .then(a.name.cmp(&b.name))
    });
    by_time.truncate(TOP_ENTRIES);
    let mut by_books: Vec<TopEntry> = entries.into_iter().filter(|e| e.books > 0).collect();
    by_books.sort_by(|a, b| {
        b.books
            .cmp(&a.books)
            .then(b.seconds.cmp(&a.seconds))
            .then(a.name.cmp(&b.name))
    });
    by_books.truncate(TOP_ENTRIES);
    TopLists { by_time, by_books }
}

/// The finished reads whose day is in `first..=last`, the latest first.
fn finishes(zone: &dyn Zone, facts: &Facts, first: Day, last: Day) -> Vec<Finish> {
    let mut out: Vec<Finish> = facts
        .reads
        .iter()
        .enumerate()
        .filter_map(|(i, r)| {
            let day = read_day(zone, r.finished);
            (first..=last).contains(&day).then(|| Finish {
                read: i,
                book: r.book,
                day,
                started: r.started.map(|s| read_day(zone, s)),
                rating: r.rating,
            })
        })
        .collect();
    out.sort_by(|a, b| {
        b.day.cmp(&a.day).then(
            facts.reads[b.read]
                .finished
                .cmp(&facts.reads[a.read].finished),
        )
    });
    out
}

/// The figures of the range of `kind` that holds `day`, with `today` the day of now.
pub fn figures(zone: &dyn Zone, facts: &Facts, kind: StatsRange, day: Day, today: Day) -> Figures {
    let day = plausible(day);
    let days = daily(zone, facts);
    let first_data = days
        .iter()
        .find(|(_, s)| **s > 0)
        .map(|(d, _)| Day::from_epoch_days(*d))
        .into_iter()
        .chain(facts.reads.iter().map(|r| read_day(zone, r.finished)))
        .min();
    // All time runs from the first day with reading data, which comes from the log (also
    // records of another device or a sync service). Its ends are clamped to the years of
    // `plausible`, as the day of the other ranges is, so that the loops over its days and
    // its months stay bounded. `docs/security.md` gives the rule.
    let (first, last) = match kind {
        StatsRange::AllTime => (
            plausible(first_data.unwrap_or(today).min(today)),
            plausible(today),
        ),
        _ => span(kind, day),
    };
    let previous = match kind {
        StatsRange::AllTime => None,
        _ => {
            let before = first.plus(-1);
            first_data.filter(|f| *f <= before).map(|_| before)
        }
    };
    let next = (kind != StatsRange::AllTime && last < today).then(|| last.plus(1));
    let (lo, hi) = (first.days_from_epoch(), last.days_from_epoch());
    let elapsed_days = day_count(hi.min(today.days_from_epoch()) - lo + 1);

    // The time read of the range: the bars, the hours, the weekdays, and the books.
    let mut by_hour = vec![0u64; 24];
    let mut by_weekday = vec![0u64; 7];
    let mut book_seconds: HashMap<usize, u64> = HashMap::new();
    let mut dated_per_book: HashMap<usize, u64> = HashMap::new();
    let mut sample_words: u64 = 0;
    let mut sample_seconds: u64 = 0;
    let mut seconds: u64 = 0;
    let mut parts = Vec::new();
    for session in &facts.sessions {
        pieces(zone, session, &mut parts);
        let dated = dated_per_book.entry(session.book).or_insert(0);
        *dated = dated.saturating_add(session.seconds);
        if session.sample_pages == 0 && (first..=last).contains(&day_of(zone, session.started)) {
            sample_words = sample_words.saturating_add(session.sample_words);
            sample_seconds = sample_seconds.saturating_add(session.sample_seconds);
        }
        for piece in &parts {
            if piece.day < lo || piece.day > hi {
                continue;
            }
            seconds += piece.seconds;
            by_hour[usize::from(piece.hour)] += piece.seconds;
            by_weekday[usize::from(Day::from_epoch_days(piece.day).weekday())] += piece.seconds;
            *book_seconds.entry(session.book).or_insert(0) += piece.seconds;
        }
    }
    let bars = match kind {
        StatsRange::Week | StatsRange::Month => (lo..=hi)
            .map(|d| StatsBar {
                first: Day::from_epoch_days(d),
                seconds: days.get(&d).copied().unwrap_or(0),
            })
            .collect(),
        StatsRange::Year | StatsRange::AllTime => {
            // All time: from the month of the first time read to the month of today.
            let start = match kind {
                StatsRange::Year => first,
                _ => plausible(
                    days.iter()
                        .find(|(_, s)| **s > 0)
                        .map(|(d, _)| Day::from_epoch_days(*d))
                        .unwrap_or(today),
                ),
            };
            let mut bars = Vec::new();
            let (mut y, mut m) = (start.year, start.month);
            while (y, m) <= (last.year, last.month) {
                let month = Day::new(y, m, 1);
                let end = Day::new(y, m, month.days_in_month());
                let total = days
                    .range(month.days_from_epoch()..=end.days_from_epoch())
                    .map(|(_, s)| *s)
                    .sum();
                bars.push(StatsBar {
                    first: month,
                    seconds: total,
                });
                if m == 12 {
                    // The year after the last one that `i32` holds ends the bars.
                    let Some(next) = y.checked_add(1) else {
                        break;
                    };
                    y = next;
                    m = 1;
                } else {
                    m += 1;
                }
            }
            bars
        }
    };

    // The time of the books without a date: a Kobo sets the time read of a book, not the
    // days. All time adds it; the other ranges only give it, so that the screen can say
    // that only All time counts it (`ryn_view::stats::undated_note`).
    let undated_seconds = facts
        .books
        .iter()
        .enumerate()
        .map(|(i, b)| {
            b.time_spent
                .saturating_sub(dated_per_book.get(&i).copied().unwrap_or(0))
        })
        .fold(0, u64::saturating_add);
    if kind == StatsRange::AllTime {
        for (i, book) in facts.books.iter().enumerate() {
            let dated = book_seconds.get(&i).copied().unwrap_or(0);
            if book.time_spent > dated {
                book_seconds.insert(i, book.time_spent);
            }
        }
    }

    let finished = finishes(zone, facts, first, last);
    let finished_before = match kind {
        StatsRange::AllTime => None,
        _ => {
            let (a, b) = span(kind, first.plus(-1));
            Some(finishes(zone, facts, a, b).len() as u32)
        }
    };
    let mut pages = 0;
    let mut paged_books = 0;
    let mut words: u64 = 0;
    let mut counted_books = 0;
    let mut ratings = Vec::new();
    let mut finished_per_book: HashMap<usize, u32> = HashMap::new();
    for finish in &finished {
        let book = &facts.books[finish.book];
        if let Some(p) = book.pages.filter(|p| *p > 0) {
            pages += u64::from(p);
            paged_books += 1;
        }
        if let Some(w) = book.words.filter(|w| *w > 0) {
            words = words.saturating_add(w);
            counted_books += 1;
        }
        if let Some(r) = finish.rating.filter(|r| *r > 0) {
            ratings.push(f32::from(r));
        }
        *finished_per_book.entry(finish.book).or_insert(0) += 1;
    }
    // The reads count quarter stars; the figure counts stars.
    let average_rating = (!ratings.is_empty()).then(|| {
        ratings.iter().sum::<f32>() / ratings.len() as f32 / f32::from(ryn_api::rating::QUARTERS)
    });

    let mut tallies = Tallies::default();
    let involved: std::collections::BTreeSet<usize> = book_seconds
        .keys()
        .chain(finished_per_book.keys())
        .copied()
        .collect();
    for i in involved {
        let secs = book_seconds.get(&i).copied().unwrap_or(0);
        let done = finished_per_book.get(&i).copied().unwrap_or(0);
        tallies.add(&facts.books[i], secs, done);
    }

    let today_n = today.days_from_epoch();
    // The average divides the time of the headline: All time adds the undated time, and
    // its months run from the month of the first day with reading data to the month of
    // today, not from the first bar.
    let total_seconds = if kind == StatsRange::AllTime {
        seconds.saturating_add(undated_seconds)
    } else {
        seconds
    };
    let average_seconds = (total_seconds > 0).then(|| match kind {
        StatsRange::Week | StatsRange::Month => seconds / u64::from(elapsed_days.max(1)),
        StatsRange::Year => {
            let months = bars.iter().filter(|b| b.first <= today).count().max(1);
            seconds / months as u64
        }
        StatsRange::AllTime => {
            let months = (i64::from(today.year) - i64::from(first.year)) * 12
                + i64::from(today.month)
                - i64::from(first.month)
                + 1;
            total_seconds / months.max(1) as u64
        }
    });
    Figures {
        range: kind,
        first,
        last,
        previous,
        next,
        today,
        elapsed_days,
        seconds,
        undated_seconds,
        bars,
        finished_before,
        pages,
        paged_books,
        words,
        counted_books,
        current_streak: current_streak(&days, today_n),
        longest_streak: streaks_in(&days, lo, hi.min(today_n)),
        words_per_minute: (sample_seconds > 0)
            .then(|| words_per_minute(sample_words, sample_seconds).round() as u32),
        total_seconds,
        average_seconds,
        busiest_hour: busiest(&by_hour),
        busiest_weekday: busiest(&by_weekday),
        by_hour,
        by_weekday,
        authors: top_lists(tallies.authors),
        genres: top_lists(tallies.genres),
        series: top_lists(tallies.series),
        rated_books: ratings.len() as u32,
        average_rating,
        review_years: review_years(zone, facts, &days, today),
        finished,
    }
}

#[cfg(test)]
#[path = "figures_tests.rs"]
pub(crate) mod tests;

#[cfg(test)]
#[path = "figures_speed_tests.rs"]
mod speed;

#[cfg(test)]
#[path = "figures_joined_libraries_tests.rs"]
mod figures_joined_libraries_tests;

#[cfg(test)]
#[path = "figures_day_count_stays_in_range_tests.rs"]
mod figures_day_count_stays_in_range_tests;

#[cfg(test)]
#[path = "figures_panic_tests.rs"]
mod panic_tests;
