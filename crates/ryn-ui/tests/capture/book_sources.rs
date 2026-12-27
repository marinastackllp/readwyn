use super::*;
use std::sync::LazyLock;

use ryn_ui::window::SourceMenuSpot;

const NAMED: [(&str, &str, u64); 12] = [
    ("The Harbour at Wexley", "Edith Marlowe", 1_600_000),
    ("The Grammar of Rivers", "Isidore Lacombe", 1_500_000),
    (VOYAGE, "Elias Rudd", 3_100_000),
    ("Barchester Towers", "Anthony Trollope", 2_500_000),
    ("The Miller’s Orchards", "Agnes Fairweather", 2_000_000),
    ("The Clocks of Lindau", "Konrad Weissmann", 1_800_000),
    ("Evenings at Thornby", "Augustus Pell", 1_600_000),
    ("The Keeping of Bees", "Josiah Penhallow", 1_600_000),
    (
        "Letters from the High Pass",
        "Margaret Thornbury",
        1_700_000,
    ),
    ("The Old Observatory", "Clara Winterbourne", 1_700_000),
    ("The Warden", "Anthony Trollope", 1_200_000),
    ("Doctor Thorne", "Anthony Trollope", 2_700_000),
];
const VOYAGE: &str = "The Voyage of the Constance, and of Those Who Sailed in Her";
/// The row over the named books in `BookSourcesSelect.dc.html`.
const BEFORE: [(&str, &str); 6] = [
    ("The Lamp at Orrin Head", "Ruth Hadley"),
    ("A Garden in the Fens", "Josiah Penhallow"),
    ("The Tailor of Brask", "Konrad Weissmann"),
    ("Three Winters Inland", "Elias Rudd"),
    ("The Ferry at Dunmore", "Edith Marlowe"),
    ("Notes of a Mapmaker", "Isidore Lacombe"),
];
const HARBOUR: usize = 1;
const RIVERS: usize = 2;
const CONSTANCE: usize = 3;
const ORCHARDS: usize = 5;
const CLOCKS: usize = 6;
const BEES: usize = 8;
const LETTERS: usize = 9;
const OBSERVATORY: usize = 10;
const WARDEN: usize = 11;
const ALL: usize = 120;

pub(crate) fn is_source_screen(screen: &str) -> bool {
    screen.starts_with("source")
}

pub(crate) fn id(n: usize) -> String {
    format!("book-{n:03}")
}

fn file(n: usize, size: u64) -> SourceFile {
    SourceFile {
        sha256: FileHash::new(&format!("{n:064x}")).expect("64 digits"),
        size,
    }
}

/// The genres of `BookSourcesGenreMenu.dc.html` with their numbers.
fn genres(n: usize) -> Vec<String> {
    let of = |genres: &[&str]| genres.iter().map(|&g| g.to_owned()).collect();
    match n {
        CONSTANCE => return of(&["Adventure", "History", "Nature", "Biography"]),
        CLOCKS => return of(&["Literary fiction", "Adventure"]),
        HARBOUR | OBSERVATORY => return of(&["Adventure", "Literary fiction"]),
        7 => return of(&["Adventure", "Ghost stories"]),
        LETTERS => return of(&["Adventure", "Essays"]),
        _ => {}
    }
    let mut rest = n - 1 - [1, 3, 6, 7, 9, 10].iter().filter(|&&a| a < n).count();
    for (genre, count) in [
        ("Literary fiction", 43),
        ("Biography", 13),
        ("Children’s books", 9),
        ("Essays", 10),
        ("Ghost stories", 7),
        ("History", 6),
        ("Nature", 4),
        ("Philosophy", 9),
        ("Plays", 4),
        ("Poetry", 9),
    ] {
        if rest < count {
            return of(&[genre]);
        }
        rest -= count;
    }
    unreachable!("the genres hold each book")
}

