//! The sample books of the capture screens: the rows of the library for each screen, and
//! the details of a book. `covers.rs` gives their covers.

use super::*;

/// The books of the sample library: the title, the author, and the percent read. Walden
/// has no cover in `covers.rs`, so the app draws its cover.
pub(crate) const BOOKS: [(&str, &str, Option<f32>); 12] = [
    ("Middlemarch", "George Eliot", Some(22.3)),
    (
        "Tomorrow, and Tomorrow, and Tomorrow",
        "Gabrielle Zevin",
        Some(62.0),
    ),
    ("பொன்னியின் செல்வன்", "Kalki Krishnamurthy", Some(41.0)),
    ("Persuasion", "Jane Austen", None),
    ("Piranesi", "Susanna Clarke", None),
    ("Klara and the Sun", "Kazuo Ishiguro", None),
    ("Walden", "Henry David Thoreau", None),
    ("Frankenstein", "Mary Shelley", None),
    ("Project Hail Mary", "Andy Weir", None),
    ("Station Eleven", "Emily St. John Mandel", None),
    ("Jane Eyre", "Charlotte Brontë", None),
    ("The Remains of the Day", "Kazuo Ishiguro", None),
];

pub(crate) const PRELUDE: &str = "Here and there is born a Saint Theresa, foundress of nothing, whose loving heart-beats and sobs after an unattained goodness tremble off and are dispersed among hindrances, instead of centring in some long-recognizable deed.";

pub(crate) const ROAR: &str = "If we had a keen vision and feeling of all ordinary human life, it would be like hearing the grass grow and the squirrel’s heart beat, and we should die of that roar which lies on the other side of silence.";

pub(crate) const WADDED: &str =
    "As it is, the quickest of us walk about well wadded with stupidity.";

pub(crate) const PARAGRAPHS: [&str; 4] = [
    "Our moods are apt to bring with them images which succeed each other like the magic-lantern pictures of a doze; and in certain states of dull forlornness Dorothea all her life continued to see the vastness of St. Peter’s, the huge bronze canopy, the excited intention in the attitudes and garments of the prophets and evangelists in the mosaics above, and the red drapery which was being hung for Christmas spreading itself everywhere like a disease of the retina.",
    "Not that this inward amazement of Dorothea’s was anything very exceptional: many souls in their young nudity are tumbled out among incongruities and left to “find their feet” among them, while their elders go about their business. Nor can I suppose that when Mrs. Casaubon is discovered in a fit of weeping six weeks after her wedding, the situation will be regarded as tragic.",
    "Some discouragement, some faintness of heart at the new real future which replaces the imaginary, is not unusual, and we do not expect people to be deeply moved by what is not unusual. That element of tragedy which lies in the very fact of frequency, has not yet wrought itself into the coarse emotion of mankind; and perhaps our frames could hardly bear much of it. If we had a keen vision and feeling of all ordinary human life, it would be like hearing the grass grow and the squirrel’s heart beat, and we should die of that roar which lies on the other side of silence. As it is, the quickest of us walk about well wadded with stupidity.",
    "However, Dorothea was crying, and if she had been required to state the cause, she could only have done so in some such general words as I have already used.",
];

/// The books that arrived on `ImportProgress.dc.html`.
pub(crate) const IMPORTED: [&str; 6] = [
    "Middlemarch",
    "Persuasion",
    "Piranesi",
    "Klara and the Sun",
    "Frankenstein",
    "Jane Eyre",
];

pub(crate) const LONG_TITLE: &str =
    "Middlemarch: A Study of Provincial Life, with an Introduction and Notes by the Editor";

/// The books that came in on `LibraryAdded.dc.html`.
pub(crate) const ADDED: [BookId; 2] = [BookId(101), BookId(102)];

/// The comic that came in on `ComicImportError.dc.html`.
pub(crate) const ADDED_COMIC: BookId = BookId(103);

