use std::time::Duration;

use ryn_api::{ReviewAuthors, ReviewBook, ReviewCard, ShelfMonth, YearReview};

use super::CardText;

pub const CARD_TIME: Duration = Duration::from_secs(10);
pub const FRAMING_TIME: Duration = Duration::from_secs(6);
pub const LINE_FADE: Duration = Duration::from_millis(900);
pub const LINE_STEP: Duration = Duration::from_millis(1200);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Framing {
    Opening,
    OtherPlaces,
    Rain,
    Moments,
    Conversation { one_voice: bool },
    Closing,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StoryCard<'a> {
    Review(&'a ReviewCard),
    Framing(Framing),
    Shelf(&'a [ShelfMonth]),
    Authors(&'a ReviewAuthors),
}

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

pub fn card_time(card: &StoryCard<'_>) -> Duration {
    match card {
        StoryCard::Review(_) | StoryCard::Authors(_) => CARD_TIME,
        StoryCard::Framing(_) => FRAMING_TIME,
        StoryCard::Shelf(shelf) => ShelfTimes::of(shelf).total(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineLook {
    Headline,
    Emphasis,
    Soft,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FramingLine {
    pub text: String,
    pub look: LineLook,
}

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

pub fn framing_stacked(framing: Framing) -> bool {
    framing == Framing::Rain
}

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

pub const SHELF_STEP: Duration = Duration::from_millis(1600);
pub const BREATH_TIME: Duration = Duration::from_millis(4000);
pub const BREATH_FADE_OUT: Duration = Duration::from_millis(3200);
pub const SHELF_FADE: Duration = Duration::from_millis(800);
pub const SHELF_END_TIME: Duration = Duration::from_secs(6);

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShelfTimes {
    pub glide: Duration,
}

impl ShelfTimes {
    pub fn of(shelf: &[ShelfMonth]) -> Self {
        let covers = shelf_books(shelf).len();
        Self {
            glide: SHELF_STEP.saturating_mul(u32::try_from(covers.max(1)).unwrap_or(u32::MAX)),
        }
    }

    pub fn total(&self) -> Duration {
        BREATH_TIME + self.glide + SHELF_FADE + SHELF_END_TIME
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ShelfPhase {
    Breath { lines: [f32; 2], covers: f32 },
    Glide { progress: f32, alpha: f32 },
    End { lines: [f32; 2] },
}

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

#[derive(Debug, Clone, PartialEq)]
pub struct ShelfBook<'a> {
    pub book: &'a ReviewBook,
    /// On the last book of its month: the shelf glides back from the latest book, so this one comes
    /// into view first.
    pub label: Option<String>,
    pub month: usize,
}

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

pub fn shelf_label(month: &ShelfMonth) -> String {
    let name = super::month_alone(month.month);
    if month.more == 0 {
        name.to_owned()
    } else {
        ryn_text::text!("stats-shelf-month-more", month = name, count = month.more)
    }
}

pub fn shelf_first_month(shelf: &[ShelfMonth]) -> &'static str {
    super::month_name(
        shelf
            .iter()
            .find(|m| !m.books.is_empty())
            .map_or(1, |m| m.month),
    )
}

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
