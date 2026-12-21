//! The cards of the story of year in review: the cards of the core, the framing cards, and the card
//! of the shelf, in the order of the story, with the time of each card and what it shows at a time.
//!
//! The core gives the cards with data, the months of the shelf (`YearReview::shelf`), and
//! the authors of the year (`YearReview::authors`). The framing cards have no data, so the
//! view puts them into the story. A framing card in the middle of the story always shows,
//! or it is the lead-in of the cards after it and shows only with them. The fades and the
//! glide follow the time of the card ([`StoryPlay::shown`](super::StoryPlay)), as the bar of
//! segments does: the view gives the state at a time ([`line_alpha`], [`shelf_phase`]), and
//! the front end draws it on each tick. The card of the shelf draws on each frame of the
//! display while it plays. A pause, a hold, and the captures stop them with the clock.
//!
//! The story of a full year has 20 cards. Six framing cards give words without figures, the
//! same for each reader, between the cards of figures. One card is a breather and a shelf
//! of the covers of the year. The order, with when each card shows:
//!
//! 1. Opening: framing, always.
//! 2. Totals: figures, with data.
//! 3. Other places: framing, the lead-in of 4 and 5, with card 4 or 5.
//! 4. Top author, 5. Top genre: figures, with data.
//! 6. Rain on the window: framing, always.
//! 7. When you read, 8. Longest streak: figures, with data.
//! 9. Breather and shelf: memory, with a finished book.
//! 10. First and last, 11. Longest book, 12. Fastest finish, 13. Highest rated: figures,
//!     with data.
//! 14. Moments: framing, always.
//! 15. Words that stayed with you: memory, with data.
//! 16. Conversation: framing, the lead-in of 17, with card 17.
//! 17. Authors: figures, with 1 author or more.
//! 18. My Words: figures, with data.
//! 19. Closing: framing, always.
//! 20. Summary: figures, always.
//!
//! So a thin year gets no framing card without sense: a year with only Totals and Summary,
//! 1 book by 1 author, has 9 cards (Opening, Totals, Rain on the window, Breather and shelf,
//! Moments, Conversation, Authors, Closing, Summary).
//!
//! The docs of [`YearReview`] and [`ReviewCard`] give the rule of a new card or field: both
//! cross the wire as JSON.

use std::time::Duration;

use ryn_api::{ReviewAuthors, ReviewBook, ReviewCard, ShelfMonth, YearReview};

use super::CardText;

/// The time of a card of figures. After the time of its card ([`card_time`]), the next card
/// shows.
pub const CARD_TIME: Duration = Duration::from_secs(10);
/// The time of a framing card.
pub const FRAMING_TIME: Duration = Duration::from_secs(6);
/// The fade of a line of a framing card, and of the words of the shelf.
pub const LINE_FADE: Duration = Duration::from_millis(900);
/// From the start of one line to the start of the next.
pub const LINE_STEP: Duration = Duration::from_millis(1200);

/// A framing card: words without figures, the same for every reader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Framing {
    Opening,
    OtherPlaces,
    Rain,
    Moments,
    /// The lead-in of the card "Authors". `one_voice`: the year has one author.
    Conversation {
        one_voice: bool,
    },
    Closing,
}