/// The books that a screen adds to the 412 of the sample library, and to its 124 to
/// read: the two books of `LibraryAdded.dc.html` and the comic of
/// `ComicImportError.dc.html`.
pub(crate) fn added_count(screen: &str) -> u32 {
    match screen {
        "added" => 2,
        "comic-import-error" => 1,
        _ => 0,
    }
}

/// The server ID of Sid’s iMac in the server screens: the pin that refused the device at
/// its address (`PairWrongServer`, `PairForgetServer`).
pub(crate) const SAMPLE_SERVER_ID: &str = "5f3c9a1e7b2d4c6f8a0e1b3d5c7f9a2e";

/// The section of Middlemarch in the 3D library on `BookDetails.dc.html` and
/// `EditDetailsSection.dc.html`: Literary fiction, from the genres and tags.
pub(crate) const MIDDLEMARCH_SECTION: BookSection = BookSection {
    automatic: Genre::LiteraryFiction,
    chosen: None,
};

/// The description of Middlemarch on `Book.dc.html`, and on the book page behind the
/// sheets of `EditDetails*.dc.html` and `CoversFetch*.dc.html`.
pub(crate) const MIDDLEMARCH_DESCRIPTION: &str = "A provincial town, a young idealist who marries the wrong scholar, and a doctor who means to reform medicine. Eliot follows a whole community through the years before the Reform Act, and asks how much one ordinary life can change.";

/// The time read ("~7 h") and the time left of Middlemarch on `Book.dc.html`.
pub(crate) const MIDDLEMARCH_TIME_SPENT: u64 = 27_600;

pub(crate) const MIDDLEMARCH_TIME_LEFT: u64 = 97_200;

/// The reading history of Middlemarch on `Book.dc.html`: "Finished · 12 Mar – 30 May
/// 2019" and "Reading now · Since 2 Oct 2026".
pub(crate) fn middlemarch_reads() -> Vec<ReadRecord> {
    let day = |text: &str| Timestamp::parse_rfc3339(text).unwrap();
    vec![
        ReadRecord {
            number: 1,
            started: Some(day("2019-03-12T10:00:00Z")),
            finished: Some(day("2019-05-30T10:00:00Z")),
            outcome: ReadOutcome::Finished,
            rating: Some(16),
        },
        ReadRecord {
            number: 2,
            started: Some(day("2026-10-02T10:00:00Z")),
            finished: None,
            outcome: ReadOutcome::InProgress,
            rating: None,
        },
    ]
}

pub(crate) fn rows_for(screen: &str) -> Vec<BookRow> {
    if smart_samples::is_filter_screen(screen) {
        return series_samples::rows("library-filter-genre");
    }
    if series_samples::is_series_screen(screen) {
        return series_samples::rows(screen);
    }
    let mut rows = BOOKS
        .iter()
        .enumerate()
        .map(|(i, (title, author, percent))| BookRow {
            id: BookId(i as u64 + 1),
            title: stress_title(screen, i as u64 + 1).unwrap_or(title).into(),
            authors: vec![(*author).into()],
            series: None,
            status: strip_sample(screen, title, *percent).0,
            shelves: if i == 0 {
                vec!["Favourites".into(), "Book club".into()]
            } else {
                vec![]
            },
            rating: (i == 0).then_some(16),
            percent_read: strip_sample(screen, title, *percent).1,
            last_read: percent.map(|_| Timestamp(1_790_000_000_000 - i as i64)),
            date_added: Timestamp::parse_rfc3339("2024-01-15T10:00:00Z").unwrap(),
            languages: vec!["eng".into()],
            formats: vec![Format::Epub],
            readable: true,
            cover_path: cover_of(title),
            thumb_path: cover_of(title),
            highlights: notebook_counts(title).0,
            notes: notebook_counts(title).1,
            reviewed: false,
            series_group: None,
        })
        .collect::<Vec<_>>();
    if matches!(screen, "added" | "comic-import-error") {
        added_sample(&mut rows);
    }
    // The two books that came in on `LibraryAdded.dc.html`, newest first.
    if screen == "added" {
        for (id, title) in [(ADDED[0], "Silas Marner"), (ADDED[1], "Adam Bede")]
            .into_iter()
            .rev()
        {
            let mut book = rows[0].clone();
            book.id = id;
            book.title = title.into();
            book.authors = vec!["George Eliot".into()];
            book.status = None;
            book.shelves = Vec::new();
            book.rating = None;
            book.percent_read = None;
            book.last_read = None;
            book.cover_path = None;
            book.thumb_path = None;
            book.highlights = 0;
            book.notes = 0;
            rows.insert(0, book);
        }
    }
    // `ComicImportError.dc.html`: the comic came in new, and the library has no other
    // comic.
    if screen == "comic-import-error" {
        let mut comic = rows[0].clone();
        comic.id = ADDED_COMIC;
        comics::added_comic(&mut comic);
        rows.insert(0, comic);
        return rows;
    }
    if comics::is_comic_screen(screen) {
        comics::comic_rows(&mut rows);
    }
    // `LibrarySelectList.dc.html` shows the list of `LibraryList.dc.html`.
    if matches!(
        screen,
        "library-list" | "library-list-on-device" | "select-list"
    ) {
        list_sample(&mut rows);
    }
    rows
}