fn entry(n: usize) -> BookEntry {
    let (title, author, size) = match n {
        1..=12 => {
            let (title, author, size) = NAMED[n - 1];
            (title.to_owned(), author, size)
        }
        13 => (BEFORE[0].0.to_owned(), BEFORE[0].1, 2_000_000),
        14..=18 => (BEFORE[n - 13].0.to_owned(), BEFORE[n - 13].1, 1_766_355),
        _ => (format!("Sample book {n}"), "Ruth Hadley", 1_766_355),
    };
    let text = |text: &str| text.to_owned();
    let clocks = n == CLOCKS;
    let mut entry = BookEntry {
        id: id(n),
        title,
        subtitle: clocks.then(|| text("A Story of the Lake")),
        authors: vec![author.to_owned()],
        translators: Vec::from_iter(clocks.then(|| text("Helen Ashdown"))),
        year: Some(1874),
        language: text("en"),
        description: text(
            "A clockmaker in a town on the lake promises a clock that will never need winding. The council pays him for seven years and waits. His daughter keeps the accounts, and learns what the clock is for before the town does.",
        ),
        genres: genres(n),
        words: 96_400,
        added: text("2026-03-01"),
        epub: file(n, size),
        cover: file(1_000 + n, 90_000),
    };
    if n == CONSTANCE {
        entry.subtitle = Some(text(
            "With an Account of the Islands, the Weather, and the Trade of the Southern Ocean, Drawn from the Log of the Ship",
        ));
        entry.authors = ["Elias Rudd", "Harriet Rudd", "Thomas Ellery Vaughan"]
            .map(text)
            .to_vec();
        entry.translators = ["Helen Ashdown", "Ruth Hadley"].map(text).to_vec();
        entry.year = Some(1838);
        entry.words = 212_700;
        entry.description = text(
            "In the spring of 1821 the brig Constance leaves Bristol with a cargo of glass and eleven people who have never been to sea. The mate keeps two logs, one for the owners and one for himself. The first tells of fair winds. The second tells of a captain who does not sleep, a passenger who gives a false name, and an island that is on no chart. When the ship is lost, only the second log comes home, in the coat of a boy who will not say how he got it. Rudd wrote the book from the papers of his father, and his sister added the letters of the passengers after his death. The two accounts do not agree, and the book never tells the reader which of them to believe.",
        );
    }
    entry
}

fn entries(screen: &str) -> Vec<BookEntry> {
    let named: Vec<usize> = (1..=12).collect();
    let order: Vec<usize> = match screen {
        "source-few" => vec![HARBOUR, CLOCKS, CONSTANCE],
        // The board shows the end of the list.
        "source-select" => (19..=ALL).chain(13..=18).chain(named).collect(),
        _ => (1..=ALL).collect(),
    };
    let days = order.len();
    let entries = order.into_iter().enumerate().map(|(place, n)| {
        let mut entry = entry(n);
        entry.added = format!("{}-06-01", 2_000 + days - place);
        if n == CONSTANCE && screen != "source-book-long" {
            entry.authors.truncate(1);
        }
        entry
    });
    entries.collect()
}

pub(crate) fn sources() -> Vec<BookSource> {
    vec![BookSource {
        id: "readwyn-classics".into(),
        name: "Readwyn Classics".into(),
        host: "books.example.com".into(),
    }]
}

pub(crate) fn list(screen: &str) -> BookList {
    use BookListFault::*;
    let kept = Timestamp::parse_rfc3339("2026-03-12T12:00:00Z");
    let (entries, state, arrived) = match screen {
        "source-empty" => (Vec::new(), BookListState::Fresh, None),
        "source-offline-no-list" => (Vec::new(), BookListState::Missing(NoConnection), None),
        "source-offline" => (entries(screen), BookListState::Kept(NoConnection), kept),
        "source-bad-list" => (entries(screen), BookListState::Kept(BadAnswer), kept),
        _ => (entries(screen), BookListState::Fresh, None),
    };
    BookList {
        source: "readwyn-classics".into(),
        entries,
        state,
        arrived,
    }
}

