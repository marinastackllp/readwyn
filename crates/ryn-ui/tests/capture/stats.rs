//! The sample data of the boards of Stats and year in review (`Stats*.dc.html`,
//! `YearReview*.dc.html`, `LibraryYearCard.dc.html`), for the capture screens stats,
//! stats-week, stats-year, stats-all, stats-empty, stats-week-past, stats-all-kobo (each also
//! with `-end`, scrolled to its end), story-1 to story-20, story-9-breath, story-9-shelf,
//! story-1-music-open, story-9-covers, story-25-covers, story-27-covers, story-3-5-covers,
//! story-3-8-covers, story-7-12-covers, thin-1 to thin-9, library-card, and
//! library-year-row (`LibraryYearRow.dc.html`).

use super::*;

const TODAY: Day = Day::new(2026, 10, 22);

/// The minutes read on each day of October 2026 up to the 22nd (`Stats.dc.html`).
const MONTH: [u64; 22] = [
    45, 80, 62, 20, 95, 70, 55, 40, 120, 88, 64, 0, 30, 52, 3, 90, 110, 66, 48, 72, 58, 38,
];
/// The time by hour of the board of the month, in minutes.
const HOURS: [u64; 24] = [
    6, 2, 0, 0, 0, 0, 4, 18, 22, 6, 4, 8, 26, 14, 6, 4, 8, 22, 30, 36, 58, 86, 112, 48,
];

fn row(title: &str) -> BookRow {
    let (i, (_, author, _)) = BOOKS
        .iter()
        .enumerate()
        .find(|(_, (t, _, _))| *t == title)
        .unwrap_or_else(|| panic!("no sample book {title}"));
    let mut row = rows_for("stats")[i].clone();
    row.authors = vec![(*author).into()];
    row
}

fn finished(title: &str, day: Day, rating: u8) -> FinishedBook {
    FinishedBook {
        library: LibraryId("home".into()),
        row: row(title),
        finished: day,
        rating: Some(rating),
        pages: None,
    }
}

fn entry(name: &str, minutes: u64, books: u32) -> TopEntry {
    TopEntry {
        key: name.into(),
        name: name.into(),
        seconds: minutes * 60,
        books,
    }
}

fn h(hours: u64) -> u64 {
    hours * 60
}

fn lists(by_time: Vec<TopEntry>) -> TopLists {
    let mut by_books: Vec<TopEntry> = by_time.iter().filter(|e| e.books > 0).cloned().collect();
    by_books.sort_by(|a, b| b.books.cmp(&a.books).then(b.seconds.cmp(&a.seconds)));
    TopLists { by_time, by_books }
}

fn minutes(values: &[u64]) -> Vec<u64> {
    values.iter().map(|m| m * 60).collect()
}

fn base(range: StatsRange, first: Day, last: Day) -> ReadingStats {
    ReadingStats {
        range,
        first,
        last,
        previous: Some(first.plus(-1)),
        next: None,
        today: TODAY,
        elapsed_days: 0,
        seconds: 0,
        undated_seconds: 0,
        bars: Vec::new(),
        finished: Vec::new(),
        finished_count: 0,
        finished_before: Some(0),
        pages: 0,
        paged_books: 0,
        words: 0,
        counted_books: 0,
        current_streak: 7,
        longest_streak: None,
        words_per_minute: None,
        by_hour: vec![0; 24],
        by_weekday: vec![0; 7],
        total_seconds: 0,
        average_seconds: None,
        busiest_hour: None,
        busiest_weekday: None,
        authors: TopLists::default(),
        genres: TopLists::default(),
        series: TopLists::default(),
        average_rating: None,
        rated_books: 0,
        review_years: vec![2025, 2024, 2023],
    }
}

fn day_bars(first: Day, values: &[u64], days: i64) -> Vec<StatsBar> {
    (0..days)
        .map(|i| StatsBar {
            first: first.plus(i),
            seconds: values.get(i as usize).copied().unwrap_or(0) * 60,
        })
        .collect()
}