/// The grid of `LibraryAdded.dc.html` and `ComicImportError.dc.html` after the books that
/// came in, by the date added, newest first: two rows of 6 tiles with the two new books
/// (one row and 5 tiles with the new comic). Persuasion and Walden are not on it.
pub(crate) const ADDED_ORDER: [&str; 10] = [
    "Tomorrow, and Tomorrow, and Tomorrow",
    "பொன்னியின் செல்வன்",
    "Project Hail Mary",
    "Klara and the Sun",
    "Piranesi",
    "Station Eleven",
    "Frankenstein",
    "Middlemarch",
    "Jane Eyre",
    "The Remains of the Day",
];

/// The books of the grid of `LibraryAdded.dc.html`, in [`ADDED_ORDER`], each added a day
/// before the one before it.
fn added_sample(rows: &mut Vec<BookRow>) {
    const DAY: i64 = 86_400_000;
    rows.retain(|r| ADDED_ORDER.contains(&r.title.as_str()));
    rows.sort_by_key(|r| ADDED_ORDER.iter().position(|t| *t == r.title));
    let newest = Timestamp::parse_rfc3339("2026-10-01T10:00:00Z").unwrap();
    for (i, row) in rows.iter_mut().enumerate() {
        row.date_added = Timestamp(newest.0 - i as i64 * DAY);
    }
}

/// The ratings and the dates of `LibraryList.dc.html` and `LibraryListOnDevice.dc.html`,
/// in the order of the list: by the last read, newest first.
fn list_sample(rows: &mut Vec<BookRow>) {
    const DAY: i64 = 86_400_000;
    let day = |text: &str| Timestamp::parse_rfc3339(&format!("{text}T10:00:00Z")).unwrap();
    let now = Timestamp::now();
    for row in rows.iter_mut() {
        let (rating, last_read, added) = match row.title.as_str() {
            "Middlemarch" => (Some(16), Some(now), "2019-03-12"),
            "Tomorrow, and Tomorrow, and Tomorrow" => {
                (None, Some(Timestamp(now.0 - DAY)), "2026-09-04")
            }
            "பொன்னியின் செல்வன்" => {
                (None, Some(day("2026-10-09")), "2025-06-01")
            }
            "Piranesi" => (Some(20), Some(day("2026-09-28")), "2021-02-02"),
            "Klara and the Sun" => (Some(16), Some(day("2026-08-14")), "2021-03-03"),
            "Frankenstein" => (None, Some(day("2026-01-03")), "2019-03-12"),
            "Project Hail Mary" => (Some(20), Some(day("2025-12-02")), "2021-05-06"),
            "Station Eleven" => (Some(16), Some(day("2025-07-19")), "2020-08-08"),
            _ => (None, None, "2019-03-12"),
        };
        row.rating = rating;
        if row.status == Some(ReadingStatus::Read) {
            row.percent_read = Some(100.0);
        }
        row.last_read = last_read;
        row.date_added = day(added);
    }
    // Persuasion and Walden, without a last read, after Klara and the Sun.
    if let Some(at) = rows.iter().position(|r| r.title == "Persuasion") {
        let persuasion = rows.remove(at);
        let klara = rows
            .iter()
            .position(|r| r.title == "Klara and the Sun")
            .map_or(rows.len(), |i| i + 1);
        rows.insert(klara, persuasion);
    }
}