fn owned(screen: &str) -> Vec<usize> {
    let mut owned = vec![ORCHARDS, 13];
    match (screen, added_books(screen)) {
        ("source-few" | "source-genre", _) => owned = vec![ORCHARDS, 14],
        ("source-book-read" | "source-book-state-library", _) => owned = vec![ORCHARDS, CLOCKS],
        (_, 3) => owned.extend([HARBOUR, RIVERS, CONSTANCE]),
        (_, 11) => owned.extend([
            HARBOUR,
            CONSTANCE,
            CLOCKS,
            7,
            BEES,
            LETTERS,
            OBSERVATORY,
            WARDEN,
            14,
            15,
            16,
        ]),
        _ => {}
    }
    owned
}

pub(crate) fn files(screen: &str, asked: &[FileHash]) -> BTreeMap<FileHash, BookId> {
    let owned = owned(screen).into_iter();
    let owned = owned.map(|n| (file(n, 0).sha256, BookId(500 + n as u64)));
    owned.filter(|(hash, _)| asked.contains(hash)).collect()
}

pub(crate) fn cover(screen: &str, cover: &SourceFile) -> Option<BookSourceCover> {
    let n = (1..=12).find(|&n| file(1_000 + n, 0).sha256 == cover.sha256)?;
    if n == LETTERS && screen.starts_with("source-tiles") {
        return None;
    }
    Some(BookSourceCover {
        path: cover_of(NAMED[n - 1].0)?,
        width: 288,
        height: 432,
    })
}

pub(crate) fn added_books(screen: &str) -> u32 {
    match screen {
        "source-running"
        | "source-running-elsewhere"
        | "source-stopped"
        | "source-disk-full"
        | "source-out-of-reach"
        | "source-stopped-elsewhere" => 3,
        "source-failed" | "source-failed-elsewhere" => 11,
        _ => 0,
    }
}

const PART: QueuedBookState = QueuedBookState::Downloading {
    done: 1_044_000,
    total: 1_800_000,
};

fn queued(n: usize, state: QueuedBookState) -> QueuedBook {
    let entry = entry(n);
    QueuedBook {
        source: "readwyn-classics".into(),
        entry: entry.id,
        title: entry.title,
        epub: entry.epub,
        library: LibraryId("home".into()),
        state,
    }
}

fn home(added: u32) -> BookQueueLibrary {
    BookQueueLibrary {
        id: LibraryId("home".into()),
        name: "Home library".into(),
        computer: None,
        added,
    }
}

/// The books that wait are below the ones of the board.
fn twelve(state: BookQueueState) -> BookQueue {
    let mut books = vec![queued(CLOCKS, PART)];
    books.extend((101..=108).map(|n| queued(n, QueuedBookState::Waiting)));
    BookQueue {
        state,
        books,
        libraries: vec![home(3)],
        done: 7_400_000,
        total: 22_800_000,
        seconds_left: Some(55),
    }
}

fn one(state: BookQueueState) -> BookQueue {
    BookQueue {
        state,
        books: vec![queued(CLOCKS, PART)],
        libraries: vec![home(0)],
        done: 1_044_000,
        total: 1_800_000,
        seconds_left: Some(55),
    }
}

fn failed(count: usize, added: u32, fault: BookQueueFault) -> BookQueue {
    let books = std::iter::once(RIVERS).chain(101..);
    BookQueue {
        state: BookQueueState::Ended { shown: false },
        books: books
            .take(count)
            .map(|n| queued(n, QueuedBookState::Failed(fault)))
            .collect(),
        libraries: vec![home(added)],
        ..BookQueue::default()
    }
}

fn other_library(mut queue: BookQueue) -> BookQueue {
    let other = LibraryId("other".into());
    queue
        .libraries
        .iter_mut()
        .for_each(|l| l.id = other.clone());
    queue
        .books
        .iter_mut()
        .for_each(|b| b.library = other.clone());
    queue
}

