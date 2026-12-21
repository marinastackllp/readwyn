//! What the lower part of a card of year in review shows (`YearReview*.dc.html`): the
//! covers, the bars, the dots of a streak, and their words. The front end gives each part
//! its size, its place, and its colour.

use std::path::PathBuf;

use ryn_api::{ReviewBook, ReviewCard};

use super::{books, day_month_long, hour_name, month_index, month_letter, story_time};

/// The most covers that the card of the time read shows.
pub const CARD_COVERS: usize = 3;
/// The most covers of the grid of the card of the top author and of the card of the
/// highest rated books: 2 rows of [`CARD_GRID_COLUMNS`].
pub const CARD_GRID_COVERS: usize = ryn_api::stats::CARD_GRID_COVERS;
/// The most columns of the grid of a card.
pub const CARD_GRID_COLUMNS: usize = 6;
/// The most rows of the grid of a card.
pub const CARD_GRID_ROWS: usize = CARD_GRID_COVERS / CARD_GRID_COLUMNS;
/// The widest cover of the grid of a card: the size of the covers of the card of the time
/// read. More books make the covers smaller, so that the rows fit the card.
pub const CARD_GRID_COVER_W: f32 = 96.;
/// The most covers that the summary card shows: all that the core gives.
pub const SUMMARY_COVERS: usize = ryn_api::stats::SUMMARY_COVERS;
/// The dots of one row of the longest streak. The streak shows 1 to 4 full rows.
pub const STREAK_ROW: u32 = 15;

/// A book with the two lines of its caption (`.cap`).
#[derive(Debug, Clone, PartialEq)]
pub struct CaptionedBook<'a> {
    pub book: &'a ReviewBook,
    /// The bold line.
    pub title: String,
    /// The small line.
    pub line: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GenreBar {
    pub name: String,
    /// The length of the bar, as a share of the longest bar: 0 to 1.
    pub share: f32,
    /// The time of an average reader, or the books finished if the genre has no time.
    pub value: String,
}

