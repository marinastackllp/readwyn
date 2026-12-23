//! The sample data of the sort, the filter, and the series boards: `LibrarySortAuthor`,
//! `LibraryFilterGenre`, `LibraryGroupSeries`, `LibraryGroupSeriesDrawn`,
//! `LibraryGroupSeriesList`, `LibrarySeries`, `LibrarySeriesStart`, and `LibrarySeriesDone`.

use ryn_api::*;

use super::cover_of;

pub const BARSETSHIRE: &str = "Chronicles of Barsetshire";
pub const EARTHSEA: &str = "The Earthsea Cycle";

fn book(id: u64, title: &str, author: &str) -> BookRow {
    BookRow {
        id: BookId(id),
        title: title.into(),
        authors: vec![author.into()],
        series: None,
        status: None,
        shelves: Vec::new(),
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: date("2019-03-12"),
        languages: vec!["eng".into()],
        formats: vec![Format::Epub],
        readable: true,
        cover_path: cover_of(title),
        thumb_path: cover_of(title),
        highlights: 0,
        notes: 0,
        reviewed: false,
        series_group: None,
    }
}

/// A book without a cover image: it shows its drawn cover.
fn drawn(id: u64, title: &str, author: &str) -> BookRow {
    BookRow {
        cover_path: None,
        thumb_path: None,
        ..book(id, title, author)
    }
}

fn date(date: &str) -> Timestamp {
    Timestamp::parse_rfc3339(&format!("{date}T12:00:00Z")).unwrap()
}

/// The last read of a row of a board: "Today", "Yesterday", or a date.
fn read_at(when: &str) -> Timestamp {
    const DAY: i64 = 86_400_000;
    match when {
        "today" => Timestamp(Timestamp::now().0 - 1000),
        "yesterday" => Timestamp(Timestamp::now().0 - DAY),
        other => date(other),
    }
}

fn reading(
    mut row: BookRow,
    status: ReadingStatus,
    percent: Option<f32>,
    rating: Option<u8>,
    last: Option<&str>,
) -> BookRow {
    row.status = Some(status);
    row.percent_read = percent;
    row.rating = rating;
    row.last_read = last.map(read_at);
    row
}

fn in_series(mut row: BookRow, name: &str, number: f64) -> BookRow {
    row.series = Some(SeriesRef {
        name: name.into(),
        index: number,
    });
    row
}

fn series_row(mut head: BookRow, name: &str, rows: Vec<BookRow>, size: u32, read: u32) -> BookRow {
    head.series_group = Some(Box::new(SeriesGroup {
        name: name.into(),
        rows,
        size: Some(size),
        read: Some(read),
    }));
    head
}

fn barsetshire(warden: BookRow) -> Vec<BookRow> {
    vec![
        in_series(warden, BARSETSHIRE, 1.0),
        in_series(
            book(22, "Barchester Towers", "Anthony Trollope"),
            BARSETSHIRE,
            2.0,
        ),
        in_series(
            book(23, "Doctor Thorne", "Anthony Trollope"),
            BARSETSHIRE,
            3.0,
        ),
        in_series(
            book(25, "The Small House at Allington", "Anthony Trollope"),
            BARSETSHIRE,
            5.0,
        ),
        in_series(
            book(26, "The Last Chronicle of Barset", "Anthony Trollope"),
            BARSETSHIRE,
            6.0,
        ),
    ]
}

fn earthsea(tombs: BookRow) -> Vec<BookRow> {
    vec![
        in_series(
            book(31, "A Wizard of Earthsea", "Ursula K. Le Guin"),
            EARTHSEA,
            1.0,
        ),
        in_series(tombs, EARTHSEA, 2.0),
        in_series(
            book(33, "The Farthest Shore", "Ursula K. Le Guin"),
            EARTHSEA,
            3.0,
        ),
        in_series(drawn(34, "Tehanu", "Ursula K. Le Guin"), EARTHSEA, 4.0),
        in_series(
            drawn(35, "Tales from Earthsea", "Ursula K. Le Guin"),
            EARTHSEA,
            5.0,
        ),
        in_series(
            drawn(36, "The Other Wind", "Ursula K. Le Guin"),
            EARTHSEA,
            6.0,
        ),
    ]
}

pub fn is_series_screen(screen: &str) -> bool {
    matches!(
        screen,
        "library-sort-author"
            | "library-filter-genre"
            | "group-series"
            | "group-series-drawn"
            | "group-series-list"
            | "series"
            | "series-start"
            | "series-done"
    )
}