fn month_bars(first: (i32, u8), values: &[u64]) -> Vec<StatsBar> {
    let (mut y, mut m) = first;
    values
        .iter()
        .map(|v| {
            let bar = StatsBar {
                first: Day::new(y, m, 1),
                seconds: v * 60,
            };
            if m == 12 {
                y += 1;
                m = 1;
            } else {
                m += 1;
            }
            bar
        })
        .collect()
}

/// The finished books of the boards of the year and all time, the latest first.
fn year_books(with_year: bool) -> Vec<FinishedBook> {
    let _ = with_year;
    [
        ("Station Eleven", (10, 20), 16),
        ("Persuasion", (10, 17), 18),
        ("Klara and the Sun", (10, 11), 16),
        ("Piranesi", (10, 3), 20),
        ("Project Hail Mary", (9, 14), 20),
        ("Jane Eyre", (8, 30), 16),
        ("Frankenstein", (8, 2), 14),
        ("The Remains of the Day", (7, 21), 20),
        ("Tomorrow, and Tomorrow, and Tomorrow", (7, 3), 16),
        ("Middlemarch", (6, 12), 20),
        ("Walden", (5, 28), 12),
    ]
    .into_iter()
    .map(|(t, (m, d), r)| finished(t, Day::new(2026, m, d), r))
    .collect()
}

/// The stats of a capture screen, with the figures that the core gives from the sample:
/// the total, the average, and the busiest hour and weekday.
pub fn stats_for(screen: &str) -> Option<ReadingStats> {
    let mut s = sample(screen)?;
    let busiest = |values: &[u64]| {
        let max = *values.iter().max()?;
        (max > 0).then(|| values.iter().position(|v| *v == max).unwrap() as u8)
    };
    // As `crates/ryn-stats/src/figures.rs`: All time divides the time of the
    // headline (with the undated time) by the calendar months from the month of the first
    // day with reading data to the month of today. Only All time adds the undated time
    // (`docs/reading/stats.md`).
    s.total_seconds = s.seconds
        + if s.range == StatsRange::AllTime {
            s.undated_seconds
        } else {
            0
        };
    s.average_seconds = (s.total_seconds > 0).then(|| match s.range {
        StatsRange::Week | StatsRange::Month => s.seconds / u64::from(s.elapsed_days.max(1)),
        StatsRange::Year => {
            s.seconds / s.bars.iter().filter(|b| b.first <= s.today).count().max(1) as u64
        }
        StatsRange::AllTime => {
            let months = (i64::from(s.today.year) - i64::from(s.first.year)) * 12
                + i64::from(s.today.month)
                - i64::from(s.first.month)
                + 1;
            s.total_seconds / months.max(1) as u64
        }
    });
    s.busiest_hour = busiest(&s.by_hour);
    s.busiest_weekday = busiest(&s.by_weekday);
    Some(s)
}

