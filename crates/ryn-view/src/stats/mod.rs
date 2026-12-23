//! The view state of Stats and of year in review: the range, the scope, the figures that
//! the backend gave, and the words of each figure and card (`Stats.dc.html`,
//! `YearReview*.dc.html`). It counts nothing: the backend gives every figure.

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

/// A press on the card holds the story: the clock, the bar, and the music stop until the
/// pointer lets go. A press that lasts this long or longer only holds the story. A shorter
/// press is a click, and turns the card.
pub const HOLD_TIME: Duration = Duration::from_millis(300);

/// The clock of a story that plays by itself. The front end gives it the time that passed
/// ([`StoryState::advance`]): `ryn-view` has no timer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StoryPlay {
    /// False after the user paused the story with its button or its key.
    pub playing: bool,
    /// True while the user holds the card.
    pub held: bool,
    /// How long the card has shown while the clock ran.
    pub shown: Duration,
}

impl Default for StoryPlay {
    /// A story plays when it opens. Pause and play last only for the open story; the mute
    /// stays (`Appearance::story_muted`).
    fn default() -> StoryPlay {
        StoryPlay {
            playing: true,
            held: false,
            shown: Duration::ZERO,
        }
    }
}

/// What the music of the story does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Music {
    Plays,
    /// The music stops at its place: the story waits for its cards, the user paused it,
    /// holds the card, or muted the music.
    Paused,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StoryState {
    pub year: i32,
    pub review: Option<YearReview>,
    pub index: usize,
    /// The number of the story ([`StoryRequest::seq`]).
    pub seq: u64,
    pub play: StoryPlay,
}

impl StoryState {
    /// True while the clock of the card runs: the story has its cards and plays, the user
    /// does not hold the card, and the card is not the last.
    pub fn runs(&self) -> bool {
        self.sounds() && !self.is_last()
    }

    /// True while the story has its cards and plays, and the user does not hold the card:
    /// the music can play, also on the last card.
    fn sounds(&self) -> bool {
        self.play.playing && !self.play.held && self.count() > 0
    }

    /// Moves the clock of the story by `elapsed`. After the time of the card
    /// ([`card_time`]), the next card shows. Returns true if the card changed.
    pub fn advance(&mut self, elapsed: Duration) -> bool {
        if !self.runs() {
            return false;
        }
        self.play.shown = self.play.shown.saturating_add(elapsed);
        self.play.shown >= self.card_time() && self.forward()
    }

    /// The time of the card that shows ([`card_time`]).
    pub fn card_time(&self) -> Duration {
        self.card().as_ref().map_or(CARD_TIME, card_time)
    }

    /// How full the segment `segment` of the bar is, from 0 to 1: the segments before the
    /// card are full, the segment of the card fills in the time of the card, and the
    /// segments after it are empty. The segment of the last card is full: the story stops
    /// there.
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

    /// Play and pause.
    pub fn toggle_play(&mut self) {
        self.play.playing = !self.play.playing;
    }

    /// The user presses on the card: the story holds.
    pub fn hold(&mut self) {
        self.play.held = true;
    }

    /// The user lets the card go after `held_for`. Returns true if the press was shorter than
    /// [`HOLD_TIME`]: a click, which turns the card.
    pub fn release(&mut self, held_for: Duration) -> bool {
        self.play.held = false;
        held_for < HOLD_TIME
    }

    /// What the music does. `muted`: the user muted the music of the story.
    /// The story stops on the last card, but the music keeps playing there, and loops,
    /// until the story closes (the owner, 2026-12-06). The mute and a press on the card
    /// stop it on the last card too.
    pub fn music(&self, muted: bool) -> Music {
        if self.sounds() && !muted {
            Music::Plays
        } else {
            Music::Paused
        }
    }

    /// The cards of the story ([`story_cards`]).
    pub fn cards(&self) -> Vec<StoryCard<'_>> {
        self.review.as_ref().map_or_else(Vec::new, story_cards)
    }

    pub fn count(&self) -> usize {
        self.cards().len()
    }

    pub fn card(&self) -> Option<StoryCard<'_>> {
        self.cards().get(self.index).copied()
    }

    /// The next card, which starts its time. False on the last card.
    pub fn forward(&mut self) -> bool {
        if self.index + 1 < self.count() {
            self.index += 1;
            self.play.shown = Duration::ZERO;
            true
        } else {
            false
        }
    }

    /// The card before, which starts its time. False on the first card. A move back from the
    /// last card plays the story again.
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

    /// The card that the saved image of the story shows: the summary card.
    pub fn image_card(&self) -> Option<&ReviewCard> {
        self.review
            .as_ref()?
            .cards
            .iter()
            .find(|c| matches!(c, ReviewCard::Summary { .. }))
    }
}