pub fn rows(screen: &str) -> Vec<BookRow> {
    match screen {
        "library-sort-author" => sort_author_rows(),
        "library-filter-genre" => filter_genre_rows(),
        "group-series-list" => group_list_rows(),
        "group-series-drawn" => group_rows(true),
        _ => group_rows(false),
    }
}

/// `LibrarySortAuthor.dc.html`.
fn sort_author_rows() -> Vec<BookRow> {
    use ReadingStatus::*;
    let reading_at = |id, title, author, status, percent, rating, last| {
        reading(book(id, title, author), status, percent, rating, last)
    };
    vec![
        reading_at(
            1,
            "Persuasion",
            "Jane Austen",
            Read,
            Some(100.),
            Some(20),
            Some("2026-03-12"),
        ),
        reading_at(
            2,
            "Jane Eyre",
            "Charlotte Brontë",
            Read,
            Some(100.),
            Some(16),
            Some("2026-08-03"),
        ),
        reading_at(
            3,
            "Piranesi",
            "Susanna Clarke",
            Read,
            Some(100.),
            Some(20),
            Some("2026-09-28"),
        ),
        reading_at(
            4,
            "Middlemarch",
            "George Eliot",
            CurrentlyReading,
            Some(22.),
            Some(16),
            Some("today"),
        ),
        reading_at(
            5,
            "Klara and the Sun",
            "Kazuo Ishiguro",
            ToRead,
            None,
            None,
            None,
        ),
        reading_at(
            6,
            "The Remains of the Day",
            "Kazuo Ishiguro",
            Read,
            Some(100.),
            Some(20),
            Some("2026-06-06"),
        ),
        reading_at(
            7,
            "Station Eleven",
            "Emily St. John Mandel",
            ToRead,
            None,
            None,
            None,
        ),
        reading_at(
            8,
            "Frankenstein",
            "Mary Shelley",
            Read,
            Some(100.),
            Some(16),
            Some("2026-01-19"),
        ),
        reading_at(
            9,
            "Project Hail Mary",
            "Andy Weir",
            ToRead,
            None,
            None,
            None,
        ),
        reading_at(
            10,
            "Tomorrow, and Tomorrow, and Tomorrow",
            "Gabrielle Zevin",
            CurrentlyReading,
            Some(62.),
            None,
            Some("yesterday"),
        ),
    ]
}

/// `LibraryFilterGenre.dc.html`.
fn filter_genre_rows() -> Vec<BookRow> {
    let mut middlemarch = book(1, "Middlemarch", "George Eliot");
    middlemarch.percent_read = Some(22.);
    middlemarch.status = Some(ReadingStatus::CurrentlyReading);
    vec![
        middlemarch,
        drawn(2, "The Mill on the Floss", "George Eliot"),
        drawn(3, "Silas Marner", "George Eliot"),
        drawn(4, "Adam Bede", "George Eliot"),
        book(5, "Persuasion", "Jane Austen"),
        book(6, "Jane Eyre", "Charlotte Brontë"),
        book(7, "Frankenstein", "Mary Shelley"),
    ]
}

/// The books of `LibraryFilter.dc.html` with its two filters (Shelf: Victorian, Author:
/// George Eliot): Middlemarch, which is being read, two books to read, and one read.
pub fn filter_eliot_rows() -> Vec<BookRow> {
    let mut rows: Vec<BookRow> = filter_genre_rows().into_iter().take(4).collect();
    for (row, status) in rows.iter_mut().skip(1).zip([
        ReadingStatus::ToRead,
        ReadingStatus::ToRead,
        ReadingStatus::Read,
    ]) {
        row.status = Some(status);
    }
    rows
}

/// The counts of the status tabs of `LibraryFilter.dc.html`.
pub fn filter_eliot_tabs() -> Facets {
    Facets {
        total: 4,
        statuses: vec![
            (ReadingStatus::CurrentlyReading, 1),
            (ReadingStatus::ToRead, 2),
            (ReadingStatus::Read, 1),
        ],
        ..Facets::default()
    }
}

/// The counts of the status tabs of `LibraryFilterGenre.dc.html`.
pub fn filter_genre_tabs() -> Facets {
    Facets {
        total: 7,
        statuses: vec![
            (ReadingStatus::CurrentlyReading, 1),
            (ReadingStatus::ToRead, 3),
            (ReadingStatus::Read, 3),
        ],
        ..Facets::default()
    }
}