fn sample(screen: &str) -> Option<ReadingStats> {
    let screen = screen.strip_suffix("-end").unwrap_or(screen);
    Some(match screen {
        "stats" => {
            let first = Day::new(2026, 10, 1);
            let mut s = base(StatsRange::Month, first, Day::new(2026, 10, 31));
            s.elapsed_days = 22;
            s.bars = day_bars(first, &MONTH, 31);
            s.seconds = MONTH.iter().sum::<u64>() * 60;
            s.finished = vec![
                finished("Station Eleven", Day::new(2026, 10, 20), 16),
                finished("Persuasion", Day::new(2026, 10, 17), 18),
                finished("Klara and the Sun", Day::new(2026, 10, 11), 16),
                finished("Piranesi", Day::new(2026, 10, 3), 20),
            ];
            s.finished_count = 4;
            s.finished_before = Some(2);
            s.pages = 1286;
            s.paged_books = 4;
            s.words = 391_000;
            s.counted_books = 3;
            s.longest_streak = Some(Streak {
                days: 11,
                first,
                last: Day::new(2026, 10, 11),
            });
            s.words_per_minute = Some(284);
            s.average_rating = Some(4.375);
            s.rated_books = 4;
            s.by_hour = minutes(&HOURS);
            let mut week = vec![0u64; 7];
            for (i, m) in MONTH.iter().enumerate() {
                week[usize::from(first.plus(i as i64).weekday())] += m * 60;
            }
            s.by_weekday = week;
            s.authors = lists(vec![
                entry("Kazuo Ishiguro", 370, 1),
                entry("Susanna Clarke", 290, 1),
                entry("Jane Austen", 245, 1),
                entry("Emily St. John Mandel", 220, 1),
                entry("George Eliot", 195, 0),
            ]);
            s.genres = lists(vec![
                entry("Literary fiction", 590, 2),
                entry("Classics", 440, 1),
                entry("Science fiction", 370, 1),
                entry("Fantasy", 290, 1),
                entry("Romance", 245, 1),
            ]);
            s.series = lists(vec![
                entry("Murderbot Diaries", 150, 2),
                entry("Barsetshire", 70, 0),
            ]);
            s
        }
        "stats-week" => {
            let first = Day::new(2026, 10, 19);
            let week = [72u64, 58, 38, 44, 0, 0, 0];
            let mut s = base(StatsRange::Week, first, first.plus(6));
            s.elapsed_days = 4;
            s.bars = day_bars(first, &week, 7);
            s.seconds = week.iter().sum::<u64>() * 60;
            s.finished = vec![finished("Station Eleven", Day::new(2026, 10, 20), 16)];
            s.finished_count = 1;
            s.finished_before = Some(1);
            s.pages = 333;
            s.paged_books = 1;
            s.words = 93_000;
            s.counted_books = 1;
            s.longest_streak = Some(Streak {
                days: 4,
                first,
                last: first.plus(3),
            });
            s.words_per_minute = Some(291);
            s.average_rating = Some(4.0);
            s.rated_books = 1;
            s.by_hour = minutes(&[
                0, 0, 0, 0, 0, 0, 0, 6, 8, 0, 0, 0, 12, 4, 0, 0, 0, 6, 10, 18, 26, 42, 60, 20,
            ]);
            s.by_weekday = minutes(&week);
            s.authors = lists(vec![
                entry("Emily St. John Mandel", 110, 1),
                entry("George Eliot", 75, 0),
                entry("Kazuo Ishiguro", 67, 0),
            ]);
            s.genres = lists(vec![
                entry("Literary fiction", 177, 1),
                entry("Classics", 75, 0),
                entry("Science fiction", 110, 1),
            ]);
            s
        }
        "stats-year" => {
            let year = [
                1420u64, 1180, 1610, 980, 1320, 1840, 2050, 1860, 1240, 1420, 0, 0,
            ];
            let mut s = base(
                StatsRange::Year,
                Day::new(2026, 1, 1),
                Day::new(2026, 12, 31),
            );
            s.elapsed_days = 295;
            s.bars = month_bars((2026, 1), &year);
            s.seconds = year.iter().sum::<u64>() * 60;
            s.finished = year_books(false);
            s.finished_count = 38;
            s.finished_before = Some(31);
            s.pages = 12_904;
            s.paged_books = 38;
            s.words = 3_600_000;
            s.counted_books = 33;
            s.longest_streak = Some(Streak {
                days: 23,
                first: Day::new(2026, 8, 3),
                last: Day::new(2026, 8, 25),
            });
            s.words_per_minute = Some(287);
            s.average_rating = Some(4.1);
            s.rated_books = 35;
            s.by_hour = minutes(&[
                40, 12, 0, 0, 0, 0, 90, 260, 300, 80, 60, 120, 380, 190, 80, 60, 120, 300, 420,
                520, 840, 1260, 1580, 640,
            ]);
            s.by_weekday = minutes(&[2140, 1680, 1920, 1760, 2380, 2600, 2440]);
            s.authors = lists(vec![
                entry("Kazuo Ishiguro", h(22), 4),
                entry("George Eliot", h(18) + 30, 2),
                entry("Jane Austen", h(14) + 10, 3),
                entry("Susanna Clarke", h(9) + 40, 2),
                entry("Andy Weir", h(8) + 20, 2),
            ]);
            s.genres = lists(vec![
                entry("Literary fiction", h(88), 14),
                entry("Classics", h(61), 9),
                entry("Science fiction", h(29), 6),
                entry("Fantasy", h(24), 5),
                entry("Romance", h(12), 3),
            ]);
            s.series = lists(vec![
                entry("Murderbot Diaries", h(9) + 10, 5),
                entry("Barsetshire", h(7) + 40, 2),
                entry("The Expanse", h(6) + 30, 1),
            ]);
            s
        }
        "stats-all" => {
            // The months from March 2022 to October 2026, as the board draws them.
            let all: Vec<u64> = (0..56u64).map(|i| 500 + (i * 7919 + 13) % 1400).collect();
            let mut s = base(StatsRange::AllTime, Day::new(2022, 3, 4), TODAY);
            s.previous = None;
            s.finished_before = None;
            s.elapsed_days = 1694;
            s.bars = month_bars((2022, 3), &all);
            s.seconds = all.iter().sum::<u64>() * 60;
            s.undated_seconds = h(64) * 60;
            s.finished = year_books(true);
            s.finished_count = 241;
            s.pages = 84_120;
            s.paged_books = 241;
            s.words = 22_000_000;
            s.counted_books = 198;
            s.longest_streak = Some(Streak {
                days: 23,
                first: Day::new(2026, 8, 3),
                last: Day::new(2026, 8, 25),
            });
            s.words_per_minute = Some(286);
            s.average_rating = Some(3.9);
            s.rated_books = 226;
            s.by_hour = minutes(&[
                120, 40, 0, 0, 0, 0, 300, 900, 1100, 300, 200, 500, 1300, 700, 300, 200, 400, 1100,
                1500, 1900, 3000, 4400, 5600, 2300,
            ]);
            s.by_weekday = minutes(&[7800, 6100, 7000, 6400, 8600, 9400, 8800]);
            s.authors = lists(vec![
                entry("Kazuo Ishiguro", h(61), 9),
                entry("Jane Austen", h(54), 7),
                entry("George Eliot", h(41), 4),
                entry("Charlotte Brontë", h(28), 3),
                entry("Andy Weir", h(22), 3),
            ]);
            s.genres = lists(vec![
                entry("Literary fiction", h(262), 71),
                entry("Classics", h(190), 48),
                entry("Science fiction", h(96), 33),
                entry("Fantasy", h(80), 29),
                entry("Romance", h(41), 17),
            ]);
            s.series = lists(vec![
                entry("Murderbot Diaries", h(22), 7),
                entry("Barsetshire", h(19), 6),
                entry("The Expanse", h(18), 4),
                entry("Discworld", h(14), 8),
            ]);
            s.review_years = vec![2025, 2024, 2023, 2022];
            s
        }
        "stats-empty" => {
            let first = Day::new(2026, 10, 12);
            let mut s = base(StatsRange::Week, first, first.plus(6));
            s.next = Some(first.plus(7));
            s.elapsed_days = 7;
            s.bars = day_bars(first, &[], 7);
            s.current_streak = 0;
            s
        }
        // The first week of 2025 after Year 2025: "Today", no time from the reader, the
        // Kobo time without a date, and a streak of today only (`StatsWeekPast.dc.html`).
        "stats-week-past" => {
            let first = Day::new(2024, 12, 30);
            let mut s = base(StatsRange::Week, first, first.plus(6));
            s.next = Some(first.plus(7));
            s.elapsed_days = 7;
            s.bars = day_bars(first, &[], 7);
            s.undated_seconds = h(64) * 60;
            s.current_streak = 1;
            s.finished = vec![finished("Station Eleven", Day::new(2025, 1, 2), 16)];
            s.finished_count = 1;
            s.finished_before = Some(0);
            s.pages = 333;
            s.paged_books = 1;
            s.words = 93_000;
            s.counted_books = 1;
            s.average_rating = Some(4.0);
            s.rated_books = 1;
            s
        }
        // All time with only Kobo time without a date (`StatsAllKobo.dc.html`).
        "stats-all-kobo" => {
            let mut s = sample("stats-all")?;
            // The core gives the month of today, empty, as the one bar of the chart.
            s.bars = month_bars((s.today.year, s.today.month), &[0]);
            s.seconds = 0;
            s.by_hour = vec![0; 24];
            s.by_weekday = vec![0; 7];
            s
        }
        _ => return None,
    })
}