fn on_imac(mut queue: BookQueue) -> BookQueue {
    let imac = || Some("Sid’s iMac".to_owned());
    queue.libraries.iter_mut().for_each(|l| l.computer = imac());
    queue
}

fn queue_of(state: &str) -> BookQueue {
    use BookQueueFault::*;
    use BookQueueState::{Running, Stopped};
    use BookQueueStop::*;
    match state {
        "running" => twelve(Running),
        "running-one" => one(Running),
        "running-other" => other_library(twelve(Running)),
        "running-failed" => {
            let mut queue = twelve(Running);
            queue.libraries = vec![home(2)];
            queue
                .books
                .push(queued(RIVERS, QueuedBookState::Failed(DamagedFile)));
            queue
        }
        "user" => twelve(Stopped(User)),
        "disk-full-one" => one(Stopped(DiskFull)),
        "disk-full" => twelve(Stopped(DiskFull)),
        "disk-full-other" => other_library(twelve(Stopped(DiskFull))),
        "disk-error" => twelve(Stopped(DiskError)),
        "out-of-reach" => on_imac(twelve(Stopped(LibraryOutOfReach))),
        "network" => twelve(Stopped(NoNetwork)),
        "imac-full" => on_imac(twelve(Stopped(LibraryDiskFull))),
        "access" => on_imac(twelve(Stopped(BookQueueStop::NotAllowed))),
        "gone" => other_library(twelve(Stopped(BookQueueStop::LibraryGone))),
        "failed" => failed(1, 11, DamagedFile),
        "failed-one" => failed(1, 0, DamagedFile),
        "failed-several" => failed(3, 9, NotOnServer),
        "failed-all" => failed(12, 0, LibraryRefused),
        other => panic!("unknown state of the queue {other}"),
    }
}

pub(crate) fn queue(screen: &str) -> BookQueue {
    if let Some(state) = screen
        .strip_prefix("source-notice-")
        .or_else(|| screen.strip_prefix("source-sidebar-"))
    {
        return queue_of(state);
    }
    let waits = |state| {
        let mut queue = twelve(state);
        queue.books.truncate(1);
        queue.books[0] = queued(101, PART);
        queue
            .books
            .extend([102, 103].map(|n| queued(n, QueuedBookState::Waiting)));
        queue.books.push(queued(CLOCKS, QueuedBookState::Waiting));
        queue
    };
    let stopped = BookQueueState::Stopped(BookQueueStop::DiskFull);
    match screen {
        "source-running" | "source-running-elsewhere" => queue_of("running"),
        "source-stopped" => queue_of("user"),
        "source-disk-full" | "source-stopped-elsewhere" => queue_of("disk-full"),
        "source-out-of-reach" => queue_of("out-of-reach"),
        "source-failed" | "source-failed-elsewhere" => queue_of("failed"),
        "source-book-state-waits" => waits(BookQueueState::Running),
        "source-book-state-present" => one(BookQueueState::Running),
        "source-book-state-stopped" => one(stopped),
        "source-book-state-waits-stopped" => waits(stopped),
        "source-book-state-failed" => {
            let mut queue = failed(1, 0, BookQueueFault::DamagedFile);
            queue.books = vec![queued(
                CLOCKS,
                QueuedBookState::Failed(BookQueueFault::DamagedFile),
            )];
            queue
        }
        _ if screen.starts_with("source-tiles") || screen.starts_with("source-menu-") => {
            let fault = QueuedBookState::Failed(BookQueueFault::DamagedFile);
            let mut queue = one(BookQueueState::Running);
            queue.books.push(queued(7, QueuedBookState::Waiting));
            queue.books.push(queued(RIVERS, fault));
            queue
        }
        _ => BookQueue::default(),
    }
}

