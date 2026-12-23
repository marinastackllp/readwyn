use std::path::PathBuf;

use ryn_api::{
    ApiError, ApiResult, BookDetail, BookId, BookKind, BookRow, Bookmark, ComicBook, ComicPage,
    FileInfo, Format, ReadOutcome, ReadRecord, ReadingDirection, ReadingStatus, SeriesRef,
    TimeLeft, Timestamp,
};

pub const LANTERN: BookId = BookId(1);
pub const NIGHT_TRAIN: BookId = BookId(2);
pub const BROKEN: BookId = BookId(3);

pub fn is_comic_screen(screen: &str) -> bool {
    screen.starts_with("comic")
}

fn pages_dir() -> PathBuf {
    std::env::var_os("RYN_COMIC_PAGES")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp/comic-pages"))
}

fn pages(book: BookId) -> (&'static str, Vec<(String, u32, u32)>) {
    match book {
        NIGHT_TRAIN => (
            "kyoto",
            (1..=12)
                .map(|n| {
                    let name = if n == 12 {
                        "012.webp".to_owned()
                    } else {
                        format!("{n:03}.jpg")
                    };
                    let width = if n == 5 { 2000 } else { 1000 };
                    (format!("Night Train to Kyoto/{name}"), width, 1500)
                })
                .collect(),
        ),
        BROKEN => (
            "broken",
            ["p01.jpg", "p02.jpg", "p03.jpg", "p04.gif", "p05.jpg"]
                .iter()
                .map(|name| {
                    let size = if *name == "p03.jpg" { 0 } else { 600 };
                    ((*name).to_owned(), size, size * 3 / 2)
                })
                .collect(),
        ),
        _ => (
            "lantern",
            (1..=10)
                .map(|n| {
                    let name = if n == 10 {
                        "p10.png".to_owned()
                    } else {
                        format!("p{n:02}.jpg")
                    };
                    let width = if n == 6 { 2000 } else { 1000 };
                    (name, width, 1500)
                })
                .collect(),
        ),
    }
}

fn comic_pages(book: BookId) -> Vec<ComicPage> {
    pages(book)
        .1
        .into_iter()
        .map(|(name, width, height)| ComicPage {
            name,
            width,
            height,
            spread: width > height,
        })
        .collect()
}

fn facts(book: BookId) -> (&'static str, &'static str, Format, f32, &'static str) {
    match book {
        NIGHT_TRAIN => (
            "Night Train to Kyoto",
            "Aiko Tanabe",
            Format::Cb7,
            66.0,
            "Night Train to Kyoto",
        ),
        BROKEN => (
            "Broken Page",
            "Mira Okafor",
            Format::Cbz,
            20.0,
            "Broken Page",
        ),
        _ => (
            "The Lantern Keeper",
            "Mira Okafor",
            Format::Cbz,
            40.0,
            "The Lantern Keeper",
        ),
    }
}

fn cover(book: BookId) -> PathBuf {
    let (dir, list) = pages(book);
    let name = &list[0].0;
    pages_dir()
        .join(dir)
        .join(name.rsplit('/').next().unwrap_or(name))
}

pub fn comic_rows(rows: &mut [BookRow]) {
    for book in [LANTERN, NIGHT_TRAIN, BROKEN] {
        let Some(row) = rows.iter_mut().find(|r| r.id == book) else {
            continue;
        };
        comic_row(row, book);
        let (_, _, _, percent, _) = facts(book);
        row.percent_read = Some(percent);
        row.status = Some(ReadingStatus::CurrentlyReading);
    }
}

pub fn added_comic(row: &mut BookRow) {
    comic_row(row, LANTERN);
    row.status = None;
    row.percent_read = None;
    row.last_read = None;
    row.rating = None;
    row.shelves = Vec::new();
}

fn comic_row(row: &mut BookRow, book: BookId) {
    let (title, author, format, _, series) = facts(book);
    row.title = title.into();
    row.authors = vec![author.into()];
    if book == LANTERN {
        row.authors.push("Tomas Lindqvist".into());
    }
    row.formats = vec![format];
    row.series = Some(SeriesRef {
        name: series.into(),
        index: 1.0,
    });
    row.cover_path = Some(cover(book));
    row.thumb_path = Some(cover(book));
    row.highlights = 0;
    row.notes = 0;
}

pub fn comic_detail(detail: &mut BookDetail, screen: &str) {
    let book = detail.row.id;
    if BookKind::of(&detail.row.formats) != BookKind::Comic {
        return;
    }
    let (title, _, format, _, _) = facts(book);
    detail.files = vec![FileInfo {
        format,
        path: PathBuf::from(format!("/books/{title}.{}", format.extension())),
        content_hash: "c".into(),
        size: if book == NIGHT_TRAIN {
            1_400_000
        } else {
            1_200_000
        },
        original_name: Some(match book {
            NIGHT_TRAIN => "night-train-to-kyoto-1.cb7".into(),
            BROKEN => "broken-page.cbz".into(),
            _ => "the-lantern-keeper-1.cbz".into(),
        }),
        converted_from: None,
        added: detail.files.first().and_then(|f| f.added),
    }];
    detail.page_count = Some(comic_pages(book).len() as u32);
    detail.page_count_estimated = false;
    detail.word_count = None;
    detail.word_count_at = None;
    detail.annotations = Vec::new();
    detail.publisher = Some("Harbour Light Press".into());
    detail.pubdate = Some("2024-03-15".into());
    detail.genres = vec!["Adventure".into(), "Fantasy".into()];
    detail.description = Some(
        "When the lamp of the lighthouse goes out on a winter night, Nell keeps the light for the ships. A boat comes in at dawn."
            .into(),
    );
    detail.time_spent_seconds = Some(540);
    detail.time_left_seconds = Some(360);
    if book == NIGHT_TRAIN {
        detail.extra.insert(
            ryn_api::comic::DIRECTION_KEY.into(),
            ryn_api::comic::RIGHT_TO_LEFT.into(),
        );
        detail.row.languages = vec!["jpn".into()];
    }
    let list = comic_pages(book);
    detail.comic = Some(ryn_api::ComicFacts {
        pages: list.len() as u32,
        page: ryn_api::place_page(&list, None, detail.row.percent_read) as u32 + 1,
        direction: if book == NIGHT_TRAIN {
            ReadingDirection::RightToLeft
        } else {
            ReadingDirection::LeftToRight
        },
    });
    if book == LANTERN && screen.starts_with("comic-book") {
        book_screen_sample(detail);
    }
}