/// The genres and the tags of `LibraryFilterGenre.dc.html`.
pub fn labels(facets: &mut Facets) {
    let values = |list: &[(&str, u32)]| {
        list.iter()
            .map(|(value, count)| FacetValue {
                value: (*value).into(),
                count: *count,
            })
            .collect::<Vec<_>>()
    };
    facets.genres = values(&[
        ("literary-fiction", 58),
        ("fantasy", 44),
        ("mystery-thriller", 37),
        ("romance", 29),
        ("science-fiction", 26),
        ("history", 21),
        ("poetry", 12),
        ("biography-memoir", 11),
        ("horror", 9),
        ("drama", 7),
        ("young-adult", 6),
        ("philosophy-religion", 5),
        ("travel-places", 4),
        ("other", 3),
    ]);
    facets.tags = values(&[
        ("19th century", 31),
        ("Gift from Mum", 7),
        ("Reread", 12),
        ("Signed", 2),
    ]);
    // "3 of 41 tags · type to find more": the other tags have one book each.
    let more = (facets.tags.len()..41).map(|n| FacetValue {
        value: format!("Sample tag {n}"),
        count: 1,
    });
    facets.tags.extend(more);
}

/// `LibraryGroupSeries.dc.html`, and with drawn covers `LibraryGroupSeriesDrawn.dc.html`.
fn group_rows(with_drawn: bool) -> Vec<BookRow> {
    let warden = if with_drawn {
        drawn(21, "The Warden", "Anthony Trollope")
    } else {
        book(21, "The Warden", "Anthony Trollope")
    };
    let tombs = if with_drawn {
        drawn(32, "The Tombs of Atuan", "Ursula K. Le Guin")
    } else {
        book(32, "The Tombs of Atuan", "Ursula K. Le Guin")
    };
    let progress = |mut row: BookRow, percent| {
        row.percent_read = Some(percent);
        row.status = Some(ReadingStatus::CurrentlyReading);
        row
    };
    let barset = barsetshire(warden);
    let earth = earthsea(tombs);
    let mut rows = vec![
        progress(book(1, "Middlemarch", "George Eliot"), 22.),
        series_row(barset[2].clone(), BARSETSHIRE, barset, 6, 2),
        progress(book(3, "பொன்னியின் செல்வன்", "Kalki Krishnamurthy"), 41.),
        book(4, "Persuasion", "Jane Austen"),
        book(5, "Piranesi", "Susanna Clarke"),
        book(6, "Klara and the Sun", "Kazuo Ishiguro"),
        series_row(earth[0].clone(), EARTHSEA, earth, 6, 3),
        book(8, "Frankenstein", "Mary Shelley"),
        book(9, "Project Hail Mary", "Andy Weir"),
        book(10, "Station Eleven", "Emily St. John Mandel"),
        book(11, "Jane Eyre", "Charlotte Brontë"),
        book(12, "The Remains of the Day", "Kazuo Ishiguro"),
    ];
    if with_drawn {
        let foundation: Vec<BookRow> = ["Foundation", "Foundation and Empire", "Second Foundation"]
            .into_iter()
            .enumerate()
            .map(|(i, title)| {
                in_series(
                    drawn(41 + i as u64, title, "Isaac Asimov"),
                    "Foundation",
                    i as f64 + 1.,
                )
            })
            .collect();
        rows[7] = series_row(foundation[0].clone(), "Foundation", foundation, 7, 1);
        let wolf_hall: Vec<BookRow> = ["Wolf Hall", "Bring Up the Bodies"]
            .into_iter()
            .enumerate()
            .map(|(i, title)| {
                in_series(
                    drawn(51 + i as u64, title, "Hilary Mantel"),
                    "The Wolf Hall Trilogy",
                    i as f64 + 1.,
                )
            })
            .collect();
        rows[8] = series_row(
            wolf_hall[0].clone(),
            "The Wolf Hall Trilogy",
            wolf_hall,
            3,
            1,
        );
    }
    rows
}