/// The status and the percent of a sample book. The screens `library` and
/// `library-strips` show the strips of `Library.dc.html` and `LibraryStrips.dc.html`.
fn strip_sample(
    screen: &str,
    title: &str,
    percent: Option<f32>,
) -> (Option<ReadingStatus>, Option<f32>) {
    use ReadingStatus::*;
    let reading = (percent.map(|_| CurrentlyReading), percent);
    // The list, the books on the Kobo, the menu of "Add books", and the menu of a book have
    // the statuses of `Library.dc.html` (`LibraryList.dc.html`, `LibraryOnDevice.dc.html`,
    // `LibraryListOnDevice.dc.html`, `LibraryAddMenu.dc.html`, `LibraryBookMenu.dc.html`,
    // `LibraryBookMenuKey.dc.html`), and so have the toasts over the library
    // (`LibraryToastStack.dc.html`, `LibraryRemoveUndo.dc.html`, `LibraryAddProgress.dc.html`,
    // `LibraryOfflineRefused.dc.html`).
    let screen = match screen {
        "library-list"
        | "library-on-device"
        | "library-list-on-device"
        | "library-add-menu"
        | "library-book-menu"
        | "library-book-menu-key"
        | "toast-stack"
        | "library-remove-undo"
        | "library-add-progress"
        | "library-offline-refused" => "library",
        other => other,
    };
    match (screen, title) {
        ("library", "Persuasion") => (Some(NextUp), None),
        (
            "library",
            "Piranesi" | "Klara and the Sun" | "Project Hail Mary" | "Station Eleven" | "Jane Eyre",
        ) => (Some(Read), None),
        ("library", "Walden") => (Some(ToRead), None),
        ("library", "Frankenstein") => (Some(DidNotFinish), Some(35.0)),
        ("library-strips", "Middlemarch") => (Some(CurrentlyReading), None),
        ("library-strips", "பொன்னியின் செல்வன்") => {
            (None, Some(41.0))
        }
        ("library-strips", "Persuasion") => (Some(NextUp), None),
        ("library-strips", "Piranesi") => (Some(Read), None),
        ("library-strips", "Klara and the Sun") => (Some(DidNotFinish), Some(0.0)),
        ("library-strips", "Walden" | "Jane Eyre") => (Some(ToRead), None),
        ("library-strips", "Frankenstein") => (Some(DidNotFinish), Some(35.0)),
        ("stats-book-menu", "Station Eleven") => (Some(Read), Some(100.0)),
        _ => reading,
    }
}