/// What one count of Stats needs.
#[derive(Debug, Clone, PartialEq)]
pub struct StatsRequest {
    pub query: StatsQuery,
    /// The number of this count. `StatsState::apply_stats` compares it with
    /// `StatsState::counts_asked`.
    pub turn: u64,
    /// True if the figures that Stats kept for this query show now. The front end draws
    /// them before the count returns.
    pub kept_shows: bool,
}

/// What the story of one year needs.
#[derive(Debug, Clone, PartialEq)]
pub struct StoryRequest {
    pub query: StatsQuery,
    pub year: i32,
    /// The number of the story that asked ([`StatsState::open_story`]). Its cards go only
    /// to that story: a story that the user closed, or a story of another library, never
    /// takes them.
    pub seq: u64,
}

impl StoryRequest {
    /// The story of `year` of `library`. A story is always of one library. Reason: two
    /// libraries can hold the same book (for example a library and a copy of it, or two
    /// libraries that one sync service fills), and all libraries together would show each
    /// such book twice on every card.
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

/// What a count of Stats did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatsApplied {
    /// A later count started: the figures are kept, and they do not show.
    Stale,
    Shown,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct StatsState {
    pub range: StatsRange,
    /// A day of the range that shows. `None`: today.
    pub day: Option<Day>,
    pub all: bool,
    pub order: TopOrder,
    pub stats: Option<ReadingStats>,
    /// True while `stats` are figures that Stats kept, and a new count runs.
    pub stale: bool,
    /// The last figures of each query that Stats counted in this session, the latest
    /// last, at most [`KEPT_COUNTS`]. A visit of Stats or a change of range shows the kept
    /// figures of its query at once and counts again ([`StatsState::load_request`]). The new
    /// count replaces them when it returns.
    pub kept: Vec<(StatsQuery, ReadingStats)>,
    pub story: Option<StoryState>,
    /// The card of the season of the current library (`Backend::year_review_card`), also
    /// after the user closed it: the row of the sidebar shows for the whole season
    /// ([`StatsState::season_card`]), the card of the library only while it is open
    /// ([`StatsState::shown_card`]).
    pub card: Option<ReviewTeaser>,
    /// The counts. An older answer is dropped.
    pub counts_asked: Asks,
    /// The stories that opened ([`StoryRequest::seq`]).
    pub(crate) stories_asked: Asks,
    /// The tile of Books finished that opened the book screen
    /// ([`ViewState::open_book_from_stats`]). When the window goes back to Stats, the front
    /// end gives that tile the focus and takes the value.
    ///
    /// [`ViewState::open_book_from_stats`]: crate::state::ViewState::open_book_from_stats
    pub back_tile: Option<usize>,
}

/// The most queries whose figures [`StatsState::kept`] holds. The oldest goes first.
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

    /// The query of Stats. In the scope All, the years of year in review are the years of
    /// the current `library`: a year opens the story of that library.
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

    /// Chooses the scope: every library if `all`, else the current library. Returns true if
    /// it changed: the front end loads the stats again.
    pub fn choose_scope(&mut self, all: bool) -> bool {
        let changed = self.all != all;
        self.all = all;
        changed
    }

    /// Chooses a range: it holds the first day of the range that shows, or today if that
    /// range holds today.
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

    /// True if "Today" shows beside Previous and Next: the range is not All time and does not
    /// hold today. It goes to the range that holds today ([`StatsState::go_today`]). Reason:
    /// a new range holds the first day of the range that shows ([`StatsState::choose_range`]),
    /// so Week after Year 2025 shows the first week of 2025, and Next alone is a long way
    /// back.
    pub fn today_shows(&self) -> bool {
        self.stats.as_ref().is_some_and(|s| {
            s.range != StatsRange::AllTime && !(s.first..=s.last).contains(&s.today)
        })
    }