fn book(title: &str, finished: Option<Day>) -> ReviewBook {
    let row = row(title);
    ReviewBook {
        library: LibraryId("home".into()),
        book: row.id,
        title: row.title,
        authors: row.authors,
        cover: row.thumb_path,
        finished,
    }
}

/// The months of the shelf of the sample year: a month of 13 books ("and 3 more"), months
/// without a book, and the books of the boards.
fn shelf() -> Vec<ShelfMonth> {
    let d = |m, day| Some(Day::new(2026, m, day));
    let month = |m: u8, books: Vec<ReviewBook>, more: u32| ShelfMonth {
        month: m,
        books,
        more,
    };
    vec![
        month(1, vec![book("Middlemarch", d(1, 9))], 0),
        month(
            3,
            vec![
                book("Piranesi", d(3, 4)),
                book("Project Hail Mary", d(3, 18)),
            ],
            0,
        ),
        month(4, sample_books(10), 3),
        month(6, vec![book("The Remains of the Day", d(6, 21))], 0),
        month(
            9,
            vec![
                book("Klara and the Sun", d(9, 2)),
                book("Station Eleven", d(9, 20)),
            ],
            0,
        ),
        month(10, vec![book("Piranesi", d(10, 3))], 0),
    ]
}

/// The twelve cards of the boards of year in review, with the shelf and the authors.
pub fn review() -> YearReview {
    let month_seconds: Vec<u64> = [69u64, 58, 79, 48, 64, 90, 91, 100, 60, 69, 0, 0]
        .iter()
        .map(|p| p * 31 * 36)
        .collect();
    let by_hour: Vec<u64> = [
        3u64, 1, 0, 0, 0, 0, 6, 16, 19, 5, 4, 8, 24, 12, 5, 4, 8, 19, 27, 33, 53, 80, 100, 41,
    ]
    .iter()
    .map(|p| p * 600)
    .collect();
    let d = |m, day| Some(Day::new(2026, m, day));
    YearReview {
        year: 2026,
        shelf: shelf(),
        authors: Some(ReviewAuthors {
            count: 23,
            names: ["Kazuo Ishiguro", "George Eliot", "Emily St. John Mandel"]
                .map(String::from)
                .to_vec(),
        }),
        cards: vec![
            ReviewCard::Totals {
                seconds: 214 * 3600 + 600,
                finished: 38,
                pages: 12_904,
                covers: vec![
                    book("Middlemarch", d(6, 12)),
                    book("Piranesi", d(10, 3)),
                    book("Klara and the Sun", d(10, 11)),
                ],
            },
            ReviewCard::FirstLast {
                first: book("Middlemarch", d(1, 9)),
                last: book("Station Eleven", d(10, 20)),
            },
            ReviewCard::TopAuthor {
                name: "Kazuo Ishiguro".into(),
                seconds: 22 * 3600,
                books: 4,
                covers: vec![
                    book("Klara and the Sun", d(10, 11)),
                    book("The Remains of the Day", d(7, 21)),
                ],
            },
            ReviewCard::TopGenre {
                name: "Historical fiction".into(),
                seconds: 88 * 3600,
                books: 14,
                share: 41,
                top: vec![
                    entry("Historical fiction", h(88), 14),
                    entry("Classics", h(61), 9),
                    entry("Science fiction", h(29), 6),
                    entry("Fantasy", h(24), 5),
                ],
            },
            ReviewCard::LongestBook {
                book: book("Middlemarch", d(6, 12)),
                pages: 880,
            },
            ReviewCard::FastestFinish {
                book: book("Project Hail Mary", d(9, 14)),
                days: 4,
                started: Day::new(2026, 9, 11),
                pages: Some(476),
            },
            ReviewCard::HighestRated {
                book: book("Piranesi", d(10, 3)),
                rating: 20,
                others: 8,
                covers: vec![book("Project Hail Mary", d(9, 14))],
            },
            ReviewCard::MostHighlighted {
                book: book("Middlemarch", None),
                highlights: 41,
                quote: "If we had a keen vision and feeling of all ordinary human life, it would be like hearing the grass grow and the squirrel’s heart beat.".into(),
                made: Day::new(2026, 6, 3),
            },
            ReviewCard::LongestStreak {
                streak: Streak {
                    days: 23,
                    first: Day::new(2026, 8, 3),
                    last: Day::new(2026, 8, 25),
                },
            },
            ReviewCard::When {
                busiest_month: 8,
                month_seconds,
                favourite_hour: 22,
                by_hour,
            },
            ReviewCard::WordsSaved {
                count: 57,
                first: "liminal".into(),
                first_book: Some("Piranesi".into()),
                sample: ["liminal", "perfunctory", "forlorn", "vellichor", "find one’s feet"]
                    .map(String::from)
                    .to_vec(),
            },
            ReviewCard::Summary {
                seconds: 214 * 3600,
                finished: 38,
                pages: 12_904,
                longest_streak: Some(23),
                top_author: Some("Kazuo Ishiguro".into()),
                top_genre: Some("Historical fiction".into()),
                covers: ["Middlemarch", "Piranesi", "Klara and the Sun", "Project Hail Mary", "Station Eleven"]
                    .map(|t| book(t, None))
                    .to_vec(),
            },
        ],
    }
}