fn book_screen_sample(detail: &mut BookDetail) {
    const PAGES: u32 = 24;
    detail.row.percent_read = Some(46.0);
    detail.row.shelves = vec!["Comics".into(), "Favourites".into()];
    detail.page_count = Some(PAGES);
    if let Some(file) = detail.files.first_mut() {
        file.size = 18_200_000;
        file.original_name = Some("The Lantern Keeper 001 (2024).cbz".into());
    }
    if let Some(comic) = &mut detail.comic {
        comic.pages = PAGES;
        comic.page = 12;
    }
    detail.description = Some(
        "Harbour Point, 1911. Nell Ashby keeps the lamp of the lighthouse while her father is ill. On the night the oil runs out, a ship comes in over the reef, and Nell has ninety-nine steps and one hour."
            .into(),
    );
    detail.reads = vec![ReadRecord {
        number: 1,
        started: Timestamp::parse_rfc3339("2026-10-18T12:00:00Z"),
        finished: None,
        outcome: ReadOutcome::InProgress,
        rating: None,
    }];
}

pub fn comic_book(screen: &str, book: BookId) -> ApiResult<ComicBook> {
    let (title, _, _, _, series) = facts(book);
    let pages = comic_pages(book);
    let page = match (screen, book) {
        ("comic-manga" | "comic-bookmark-manga", _) => 8,
        ("comic-one" | "comic-fit-width", _) => 6,
        ("comic-spread", _) => 5,
        ("comic-corrupt", _) => 2,
        _ => 4,
    };
    let mut comic = ComicBook {
        book,
        title: format!("{title} #1"),
        pages,
        direction: if book == NIGHT_TRAIN {
            ReadingDirection::RightToLeft
        } else {
            ReadingDirection::LeftToRight
        },
        position: None,
        series: Some(SeriesRef {
            name: series.into(),
            index: 1.0,
        }),
        bookmarks: Vec::new(),
    };
    comic.position = Some(comic.position_of(page));
    let marks = sample_marks(&comic, screen);
    comic.set_bookmarks(marks);
    Ok(comic)
}

fn sample_marks(comic: &ComicBook, screen: &str) -> Vec<Bookmark> {
    const DAY: i64 = 86_400_000;
    let date = |text: &str| Timestamp::parse_rfc3339(&format!("{text}T12:00:00Z")).unwrap();
    let now = Timestamp::now();
    let marks = match screen {
        "comic-bookmarks" | "comic-bookmarks-remove" | "comic-bookmarks-private" => vec![
            (1, date("2026-10-02")),
            (2, date("2026-10-09")),
            (3, now),
            (7, Timestamp(now.0 - DAY)),
        ],
        "comic-bookmark-manga" => vec![(7, now)],
        _ => Vec::new(),
    };
    marks
        .into_iter()
        .map(|(page, created)| Bookmark {
            id: format!("page-{page}"),
            position: comic.position_of(page),
            title: None,
            text: String::new(),
            created,
        })
        .collect()
}

pub fn shows_bookmarks(screen: &str) -> bool {
    matches!(
        screen,
        "comic-bookmarks"
            | "comic-bookmarks-empty"
            | "comic-bookmarks-remove"
            | "comic-bookmarks-private"
            | "comic-opened-bookmarks"
    )
}

pub fn comic_page(book: BookId, index: u32) -> ApiResult<PathBuf> {
    let (dir, list) = pages(book);
    let (name, _, _) = list
        .get(index as usize)
        .ok_or_else(|| ApiError::not_found("no page"))?;
    Ok(pages_dir()
        .join(dir)
        .join(name.rsplit('/').next().unwrap_or(name)))
}

pub fn time_left(screen: &str) -> TimeLeft {
    TimeLeft {
        chapter_seconds: None,
        book_seconds: Some(if screen == "comic-manga" { 150 } else { 180 }),
        words_per_minute: 250,
    }
}

pub fn screen_book(screen: &str) -> BookId {
    match screen {
        "comic-manga" | "comic-bookmark-manga" => NIGHT_TRAIN,
        "comic-corrupt" => BROKEN,
        _ => LANTERN,
    }
}

pub fn opens_reader(screen: &str) -> bool {
    matches!(
        screen,
        "comic"
            | "comic-one"
            | "comic-spread"
            | "comic-manga"
            | "comic-fit-width"
            | "comic-zoom"
            | "comic-full-screen"
            | "comic-corrupt"
            | "comic-error"
            | "comic-bookmarks"
            | "comic-bookmarks-empty"
            | "comic-bookmarks-remove"
            | "comic-bookmarks-private"
            | "comic-bookmark-manga"
    )
}