pub(crate) fn stress_detail(
    screen: &str,
    row: &BookRow,
    annotations: &[Annotation],
) -> Option<BookDetail> {
    if row.id != BookId(1) {
        return None;
    }
    let file = |format, name: &str, size| FileInfo {
        format,
        path: PathBuf::from(format!("/Users/admin/Books/{name}")),
        content_hash: "0".repeat(64),
        size,
        original_name: Some(name.into()),
        converted_from: None,
        added: None,
    };
    let read = |number: u32, outcome| ReadRecord {
        number,
        started: Some(Timestamp(1_640_000_000_000 + number as i64 * 9_000_000_000)),
        finished: Some(Timestamp(1_642_000_000_000 + number as i64 * 9_000_000_000)),
        outcome,
        rating: None,
    };
    let text = "A provincial town, a young idealist who marries the wrong scholar, and a doctor who means to reform medicine. Eliot follows a whole community through the years before the Reform Act, and asks how much one ordinary life can change.";
    let mut detail = BookDetail {
        spine: None,
        file_spine: false,
        narrated: false,
        row: row.clone(),
        description: Some(format!("<p>{text}</p>\n\n<p>{text}</p>")),
        publisher: Some("Penguin Classics, an imprint of Penguin Books Limited".into()),
        pubdate: Some("2003-04-29".into()),
        identifiers: BTreeMap::from([
            ("isbn".into(), "9780141439549".into()),
            ("google".into(), "aBcDeFgHiJkL".into()),
            ("amazon".into(), "B00ABCDEFG".into()),
            ("goodreads".into(), "19089".into()),
            (
                "uri".into(),
                "urn:uuid:2f6c9a3e-1b2c-4d5e-8f9a-0b1c2d3e4f5a".into(),
            ),
            ("mobi-asin".into(), "B000FC2L1Q".into()),
        ]),
        genres: vec![
            "Classics".into(),
            "Fiction / Literary".into(),
            "Historical Fiction".into(),
            "British Literature".into(),
            "Fiction / Science Fiction / Action & Adventure".into(),
        ],
        tags: vec![
            "classic".into(),
            "favourite".into(),
            "re-read".into(),
            "19th century".into(),
            "provincial life".into(),
            "book club 2025".into(),
        ],
        page_count: Some(880),
        page_count_estimated: true,
        word_count: Some(219_880),
        time_spent_seconds: Some(28_200),
        rest_of_book_estimate_seconds: Some(97_200),
        review: Some(format!("{text} {text}")),
        reads: vec![
            read(1, ReadOutcome::Finished),
            read(2, ReadOutcome::Abandoned),
            read(3, ReadOutcome::Finished),
            read(4, ReadOutcome::InProgress),
        ],
        annotations: annotations.to_vec(),
        bookmarks: vec![],
        files: vec![
            file(
                Format::Epub,
                "Middlemarch - George Eliot (Penguin Classics, annotated edition with notes).epub",
                412_000,
            ),
            file(
                Format::Pdf,
                "Middlemarch_scan_from_the_library_2009_second_printing_with_plates.pdf",
                12_000_000,
            ),
        ],
        extra: BTreeMap::new(),
        voice: BookVoice::default(),
        review_spoilers: false,
        service_reviews: Vec::new(),
        service_progress: Vec::new(),
        word_count_at: None,
        metadata_fetched: None,
        origin: Default::default(),
        time_left_seconds: None,
        comic: None,
        section: Default::default(),
    };
    detail.row.rating = Some(14);
    detail.row.shelves = [
        "Favourites",
        "Book club",
        "Classics to read again",
        "Gifts from Mum",
        "Summer 2025 holiday",
        "Kobo sideloads",
        "Translated fiction",
        "Prize winners",
    ]
    .map(String::from)
    .to_vec();
    match screen {
        "book-details-long" | "book-long" | "book-highlights-long" | "notebook-long" => {
            if screen != "book-details-long" {
                for a in &mut detail.annotations {
                    a.chapter_title = Some("Book II · Chapter 20 · In which Dorothea, newly married, finds Rome a city of visible history and weeps in her rooms on the Via Sistina".into());
                }
            }
        }
        "edit-voice-none" => {}
        "edit-long" => {
            detail.row.title = LONG_TITLE.repeat(2);
        }
        "edit-authors-many" => {
            detail.row.authors = [
                "George Eliot",
                "Rosemary Ashton",
                "Gabrielle Zevin",
                "Kalki Krishnamurthy",
                "Emily St. John Mandel",
                "Charlotte Brontë",
            ]
            .map(String::from)
            .to_vec();
        }
        "edit-description-end" => {
            detail.description = Some(
                (1..=60)
                    .map(|n| format!("Line {n} of a long description."))
                    .collect::<Vec<_>>()
                    .join("\n"),
            );
        }
        _ => return None,
    }
    Some(detail)
}