/// The card of the library on `LibraryYearCard.dc.html`. `closed`: the user closed the
/// card, and only the row of the sidebar shows (`LibraryYearRow.dc.html`).
pub fn teaser(closed: bool) -> ReviewTeaser {
    ReviewTeaser {
        year: 2026,
        seconds: 214 * 3600,
        finished: 38,
        top_author: Some("Kazuo Ishiguro".into()),
        closed,
        // The 3 books finished last, the latest first: the first covers of the summary.
        covers: ["Middlemarch", "Piranesi", "Klara and the Sun"]
            .map(|t| book(t, None))
            .to_vec(),
    }
}

/// The capture screen of the summary card with 9 covers: a row of 5 and a row of 4 centred
/// under it, the grid centred between the figures and the mark (`docs/reading/stats.md`,
/// "The grid of the summary").
pub const STORY_9_COVERS: &str = "story-9-covers";
/// The capture screen of the summary card with 25 covers: rows of 9, 9, and 7. The board
/// `LinuxYearReviewSummary.dc.html` shows the same rows at the bottom of the room.
pub const STORY_25_COVERS: &str = "story-25-covers";
/// The capture screen of the summary card with the most covers: 3 rows of 9.
pub const STORY_27_COVERS: &str = "story-27-covers";

/// The capture screen of the card of the top author with 5 covers: a row of 2 over a row of
/// 3, at the left and at the bottom (`docs/reading/stats.md`, "The grid of a card").
pub const STORY_AUTHOR_5_COVERS: &str = "story-3-5-covers";
/// The capture screen of the card of the top author with 8 covers: 2 rows of 4.
pub const STORY_AUTHOR_8_COVERS: &str = "story-3-8-covers";
/// The capture screen of the card of the highest rated books with the most covers: 2 rows
/// of 6.
pub const STORY_RATED_12_COVERS: &str = "story-7-12-covers";