/// `LibraryGroupSeriesList.dc.html`.
fn group_list_rows() -> Vec<BookRow> {
    use ReadingStatus::*;
    let added = |mut row: BookRow, day: &str| {
        row.date_added = date(day);
        row
    };
    let barset = barsetshire(book(21, "The Warden", "Anthony Trollope"));
    let earth = earthsea(book(32, "The Tombs of Atuan", "Ursula K. Le Guin"));
    let thorne = added(
        reading(
            barset[2].clone(),
            CurrentlyReading,
            Some(34.),
            None,
            Some("yesterday"),
        ),
        "2024-02-02",
    );
    let tombs = added(
        reading(
            earth[0].clone(),
            Read,
            Some(100.),
            Some(20),
            Some("2026-08-03"),
        ),
        "2021-11-09",
    );
    vec![
        reading(
            book(1, "Middlemarch", "George Eliot"),
            CurrentlyReading,
            Some(22.),
            Some(16),
            Some("today"),
        ),
        series_row(thorne, BARSETSHIRE, barset, 6, 2),
        added(
            reading(
                book(3, "பொன்னியின் செல்வன்", "Kalki Krishnamurthy"),
                CurrentlyReading,
                Some(41.),
                None,
                Some("2026-10-09"),
            ),
            "2025-06-01",
        ),
        series_row(tombs, EARTHSEA, earth, 6, 3),
        added(
            reading(
                book(6, "Klara and the Sun", "Kazuo Ishiguro"),
                Read,
                Some(100.),
                Some(16),
                Some("2026-08-14"),
            ),
            "2021-03-03",
        ),
        reading(
            book(4, "Persuasion", "Jane Austen"),
            NextUp,
            None,
            None,
            None,
        ),
        reading(
            drawn(7, "Walden", "Henry David Thoreau"),
            ToRead,
            None,
            None,
            None,
        ),
        reading(
            book(8, "Frankenstein", "Mary Shelley"),
            DidNotFinish,
            Some(35.),
            None,
            Some("2026-01-03"),
        ),
        added(
            reading(
                book(9, "Project Hail Mary", "Andy Weir"),
                Read,
                Some(100.),
                Some(20),
                Some("2025-12-02"),
            ),
            "2021-05-06",
        ),
        added(
            reading(
                book(10, "Station Eleven", "Emily St. John Mandel"),
                Read,
                Some(100.),
                Some(16),
                Some("2025-07-19"),
            ),
            "2020-08-08",
        ),
    ]
}

fn place(number: f64, row: BookRow, finished: bool) -> SeriesPlace {
    SeriesPlace::Book {
        number,
        row,
        finished,
    }
}

pub fn page(screen: &str) -> SeriesPage {
    use ReadingStatus::*;
    let trollope = "Anthony Trollope";
    let warden = |row| reading(row, Read, Some(100.), None, None);
    match screen {
        "series-start" => {
            let le_guin = "Ursula K. Le Guin";
            SeriesPage {
                name: EARTHSEA.into(),
                authors: vec![le_guin.into()],
                books: 5,
                size: Some(11),
                read: Some(0),
                next: Some(SeriesNext {
                    step: SeriesStep::Start,
                    book: BookId(31),
                    title: "A Wizard of Earthsea".into(),
                }),
                places: vec![
                    place(1., book(31, "A Wizard of Earthsea", le_guin), false),
                    place(1.5, drawn(34, "The Word of Unbinding", le_guin), false),
                    place(2., book(32, "The Tombs of Atuan", le_guin), false),
                    place(3., book(33, "The Farthest Shore", le_guin), false),
                    SeriesPlace::Missing { from: 4, to: 9 },
                    place(10., drawn(35, "The Other Wind", le_guin), false),
                ],
            }
        }
        "series-done" => SeriesPage {
            name: BARSETSHIRE.into(),
            authors: vec![trollope.into()],
            books: 6,
            size: Some(6),
            read: Some(6),
            next: Some(SeriesNext {
                step: SeriesStep::ReadAgain,
                book: BookId(21),
                title: "The Warden".into(),
            }),
            places: vec![
                place(1., warden(book(21, "The Warden", trollope)), true),
                place(2., warden(book(22, "Barchester Towers", trollope)), true),
                place(3., warden(book(23, "Doctor Thorne", trollope)), true),
                place(4., warden(drawn(24, "Framley Parsonage", trollope)), true),
                place(
                    5.,
                    warden(book(25, "The Small House at Allington", trollope)),
                    true,
                ),
                place(
                    6.,
                    warden(book(26, "The Last Chronicle of Barset", trollope)),
                    true,
                ),
            ],
        },
        _ => SeriesPage {
            name: BARSETSHIRE.into(),
            authors: vec![trollope.into()],
            books: 5,
            size: Some(6),
            read: Some(2),
            next: Some(SeriesNext {
                step: SeriesStep::Continue,
                book: BookId(23),
                title: "Doctor Thorne".into(),
            }),
            places: vec![
                place(1., warden(book(21, "The Warden", trollope)), true),
                place(2., warden(book(22, "Barchester Towers", trollope)), true),
                place(
                    3.,
                    reading(
                        book(23, "Doctor Thorne", trollope),
                        CurrentlyReading,
                        Some(34.),
                        None,
                        None,
                    ),
                    false,
                ),
                SeriesPlace::Missing { from: 4, to: 4 },
                place(
                    5.,
                    book(25, "The Small House at Allington", trollope),
                    false,
                ),
                place(
                    6.,
                    book(26, "The Last Chronicle of Barset", trollope),
                    false,
                ),
            ],
        },
    }
}
