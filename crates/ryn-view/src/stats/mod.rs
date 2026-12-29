pub mod actions;
pub mod card;
pub mod nav;
mod story_cards;

pub use card::*;
pub use nav::*;
pub use story_cards::*;

use std::time::Duration;

use ryn_api::{
    Day, ReadingStats, ReviewBook, ReviewCard, ReviewTeaser, StatsBar, StatsQuery, StatsRange,
    StatsScope, Timestamp, TopEntry, TopLists, YearReview,
};

use crate::asks::Asks;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TopOrder {
    #[default]
    ByTime,
    ByBooks,
}

pub const HOLD_TIME: Duration = Duration::from_millis(300);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoryPlay {
    pub playing: bool,
    pub held: bool,
    pub shown: Duration,
}

impl Default for StoryPlay {
    fn default() -> StoryPlay {
        StoryPlay {
            playing: true,
            held: false,
            shown: Duration::ZERO,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Music {
    Plays,
    Paused,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StoryState {
    pub year: i32,
    pub review: Option<YearReview>,
    pub index: usize,
    pub seq: u64,
    pub play: StoryPlay,
}

impl StoryState {
    pub fn runs(&self) -> bool {
        self.sounds() && !self.is_last()
    }

    fn sounds(&self) -> bool {
        self.play.playing && !self.play.held && self.count() > 0
    }

    pub fn advance(&mut self, elapsed: Duration) -> bool {
        if !self.runs() {
            return false;
        }
        self.play.shown = self.play.shown.saturating_add(elapsed);
        self.play.shown >= self.card_time() && self.forward()
    }

    pub fn card_time(&self) -> Duration {
        self.card().as_ref().map_or(CARD_TIME, card_time)
    }

    pub fn fill(&self, segment: usize) -> f32 {
        match segment.cmp(&self.index) {
            std::cmp::Ordering::Less => 1.0,
            std::cmp::Ordering::Greater => 0.0,
            std::cmp::Ordering::Equal if self.is_last() => 1.0,
            std::cmp::Ordering::Equal => {
                (self.play.shown.as_secs_f32() / self.card_time().as_secs_f32()).clamp(0.0, 1.0)
            }
        }
    }

    pub fn toggle_play(&mut self) {
        self.play.playing = !self.play.playing;
    }

    pub fn hold(&mut self) {
        self.play.held = true;
    }

    pub fn release(&mut self, held_for: Duration) -> bool {
        self.play.held = false;
        held_for < HOLD_TIME
    }

    /// Not `runs`: the music keeps playing on the last card, until the story closes.
    pub fn music(&self, muted: bool) -> Music {
        if self.sounds() && !muted {
            Music::Plays
        } else {
            Music::Paused
        }
    }

    pub fn cards(&self) -> Vec<StoryCard<'_>> {
        self.review.as_ref().map_or_else(Vec::new, story_cards)
    }

    pub fn count(&self) -> usize {
        self.cards().len()
    }

    pub fn card(&self) -> Option<StoryCard<'_>> {
        self.cards().get(self.index).copied()
    }

    pub fn forward(&mut self) -> bool {
        if self.index + 1 < self.count() {
            self.index += 1;
            self.play.shown = Duration::ZERO;
            true
        } else {
            false
        }
    }

    pub fn back(&mut self) -> bool {
        if self.index > 0 {
            self.index -= 1;
            self.play.shown = Duration::ZERO;
            true
        } else {
            false
        }
    }

    pub fn is_last(&self) -> bool {
        self.count() > 0 && self.index + 1 == self.count()
    }

    pub fn image_card(&self) -> Option<&ReviewCard> {
        self.review
            .as_ref()?
            .cards
            .iter()
            .find(|c| matches!(c, ReviewCard::Summary { .. }))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct StatsRequest {
    pub query: StatsQuery,
    pub turn: u64,
    pub kept_shows: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StoryRequest {
    pub query: StatsQuery,
    pub year: i32,
    pub seq: u64,
}

impl StoryRequest {
    /// One library, never all: two libraries can hold the same book, and each card would show it
    /// twice.
    pub fn new(year: i32, library: &ryn_api::LibraryId) -> Self {
        Self {
            query: StatsQuery {
                scope: StatsScope::Library(library.clone()),
                range: StatsRange::Year,
                day: None,
                zone: None,
                years_of: None,
            },
            year,
            seq: 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatsApplied {
    Stale,
    Shown,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct StatsState {
    pub range: StatsRange,
    /// `None`: today.
    pub day: Option<Day>,
    pub all: bool,
    pub order: TopOrder,
    pub stats: Option<ReadingStats>,
    shown_query: Option<StatsQuery>,
    pub stale: bool,
    pub kept: Vec<(StatsQuery, ReadingStats)>,
    pub story: Option<StoryState>,
    pub card: Option<ReviewTeaser>,
    /// A reply that was asked before the close is stored still says that the card is open.
    closed_cards: Vec<(ryn_api::LibraryId, i32)>,
    pub counts_asked: Asks,
    pub(crate) stories_asked: Asks,
    pub back_tile: Option<usize>,
}

pub const KEPT_COUNTS: usize = 16;

impl StatsState {
    pub fn kept(&self, query: &StatsQuery) -> Option<&ReadingStats> {
        self.kept.iter().find(|(q, _)| q == query).map(|(_, s)| s)
    }

    pub fn keep(&mut self, query: StatsQuery, stats: ReadingStats) {
        self.kept.retain(|(q, _)| *q != query);
        self.kept.push((query, stats));
        if self.kept.len() > KEPT_COUNTS {
            self.kept.remove(0);
        }
    }

    pub fn query(&self, library: Option<&ryn_api::LibraryId>) -> Option<StatsQuery> {
        let scope = match (self.all, library) {
            (true, _) => StatsScope::All,
            (false, Some(id)) => StatsScope::Library(id.clone()),
            (false, None) => return None,
        };
        Some(StatsQuery {
            scope,
            range: self.range,
            day: self.day,
            zone: None,
            years_of: if self.all { library.cloned() } else { None },
        })
    }

    pub fn choose_scope(&mut self, all: bool) -> bool {
        let changed = self.all != all;
        self.all = all;
        changed
    }

    pub fn choose_range(&mut self, range: StatsRange) {
        if self.range != range {
            self.range = range;
            self.day = self.stats.as_ref().and_then(ReadingStats::day_to_hold);
        }
    }

    pub fn step(&mut self, forward: bool) {
        let to = self
            .stats
            .as_ref()
            .and_then(|s| if forward { s.next } else { s.previous });
        if let Some(day) = to {
            self.day = Some(day);
        }
    }

    pub fn today_shows(&self) -> bool {
        self.stats.as_ref().is_some_and(|s| {
            s.range != StatsRange::AllTime && !(s.first..=s.last).contains(&s.today)
        })
    }

    pub fn is_of_another_day(&self, now: Timestamp) -> bool {
        self.stats
            .as_ref()
            .is_some_and(|s| s.today.days_from_epoch() != now.local_day(ryn_api::local_offset))
    }

    pub fn go_today(&mut self) {
        self.day = None;
    }

    pub fn top<'a>(&self, lists: &'a TopLists) -> &'a [TopEntry] {
        match self.order {
            TopOrder::ByTime => &lists.by_time,
            TopOrder::ByBooks => &lists.by_books,
        }
    }

    pub fn open_story(&mut self, year: i32) -> u64 {
        let seq = self.stories_asked.ask();
        self.story = Some(StoryState {
            year,
            review: None,
            index: 0,
            seq,
            play: StoryPlay::default(),
        });
        seq
    }

    pub fn begin_story(
        &mut self,
        year: i32,
        library: Option<&ryn_api::LibraryId>,
    ) -> Option<StoryRequest> {
        let mut request = StoryRequest::new(year, library?);
        request.seq = self.open_story(year);
        Some(request)
    }

    pub fn load_request(&mut self, library: Option<&ryn_api::LibraryId>) -> Option<StatsRequest> {
        let query = self.query(library)?;
        let kept = self.kept(&query).cloned();
        let kept_shows = kept.is_some();
        if let Some(kept) = kept {
            self.stats = Some(kept);
            self.shown_query = Some(query.clone());
            self.stale = true;
        }
        Some(StatsRequest {
            query,
            turn: self.counts_asked.ask(),
            kept_shows,
        })
    }

    pub fn apply_stats(&mut self, stats: ReadingStats, request: StatsRequest) -> StatsApplied {
        self.keep(request.query.clone(), stats.clone());
        if !self.counts_asked.is_latest(request.turn) {
            return StatsApplied::Stale;
        }
        self.stats = Some(stats);
        self.shown_query = Some(request.query);
        self.stale = false;
        StatsApplied::Shown
    }

    pub fn fail_count(&mut self, request: &StatsRequest) {
        let asked = &request.query;
        let answers = self
            .shown_query
            .as_ref()
            .is_some_and(|q| q.scope == asked.scope && q.years_of == asked.years_of);
        if self.counts_asked.is_latest(request.turn) && !answers {
            self.stats = None;
        }
    }

    pub fn story_closes_card(&self, year: i32) -> bool {
        self.shown_card().is_some_and(|card| card.year == year)
    }

    pub fn shown_card(&self) -> Option<&ReviewTeaser> {
        self.card.as_ref().filter(|card| !card.closed)
    }

    pub fn season_card(&self) -> Option<&ReviewTeaser> {
        self.card.as_ref()
    }

    pub fn apply_story(&mut self, review: YearReview, asked: &StoryRequest) {
        if let Some(story) = self
            .story
            .as_mut()
            .filter(|s| s.seq == asked.seq && s.year == asked.year)
        {
            story.review = Some(review);
        }
    }

    pub fn apply_review_card(&mut self, library: &ryn_api::LibraryId, card: Option<ReviewTeaser>) {
        self.card = card;
        if let Some(card) = &mut self.card {
            card.closed |= self
                .closed_cards
                .iter()
                .any(|(of, year)| of == library && *year == card.year);
        }
    }

    pub fn close_card(&mut self, library: &ryn_api::LibraryId) -> Option<i32> {
        let card = self.card.as_mut().filter(|card| !card.closed)?;
        card.closed = true;
        self.closed_cards.push((library.clone(), card.year));
        Some(card.year)
    }
}

pub fn month_name(month: u8) -> &'static str {
    ryn_api::text_units::joined(match month.clamp(1, 12) {
        1 => ryn_text::text!("stats-month-1"),
        2 => ryn_text::text!("stats-month-2"),
        3 => ryn_text::text!("stats-month-3"),
        4 => ryn_text::text!("stats-month-4"),
        5 => ryn_text::text!("stats-month-5"),
        6 => ryn_text::text!("stats-month-6"),
        7 => ryn_text::text!("stats-month-7"),
        8 => ryn_text::text!("stats-month-8"),
        9 => ryn_text::text!("stats-month-9"),
        10 => ryn_text::text!("stats-month-10"),
        11 => ryn_text::text!("stats-month-11"),
        _ => ryn_text::text!("stats-month-12"),
    })
}

/// Not [`month_name`]: Polish writes a month in a date in the genitive ("maja") and a month alone
/// in the nominative ("maj").
pub fn month_alone(month: u8) -> &'static str {
    match month.clamp(1, 12) {
        1 => ryn_text::text!("stats-month-alone-1"),
        2 => ryn_text::text!("stats-month-alone-2"),
        3 => ryn_text::text!("stats-month-alone-3"),
        4 => ryn_text::text!("stats-month-alone-4"),
        5 => ryn_text::text!("stats-month-alone-5"),
        6 => ryn_text::text!("stats-month-alone-6"),
        7 => ryn_text::text!("stats-month-alone-7"),
        8 => ryn_text::text!("stats-month-alone-8"),
        9 => ryn_text::text!("stats-month-alone-9"),
        10 => ryn_text::text!("stats-month-alone-10"),
        11 => ryn_text::text!("stats-month-alone-11"),
        _ => ryn_text::text!("stats-month-alone-12"),
    }
}

fn month_index(month: u8) -> Option<usize> {
    usize::from(month).checked_sub(1).filter(|i| *i < 12)
}

pub fn month_short(month: u8) -> &'static str {
    ryn_api::text_units::joined(match month.clamp(1, 12) {
        1 => ryn_text::text!("stats-month-short-1"),
        2 => ryn_text::text!("stats-month-short-2"),
        3 => ryn_text::text!("stats-month-short-3"),
        4 => ryn_text::text!("stats-month-short-4"),
        5 => ryn_text::text!("stats-month-short-5"),
        6 => ryn_text::text!("stats-month-short-6"),
        7 => ryn_text::text!("stats-month-short-7"),
        8 => ryn_text::text!("stats-month-short-8"),
        9 => ryn_text::text!("stats-month-short-9"),
        10 => ryn_text::text!("stats-month-short-10"),
        11 => ryn_text::text!("stats-month-short-11"),
        _ => ryn_text::text!("stats-month-short-12"),
    })
}

pub fn month_letter(month: u8) -> &'static str {
    match month.clamp(1, 12) {
        1 => ryn_text::text!("stats-month-letter-1"),
        2 => ryn_text::text!("stats-month-letter-2"),
        3 => ryn_text::text!("stats-month-letter-3"),
        4 => ryn_text::text!("stats-month-letter-4"),
        5 => ryn_text::text!("stats-month-letter-5"),
        6 => ryn_text::text!("stats-month-letter-6"),
        7 => ryn_text::text!("stats-month-letter-7"),
        8 => ryn_text::text!("stats-month-letter-8"),
        9 => ryn_text::text!("stats-month-letter-9"),
        10 => ryn_text::text!("stats-month-letter-10"),
        11 => ryn_text::text!("stats-month-letter-11"),
        _ => ryn_text::text!("stats-month-letter-12"),
    }
}

/// 0 is Monday.
fn weekday_short(index: usize) -> &'static str {
    match index {
        0 => ryn_text::text!("stats-weekday-short-0"),
        1 => ryn_text::text!("stats-weekday-short-1"),
        2 => ryn_text::text!("stats-weekday-short-2"),
        3 => ryn_text::text!("stats-weekday-short-3"),
        4 => ryn_text::text!("stats-weekday-short-4"),
        5 => ryn_text::text!("stats-weekday-short-5"),
        _ => ryn_text::text!("stats-weekday-short-6"),
    }
}

pub fn day_month(day: Day) -> String {
    format!("{}\u{a0}{}", day.day, month_short(day.month))
}

pub fn day_month_year(day: Day) -> String {
    format!(
        "{}\u{a0}{}\u{a0}{}",
        day.day,
        month_short(day.month),
        day.year
    )
}

pub fn day_month_long(day: Day) -> String {
    format!("{}\u{a0}{}", day.day, month_name(day.month))
}

pub fn day_month_year_long(day: Day) -> String {
    format!("{}\u{a0}{}", day_month_long(day), day.year)
}

pub fn hours_minutes(seconds: u64) -> String {
    let minutes = seconds / 60;
    let (h, m) = (minutes / 60, minutes % 60);
    if h >= 100 {
        ryn_text::text!(
            "stats-time-hours",
            hours = crate::state::grouped(seconds.saturating_add(1800) / 3600)
        )
    } else if h == 0 {
        ryn_text::text!("stats-time-minutes", minutes = m)
    } else if m == 0 {
        ryn_text::text!("stats-time-hours", hours = h.to_string())
    } else {
        ryn_text::text!("stats-time-hours-minutes", hours = h, minutes = m)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoryTime {
    Minutes(u64),
    Hours(u64),
}

impl StoryTime {
    pub fn short(self) -> String {
        match self {
            StoryTime::Minutes(m) => ryn_text::text!("stats-time-minutes", minutes = m),
            StoryTime::Hours(h) => {
                ryn_text::text!("stats-time-hours", hours = crate::state::grouped(h))
            }
        }
    }

    pub fn words(self) -> String {
        match self {
            StoryTime::Minutes(m) => ryn_text::text!("stats-minutes", count = m),
            StoryTime::Hours(h) => {
                ryn_text::text!("stats-hours", count = h, shown = crate::state::grouped(h))
            }
        }
    }
}

pub fn story_time(seconds: u64) -> Option<StoryTime> {
    match (seconds / 3600, seconds / 60) {
        (0, 0) => None,
        (0, m) => Some(StoryTime::Minutes(m)),
        (h, _) => Some(StoryTime::Hours(h)),
    }
}

pub fn books(n: u32) -> String {
    ryn_text::text!("stats-books", count = n)
}

pub fn days(n: u32) -> String {
    ryn_text::text!("stats-days", count = n)
}

/// GPUI breaks a line before a dash, so a word joiner (U+2060) holds the dash of a range of days.
pub fn range_title(stats: &ReadingStats) -> String {
    let (a, b) = (stats.first, stats.last);
    match stats.range {
        StatsRange::Week if a.month == b.month => {
            format!(
                "{}\u{2060}–{}\u{a0}{}\u{a0}{}",
                a.day,
                b.day,
                month_name(b.month),
                b.year
            )
        }
        StatsRange::Week if a.year == b.year => {
            format!(
                "{} – {}\u{a0}{}",
                day_month_long(a),
                day_month_long(b),
                b.year
            )
        }
        StatsRange::Week => format!(
            "{}\u{a0}{} – {}\u{a0}{}",
            day_month_long(a),
            a.year,
            day_month_long(b),
            b.year
        ),
        StatsRange::Month => ryn_api::text_units::joined_text(&ryn_text::text!(
            "stats-month-title",
            month = month_alone(a.month),
            year = a.year.to_string()
        )),
        StatsRange::Year => a.year.to_string(),
        StatsRange::AllTime => ryn_text::text!("stats-rules-all-time").to_owned(),
    }
}

pub fn range_sub(stats: &ReadingStats) -> String {
    let (a, b) = (stats.first, stats.last);
    match stats.range {
        StatsRange::Week if (a..=b).contains(&stats.today) => {
            ryn_text::text!("stats-rules-this-week").to_owned()
        }
        StatsRange::Week if (a.plus(7)..=b.plus(7)).contains(&stats.today) => {
            ryn_text::text!("stats-rules-last-week").to_owned()
        }
        StatsRange::Week => ryn_text::text!("stats-rules-monday-to-sunday").to_owned(),
        StatsRange::Month => format!("1\u{2060}–{}\u{a0}{}", b.day, month_name(b.month)),
        StatsRange::Year => ryn_text::text!("stats-rules-january-to-december").to_owned(),
        StatsRange::AllTime => ryn_api::text_units::joined_text(&ryn_text::text!(
            "stats-since-month",
            month = month_name(a.month),
            year = a.year.to_string()
        )),
    }
}

pub fn average(stats: &ReadingStats) -> Option<String> {
    let seconds = stats.average_seconds?;
    let time = if (1..60).contains(&seconds) {
        ryn_text::text!("stats-rules-under-1-min").to_owned()
    } else {
        hours_minutes(seconds)
    };
    Some(match stats.range {
        StatsRange::Week | StatsRange::Month => ryn_text::text!("stats-daily-average", time = time),
        StatsRange::Year | StatsRange::AllTime => {
            ryn_text::text!("stats-monthly-average", time = time)
        }
    })
}

pub const ALL_TIME_PLACES: usize = 12;

pub fn time_chart(stats: &ReadingStats) -> (Vec<u64>, Vec<String>) {
    let mut values: Vec<u64> = stats.bars.iter().map(|b| b.seconds).collect();
    let mut labels = bar_labels(stats.range, &stats.bars);
    if stats.range == StatsRange::AllTime && values.len() < ALL_TIME_PLACES {
        values.resize(ALL_TIME_PLACES, 0);
        labels.resize(ALL_TIME_PLACES, String::new());
    }
    (values, labels)
}

pub fn bar_labels(range: StatsRange, bars: &[StatsBar]) -> Vec<String> {
    bars.iter()
        .enumerate()
        .map(|(i, bar)| {
            let d = bar.first;
            match range {
                StatsRange::Week => {
                    format!("{}\u{a0}{}", weekday_short(usize::from(d.weekday())), d.day)
                }
                StatsRange::Month => {
                    if d.day == 1 || d.day % 5 == 0 {
                        d.day.to_string()
                    } else {
                        String::new()
                    }
                }
                StatsRange::Year => month_short(d.month).to_owned(),
                StatsRange::AllTime => {
                    if i == 0 && d.month != 1 {
                        format!("{}\u{a0}{}", month_short(d.month), d.year)
                    } else if d.month == 1 {
                        d.year.to_string()
                    } else {
                        String::new()
                    }
                }
            }
        })
        .collect()
}

fn before_name(stats: &ReadingStats) -> String {
    let p = stats.first.plus(-1);
    match stats.range {
        StatsRange::Week => ryn_text::text!("stats-rules-the-week-before").to_owned(),
        StatsRange::Month => ryn_text::text!("stats-in-month", month = month_name(p.month)),
        StatsRange::Year => ryn_api::text_units::joined_text(&ryn_text::text!(
            "stats-in-year",
            year = p.year.to_string()
        )),
        StatsRange::AllTime => String::new(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Figure {
    pub label: &'static str,
    pub value: String,
    pub star: bool,
    pub line: String,
}

pub fn figures(stats: &ReadingStats) -> Vec<Figure> {
    let n = stats.finished_count;
    let finished_line = match (stats.range, stats.finished_before) {
        (StatsRange::AllTime, _) if n > 0 => ryn_api::text_units::joined_text(&ryn_text::text!(
            "stats-since-year",
            year = stats.first.year.to_string()
        )),
        (StatsRange::AllTime, _) => ryn_text::text!("stats-rules-none-yet").to_owned(),
        (_, Some(before)) if n > before => {
            ryn_text::text!("stats-up-from", before = before, when = before_name(stats))
        }
        (_, Some(before)) if n < before => {
            ryn_text::text!(
                "stats-down-from",
                before = before,
                when = before_name(stats)
            )
        }
        (_, Some(_)) if n == 0 => {
            ryn_text::text!("stats-none-this", range = range_key(stats.range))
        }
        (_, _) => ryn_text::text!("stats-as-many-as", when = before_name(stats)),
    };
    let pages_line = if n == 0 {
        ryn_text::text!("stats-rules-no-books-finished").to_owned()
    } else if stats.counted_books == n {
        ryn_text::text!("stats-words", words = words(stats.words))
    } else if stats.counted_books > 0 {
        ryn_text::text!(
            "stats-words-in",
            words = words(stats.words),
            counted = stats.counted_books,
            books = books(n)
        )
    } else if stats.paged_books == n {
        ryn_text::text!("stats-in-books", books = books(n))
    } else {
        ryn_text::text!(
            "stats-in-some-books",
            paged = stats.paged_books,
            books = books(n)
        )
    };
    let streak_line = match stats.longest_streak {
        Some(s) if stats.range == StatsRange::AllTime || s.days > 1 => ryn_text::text!(
            "stats-longest-span",
            days = days(s.days),
            span = span(s.first, s.last, stats.range == StatsRange::AllTime)
        ),
        Some(s) => ryn_text::text!("stats-longest", days = days(s.days)),
        None if stats.current_streak == 0 => {
            ryn_text::text!("stats-rules-read-5-minutes-start-one").to_owned()
        }
        None => ryn_text::text!("stats-longest-none", range = range_key(stats.range)),
    };
    vec![
        Figure {
            label: ryn_text::text!("stats-rules-books-finished"),
            value: crate::state::grouped(u64::from(n)),
            star: false,
            line: finished_line,
        },
        Figure {
            label: ryn_text::text!("stats-rules-pages-read"),
            value: crate::state::grouped(stats.pages),
            star: false,
            line: pages_line,
        },
        Figure {
            label: ryn_text::text!("stats-rules-streak"),
            value: days(stats.current_streak),
            star: false,
            line: streak_line,
        },
        match stats.words_per_minute {
            Some(wpm) => Figure {
                label: ryn_text::text!("stats-rules-reading-speed"),
                value: wpm.to_string(),
                star: false,
                line: ryn_text::text!("stats-rules-words-per-minute").to_owned(),
            },
            None => Figure {
                label: ryn_text::text!("stats-rules-reading-speed"),
                value: "—".to_owned(),
                star: false,
                line: ryn_text::text!("stats-not-enough", range = range_key(stats.range)),
            },
        },
        match stats.average_rating {
            Some(avg) => Figure {
                label: ryn_text::text!("stats-rules-average-rating"),
                value: format!("{avg:.1}"),
                star: true,
                line: ryn_text::text!("stats-rated", books = books(stats.rated_books)),
            },
            None => Figure {
                label: ryn_text::text!("stats-rules-average-rating"),
                value: "—".to_owned(),
                star: false,
                line: ryn_text::text!("stats-rules-no-books-rated").to_owned(),
            },
        },
    ]
}

fn range_key(range: StatsRange) -> &'static str {
    match range {
        StatsRange::Week => "week",
        StatsRange::Month => "month",
        StatsRange::Year => "year",
        StatsRange::AllTime => "all",
    }
}

pub fn no_finished_text(range: StatsRange) -> String {
    ryn_text::text!("stats-no-finished", range = range_key(range))
}

pub fn no_reading_text(range: StatsRange) -> String {
    match range {
        StatsRange::AllTime => ryn_text::text!("stats-rules-no-reading-app-yet").to_owned(),
        r => ryn_text::text!("stats-no-reading", range = range_key(r)),
    }
}

pub fn empty_chart_text(stats: &ReadingStats) -> String {
    if stats.range == StatsRange::AllTime && stats.undated_seconds >= 60 {
        return ryn_text::text!(
            "stats-undated-only",
            undated = hours_minutes(stats.undated_seconds)
        );
    }
    no_reading_text(stats.range)
}

pub fn reader_label_shows(stats: &ReadingStats) -> bool {
    !(stats.range == StatsRange::AllTime && stats.undated_seconds >= 60)
}

pub fn span(a: Day, b: Day, with_year: bool) -> String {
    let year = if with_year {
        format!("\u{a0}{}", b.year)
    } else {
        String::new()
    };
    if a.month == b.month && a.year == b.year {
        format!(
            "{}\u{2060}–{}\u{a0}{}{year}",
            a.day,
            b.day,
            month_short(b.month)
        )
    } else {
        format!("{} – {}{year}", day_month(a), day_month(b))
    }
}

pub fn words(n: u64) -> String {
    if n >= 1_000_000 {
        let tenths = n.saturating_add(50_000) / 100_000;
        if tenths.is_multiple_of(10) {
            ryn_text::text!("stats-million", value = (tenths / 10).to_string())
        } else {
            ryn_text::text!(
                "stats-million",
                value = format!("{}.{}", tenths / 10, tenths % 10)
            )
        }
    } else if n >= 1000 {
        crate::state::grouped((n + 500) / 1000 * 1000)
    } else {
        n.to_string()
    }
}

pub fn finished_date(range: StatsRange, day: Day) -> String {
    match range {
        StatsRange::Week | StatsRange::Month => {
            ryn_text::text!("stats-finished-on", date = day_month(day))
        }
        StatsRange::Year => day_month(day),
        StatsRange::AllTime => day_month_year(day),
    }
}

pub const FINISHED_TILES: usize = 14;

pub fn finished_shown(stats: &ReadingStats, columns: usize) -> usize {
    stats
        .finished
        .len()
        .min(FINISHED_TILES)
        .min(columns.max(1).saturating_mul(2))
}

pub fn all_finished(stats: &ReadingStats, columns: usize) -> Option<String> {
    let shown = u32::try_from(finished_shown(stats, columns)).unwrap_or(u32::MAX);
    (stats.finished_count > shown).then(|| ryn_text::text!("stats-all-finished-books").to_owned())
}

pub fn hour_name(hour: u8) -> String {
    match hour {
        0 => ryn_text::text!("stats-rules-12-am").to_owned(),
        1..=11 => ryn_text::text!("stats-hour-am", hour = hour),
        12 => ryn_text::text!("stats-rules-12-pm").to_owned(),
        _ => ryn_text::text!("stats-hour-pm", hour = hour - 12),
    }
}

pub fn hour_labels() -> Vec<String> {
    (0..24u8)
        .map(|h| {
            if h % 6 == 0 {
                hour_name(h)
            } else {
                String::new()
            }
        })
        .collect()
}

pub fn weekday_labels() -> Vec<String> {
    (0..7).map(|i| weekday_short(i).to_owned()).collect()
}

pub fn hour_caption(stats: &ReadingStats) -> Option<String> {
    stats
        .busiest_hour
        .map(|h| ryn_text::text!("stats-most-at", hour = hour_name(h)))
}

pub fn weekday_caption(stats: &ReadingStats) -> Option<String> {
    stats
        .busiest_weekday
        .filter(|d| *d < 7)
        .map(|d| ryn_text::text!("stats-most-on", weekday = d))
}

pub fn top_value(entry: &TopEntry) -> (String, String) {
    (hours_minutes(entry.seconds), books(entry.books))
}

pub fn undated_note(stats: &ReadingStats) -> Option<String> {
    if stats.undated_seconds < 60 {
        return None;
    }
    match stats.range {
        StatsRange::AllTime if stats.seconds == 0 => None,
        StatsRange::AllTime => Some(ryn_text::text!(
            "stats-undated",
            dated = hours_minutes(stats.seconds),
            undated = hours_minutes(stats.undated_seconds)
        )),
        _ if stats.seconds == 0 => Some(ryn_text::text!("stats-undated-elsewhere").to_owned()),
        _ => None,
    }
}

pub fn total_time(stats: &ReadingStats) -> String {
    hours_minutes(stats.total_seconds)
}

pub fn card_line(card: &ReviewTeaser) -> String {
    let mut parts = Vec::new();
    if card.finished > 0 {
        parts.push(books(card.finished));
    }
    if let Some(time) = story_time(card.seconds) {
        parts.push(ryn_text::text!(
            "stats-card-time-average",
            time = time.words()
        ));
    }
    if card.top_author.is_some() {
        parts.push(ryn_text::text!("stats-rules-your-top-author").to_owned());
    }
    let list = match parts.len() {
        0 => String::new(),
        1 => parts[0].clone(),
        n => ryn_text::text!(
            "stats-list-and",
            rest = ryn_text::join_list(&parts[..n - 1]),
            last = parts[n - 1].as_str()
        ),
    };
    if list.is_empty() {
        ryn_text::text!("stats-rules-short-story-year").to_owned()
    } else {
        ryn_text::text!("stats-card-line", list = list)
    }
}

pub fn year_label(year: i32) -> String {
    ryn_text::text!("stats-year-label", year = year.to_string())
}

pub fn year_title(year: i32) -> String {
    ryn_text::text!("stats-year-title", year = year.to_string())
}

pub fn row_stack(card: &ReviewTeaser) -> Vec<&ReviewBook> {
    card.covers.iter().rev().collect()
}

pub fn row_line(card: &ReviewTeaser) -> String {
    if card.finished == 0 {
        return ryn_text::text!("window-year-review-line-see").to_owned();
    }
    ryn_text::text!("window-year-review-line", count = card.finished)
}

pub fn row_description(card: &ReviewTeaser) -> String {
    if card.finished == 0 {
        return ryn_text::text!("window-place-year-review-description").to_owned();
    }
    ryn_text::text!(
        "window-place-year-review-description-books",
        count = card.finished
    )
}

pub fn card_place(index: usize, count: usize) -> String {
    ryn_text::text!("stats-card-place", index = index + 1, count = count)
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CardText {
    pub kicker: String,
    pub big: Option<String>,
    pub headline: String,
    pub line: Option<String>,
}

pub fn on_accent(index: usize, card: &StoryCard<'_>) -> bool {
    match card {
        StoryCard::Review(ReviewCard::Summary { .. }) => false,
        StoryCard::Review(ReviewCard::MostHighlighted { .. }) => true,
        _ => index.is_multiple_of(2),
    }
}

pub fn card_text(year: i32, card: &ReviewCard) -> CardText {
    match card {
        ReviewCard::Totals {
            seconds,
            finished,
            pages,
            ..
        } => {
            let time = story_time(*seconds);
            let (big, headline) = match time {
                Some(StoryTime::Hours(hours)) => (
                    crate::state::grouped(hours),
                    if hours == 1 {
                        ryn_text::text!("stats-rules-hour-of-reading")
                    } else {
                        ryn_text::text!("stats-rules-hours-of-reading")
                    },
                ),
                Some(StoryTime::Minutes(minutes)) => (
                    minutes.to_string(),
                    ryn_text::text!("stats-rules-minutes-of-reading"),
                ),
                None => (
                    finished.to_string(),
                    if *finished == 1 {
                        ryn_text::text!("stats-rules-book-finished")
                    } else {
                        ryn_text::text!("stats-rules-books-finished-2")
                    },
                ),
            };
            let line = if time.is_some() {
                let shown = crate::state::grouped(u64::from(*finished));
                Some(if *pages > 0 {
                    ryn_text::text!(
                        "stats-totals-average-pages",
                        books = *finished,
                        shown = shown,
                        count = *pages,
                        pages = crate::state::grouped(*pages)
                    )
                } else {
                    ryn_text::text!("stats-totals-average", books = *finished, shown = shown)
                })
            } else if *pages > 0 {
                Some(ryn_text::text!(
                    "stats-totals-pages",
                    count = *pages,
                    pages = crate::state::grouped(*pages)
                ))
            } else {
                None
            };
            CardText {
                kicker: ryn_text::text!("stats-review-kicker", year = year.to_string()),
                big: Some(big),
                headline: headline.to_owned(),
                line,
            }
        }
        ReviewCard::FirstLast { .. } => CardText {
            kicker: ryn_text::text!("stats-rules-from-january-to-december").to_owned(),
            big: None,
            headline: ryn_text::text!("stats-rules-first-book-last").to_owned(),
            line: None,
        },
        ReviewCard::TopAuthor {
            name,
            seconds,
            books: n,
            ..
        } => CardText {
            kicker: ryn_text::text!("stats-rules-your-top-author-2").to_owned(),
            big: None,
            headline: name.clone(),
            line: Some(match story_time(*seconds) {
                Some(time) => {
                    ryn_text::text!("stats-author-average", time = time.words(), books = *n)
                }
                None => ryn_text::text!("stats-author-finished", books = *n),
            }),
        },
        ReviewCard::TopGenre {
            name,
            share,
            books: n,
            seconds,
            ..
        } => CardText {
            kicker: ryn_text::text!("stats-rules-your-top-genre").to_owned(),
            big: None,
            headline: name.clone(),
            line: Some(match (*seconds > 0, *n > 0) {
                (true, true) => {
                    ryn_text::text!("stats-genre-average", share = *share, books = books(*n))
                }
                (true, false) => ryn_text::text!("stats-genre-average-time", share = *share),
                (false, _) => ryn_text::text!("stats-genre-finished", share = *share),
            }),
        },
        ReviewCard::LongestBook { book, pages } => CardText {
            kicker: ryn_text::text!("stats-rules-your-longest-book").to_owned(),
            big: Some(crate::state::grouped(u64::from(*pages))),
            headline: ryn_text::text!("stats-longest-book-pages", title = book.title.as_str()),
            line: None,
        },
        ReviewCard::FastestFinish {
            book,
            days: n,
            started,
            pages,
        } => {
            let finished = book.finished.unwrap_or(*started);
            let when = if *n == 1 {
                ryn_text::text!("stats-fastest-on", date = day_month_long(finished))
            } else if started.year != finished.year {
                ryn_text::text!(
                    "stats-fastest-from-to",
                    from = day_month_year_long(*started),
                    to = day_month_long(finished)
                )
            } else if started.month == finished.month {
                ryn_text::text!(
                    "stats-fastest-from-to",
                    from = started.day.to_string(),
                    to = day_month_long(finished)
                )
            } else {
                ryn_text::text!(
                    "stats-fastest-from-to",
                    from = day_month_long(*started),
                    to = day_month_long(finished)
                )
            };
            CardText {
                kicker: ryn_text::text!("stats-rules-your-fastest-finish").to_owned(),
                big: Some(n.to_string()),
                headline: ryn_text::text!(
                    "stats-fastest-headline",
                    days = *n,
                    title = book.title.as_str()
                ),
                line: Some(match pages {
                    Some(p) => ryn_text::text!(
                        "stats-fastest-pages",
                        pages = crate::state::grouped(u64::from(*p)),
                        when = when
                    ),
                    None => ryn_text::text!("stats-fastest-read", when = when),
                }),
            }
        }
        ReviewCard::HighestRated {
            book,
            rating,
            others,
            ..
        } => {
            let stars = stars_text(*rating);
            CardText {
                kicker: ryn_text::text!("stats-rules-your-highest-rated").to_owned(),
                big: None,
                headline: book.title.clone(),
                line: Some(match others {
                    0 => stars,
                    n => ryn_text::text!(
                        "stats-rated-others",
                        stars = stars,
                        count = *n,
                        rating = star_count(*rating)
                    ),
                }),
            }
        }
        ReviewCard::MostHighlighted { book, quote, .. } => CardText {
            kicker: ryn_text::text!("stats-words-stayed-kicker").to_owned(),
            big: None,
            headline: ryn_text::quoted(quote),
            line: Some(match book.authors.first() {
                Some(author) => ryn_text::text!(
                    "stats-words-stayed-book",
                    title = book.title.as_str(),
                    author = author.as_str()
                ),
                None => ryn_text::text!("stats-words-stayed-title", title = book.title.as_str()),
            }),
        },
        ReviewCard::LongestStreak { streak } => CardText {
            kicker: ryn_text::text!("stats-rules-your-longest-streak").to_owned(),
            big: Some(streak.days.to_string()),
            headline: ryn_text::text!("stats-rules-days-in-a-row").to_owned(),
            line: Some(ryn_text::text!(
                "stats-streak-line",
                from = if streak.first.month == streak.last.month {
                    streak.first.day.to_string()
                } else {
                    day_month_long(streak.first)
                },
                to = day_month_long(streak.last)
            )),
        },
        ReviewCard::When {
            busiest_month,
            month_seconds,
            favourite_hour,
            ..
        } => {
            let hour = hour_name(*favourite_hour);
            let index = month_index(*busiest_month);
            let month = index.and_then(|i| month_seconds.get(i));
            let (headline, line) = match month {
                Some(seconds) => (
                    ryn_text::text!("stats-busiest-month", month = month_name(*busiest_month)),
                    Some(ryn_text::text!(
                        "stats-busiest-line-reader",
                        time = story_time(*seconds)
                            .unwrap_or(StoryTime::Minutes(1))
                            .words(),
                        hour = hour.as_str()
                    )),
                ),
                None => (
                    ryn_text::text!("stats-read-most-at", hour = hour.as_str()),
                    None,
                ),
            };
            CardText {
                kicker: ryn_text::text!("stats-rules-when-you-read").to_owned(),
                big: None,
                headline,
                line,
            }
        }
        ReviewCard::WordsSaved {
            count,
            first,
            first_book,
            ..
        } => CardText {
            kicker: ryn_text::text!("stats-rules-my-words").to_owned(),
            big: Some(count.to_string()),
            headline: if *count == 1 {
                ryn_text::text!("stats-rules-word-you-saved").to_owned()
            } else {
                ryn_text::text!("stats-rules-words-you-saved").to_owned()
            },
            line: Some(match first_book {
                Some(title) => ryn_text::text!(
                    "stats-first-word-in",
                    word = first.as_str(),
                    title = title.as_str()
                ),
                None => ryn_text::text!("stats-first-word", word = first.as_str()),
            }),
        },
        ReviewCard::Summary { .. } => CardText {
            kicker: ryn_text::text!("stats-review-kicker", year = year.to_string()),
            big: None,
            headline: ryn_text::text!("stats-rules-year-one-card").to_owned(),
            line: None,
        },
    }
}

pub fn stars_text(rating: u8) -> String {
    crate::book::rating_stars(rating)
}

fn star_count(rating: u8) -> String {
    use ryn_api::rating::{Part, split};
    match split(rating) {
        (full, Part::None) => ryn_text::text!("stats-stars", count = full),
        (full, Part::Quarter) => ryn_text::text!("stats-stars-quarter", full = full),
        (full, Part::Half) => ryn_text::text!("stats-stars-half", full = full),
        (full, Part::ThreeQuarters) => ryn_text::text!("stats-stars-three-quarters", full = full),
    }
}

pub fn summary_figures(card: &ReviewCard) -> Vec<(String, &'static str)> {
    let ReviewCard::Summary {
        seconds,
        finished,
        pages,
        longest_streak,
        top_author,
        top_genre,
        ..
    } = card
    else {
        return Vec::new();
    };
    let mut out = Vec::new();
    if let Some(time) = story_time(*seconds) {
        out.push((time.short(), ryn_text::text!("stats-summary-average")));
    }
    out.push((
        crate::state::grouped(u64::from(*finished)),
        ryn_text::text!("stats-rules-books-finished-2"),
    ));
    if *pages > 0 {
        out.push((
            crate::state::grouped(*pages),
            ryn_text::text!("stats-summary-pages"),
        ));
    }
    if let Some(days_) = longest_streak.filter(|d| *d >= 2) {
        out.push((days(days_), ryn_text::text!("stats-rules-longest-streak")));
    }
    if let Some(author) = top_author {
        out.push((author.clone(), ryn_text::text!("stats-rules-top-author")));
    }
    if let Some(genre) = top_genre {
        out.push((genre.clone(), ryn_text::text!("stats-rules-top-genre")));
    }
    out
}

pub fn image_name(year: i32) -> String {
    ryn_text::text!("stats-image-name", year = year.to_string())
}

pub fn period_spoken(stats: &ReadingStats) -> String {
    ryn_text::text!(
        "stats-period-spoken",
        title = range_title(stats),
        sub = range_sub(stats)
    )
}

pub fn summary_spoken(stats: &ReadingStats) -> String {
    ryn_text::text!(
        "stats-summary-spoken",
        time = time_spoken(stats.total_seconds),
        books = stats.finished_count,
        pages = stats.pages,
        shown = crate::state::grouped(stats.pages)
    )
}

pub fn step_spoken(range: StatsRange, forward: bool) -> &'static str {
    match (range, forward) {
        (StatsRange::Week, false) => ryn_text::text!("stats-screen-previous-week"),
        (StatsRange::Month, false) => ryn_text::text!("stats-screen-previous-month"),
        (StatsRange::Year, false) => ryn_text::text!("stats-screen-previous-year"),
        (StatsRange::AllTime, false) => ryn_text::text!("stats-screen-previous"),
        (StatsRange::Week, true) => ryn_text::text!("stats-screen-next-week"),
        (StatsRange::Month, true) => ryn_text::text!("stats-screen-next-month"),
        (StatsRange::Year, true) => ryn_text::text!("stats-screen-next-year"),
        (StatsRange::AllTime, true) => ryn_text::text!("stats-screen-next"),
    }
}

pub fn period_status_spoken(stats: &ReadingStats) -> String {
    ryn_text::text!(
        "stats-period-status-spoken",
        period = period_spoken(stats),
        summary = summary_spoken(stats)
    )
}

fn sentences(parts: Vec<String>) -> String {
    let sentences = parts
        .into_iter()
        .map(|p| p.trim().to_owned())
        .filter(|p| !p.is_empty())
        .map(|p| {
            if p.ends_with(['.', '!', '?', ':', '…']) {
                p
            } else {
                ryn_text::text!("stats-spoken-sentence", text = p.as_str())
            }
        })
        .collect::<Vec<_>>();
    ryn_text::join_sentences(sentences)
}

fn caption_spoken(book: &CaptionedBook<'_>) -> String {
    ryn_text::text!(
        "stats-card-caption-spoken",
        title = book.title.as_str(),
        line = book.line.as_str()
    )
}

/// The card draws separate texts: Orca would read each of them, and then the whole dialog again.
pub fn card_spoken(year: i32, card: &ReviewCard, index: usize, count: usize) -> String {
    let text = card_text(year, card);
    let mut parts = vec![text.kicker];
    parts.push(match &text.big {
        Some(big) => format!("{big} {}", text.headline),
        None => text.headline.clone(),
    });
    parts.extend(text.line);
    match card_visual(card) {
        Some(CardVisual::FirstLast { first, last }) => {
            parts.push(caption_spoken(&first));
            parts.push(caption_spoken(&last));
        }
        Some(CardVisual::LongestBook(book)) => parts.push(caption_spoken(&book)),
        Some(CardVisual::Genres(bars)) => {
            parts.extend(bars.into_iter().map(|b| format!("{} {}", b.name, b.value)));
        }
        Some(CardVisual::Words(sample)) => parts.push(ryn_text::join_list(sample)),
        _ => {}
    }
    parts.extend(
        summary_figures(card)
            .into_iter()
            .map(|(value, label)| format!("{value} {label}")),
    );
    parts.push(card_place(index, count));
    sentences(parts)
}

pub fn story_card_spoken(year: i32, card: &StoryCard<'_>, index: usize, count: usize) -> String {
    let mut parts = match card {
        StoryCard::Review(card) => return card_spoken(year, card, index, count),
        StoryCard::Framing(framing) => framing_lines(*framing)
            .into_iter()
            .map(|l| l.text)
            .collect(),
        StoryCard::Authors(authors) => {
            let text = authors_text(authors);
            let mut parts = vec![text.kicker];
            parts.push(match &text.big {
                Some(big) => format!("{big} {}", text.headline),
                None => text.headline.clone(),
            });
            parts.extend(text.line);
            parts
        }
        StoryCard::Shelf(shelf) => {
            let (breath, end) = shelf_lines(shelf);
            let months: Vec<String> = shelf
                .iter()
                .filter(|m| !m.books.is_empty())
                .map(shelf_label)
                .collect();
            let mut parts = breath.to_vec();
            parts.push(ryn_text::text!(
                "stats-shelf-spoken",
                months = ryn_text::join_list(&months).as_str()
            ));
            parts.extend(end);
            parts
        }
    };
    parts.push(card_place(index, count));
    sentences(parts)
}

pub fn time_spoken(seconds: u64) -> String {
    let minutes = seconds / 60;
    let (hours, minutes) = (minutes / 60, minutes % 60);
    if hours == 0 {
        ryn_text::text!("stats-minutes", count = minutes)
    } else if minutes == 0 {
        ryn_text::text!(
            "stats-hours",
            count = hours,
            shown = crate::state::grouped(hours)
        )
    } else {
        ryn_text::text!(
            "stats-hours-minutes-spoken",
            hours = hours,
            minutes = minutes
        )
    }
}

/// Orca reads "★★★★★" as "5 ★ characters".
pub fn rating_spoken(rating: u8) -> String {
    use ryn_api::rating::{Part, split};
    match split(rating) {
        (full, Part::None) => ryn_text::text!("stats-rating-spoken", full = full, half = "no"),
        (full, Part::Half) => ryn_text::text!("stats-rating-spoken", full = full, half = "yes"),
        _ => crate::format::rating_words(Some(rating)),
    }
}

pub fn finished_spoken(title: &str, day: Day, pages: Option<u32>, rating: Option<u8>) -> String {
    let date = day_month_year_long(day);
    let rating = rating.filter(|r| *r > 0).map(rating_spoken);
    let Some(pages) = pages.filter(|p| *p > 0) else {
        return match rating {
            Some(rating) => ryn_text::text!(
                "stats-finished-rated-spoken",
                title = title,
                date = date,
                rating = rating
            ),
            None => ryn_text::text!("stats-finished-spoken", title = title, date = date),
        };
    };
    let shown = crate::state::grouped(u64::from(pages));
    match rating {
        Some(rating) => ryn_text::text!(
            "stats-finished-paged-rated-spoken",
            title = title,
            date = date,
            pages = pages,
            shown = shown,
            rating = rating
        ),
        None => ryn_text::text!(
            "stats-finished-paged-spoken",
            title = title,
            date = date,
            pages = pages,
            shown = shown
        ),
    }
}

pub fn top_spoken(place: usize, entry: &TopEntry) -> String {
    ryn_text::text!(
        "stats-top-spoken",
        place = place,
        name = entry.name.as_str(),
        time = time_spoken(entry.seconds),
        books = entry.books
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatsSections {
    pub when: bool,
    pub tops: bool,
    pub years: bool,
}

pub fn sections(stats: &ReadingStats) -> StatsSections {
    StatsSections {
        when: stats.seconds > 0,
        tops: [&stats.authors, &stats.genres, &stats.series]
            .iter()
            .any(|l| !l.by_time.is_empty()),
        years: !stats.review_years.is_empty(),
    }
}

#[cfg(test)]
#[path = "mod_panic_tests.rs"]
mod panic_tests;
#[cfg(test)]
#[path = "mod_step_spoken_tests.rs"]
mod step_spoken_tests;
#[cfg(test)]
#[path = "mod_story_play_tests.rs"]
mod story_play_tests;
#[cfg(test)]
#[path = "mod_story_scope_tests.rs"]
mod story_scope_tests;
#[cfg(test)]
#[path = "mod_tests.rs"]
pub(crate) mod tests;