/// A thin year (`docs/reading/stats.md`, "The cards"): one book by one author, so only
/// Totals and the summary, a shelf of one book, and one author.
pub fn thin_review() -> YearReview {
    let piranesi = book("Piranesi", Some(Day::new(2026, 3, 4)));
    YearReview {
        year: 2026,
        shelf: vec![ShelfMonth {
            month: 3,
            books: vec![piranesi.clone()],
            more: 0,
        }],
        authors: Some(ReviewAuthors {
            count: 1,
            names: vec!["Susanna Clarke".into()],
        }),
        cards: vec![
            ReviewCard::Totals {
                seconds: 7 * 3600,
                finished: 1,
                pages: 272,
                covers: vec![piranesi.clone()],
            },
            ReviewCard::Summary {
                seconds: 7 * 3600,
                finished: 1,
                pages: 272,
                longest_streak: Some(3),
                top_author: Some("Susanna Clarke".into()),
                top_genre: None,
                covers: vec![piranesi],
            },
        ],
    }
}

/// The capture screen of the card of the shelf in its breather.
pub const STORY_SHELF_BREATH: &str = "story-9-breath";
/// The capture screen of the card of the shelf early in its glide: October and September,
/// with their names.
pub const STORY_SHELF_GLIDE: &str = "story-9-shelf";
/// The capture screen of the first card with the music pill open.
pub const STORY_MUSIC_OPEN: &str = "story-1-music-open";