    /// True if the figures that show were counted on another day than the day of `now`: the
    /// range, "Today", and Next can be those of the day before.
    pub fn is_of_another_day(&self, now: Timestamp) -> bool {
        self.stats
            .as_ref()
            .is_some_and(|s| s.today.days_from_epoch() != now.local_day(ryn_api::local_offset))
    }

    /// "Today": the range that holds today.
    pub fn go_today(&mut self) {
        self.day = None;
    }

    pub fn top<'a>(&self, lists: &'a TopLists) -> &'a [TopEntry] {
        match self.order {
            TopOrder::ByTime => &lists.by_time,
            TopOrder::ByBooks => &lists.by_books,
        }
    }

    /// Opens the story of `year`, and returns its number. The cards of every story that
    /// opened before are stale.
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

    /// Opens the story of `year` of the current `library`, also in the scope All of Stats.
    /// Returns the request of its cards. `None` if no library is current.
    pub fn begin_story(
        &mut self,
        year: i32,
        library: Option<&ryn_api::LibraryId>,
    ) -> Option<StoryRequest> {
        let mut request = StoryRequest::new(year, library?);
        request.seq = self.open_story(year);
        Some(request)
    }

    /// Starts a count of Stats. The figures of the last count of this query show at once;
    /// the new count replaces them when it returns. If the query has no kept figures, the
    /// screen keeps the figures that showed until the count returns. `None` if the count has
    /// no scope.
    pub fn load_request(&mut self, library: Option<&ryn_api::LibraryId>) -> Option<StatsRequest> {
        let query = self.query(library)?;
        let kept = self.kept(&query).cloned();
        let kept_shows = kept.is_some();
        if let Some(kept) = kept {
            self.stats = Some(kept);
            self.stale = true;
        }
        Some(StatsRequest {
            query,
            turn: self.counts_asked.ask(),
            kept_shows,
        })
    }

    /// Keeps the figures of a count. The figures show only if no later count started.
    pub fn apply_stats(&mut self, stats: ReadingStats, request: StatsRequest) -> StatsApplied {
        self.keep(request.query, stats.clone());
        if !self.counts_asked.is_latest(request.turn) {
            return StatsApplied::Stale;
        }
        self.stats = Some(stats);
        self.stale = false;
        StatsApplied::Shown
    }

    /// True if the card of the library is for `year`. The card closes for the season once
    /// the user opens the story of that year.
    pub fn story_closes_card(&self, year: i32) -> bool {
        self.shown_card().is_some_and(|card| card.year == year)
    }

    /// The card over the library: the card of the season, if the user did not close it.
    pub fn shown_card(&self) -> Option<&ReviewTeaser> {
        self.card.as_ref().filter(|card| !card.closed)
    }

    /// The card of the row "Your 2026 in books" of the sidebar: the card of the season, open
    /// or closed. `None` outside the season (`season`, `crates/ryn-stats/src/review.rs`).
    pub fn season_card(&self) -> Option<&ReviewTeaser> {
        self.card.as_ref()
    }

    /// Gives the cards to the story that `asked`. If that story does not show, nothing
    /// changes.
    pub fn apply_story(&mut self, review: YearReview, asked: &StoryRequest) {
        if let Some(story) = self
            .story
            .as_mut()
            .filter(|s| s.seq == asked.seq && s.year == asked.year)
        {
            story.review = Some(review);
        }
    }

    pub fn apply_review_card(&mut self, card: Option<ReviewTeaser>) {
        self.card = card;
    }

    /// Takes the card off the library. The row of the sidebar stays. Returns the year that
    /// the backend must close, or `None` if no card shows.
    pub fn close_card(&mut self) -> Option<i32> {
        let card = self.card.as_mut().filter(|card| !card.closed)?;
        card.closed = true;
        Some(card.year)
    }
}

/// The name of a month in a date ("20 May 2026") and in a sentence ("Since May 2026"). A
/// month alone is [`month_alone`]: Polish writes a date in the genitive ("maja") and a
/// month alone in the nominative ("maj"). A line never breaks inside the name
/// (`ryn_api::text_units::joined`): "8月" stays whole in a date.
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