/// One card of the story.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StoryCard<'a> {
    /// A card of the core.
    Review(&'a ReviewCard),
    Framing(Framing),
    /// The breather and the shelf: the months of the year, January first.
    Shelf(&'a [ShelfMonth]),
    /// The number of the authors of the year.
    Authors(&'a ReviewAuthors),
}

/// The kinds of the cards of the core, in the order of the story.
type Kind = fn(&ReviewCard) -> bool;

const TOTALS: Kind = |c| matches!(c, ReviewCard::Totals { .. });
const TOP: [Kind; 2] = [
    |c| matches!(c, ReviewCard::TopAuthor { .. }),
    |c| matches!(c, ReviewCard::TopGenre { .. }),
];
const HABITS: [Kind; 2] = [
    |c| matches!(c, ReviewCard::When { .. }),
    |c| matches!(c, ReviewCard::LongestStreak { .. }),
];
const BOOKS: [Kind; 4] = [
    |c| matches!(c, ReviewCard::FirstLast { .. }),
    |c| matches!(c, ReviewCard::LongestBook { .. }),
    |c| matches!(c, ReviewCard::FastestFinish { .. }),
    |c| matches!(c, ReviewCard::HighestRated { .. }),
];
const HIGHLIGHT: Kind = |c| matches!(c, ReviewCard::MostHighlighted { .. });
const WORDS: Kind = |c| matches!(c, ReviewCard::WordsSaved { .. });
const SUMMARY: Kind = |c| matches!(c, ReviewCard::Summary { .. });

/// The cards of the story of `review`, in the order of `docs/reading/stats.md`, "The
/// cards". A review without cards (a year without a review) has no story, so it gets no
/// framing card either. "Other places" is the lead-in of the top author and the top genre,
/// and "Conversation" of the authors: each shows only with them. The order places each kind
/// of card of the core (`each_kind_of_card_has_its_place` checks it).
pub fn story_cards(review: &YearReview) -> Vec<StoryCard<'_>> {
    if review.cards.is_empty() {
        return Vec::new();
    }
    let of = |kinds: &[Kind]| -> Vec<StoryCard<'_>> {
        kinds
            .iter()
            .flat_map(|is| review.cards.iter().filter(move |c| is(c)))
            .map(StoryCard::Review)
            .collect()
    };
    let mut out = vec![StoryCard::Framing(Framing::Opening)];
    out.extend(of(&[TOTALS]));
    let top = of(&TOP);
    if !top.is_empty() {
        out.push(StoryCard::Framing(Framing::OtherPlaces));
        out.extend(top);
    }
    out.push(StoryCard::Framing(Framing::Rain));
    out.extend(of(&HABITS));
    if shelf_shows(&review.shelf) {
        out.push(StoryCard::Shelf(&review.shelf));
    }
    out.extend(of(&BOOKS));
    out.push(StoryCard::Framing(Framing::Moments));
    out.extend(of(&[HIGHLIGHT]));
    if let Some(authors) = review.authors.as_ref().filter(|a| a.count > 0) {
        out.push(StoryCard::Framing(Framing::Conversation {
            one_voice: authors.count == 1,
        }));
        out.push(StoryCard::Authors(authors));
    }
    out.extend(of(&[WORDS]));
    out.push(StoryCard::Framing(Framing::Closing));
    out.extend(of(&[SUMMARY]));
    out
}

/// Each kind of card of the core, for the test that each has its place.
#[cfg(test)]
pub(crate) fn kinds() -> Vec<Kind> {
    let mut out = vec![TOTALS];
    out.extend(TOP);
    out.extend(HABITS);
    out.extend(BOOKS);
    out.extend([HIGHLIGHT, WORDS, SUMMARY]);
    out
}

fn shelf_shows(shelf: &[ShelfMonth]) -> bool {
    shelf.iter().any(|m| !m.books.is_empty())
}

/// How long `card` shows before the next card.
pub fn card_time(card: &StoryCard<'_>) -> Duration {
    match card {
        StoryCard::Review(_) | StoryCard::Authors(_) => CARD_TIME,
        StoryCard::Framing(_) => FRAMING_TIME,
        StoryCard::Shelf(shelf) => ShelfTimes::of(shelf).total(),
    }
}

/// The look of a line of a framing card.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineLook {
    /// The large words of the card, in the headline face.
    Headline,
    /// The last part of the words, in italics, in the ink of the accent on the panel. The
    /// front end sets it in Literata Display Medium Italic, its own face (`tools/make-fonts`),
    /// so it is the same on each system. In a language without italics
    /// ([`ryn_text::writes_italics`]) it stays upright, in the ink of the accent.
    Emphasis,
    /// A small line under the words: the other second lines.
    Soft,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FramingLine {
    pub text: String,
    pub look: LineLook,
}

/// The lines of a framing card, in the order in which they appear.
pub fn framing_lines(framing: Framing) -> Vec<FramingLine> {
    let line = |text: &str, look| FramingLine {
        text: text.to_owned(),
        look,
    };
    use LineLook::*;
    match framing {
        Framing::Opening => vec![
            line(ryn_text::text!("stats-framing-opening"), Headline),
            line(ryn_text::text!("stats-framing-opening-line"), Soft),
        ],
        Framing::OtherPlaces => vec![
            line(ryn_text::text!("stats-framing-places"), Headline),
            line(ryn_text::text!("stats-framing-places-people"), Emphasis),
        ],
        Framing::Rain => vec![
            line(ryn_text::text!("stats-framing-rain"), Headline),
            line(ryn_text::text!("stats-framing-rain-cup"), Headline),
            line(ryn_text::text!("stats-framing-rain-page"), Emphasis),
        ],
        Framing::Moments => vec![
            line(ryn_text::text!("stats-framing-moments"), Headline),
            line(ryn_text::text!("stats-framing-moments-cried"), Emphasis),
        ],
        Framing::Conversation { one_voice } => vec![
            line(ryn_text::text!("stats-framing-conversation"), Headline),
            line(
                if one_voice {
                    ryn_text::text!("stats-framing-conversation-one")
                } else {
                    ryn_text::text!("stats-framing-conversation-line")
                },
                Soft,
            ),
        ],
        Framing::Closing => vec![
            line(ryn_text::text!("stats-framing-closing"), Headline),
            line(ryn_text::text!("stats-framing-closing-line"), Soft),
        ],
    }
}