/// The sample books in turn, `count` of them.
fn sample_books(count: usize) -> Vec<ReviewBook> {
    BOOKS
        .iter()
        .cycle()
        .take(count)
        .map(|(title, _, _)| book(title, None))
        .collect()
}

/// The number of covers of a capture screen of the summary card with many covers.
fn many_covers(screen: &str) -> Option<usize> {
    match screen {
        STORY_9_COVERS => Some(9),
        STORY_25_COVERS => Some(25),
        STORY_27_COVERS => Some(27),
        _ => None,
    }
}

/// The story of a capture screen: the twelve cards of the boards, and for
/// [`STORY_9_COVERS`], [`STORY_25_COVERS`], and [`STORY_27_COVERS`] a summary of 9, 25, or
/// 27 covers, the sample books in turn.
pub fn review_for(screen: &str) -> YearReview {
    if screen.starts_with("thin-") {
        return thin_review();
    }
    let mut review = review();
    if let Some(count) = many_covers(screen)
        && let Some(ReviewCard::Summary { covers, .. }) = review.cards.last_mut()
    {
        *covers = sample_books(count);
    }
    for card in &mut review.cards {
        match card {
            ReviewCard::TopAuthor { covers, books, .. } if screen == STORY_AUTHOR_5_COVERS => {
                *covers = sample_books(5);
                *books = 5;
            }
            ReviewCard::TopAuthor { covers, books, .. } if screen == STORY_AUTHOR_8_COVERS => {
                *covers = sample_books(8);
                *books = 8;
            }
            ReviewCard::HighestRated {
                book,
                covers,
                others,
                ..
            } if screen == STORY_RATED_12_COVERS => {
                let mut all = sample_books(12);
                *book = all.remove(0);
                *covers = all;
                *others = 11;
            }
            _ => {}
        }
    }
    review
}

/// Which card of the story a capture screen shows.
#[derive(Clone, Copy)]
pub enum StoryPick {
    /// The card at this index.
    Index(usize),
    /// The last card.
    Last,
    /// The first card of the core that matches.
    Kind(fn(&ReviewCard) -> bool),
}

/// The moment of the card that a capture screen shows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StoryMoment {
    /// A card of figures at half its time, a framing card with all its lines, and the card
    /// of the shelf at its last words.
    Settled,
    /// The card of the shelf in its breather.
    Breath,
    /// The card of the shelf at a tenth of its glide.
    Glide,
    /// The music pill open.
    MusicOpen,
}

/// The card and the moment of a story screen: `story-3` is the third card, `thin-3` the
/// third card of the thin year, and the screens of the summary with many covers
/// ([`many_covers`]) the last.
pub fn story_screen(screen: &str) -> Option<(StoryPick, StoryMoment)> {
    if many_covers(screen).is_some() {
        return Some((StoryPick::Last, StoryMoment::Settled));
    }
    let author: fn(&ReviewCard) -> bool = |c| matches!(c, ReviewCard::TopAuthor { .. });
    let rated: fn(&ReviewCard) -> bool = |c| matches!(c, ReviewCard::HighestRated { .. });
    match screen {
        STORY_AUTHOR_5_COVERS | STORY_AUTHOR_8_COVERS => {
            return Some((StoryPick::Kind(author), StoryMoment::Settled));
        }
        STORY_RATED_12_COVERS => return Some((StoryPick::Kind(rated), StoryMoment::Settled)),
        STORY_SHELF_BREATH => return Some((StoryPick::Index(8), StoryMoment::Breath)),
        STORY_SHELF_GLIDE => return Some((StoryPick::Index(8), StoryMoment::Glide)),
        STORY_MUSIC_OPEN => return Some((StoryPick::Index(0), StoryMoment::MusicOpen)),
        _ => {}
    }
    let (prefix, most) = if screen.starts_with("thin-") {
        ("thin-", 9)
    } else {
        ("story-", 20)
    };
    screen
        .strip_prefix(prefix)?
        .parse::<usize>()
        .ok()
        .filter(|n| (1..=most).contains(n))
        .map(|n| (StoryPick::Index(n - 1), StoryMoment::Settled))
}