/// The lower part of a card, under its words.
#[derive(Debug, Clone, PartialEq)]
pub enum CardVisual<'a> {
    /// The covers of the card of the time read, at most [`CARD_COVERS`].
    Covers(&'a [ReviewBook]),
    /// The covers of the card of the top author or of the highest rated books, at most
    /// [`CARD_GRID_COVERS`], in the grid of [`card_grid`].
    Grid(Vec<&'a ReviewBook>),
    /// The first and the last book of the year.
    FirstLast {
        first: CaptionedBook<'a>,
        last: CaptionedBook<'a>,
    },
    Genres(Vec<GenreBar>),
    /// The longest book, with its author and the day it was finished.
    LongestBook(CaptionedBook<'a>),
    FastestFinish(&'a ReviewBook),
    /// The dots of the longest streak: `slots` dots in rows of [`STREAK_ROW`], and the
    /// first `filled` dots are full.
    Streak {
        slots: u32,
        filled: u32,
    },
    /// The bars of the months and of the hours. `busiest_month` and `favourite_hour` are
    /// the indexes of the bars that show in full colour. `busiest_month` is `usize::MAX`, no
    /// bar, if the card gives no month of 1 to 12.
    When {
        month_seconds: &'a [u64],
        busiest_month: usize,
        month_letters: Vec<String>,
        by_hour: &'a [u64],
        favourite_hour: usize,
        hour_labels: Vec<String>,
    },
    /// The words saved, the first ones.
    Words(&'a [String]),
    /// The covers of the summary card, at most [`SUMMARY_COVERS`].
    Summary(&'a [ReviewBook]),
}

/// The lower part of `card`. `None` if the card shows nothing under its words.
pub fn card_visual(card: &ReviewCard) -> Option<CardVisual<'_>> {
    Some(match card {
        ReviewCard::Totals { covers, .. } => {
            if covers.is_empty() {
                return None;
            }
            CardVisual::Covers(&covers[..covers.len().min(CARD_COVERS)])
        }
        ReviewCard::TopAuthor { covers, .. } => {
            if covers.is_empty() {
                return None;
            }
            CardVisual::Grid(covers.iter().take(CARD_GRID_COVERS).collect())
        }
        ReviewCard::FirstLast { first, last } => {
            let column = |label: &str, b: &ReviewBook| {
                let when = b
                    .finished
                    .map(|d| {
                        ryn_text::text!(
                            "stats-card-finished-label",
                            label = label,
                            date = day_month_long(d)
                        )
                    })
                    .unwrap_or_else(|| label.to_owned());
                (b.title.clone(), when)
            };
            let (first_title, first_line) = column(ryn_text::text!("stats-card-first"), first);
            let (last_title, last_line) = column(ryn_text::text!("stats-card-last"), last);
            CardVisual::FirstLast {
                first: CaptionedBook {
                    book: first,
                    title: first_title,
                    line: first_line,
                },
                last: CaptionedBook {
                    book: last,
                    title: last_title,
                    line: last_line,
                },
            }
        }
        ReviewCard::TopGenre { top, .. } => {
            let max = top.first().map_or(1, |e| e.seconds.max(1));
            let by_books = top.first().is_some_and(|e| e.seconds == 0);
            let max_books = top.first().map_or(1, |e| e.books.max(1));
            CardVisual::Genres(
                top.iter()
                    .map(|e| GenreBar {
                        name: e.name.clone(),
                        share: if by_books {
                            e.books as f32 / max_books as f32
                        } else {
                            e.seconds as f32 / max as f32
                        },
                        // A genre without a time shows its books, not "0 h".
                        value: match story_time(e.seconds).filter(|_| !by_books) {
                            Some(time) => time.short(),
                            None => books(e.books),
                        },
                    })
                    .collect(),
            )
        }
        ReviewCard::LongestBook { book, .. } => {
            let line = book
                .finished
                .map(|d| ryn_text::text!("stats-card-finished", date = day_month_long(d)))
                .unwrap_or_default();
            CardVisual::LongestBook(CaptionedBook {
                book,
                title: book.authors.first().cloned().unwrap_or_default(),
                line,
            })
        }
        ReviewCard::FastestFinish { book, .. } => CardVisual::FastestFinish(book),
        // The book of the card first, then the other books with its rating, all of one
        // size (`docs/reading/stats.md`, "The grid of a card").
        ReviewCard::HighestRated { book, covers, .. } => CardVisual::Grid(
            std::iter::once(book)
                .chain(covers)
                .take(CARD_GRID_COVERS)
                .collect(),
        ),
        // "Words that stayed with you" gives its quote and its book as words (`card_text`).
        ReviewCard::MostHighlighted { .. } => return None,
        ReviewCard::LongestStreak { streak } => {
            let slots =
                (streak.days.div_ceil(STREAK_ROW) * STREAK_ROW).clamp(STREAK_ROW, 4 * STREAK_ROW);
            CardVisual::Streak {
                slots,
                filled: streak.days.min(slots),
            }
        }
        ReviewCard::When {
            busiest_month,
            month_seconds,
            favourite_hour,
            by_hour,
        } => CardVisual::When {
            month_seconds,
            busiest_month: month_index(*busiest_month).unwrap_or(usize::MAX),
            month_letters: (1..=12).map(|m| month_letter(m).to_owned()).collect(),
            by_hour,
            favourite_hour: usize::from(*favourite_hour),
            hour_labels: [0u8, 6, 12, 18].map(hour_name).to_vec(),
        },
        ReviewCard::WordsSaved { sample, .. } => CardVisual::Words(sample),
        ReviewCard::Summary { covers, .. } => {
            CardVisual::Summary(&covers[..covers.len().min(SUMMARY_COVERS)])
        }
    })
}

/// A cover of the saved image: its picture, and the title that a cover without a picture
/// shows.
#[derive(Debug, Clone, PartialEq)]
pub struct ImageCover {
    pub picture: Option<PathBuf>,
    pub title: String,
}

/// The covers of the saved image of the story: the covers of the grid of the summary card,
/// in order. Another card gives none.
pub fn image_covers(card: &ReviewCard) -> Vec<ImageCover> {
    match card {
        ReviewCard::Summary { covers, .. } => covers
            .iter()
            .take(SUMMARY_COVERS)
            .map(|b| ImageCover {
                picture: b.cover.clone(),
                title: b.title.clone(),
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// The most columns of the grid of the summary card: [`SUMMARY_COVERS`] make 3 rows.
pub const SUMMARY_COLUMNS: usize = 9;
/// The most rows of the grid of the summary card.
pub const SUMMARY_ROWS: usize = SUMMARY_COVERS / SUMMARY_COLUMNS;
/// The widest cover of the summary card: 64 × 96, 8 apart (`YearReviewSummary.dc.html`).
pub const SUMMARY_COVER_W: f32 = 64.;
/// The narrowest cover: a grid never gets smaller, so a card too low for it grows.
pub const SUMMARY_COVER_MIN_W: f32 = 1.;

/// A grid of covers: of the summary card ([`summary_grid`]) or of a card with more books
/// ([`card_grid`]). The full rows have [`CoverGrid::columns`] covers, and one row can be shorter
/// ([`ShortRow`]). A cover is 2 by 3, and the gap is 1/8 of its width.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoverGrid {
    /// The covers in the grid.
    pub count: usize,
    /// The x of the grid from the left of the room.
    pub left: f32,
    /// The covers of a full row.
    pub columns: usize,
    pub rows: usize,
    pub cover_w: f32,
    pub cover_h: f32,
    pub gap: f32,
    /// The place of the row that is not full.
    pub short_row: ShortRow,
}

/// The place of the row of a grid that is not full.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortRow {
    /// The last row, centred under the full rows: the summary card.
    LastCentred,
    /// The first row, over the full rows. Every row starts at the left: the card of the
    /// top author and the card of the highest rated books.
    FirstLeft,
}

impl CoverGrid {
    /// The top left corner of cover `i`, from the top left corner of the grid. The covers
    /// read from left to right and from top to bottom.
    pub fn place(&self, i: usize) -> (f32, f32) {
        let columns = self.columns.max(1);
        let short = self.short_len();
        let (row, column, in_row) = match self.short_row {
            ShortRow::LastCentred => {
                let row = i / columns;
                let in_row = if row + 1 == self.rows { short } else { columns };
                (row, i % columns, in_row)
            }
            ShortRow::FirstLeft if i < short => (0, i, short),
            ShortRow::FirstLeft => {
                let rest = i - short;
                (1 + rest / columns, rest % columns, columns)
            }
        };
        let indent = match self.short_row {
            ShortRow::LastCentred => (self.width() - span(in_row, self.cover_w, self.gap)) / 2.,
            ShortRow::FirstLeft => 0.,
        };
        (
            indent + column as f32 * (self.cover_w + self.gap),
            row as f32 * (self.cover_h + self.gap),
        )
    }

    /// The covers of the row that is not full: [`CoverGrid::columns`] if every row is full.
    fn short_len(&self) -> usize {
        self.count
            .saturating_sub(self.rows.saturating_sub(1) * self.columns)
    }

    pub fn width(&self) -> f32 {
        let columns = self.count.min(self.columns);
        span(columns, self.cover_w, self.gap)
    }

    pub fn height(&self) -> f32 {
        span(self.rows, self.cover_h, self.gap)
    }

    /// The title on a cover of the grid without a picture (`.cover.blank.mini`): the title
    /// only, in the book face, at the largest size up to [`GRID_TITLE_MAX`] at which its
    /// widest word fits the cover, so that it never breaks inside a word. `widest` is the
    /// width of that word at [`GRID_TITLE_MAX`]. A size under [`GRID_TITLE_MIN`] is not
    /// readable: the cover shows no title.
    pub fn title(&self, widest: f32) -> Option<GridTitle> {
        grid_title(self.cover_w, self.cover_h, widest)
    }
}

/// [`CoverGrid::title`] for a cover `cover_w` by `cover_h`.
pub fn grid_title(cover_w: f32, cover_h: f32, widest: f32) -> Option<GridTitle> {
    let padding = (cover_w / 8.).round();
    let room = cover_w - 2. * padding;
    let size = if widest <= room {
        GRID_TITLE_MAX
    } else {
        (GRID_TITLE_MAX * room / widest * 2.).floor() / 2.
    };
    if size < GRID_TITLE_MIN {
        return None;
    }
    let line_height = (size * GRID_TITLE_LINE / GRID_TITLE_MAX).round();
    Some(GridTitle {
        size,
        line_height,
        padding,
        lines: ((cover_h - 2. * padding) / line_height).floor().max(1.) as usize,
    })
}

/// The largest title on a cover of the grid, and its line height (`.cover.blank.mini`).
pub const GRID_TITLE_MAX: f32 = 11.;
const GRID_TITLE_LINE: f32 = 14.;
/// The smallest title that a cover of the grid shows.
pub const GRID_TITLE_MIN: f32 = 7.;

/// The title on a cover of the grid without a picture ([`CoverGrid::title`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GridTitle {
    pub size: f32,
    pub line_height: f32,
    /// From each edge of the cover.
    pub padding: f32,
    /// The most lines that fit the cover. A longer title ends with "…".
    pub lines: usize,
}

/// The length of `n` items of `size`, `gap` apart.
fn span(n: usize, size: f32, gap: f32) -> f32 {
    if n == 0 {
        return 0.;
    }
    n as f32 * size + (n - 1) as f32 * gap
}

/// The grid of `count` covers in a room `width` wide and `room` high, centred in its
/// width: at most [`SUMMARY_COLUMNS`] columns and [`SUMMARY_ROWS`] rows, in the shape of
/// `cover_grid`: so 5 covers make one row, and 10 covers make 5 + 5, not 9 + 1. The short
/// row is the last row, centred under the full rows, and the latest book is the first cover
/// of the first row.
pub fn summary_grid(count: usize, width: f32, room: f32) -> CoverGrid {
    let mut grid = cover_grid(
        count.min(SUMMARY_COVERS),
        (SUMMARY_COLUMNS, SUMMARY_ROWS),
        SUMMARY_COVER_W,
        width,
        room,
    );
    grid.left = ((width - grid.width()) / 2.).max(0.);
    grid.short_row = ShortRow::LastCentred;
    grid
}

/// The grid of `count` covers of the card of the top author or of the highest rated books in a room
/// `width` wide and `room` high: at most [`CARD_GRID_COLUMNS`] columns and [`CARD_GRID_ROWS`] rows,
/// in the shape of `cover_grid`, at the left of the room as the words of the card. The short row is
/// the first row, and every row starts at the left edge of the room, under the words of the card,
/// as the covers of the totals. The covers are at most [`CARD_GRID_COVER_W`]: 1 to 3 covers keep
/// the size of the covers of the totals (96 × 144, 12 px apart) on a card of 640 px.
pub fn card_grid(count: usize, width: f32, room: f32) -> CoverGrid {
    let mut grid = cover_grid(
        count.min(CARD_GRID_COVERS),
        (CARD_GRID_COLUMNS, CARD_GRID_ROWS),
        CARD_GRID_COVER_W,
        width,
        room,
    );
    grid.short_row = ShortRow::FirstLeft;
    grid
}

/// The grid of `count` covers, at most `most.0` columns wide and `most.1` rows high, at the left of
/// the room. Each count of rows gives `count / rows` columns, rounded up, so the full rows have one
/// length and no row is empty. The grid takes the shape with the widest covers, and of two shapes
/// with one width, the shape with fewer rows.
fn cover_grid(
    count: usize,
    (most_columns, most_rows): (usize, usize),
    widest_w: f32,
    width: f32,
    room: f32,
) -> CoverGrid {
    let mut best: Option<CoverGrid> = None;
    for rows in 1..=most_rows.max(1) {
        let columns = count.div_ceil(rows).max(1);
        if columns > most_columns || (rows - 1) * columns >= count.max(1) {
            continue;
        }
        let grid = shaped_grid(count, columns, rows, widest_w, width, room);
        if best.is_none_or(|b| grid.cover_w > b.cover_w) {
            best = Some(grid);
        }
    }
    best.unwrap_or_else(|| {
        shaped_grid(
            count,
            most_columns,
            count.div_ceil(most_columns),
            widest_w,
            width,
            room,
        )
    })
}

/// The grid of `count` covers in `rows` rows of `columns`. A cover is the largest whole
/// width, at most `widest_w` and at least [`SUMMARY_COVER_MIN_W`], at which the widest row
/// fits `width` and the rows fit `room`.
fn shaped_grid(
    count: usize,
    columns: usize,
    rows: usize,
    widest_w: f32,
    width: f32,
    room: f32,
) -> CoverGrid {
    let widest = count.clamp(1, columns.max(1));
    // In units of the width of a cover: a cover is 1.5 high, and a gap is 1/8.
    let across = widest as f32 + (widest - 1) as f32 / 8.;
    let down = (rows as f32 * 1.5 + rows.saturating_sub(1) as f32 / 8.).max(1.5);
    let cover_w = (width / across)
        .min(room / down)
        .min(widest_w)
        .floor()
        .max(SUMMARY_COVER_MIN_W);
    CoverGrid {
        count,
        left: 0.,
        columns,
        rows: if count == 0 { 0 } else { rows },
        cover_w,
        cover_h: cover_w * 1.5,
        gap: cover_w / 8.,
        short_row: ShortRow::LastCentred,
    }
}

#[cfg(test)]
#[path = "card_grid_tests.rs"]
mod card_grid_tests;
#[cfg(test)]
#[path = "card_panic_tests.rs"]
mod panic_tests;
#[cfg(test)]
#[path = "card_summary_grid_tests.rs"]
mod summary_grid_tests;
#[cfg(test)]
#[path = "card_tests.rs"]
mod tests;