/// The sample spine image of `EditDetailsSpine.dc.html`, 96 × 480: the board shows the same
/// PNG.
pub(crate) fn sample_spine(origin: SpineOrigin) -> SpinePreview {
    SpinePreview {
        bytes: include_bytes!("spine-middlemarch.png").to_vec(),
        extension: "png".into(),
        width: 96,
        height: 480,
        origin,
    }
}

/// The books of the 3D library of the boards (`Library3d*.dc.html`): the books of the
/// samples, among generated books of every genre.
pub(crate) fn design_books_3d(count: usize) -> Vec<Library3dBook> {
    let book = |id: u64, title: &str, author: &str, genre: Genre| Library3dBook {
        language: None,
        spine_ratio: None,
        id: BookId(id),
        title: title.into(),
        authors: vec![author.into()],
        surname: author.rsplit(' ').next().unwrap_or("").into(),
        series: None,
        year: Some(1960 + (id % 60) as i32),
        pages: Some(180 + (id * 37 % 420) as u32),
        genre,
        genre_chosen: false,
        has_cover: false,
        cover_color: None,
        readable: true,
        status: None,
        percent_read: None,
    };
    let mut ostrava = book(
        1,
        "A Winter in Ostrava Road",
        "Ingrid Greer",
        Genre::LiteraryFiction,
    );
    ostrava.year = Some(1989);
    ostrava.pages = Some(333);
    ostrava.status = Some(ReadingStatus::ToRead);
    let mut thread = book(
        2,
        "What the Thread Knew",
        "Louise Gupta",
        Genre::LiteraryFiction,
    );
    thread.series = Some(SeriesRef {
        name: "The Weaver’s Rooms".into(),
        index: 2.0,
    });
    thread.year = Some(1959);
    thread.pages = Some(504);
    thread.status = Some(ReadingStatus::CurrentlyReading);
    thread.percent_read = Some(34.0);
    let mut night = book(6, "Night Trains", "Tomas Vik", Genre::ScienceFiction);
    night.series = Some(SeriesRef {
        name: "The Ostrava Cycle".into(),
        index: 1.0,
    });
    let mut books = vec![
        ostrava,
        thread,
        book(3, "The Ostrich Year", "Mara Lind", Genre::LiteraryFiction),
        book(
            4,
            "Letters from Ostrava",
            "Ingrid Greer",
            Genre::BiographyMemoir,
        ),
        book(
            5,
            "Ostrom’s Lighthouse",
            "Pell Haugen",
            Genre::MysteryThriller,
        ),
        night,
        book(7, "The Glass Orchard", "Kasia Ostrowska", Genre::Fantasy),
    ];
    const FIRST: [&str; 12] = [
        "Anna", "Bo", "Clara", "David", "Elin", "Frank", "Greta", "Hugo", "Ingrid", "Jonas",
        "Karin", "Lars",
    ];
    const LAST: [&str; 16] = [
        "Berg", "Dahl", "Ek", "Fors", "Gran", "Holm", "Kvist", "Lind", "Moberg", "Nyström", "Palm",
        "Rask", "Sand", "Torn", "Wall", "Åberg",
    ];
    const WORDS: [&str; 16] = [
        "Harbour", "Orchard", "River", "Garden", "Island", "Archive", "Season", "Letters", "Shore",
        "Bridge", "Forest", "Lantern", "Summer", "Weather", "Winter", "Salt",
    ];
    let statuses = [
        None,
        None,
        None,
        Some(ReadingStatus::ToRead),
        Some(ReadingStatus::Read),
        Some(ReadingStatus::NextUp),
    ];
    let mut id = 100u64;
    while books.len() < count {
        let i = id as usize;
        let author = format!("{} {}", FIRST[i % 12], LAST[(i / 12) % 16]);
        let title = format!("The {} of {}", WORDS[i % 16], WORDS[(i / 7) % 16]);
        let mut b = book(id, &title, &author, Genre::ALL[(i * 7) % Genre::ALL.len()]);
        b.status = statuses[(i / 3) % statuses.len()];
        books.push(b);
        id += 1;
    }
    books
}