/// The name of a month alone, not in a date or a sentence: the title of a month ("May
/// 2026"), and the label of a month on the shelf of year in review ("May"). A month alone
/// and a month in a date are two messages: `stats-month-alone-1` to `stats-month-alone-12`
/// here, and `stats-month-1` to `stats-month-12` of [`month_name`]. A sentence of a
/// translation chooses its words for the form of a date: Polish "Od maja 2026".
/// `crates/ryn-view/tests/year_in_review_in_polish.rs` checks both forms.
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

/// The index of `month` in a list of the 12 months. `None` if `month` is not 1 to 12.
fn month_index(month: u8) -> Option<usize> {
    usize::from(month).checked_sub(1).filter(|i| *i < 12)
}

/// The short name of a month in a date ("20 Oct"). A line never breaks inside it
/// (`ryn_api::text_units::joined`): "8月" stays whole in a date.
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

/// The label of a month under the bars of the story card of the busiest month: "J".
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

/// The short name of weekday `index` (0 is Monday): "Mon".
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

/// "20 November 2025". The parts of a date join with no-break spaces, and a range of days
/// joins its dash to the day before it with a word joiner (U+2060): a line never breaks
/// inside "19–22 Oct".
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

/// A time of year in review in the unit that the cards show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StoryTime {
    Minutes(u64),
    Hours(u64),
}

impl StoryTime {
    /// The unit of a figure: "45 min", "1,169 h".
    pub fn short(self) -> String {
        match self {
            StoryTime::Minutes(m) => ryn_text::text!("stats-time-minutes", minutes = m),
            StoryTime::Hours(h) => {
                ryn_text::text!("stats-time-hours", hours = crate::state::grouped(h))
            }
        }
    }

    /// The word of a line: "45 minutes", "22 hours".
    pub fn words(self) -> String {
        match self {
            StoryTime::Minutes(m) => ryn_text::text!("stats-minutes", count = m),
            StoryTime::Hours(h) => {
                ryn_text::text!("stats-hours", count = h, shown = crate::state::grouped(h))
            }
        }
    }
}

/// The one rule of the time of every card of the story and of the card of the library. A
/// time of 1 hour or more shows in whole hours: the hours are cut, not rounded. A time under
/// 1 hour shows in minutes. `None` under 1 minute, so that no card shows "0 h" or "0 min":
/// the card shows the books finished instead. A figure (a bar of the top genre, the summary,
/// the big number of the totals) uses [`StoryTime::short`]: "88 h", "45 min". A line of
/// words uses [`StoryTime::words`]: "22 hours", "45 minutes".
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

/// The title of the range of the stats: "19–22 October 2026", "29 September – 5 October
/// 2026". The parts of one date join with no-break spaces (U+00A0). The dash of a range of
/// days joins the day before it with a word joiner (U+2060): GPUI breaks a line before a
/// dash. The spaces around the dash of a range of two dates stay plain spaces.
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
        // A date of the words of the language stays whole: "2026年12月".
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

/// The line of the daily average (Week, Month) or of the monthly average (Year, All time).
/// An average of more than 0 and less than 1 minute shows "under 1 min".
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

/// The least number of places in the chart of All time. A history of fewer months draws
/// each month as wide as a month of Year (`StatsYear.dc.html`), from the left, and leaves
/// the other places empty: one month does not fill the chart.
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

/// The five figure tiles (`.figs`).
///
/// - Books finished: the line compares with the range before. For All time, the line gives
///   the year of the first reading data.
/// - Pages of finished books: the name is not "Pages read", because the figure counts only
///   the pages of the finished books. The line gives the words of the books with a word
///   count, and the number of those books if a book has none.
/// - Streak: the line gives the longest streak of the range, with its days. A range without
///   a streak says "none" if a streak goes on today, else it asks for 5 minutes to start one.
/// - Reading speed and average rating: "—" without samples or without a rated read.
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

/// The key of `range` for the selectors of the messages: week, month, year, or all.
fn range_key(range: StatsRange) -> &'static str {
    match range {
        StatsRange::Week => "week",
        StatsRange::Month => "month",
        StatsRange::Year => "year",
        StatsRange::AllTime => "all",
    }
}

/// The line of Books finished without a finished book.
pub fn no_finished_text(range: StatsRange) -> String {
    ryn_text::text!("stats-no-finished", range = range_key(range))
}

