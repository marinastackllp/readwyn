use std::path::PathBuf;

use ryn_api::{ReviewBook, ReviewCard};

use super::{books, day_month_long, hour_name, month_index, month_letter, story_time};

pub const CARD_COVERS: usize = 3;
pub const CARD_GRID_COVERS: usize = ryn_api::stats::CARD_GRID_COVERS;
pub const CARD_GRID_COLUMNS: usize = 6;
pub const CARD_GRID_ROWS: usize = CARD_GRID_COVERS / CARD_GRID_COLUMNS;
pub const CARD_GRID_COVER_W: f32 = 96.;
const SHELF_MONTH_BOOKS: usize = ryn_api::stats::SHELF_MONTH_BOOKS;
const SHELF_GRID_ROWS: usize = 2;
pub const SUMMARY_COVERS: usize = ryn_api::stats::SUMMARY_COVERS;
pub const STREAK_ROW: u32 = 15;

#[derive(Debug, Clone, PartialEq)]
pub struct CaptionedBook<'a> {
    pub book: &'a ReviewBook,
    pub title: String,
    pub line: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GenreBar {
    pub name: String,
    pub share: f32,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CardVisual<'a> {
    Covers(&'a [ReviewBook]),
    Grid(Vec<&'a ReviewBook>),
    FirstLast {
        first: CaptionedBook<'a>,
        last: CaptionedBook<'a>,
    },
    Genres(Vec<GenreBar>),
    LongestBook(CaptionedBook<'a>),
    FastestFinish(&'a ReviewBook),
    Streak {
        slots: u32,
        filled: u32,
    },
    /// `busiest_month` is an index, or `usize::MAX` for no bar.
    When {
        month_seconds: &'a [u64],
        busiest_month: usize,
        month_letters: Vec<String>,
        by_hour: &'a [u64],
        favourite_hour: usize,
        hour_labels: Vec<String>,
    },
    Words(&'a [String]),
    Summary(&'a [ReviewBook]),
}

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
        ReviewCard::HighestRated { book, covers, .. } => CardVisual::Grid(
            std::iter::once(book)
                .chain(covers)
                .take(CARD_GRID_COVERS)
                .collect(),
        ),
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

#[derive(Debug, Clone, PartialEq)]
pub struct ImageCover {
    pub picture: Option<PathBuf>,
    pub title: String,
}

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

pub const SUMMARY_COLUMNS: usize = 9;
pub const SUMMARY_ROWS: usize = SUMMARY_COVERS / SUMMARY_COLUMNS;
pub const SUMMARY_COVER_W: f32 = 64.;
pub const SUMMARY_COVER_MIN_W: f32 = 1.;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoverGrid {
    pub count: usize,
    pub left: f32,
    pub columns: usize,
    pub rows: usize,
    pub cover_w: f32,
    pub cover_h: f32,
    pub gap: f32,
    pub short_row: ShortRow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortRow {
    LastCentred,
    FirstLeft,
}

impl CoverGrid {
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

    /// `widest`: the width of the widest word of the title at [`GRID_TITLE_MAX`].
    pub fn title(&self, widest: f32) -> Option<GridTitle> {
        grid_title(self.cover_w, self.cover_h, widest)
    }
}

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

pub const GRID_TITLE_MAX: f32 = 11.;
const GRID_TITLE_LINE: f32 = 14.;
pub const GRID_TITLE_MIN: f32 = 7.;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GridTitle {
    pub size: f32,
    pub line_height: f32,
    pub padding: f32,
    pub lines: usize,
}

fn span(n: usize, size: f32, gap: f32) -> f32 {
    if n == 0 {
        return 0.;
    }
    n as f32 * size + (n - 1) as f32 * gap
}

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

pub fn shelf_grid(count: usize, width: f32, room: f32) -> CoverGrid {
    let mut grid = cover_grid(
        count.min(SHELF_MONTH_BOOKS),
        (SHELF_MONTH_BOOKS / SHELF_GRID_ROWS, SHELF_GRID_ROWS),
        CARD_GRID_COVER_W,
        width,
        room,
    );
    grid.left = ((width - grid.width()) / 2.).max(0.);
    grid
}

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

fn shaped_grid(
    count: usize,
    columns: usize,
    rows: usize,
    widest_w: f32,
    width: f32,
    room: f32,
) -> CoverGrid {
    let widest = count.clamp(1, columns.max(1));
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