pub(crate) fn remote_level(screen: &str) -> Option<Level> {
    match screen {
        "source-out-of-reach" | "source-sidebar-out-of-reach" | "source-sidebar-imac-full" => {
            Some(Level::Admin)
        }
        "source-sidebar-access" => Some(Level::Reading),
        _ => None,
    }
}

pub(crate) fn holds_error(screen: &str) -> bool {
    matches!(
        screen,
        "source-failed-elsewhere" | "source-stopped-elsewhere"
    )
}

pub(crate) fn library_rows(screen: &str) -> Option<Vec<BookRow>> {
    let newest = match screen {
        "source-running-elsewhere" | "source-stopped-elsewhere" => [CONSTANCE, RIVERS, HARBOUR],
        "source-failed-elsewhere" => [WARDEN, OBSERVATORY, LETTERS],
        _ => return None,
    };
    let sample = rows_for("library").remove(0);
    let newest = newest.map(|n| (NAMED[n - 1].0, NAMED[n - 1].1, None));
    let older = [
        (
            "Tomorrow, and Tomorrow, and Tomorrow",
            "Gabrielle Zevin",
            Some(62.),
        ),
        ("The Miller’s Orchards", "Agnes Fairweather", Some(22.)),
        ("Piranesi", "Susanna Clarke", Some(100.)),
        ("Klara and the Sun", "Kazuo Ishiguro", Some(100.)),
        ("Project Hail Mary", "Andy Weir", Some(100.)),
        ("Station Eleven", "Emily St. John Mandel", Some(100.)),
        ("The Remains of the Day", "Kazuo Ishiguro", Some(100.)),
        ("A Wizard of Earthsea", "Ursula K. Le Guin", Some(100.)),
        ("The Tombs of Atuan", "Ursula K. Le Guin", Some(100.)),
    ];
    let rows = newest.into_iter().chain(older).enumerate();
    let rows = rows.map(
        |(i, (title, author, percent)): (usize, (&str, &str, Option<f32>))| BookRow {
            id: BookId(i as u64 + 1),
            title: title.into(),
            authors: vec![author.into()],
            status: percent.map(|percent| match percent {
                100. => ReadingStatus::Read,
                _ => ReadingStatus::CurrentlyReading,
            }),
            percent_read: percent,
            shelves: Vec::new(),
            rating: None,
            last_read: percent.map(|_| Timestamp(1_790_000_000_000 - i as i64)),
            cover_path: cover_of(title),
            thumb_path: cover_of(title),
            highlights: 0,
            notes: 0,
            ..sample.clone()
        },
    );
    Some(rows.collect())
}

pub(crate) fn opens_page(screen: &str) -> bool {
    !screen.ends_with("-elsewhere") && !screen.starts_with("source-sidebar-")
}

fn hovered_tile(screen: &str) -> Option<usize> {
    match screen.strip_prefix("source-tiles-")? {
        "rest" => Some(HARBOUR),
        "waiting" => Some(7),
        "failed" => Some(RIVERS),
        "library" => Some(ORCHARDS),
        _ => None,
    }
}

/// From this height, the first two lines of tiles show under a notice.
const TWO_LINES: f32 = 800.;

fn columns(viewport: gpui::Size<gpui::Pixels>) -> (usize, f32) {
    let width = f32::from(viewport.width);
    let room = width - ryn_ui::window::sidebar_width(width) - 56. + 24.;
    let columns = (room / 160.).floor();
    (columns as usize, room / columns)
}

/// The page has a notice in these screens.
pub(crate) fn pointer(
    screen: &str,
    viewport: gpui::Size<gpui::Pixels>,
) -> Option<gpui::Point<gpui::Pixels>> {
    let place = hovered_tile(screen)? - 1;
    let (columns, step) = columns(viewport);
    let width = f32::from(viewport.width);
    let left = ryn_ui::window::sidebar_width(width) + 28. + (step - 24.) / 2.;
    let top = if f32::from(viewport.height) < TWO_LINES {
        // `show_place` put the line at the top.
        ryn_ui::window::TOOLBAR_HEIGHT + 60.
    } else {
        300. + 320. * (place / columns) as f32
    };
    Some(point(px(left + step * (place % columns) as f32), px(top)))
}