/// True for a framing card whose lines stand one under the other, each a short sentence,
/// in a smaller size ("Rain on the window.").
pub fn framing_stacked(framing: Framing) -> bool {
    framing == Framing::Rain
}

/// How visible line `i` is `shown` after the start of its card, from 0 to 1. A framing card
/// starts blank, and its lines fade in one after another: each fade lasts [`LINE_FADE`]
/// (0.9 s), and line `i` starts its fade [`LINE_STEP`] (1.2 s) after line `i - 1`. A
/// framing card shows for [`FRAMING_TIME`] (6 s). With less motion, every line shows at
/// once.
pub fn line_alpha(i: usize, shown: Duration, less_motion: bool) -> f32 {
    if less_motion {
        return 1.0;
    }
    let start = LINE_STEP.saturating_mul(u32::try_from(i).unwrap_or(u32::MAX));
    let into = shown.saturating_sub(start).as_secs_f32();
    if shown < start {
        return 0.0;
    }
    (into / LINE_FADE.as_secs_f32()).clamp(0.0, 1.0)
}

/// The words of the card "Authors": the number, and the authors with the most time read.
pub fn authors_text(authors: &ReviewAuthors) -> CardText {
    let names = &authors.names;
    let more = authors.count.saturating_sub(names.len() as u32);
    let line = match (names.as_slice(), more) {
        ([one], 0) => ryn_text::text!("stats-authors-only", name = one.as_str()),
        ([a, b], 0) => ryn_text::text!("stats-authors-two", a = a.as_str(), b = b.as_str()),
        ([a, b, c], 0) => ryn_text::text!(
            "stats-authors-three",
            a = a.as_str(),
            b = b.as_str(),
            c = c.as_str()
        ),
        _ => {
            let shown = ryn_text::join_list(names);
            ryn_text::text!("stats-authors-more", names = shown.as_str(), count = more)
        }
    };
    CardText {
        kicker: ryn_text::text!("stats-authors-kicker").to_owned(),
        big: Some(crate::state::grouped(u64::from(authors.count))),
        headline: if authors.count == 1 {
            ryn_text::text!("stats-authors-one-headline").to_owned()
        } else {
            ryn_text::text!("stats-authors-headline").to_owned()
        },
        line: Some(line),
    }
}

/// The time of each cover on the shelf (the speed "S2"). After the breather, a row of covers
/// (96 px wide, 12 px apart) glides to the right at this one steady speed: from the latest
/// book, at the left edge of the card, back to the first book of the year, in the middle of
/// the card. The shelf then fades out ([`SHELF_FADE`]), and the two last lines fade in, for
/// [`SHELF_END_TIME`]. The card lasts [`BREATH_TIME`], this time for each cover,
/// [`SHELF_FADE`], and [`SHELF_END_TIME`] ([`ShelfTimes::total`]). A year of 120 books makes
/// a shelf of about 3 minutes, and the owner accepts this.
pub const SHELF_STEP: Duration = Duration::from_millis(1600);
/// The breather, with the fade of its words and of the covers of the year: its two lines
/// fade in over the covers, small and faint, for 4 s. GPUI has no blur, so the covers are
/// small and faint, not blurred.
pub const BREATH_TIME: Duration = Duration::from_millis(4000);
/// The words of the breather fade out from this time.
pub const BREATH_FADE_OUT: Duration = Duration::from_millis(3200);
/// The fade of the shelf after its glide.
pub const SHELF_FADE: Duration = Duration::from_millis(800);
/// The last words of the shelf card.
pub const SHELF_END_TIME: Duration = Duration::from_secs(6);

/// The phases of the card of the shelf.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShelfTimes {
    pub glide: Duration,
}

impl ShelfTimes {
    pub fn of(shelf: &[ShelfMonth]) -> Self {
        let covers = shelf_books(shelf).len();
        // One step for each cover: from the latest cover at the left edge of the card to the
        // first cover in its middle.
        Self {
            glide: SHELF_STEP.saturating_mul(u32::try_from(covers.max(1)).unwrap_or(u32::MAX)),
        }
    }

    pub fn total(&self) -> Duration {
        BREATH_TIME + self.glide + SHELF_FADE + SHELF_END_TIME
    }
}