/// The words in the place of the chart of the time read, without reading.
pub fn no_reading_text(range: StatsRange) -> String {
    match range {
        StatsRange::AllTime => ryn_text::text!("stats-rules-no-reading-app-yet").to_owned(),
        r => ryn_text::text!("stats-no-reading", range = range_key(r)),
    }
}

/// The words in the place of an empty chart. All time with only time without a date
/// says where its headline comes from.
pub fn empty_chart_text(stats: &ReadingStats) -> String {
    if stats.range == StatsRange::AllTime && stats.undated_seconds >= 60 {
        return ryn_text::text!(
            "stats-undated-only",
            undated = hours_minutes(stats.undated_seconds)
        );
    }
    no_reading_text(stats.range)
}

/// True if the line "Time from the Readwyn reader" shows over the chart: the headline is
/// the time of the reader. All time with time without a date adds the Kobo time to the
/// headline, and the words of the chart say where each part comes from.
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

/// The most finished books that the Books finished pane shows: two rows.
pub const FINISHED_TILES: usize = 14;

/// The covers that the Books finished pane shows in `columns` columns: two rows at most,
/// and at most [`FINISHED_TILES`]. A narrow window or Larger text gives fewer columns.
pub fn finished_shown(stats: &ReadingStats, columns: usize) -> usize {
    stats
        .finished
        .len()
        .min(FINISHED_TILES)
        .min(columns.max(1).saturating_mul(2))
}

/// The button of Books finished when the range has more books than the pane shows in
/// `columns` columns. It opens the tab Read with the finished books of every range, so it
/// names no count of the range.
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

/// The line under the chart about the time without a date. All time adds it to the
/// headline and gives both parts; an empty chart of All time says it in its place
/// (`empty_chart_text`). The other ranges without time from the reader say that only All
/// time counts it: their headline is "0 min".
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

/// The line of the card of year in review over the library: the books finished, the time
/// that an average reader takes for them, and the top author.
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

/// The label of the button of a year in review on Stats.
pub fn year_label(year: i32) -> String {
    ryn_text::text!("stats-year-label", year = year.to_string())
}

/// The title of a year in review: the card over the library and the story.
pub fn year_title(year: i32) -> String {
    ryn_text::text!("stats-year-title", year = year.to_string())
}

/// The covers of the row of the sidebar from the back to the front: the book finished last
/// stands in front, the book finished third to last at the back. Empty for a
/// year without a finished book: the row shows the gift.
pub fn row_stack(card: &ReviewTeaser) -> Vec<&ReviewBook> {
    card.covers.iter().rev().collect()
}

/// The small line of the row of the sidebar, under its title.
pub fn row_line(card: &ReviewTeaser) -> String {
    if card.finished == 0 {
        return ryn_text::text!("window-year-review-line-see").to_owned();
    }
    ryn_text::text!("window-year-review-line", count = card.finished)
}

/// The description of the row of the sidebar for a screen reader: the books finished, and
/// what the row opens.
pub fn row_description(card: &ReviewTeaser) -> String {
    if card.finished == 0 {
        return ryn_text::text!("window-place-year-review-description").to_owned();
    }
    ryn_text::text!(
        "window-place-year-review-description-books",
        count = card.finished
    )
}

/// The place of a card in the story. `index` counts from 0.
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