static MENUS: LazyLock<BTreeMap<&str, usize>> = LazyLock::new(|| {
    BTreeMap::from([
        ("rest", HARBOUR),
        ("waiting", 7),
        ("present", CLOCKS),
        ("failed", RIVERS),
        ("library", ORCHARDS),
        ("selected", BEES),
    ])
});

pub(crate) async fn open(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    screen: &str,
    book_end: bool,
) {
    wait_for(cx, window, "the sources", |v, _| {
        v.state.book_sources.source_id().is_some()
    })
    .await;
    if !opens_page(screen) {
        // The first look came before the window had its rail: the next one finds the fault again.
        window
            .update(cx, |view, _, _| {
                let seq = view.state.book_sources.ask_queue();
                view.state
                    .apply_book_queue(seq, BookQueue::default(), false);
            })
            .unwrap();
        cx.background_executor()
            .timer(Duration::from_millis(6_000))
            .await;
        return;
    }
    let show = |view: &mut LibraryWindow, cx: &mut gpui::Context<LibraryWindow>| {
        view.open_book_source(cx);
        if screen == "source-loading" {
            // The answer to the first question comes too late.
            let _ = view.state.book_sources.list_request();
        }
    };
    window.update(cx, |view, _, cx| show(view, cx)).unwrap();
    // The window looks at the queue some seconds after its start.
    cx.background_executor()
        .timer(Duration::from_millis(6_000))
        .await;
    window
        .update(cx, |view, window, cx| match screen {
            "source-genre-menu" => view.toggle_menu(Menu::SourceGenre, cx),
            "source-genre" => view.choose_source_genre(Some("Adventure".into()), cx),
            "source-download-all" => view.ask_download_shown(window, cx),
            "source-select" => {
                for n in [RIVERS, CONSTANCE, CLOCKS, BEES, LETTERS, OBSERVATORY] {
                    view.toggle_source_book(&id(n), cx);
                }
            }
            "source-tiles-selected" => view.toggle_source_book(&id(HARBOUR), cx),
            "source-book-long" => view.open_source_entry(&id(CONSTANCE), cx),
            _ if screen.starts_with("source-book") => view.open_source_entry(&id(CLOCKS), cx),
            _ => {
                let Some(state) = screen.strip_prefix("source-menu-") else {
                    return;
                };
                let book = id(MENUS[state]);
                if state == "selected" {
                    view.toggle_source_book(&book, cx);
                }
                view.open_source_menu(&book, SourceMenuSpot::Tile, cx);
            }
        })
        .unwrap();
    show_place(cx, window, screen, book_end).await;
}

/// The boards of the selection show the end of the list. A new size of the window changes the place.
pub(crate) async fn show_place(
    cx: &mut AsyncApp,
    window: WindowHandle<LibraryWindow>,
    screen: &str,
    book_end: bool,
) {
    let menu = screen
        .strip_prefix("source-menu-")
        .map(|state| MENUS[state]);
    let book = hovered_tile(screen).or(menu);
    if book.is_none() && screen != "source-select" && !book_end {
        return;
    }
    for _ in 0..3 {
        cx.background_executor()
            .timer(Duration::from_millis(300))
            .await;
        window
            .update(cx, |view, window, cx| {
                let viewport = window.viewport_size();
                match book {
                    None if book_end => view.scroll_source_book_to_end(cx),
                    None => view.scroll_source_to(usize::MAX, cx),
                    Some(book) if f32::from(viewport.height) < TWO_LINES => {
                        view.scroll_source_to((book - 1) / columns(viewport).0 + 1, cx)
                    }
                    Some(_) => {}
                }
            })
            .unwrap();
    }
}