/// What the card of the shelf shows at a time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ShelfPhase {
    /// "Take a breath." over the faint covers. `lines` gives the alpha of its two lines, and
    /// `covers` the alpha of the covers.
    Breath { lines: [f32; 2], covers: f32 },
    /// The shelf glides: `progress` runs from 0 (the latest cover at the left edge) to 1 (the
    /// first cover in the middle). `alpha` is the fade of the shelf.
    Glide { progress: f32, alpha: f32 },
    /// "That was January." and "Look how far you’ve come.", with their alphas.
    End { lines: [f32; 2] },
}

/// The phase of the card of `shelf` at `shown`.
pub fn shelf_phase(shelf: &[ShelfMonth], shown: Duration, less_motion: bool) -> ShelfPhase {
    let times = ShelfTimes::of(shelf);
    if shown < BREATH_TIME {
        let out = if less_motion || shown < BREATH_FADE_OUT {
            1.0
        } else {
            let fade = (BREATH_TIME - BREATH_FADE_OUT).as_secs_f32();
            1.0 - (shown - BREATH_FADE_OUT).as_secs_f32() / fade
        };
        return ShelfPhase::Breath {
            lines: [0, 1].map(|i| line_alpha(i, shown, less_motion).min(out)),
            covers: out,
        };
    }
    let into = shown - BREATH_TIME;
    if into < times.glide + SHELF_FADE {
        let progress = (into.as_secs_f32() / times.glide.as_secs_f32()).clamp(0.0, 1.0);
        let alpha = if into <= times.glide {
            1.0
        } else {
            1.0 - (into - times.glide).as_secs_f32() / SHELF_FADE.as_secs_f32()
        };
        return ShelfPhase::Glide { progress, alpha };
    }
    let end = into - times.glide - SHELF_FADE;
    ShelfPhase::End {
        lines: [0, 1].map(|i| line_alpha(i, end, less_motion)),
    }
}

/// A book of the shelf, with the words under it.
#[derive(Debug, Clone, PartialEq)]
pub struct ShelfBook<'a> {
    pub book: &'a ReviewBook,
    /// The month under this book: the last book of its month (the first of the month that
    /// comes into view) has the name of the month, with "and N more" if the month has more
    /// books. A month without a finished book has no name.
    pub label: Option<String>,
    /// The index of its month in the shelf, for the faint line under all the books of one
    /// month.
    pub month: usize,
}

/// The books of the shelf from January to December, each with the words under it.
pub fn shelf_books(shelf: &[ShelfMonth]) -> Vec<ShelfBook<'_>> {
    let mut out = Vec::new();
    for (m, month) in shelf.iter().enumerate() {
        let last = month.books.len().saturating_sub(1);
        for (i, book) in month.books.iter().enumerate() {
            out.push(ShelfBook {
                book,
                label: (i == last).then(|| shelf_label(month)),
                month: m,
            });
        }
    }
    out
}

/// The name of a month of the shelf, with "and N more" for the books that it does not show.
/// The month stands alone ([`super::month_alone`]).
pub fn shelf_label(month: &ShelfMonth) -> String {
    let name = super::month_alone(month.month);
    if month.more == 0 {
        name.to_owned()
    } else {
        ryn_text::text!("stats-shelf-month-more", month = name, count = month.more)
    }
}

/// The month of the first book of the shelf, for "That was January.". The month is in a
/// sentence ([`super::month_name`]): Polish writes "Z powrotem do stycznia.".
pub fn shelf_first_month(shelf: &[ShelfMonth]) -> &'static str {
    super::month_name(
        shelf
            .iter()
            .find(|m| !m.books.is_empty())
            .map_or(1, |m| m.month),
    )
}

/// The two lines of the breather and the two lines of the end of the shelf.
pub fn shelf_lines(shelf: &[ShelfMonth]) -> ([String; 2], [String; 2]) {
    (
        [
            ryn_text::text!("stats-shelf-breath").to_owned(),
            ryn_text::text!("stats-shelf-breath-line").to_owned(),
        ],
        [
            ryn_text::text!("stats-shelf-end", month = shelf_first_month(shelf)),
            ryn_text::text!("stats-shelf-end-line").to_owned(),
        ],
    )
}

/// The month of the shelf that shows with less motion during the glide: the shelf does not
/// glide, and the books of each month show in the middle of the card, from the last month
/// to the first, one after another, each for its part of the glide.
pub fn shelf_month_shown(shelf: &[ShelfMonth], progress: f32) -> usize {
    let months = shelf.len();
    if months == 0 {
        return 0;
    }
    let from_end = ((progress * months as f32) as usize).min(months - 1);
    months - 1 - from_end
}

#[cfg(test)]
#[path = "story_cards_tests.rs"]
mod tests;