/// True for a card on the accent: every second card, from the first. The summary is
/// always on the panel, as the image that "Save as image" saves. "Words that stayed with
/// you" is always on the accent (the owner, 2026-12-07).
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
                // Without an estimate, the books finished are the big number.
                None => (
                    finished.to_string(),
                    if *finished == 1 {
                        ryn_text::text!("stats-rules-book-finished")
                    } else {
                        ryn_text::text!("stats-rules-books-finished-2")
                    },
                ),
            };
            // The time is the estimate of an average reader for the books finished.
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
            // The time is the estimate of an average reader for their books finished.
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
            // The line names only a true count: no "in 0 books".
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
                // A read that started in a year before names that year.
                ryn_text::text!(
                    "stats-fastest-from-to",
                    from = day_month_year_long(*started),
                    to = day_month_long(finished)
                )
            } else if started.month == finished.month {
                // Both days are in one month: the month shows once.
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
        // "Words that stayed with you": the quote is the headline, and its book the line.
        // The card gives no count (the owner, 2026-12-07).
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

/// The stars of a rating in quarter stars: "★★★★½" for 18.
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

/// The figures of the summary card, in the order of the board: (value, label).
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
    // The time is the estimate of an average reader for the books finished.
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

/// The period that Stats shows, for a screen reader: the title and the line under it
/// ("October 2026, 1–31 October"). A live status says it when the period changes: the
/// tabs of the range, Previous, and Next change it in silence on the screen.
pub fn period_spoken(stats: &ReadingStats) -> String {
    ryn_text::text!(
        "stats-period-spoken",
        title = range_title(stats),
        sub = range_sub(stats)
    )
}

/// What Stats counted in the period, for a screen reader: the time read, the books
/// finished, and the pages of finished books ("21 hours read, 1 book finished, 880 pages of
/// finished books"). The figures are texts that Tab does not reach, and Previous would
/// change them in silence.
pub fn summary_spoken(stats: &ReadingStats) -> String {
    ryn_text::text!(
        "stats-summary-spoken",
        time = time_spoken(stats.seconds),
        books = stats.finished_count,
        pages = stats.pages,
        shown = crate::state::grouped(stats.pages)
    )
}

/// The name of the arrow Previous (`forward` false) or Next of `range`, for a screen
/// reader: the period that it goes to ("Previous year"), not only "Previous" or "Next".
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

/// The words of the live status of Stats: the period and what Stats counted in it. The
/// status says them when Stats shows and when the period changes.
pub fn period_status_spoken(stats: &ReadingStats) -> String {
    ryn_text::text!(
        "stats-period-status-spoken",
        period = period_spoken(stats),
        summary = summary_spoken(stats)
    )
}

/// Each part ends as a sentence, and the parts make one text: a part without an end mark
/// gets a full stop.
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

/// The two lines of a caption of a card, for a screen reader.
fn caption_spoken(book: &CaptionedBook<'_>) -> String {
    ryn_text::text!(
        "stats-card-caption-spoken",
        title = book.title.as_str(),
        line = book.line.as_str()
    )
}

/// A card of year in review for a screen reader, as one text in the order of the card: the
/// kicker, the big figure with its headline, the line, the words of the lower part, and the
/// place of the card ("2022 in books. 1 book finished. That is 1 page. 1 of 4."). The card
/// draws these as separate texts: Orca would read each of them, and then the whole dialog
/// again.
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

/// A card of the story for a screen reader, as one text ([`card_spoken`]). A framing card
/// says all its lines, and the card of the shelf its words and its months.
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

/// A time read in words, for a screen reader: "69 hours 23 minutes", not "69 h 23 min".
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

/// A rating in quarter stars in words, for a screen reader: "4 and a half stars", not the
/// star characters (Orca says "5 ★ characters"). A quarter or three quarters of a star
/// say the number: "3.75 of 5 stars".
pub fn rating_spoken(rating: u8) -> String {
    use ryn_api::rating::{Part, split};
    match split(rating) {
        (full, Part::None) => ryn_text::text!("stats-rating-spoken", full = full, half = "no"),
        (full, Part::Half) => ryn_text::text!("stats-rating-spoken", full = full, half = "yes"),
        _ => crate::format::rating_words(Some(rating)),
    }
}

/// The name of a book of Books finished for a screen reader: its title once, the day it was
/// finished with its year, and its rating in words. The tile shows the title twice for a
/// book without a cover (on the plain cover and under it), and the rating as stars. The day
/// has its year: "Walden, finished 30 Nov" does not say which year it is. The name says the
/// length of a book with a page count, so that a reader who looks for the longest book of a
/// year need not open each book.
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

/// The name of a row of a top list for a screen reader: its place, its name, the time
/// read, and the books finished in the range. The row shows "· 1 book" without saying
/// that it counts the books finished.
pub fn top_spoken(place: usize, entry: &TopEntry) -> String {
    ryn_text::text!(
        "stats-top-spoken",
        place = place,
        name = entry.name.as_str(),
        time = time_spoken(entry.seconds),
        books = entry.books
    )
}

/// The sections of Stats after Books finished that show (`Stats.dc.html`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatsSections {
    /// When the user reads: the range has time read with a date.
    pub when: bool,
    /// The header of the top lists and the three lists: an author, a genre, or a series
    /// has time read.
    pub tops: bool,
    /// The years of year in review.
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
mod tests;
