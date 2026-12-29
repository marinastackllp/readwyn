use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ryn_api::calls::*;
use ryn_api::{
    BookDetail, BookId, BookQuery, BookRow, Facets, Filter, GuestSees, HighlightHits, Level,
    Library3dBook, LibraryId, ListenAddress, NotebookCounts, ReaderBook, ReadingPosition,
    ReadingStatus, RenderChapter, SeriesPage, SmartRules, SortKey, StatusFilter,
};
use ryn_core::config::Paths;
use ryn_core::{Core, MemorySecrets, Services};
use ryn_fixtures::books::{self, BookSpec};
use ryn_protocol::keys::HybridKey;
use ryn_protocol::wire::{Admission, Call, Reply, Standing, read_frame, write_frame};
use ryn_server::{LibraryLock, Server, ServerConfig, client_side};
use ryn_store::StepClock;
use serde::de::DeserializeOwned;

struct Env {
    dir: tempfile::TempDir,
    app_support: PathBuf,
    server: Arc<Server>,
    library: LibraryId,
}

impl Env {
    fn new() -> Env {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths::for_home(&dir.path().join("home"));
        ServerConfig {
            enabled: true,
            listen: ListenAddress::ThisMac,
            port: 0,
            ..ServerConfig::default()
        }
        .save(&paths.app_support)
        .unwrap();
        let clock = StepClock::at(1_800_000_000_000, 1000);
        let core = Arc::new(
            Core::new(
                paths.clone(),
                Services {
                    clock: clock.clone(),
                    secrets: Arc::new(MemorySecrets::default()),
                    http: Arc::new(ryn_http::FakeHttp::new()),
                    metadata_sources: Vec::new(),
                    sync_services: Vec::new(),
                    dictionaries: ryn_dict::Dictionaries::default(),
                    speaker: Arc::new(ryn_speech::Silent),
                },
            )
            .unwrap(),
        );
        let lock = LibraryLock::try_take(&paths.app_support).unwrap().unwrap();
        let server = Server::with_lock(core, clock, lock, "Mac A".into()).unwrap();
        server.restart_tcp();
        let library = server.core().libraries().unwrap()[0].id.clone();
        Env {
            dir,
            app_support: paths.app_support,
            server,
            library,
        }
    }

    fn core(&self) -> &Arc<Core> {
        self.server.core()
    }

    fn add(&self, title: &str) -> BookId {
        let file = self.dir.path().join(format!("{title}.epub"));
        std::fs::write(&file, books::epub(&BookSpec::new(title, "Susanna Clarke"))).unwrap();
        let report = self.core().add_books(&self.library, &[file]).unwrap();
        assert!(report.failed.is_empty(), "{:?}", report.failed);
        report.added[0]
    }

    fn pair(&self, id: &str, level: Level) -> Paired {
        let code = self.server.new_pairing_code(level).unwrap().code;
        let address = self.server.tcp_address().expect("the server listens");
        let stream = TcpStream::connect(address).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        let mut stream = client_side::open(stream).unwrap();
        let key = HybridKey::generate();
        let (_greeting, admission) =
            client_side::pair_with_code(&mut stream, id, "Guest Mac", &key, &code).unwrap();
        assert_eq!(admission, Admission::Welcome { level });
        Paired(stream)
    }
}

impl Drop for Env {
    fn drop(&mut self) {
        self.server.stop();
    }
}

struct Paired(ryn_protocol::tls::ClientChannel<TcpStream>);

impl Paired {
    fn ok<T: DeserializeOwned>(&mut self, call: Call) -> T {
        write_frame(&mut self.0, &call, &[]).unwrap();
        match read_frame::<Reply>(&mut self.0).unwrap().0 {
            Reply::Ok(value) => serde_json::from_value(value).unwrap(),
            Reply::Err(error) => panic!("{call:?}: {error:?}"),
        }
    }

    fn list(&mut self, env: &Env, query: &BookQuery) -> Vec<BookRow> {
        self.ok(Call::ListBooks {
            library: env.library.clone(),
            query: query.clone(),
        })
    }
}

struct Read {
    env: Env,
    piranesi: BookId,
    ladies: BookId,
    jonathan: BookId,
    smart: String,
}

const HIDDEN_SORTS: [SortKey; 4] = [
    SortKey::Recent,
    SortKey::LastRead,
    SortKey::PercentRead,
    SortKey::Rating,
];

fn read_library() -> Read {
    let env = Env::new();
    let (piranesi, ladies) = (env.add("Piranesi"), env.add("Ladies"));
    let jonathan = env.add("Jonathan");
    let (core, library) = (env.core(), &env.library);
    for (book, index) in [(piranesi, 1.0), (ladies, 2.0)] {
        let edit = ryn_api::BookEdit {
            series: Some(Some(ryn_api::SeriesRef {
                name: "Saga".into(),
                index,
            })),
            ..ryn_api::BookEdit::default()
        };
        core.edit_details(library, book, &edit).unwrap();
        let highlight = ryn_api::NewHighlight {
            chapter: 0,
            start: 0,
            end: 5,
            color: ryn_api::HighlightColor::Yellow,
            note: Some("My note".into()),
        };
        core.create_highlight(library, book, &highlight).unwrap();
    }
    let opened = core.open_reader(library, ladies).unwrap();
    let position = ReadingPosition {
        chapter: opened.chapters.last().unwrap().clone(),
        offset: 1,
    };
    core.set_reading_position(library, ladies, &position)
        .unwrap();
    core.add_bookmark(library, ladies, &position).unwrap();
    core.close_reader(library, ladies).unwrap();
    core.record_progress(library, ladies, 40.0).unwrap();
    core.set_status(library, ladies, Some(ReadingStatus::CurrentlyReading))
        .unwrap();
    core.set_rating(library, ladies, Some(4)).unwrap();
    core.record_progress(library, piranesi, 100.0).unwrap();
    core.set_status(library, piranesi, Some(ReadingStatus::Read))
        .unwrap();
    core.set_rating(library, piranesi, Some(8)).unwrap();
    core.set_review(library, piranesi, Some("Good.".into()))
        .unwrap();
    let rules = SmartRules {
        matching: ryn_api::SmartMatch::All,
        rules: vec![ryn_api::SmartRule {
            field: ryn_api::SmartField::Status,
            condition: ryn_api::SmartCondition::Is,
            value: "read".into(),
        }],
    };
    let smart = core
        .save_smart_shelf(library, None, "Finished", &rules)
        .unwrap()
        .id;
    Read {
        env,
        piranesi,
        ladies,
        jonathan,
        smart,
    }
}

fn sorted(sort: SortKey, descending: bool) -> BookQuery {
    BookQuery {
        sort,
        descending,
        ..BookQuery::default()
    }
}

fn filtered(filter: Filter) -> BookQuery {
    BookQuery {
        filter,
        ..BookQuery::default()
    }
}

fn status(status: ReadingStatus) -> Filter {
    Filter {
        status: Some(StatusFilter::Is(status)),
        ..Filter::default()
    }
}

fn ids(rows: &[BookRow]) -> Vec<BookId> {
    ryn_api::book_rows(rows).map(|row| row.id).collect()
}

fn shown(rows: &[BookRow]) -> [usize; 4] {
    let all: Vec<&BookRow> = rows.iter().chain(ryn_api::book_rows(rows)).collect();
    let count = |has: &dyn Fn(&BookRow) -> bool| all.iter().filter(|row| has(row)).count();
    [
        count(&|row| row.status.is_some()),
        count(&|row| row.percent_read.is_some()),
        count(&|row| row.last_read.is_some()),
        count(&|row| row.rating.is_some()),
    ]
}

#[test]
fn sec_a_guest_mac_gets_lists_without_the_status_the_progress_and_the_rating() {
    let read = read_library();
    let (env, library) = (&read.env, read.env.library.clone());
    let mut guest = env.pair("mac-guest", Level::Guest);
    for group_series in [false, true] {
        for sort in SortKey::ALL {
            let query = BookQuery {
                group_series,
                ..sorted(sort, true)
            };
            let own = env.core().list_books(&library, &query).unwrap();
            assert!(!shown(&own).contains(&0), "the owner sees each value");
            assert_eq!(shown(&guest.list(env, &query)), [0; 4], "{query:?}");
        }
    }
    for descending in [false, true] {
        let added = ids(&guest.list(env, &sorted(SortKey::DateAdded, descending)));
        for sort in HIDDEN_SORTS {
            let rows = guest.list(env, &sorted(sort, descending));
            assert_eq!(ids(&rows), added, "{sort:?} tells no order of the owner");
        }
    }

    let no_status = Filter {
        status: Some(StatusFilter::NoStatus),
        ..Filter::default()
    };
    let smart = Filter {
        smart_shelves: vec![read.smart.clone()],
        ..Filter::default()
    };
    for (filter, count) in [
        (status(ReadingStatus::Read), 0),
        (status(ReadingStatus::CurrentlyReading), 0),
        (no_status, 3),
        (smart, 0),
    ] {
        let rows = guest.list(env, &filtered(filter.clone()));
        assert_eq!(rows.len(), count, "{filter:?}");
        let facets: Facets = guest.ok(Call::FacetsFor {
            library: library.clone(),
            filter: filter.clone(),
        });
        assert_eq!(facets.total as usize, count, "{filter:?}");
        assert_eq!(facets.statuses, []);
    }
    let facets: Facets = guest.ok(Call::Facets {
        library: library.clone(),
    });
    assert_eq!((facets.total, facets.statuses), (3, Vec::new()));
    assert_eq!(facets.smart_shelves, []);

    let page: SeriesPage = guest.ok(Call::SeriesPage {
        library: library.clone(),
        series: "Saga".into(),
    });
    assert_eq!(page.read, None);
    assert_eq!(page.next.unwrap().book, read.piranesi);
    let opened: ReaderBook = guest.ok(Call::OpenReader {
        library: library.clone(),
        book: read.ladies,
        private: false,
    });
    assert_eq!(opened.position, None);
}

#[test]
fn sec_a_guest_mac_gets_no_highlights() {
    let read = read_library();
    let (env, library, book) = (&read.env, read.env.library.clone(), read.piranesi);
    let mut guest = env.pair("mac-guest", Level::Guest);
    let detail: BookDetail = guest.ok(Call::Book {
        library: library.clone(),
        book,
    });
    assert_eq!(detail.annotations, []);
    assert_eq!((detail.row.highlights, detail.row.notes), (0, 0));
    let rows = guest.list(env, &BookQuery::default());
    assert!(rows.iter().all(|row| row.highlights + row.notes == 0));
    assert_eq!(guest.list(env, &BookQuery::highlighted()), []);
    let _: ReaderBook = guest.ok(Call::OpenReader {
        library: library.clone(),
        book,
        private: false,
    });
    let chapter: RenderChapter = guest.ok(Call::ReaderChapter {
        library: library.clone(),
        book,
        index: 0,
    });
    assert_eq!(chapter.highlights, []);
    let found: Vec<HighlightHits> = guest.ok(Call::SearchHighlights {
        library: library.clone(),
        query: "note".into(),
    });
    assert_eq!(found, []);
    let counts: NotebookCounts = guest.ok(Call::NotebookCounts {
        library: library.clone(),
    });
    assert_eq!((counts.highlights, counts.notes, counts.books), (0, 0, 0));
}

#[test]
fn a_guest_mac_gets_no_review_rating_or_reads_of_a_book() {
    let env = Env::new();
    let (server, library) = (&env.server, env.library.clone());
    let book = env.add("Piranesi");
    let review = "My private review: I read this in hospital, the week after the diagnosis.";
    server
        .core()
        .set_status(&library, book, Some(ReadingStatus::Read))
        .unwrap();
    server.core().set_rating(&library, book, Some(8)).unwrap();
    server
        .core()
        .set_review(&library, book, Some(review.to_owned()))
        .unwrap();
    let owner = server.core().book(&library, book).unwrap();
    assert_eq!(
        owner.review.as_deref(),
        Some(review),
        "the owner sees the review"
    );

    let guest: BookDetail = env.pair("mac-guest", Level::Guest).ok(Call::Book {
        library: library.clone(),
        book,
    });

    let mut leaked = Vec::new();
    if guest.review.is_some() {
        leaked.push(format!("the review {:?}", guest.review));
    }
    if guest.row.rating.is_some() {
        leaked.push(format!("the rating {:?}", guest.row.rating));
    }
    if !guest.reads.is_empty() {
        leaked.push(format!("the reads {:?}", guest.reads));
    }
    if guest.row.percent_read.is_some() {
        leaked.push(format!("the progress {:?}", guest.row.percent_read));
    }
    if guest.row.last_read.is_some() {
        leaked.push(format!("the last read {:?}", guest.row.last_read));
    }
    if guest.time_spent_seconds.is_some() {
        leaked.push(format!("the time read {:?}", guest.time_spent_seconds));
    }
    assert!(
        leaked.is_empty(),
        "Call::Book of a paired Guest Mac gave the reading data of the owner: {}",
        leaked.join("; ")
    );
}

fn places_shown(guest: &mut Paired, read: &Read) -> [bool; 3] {
    let (library, book) = (read.env.library.clone(), read.ladies);
    let detail: BookDetail = guest.ok(Call::Book {
        library: library.clone(),
        book,
    });
    let opened: ReaderBook = guest.ok(Call::OpenReader {
        library,
        book,
        private: false,
    });
    [
        opened.position.is_some(),
        !opened.bookmarks.is_empty(),
        !detail.bookmarks.is_empty(),
    ]
}

#[test]
fn sec_a_guest_mac_gets_only_the_values_that_the_host_lets_it_see() {
    let read = read_library();
    let (env, library) = (&read.env, read.env.library.clone());
    let mut guest = env.pair("mac-guest", Level::Guest);
    let mut reader = env.pair("mac-reader", Level::Reading);
    let owner = env
        .core()
        .list_books(&library, &BookQuery::default())
        .unwrap();
    let [status_count, percent_count, last_count, rating_count] = shown(&owner);
    let none = GuestSees::default();
    for sees in [
        none,
        GuestSees {
            status: true,
            ..none
        },
        GuestSees {
            progress: true,
            ..none
        },
        GuestSees {
            rating: true,
            ..none
        },
        GuestSees::ALL,
    ] {
        env.server.set_guest_sees(sees).unwrap();
        let saved = ServerConfig::load(&env.app_support);
        assert_eq!(saved.guest_sees, sees, "the settings file keeps the choice");
        let standing: Standing = guest.ok(Call::Standing);
        assert_eq!(standing.guest_sees, sees);

        let when = |on: bool, count: usize| if on { count } else { 0 };
        let rows = guest.list(env, &BookQuery::default());
        assert_eq!(
            shown(&rows),
            [
                when(sees.status, status_count),
                when(sees.progress, percent_count),
                when(sees.progress, last_count),
                when(sees.rating, rating_count),
            ],
            "{sees:?}"
        );
        let book: BookDetail = guest.ok(Call::Book {
            library: library.clone(),
            book: read.piranesi,
        });
        assert_eq!(book.row.status.is_some(), sees.status);
        assert_eq!(book.row.percent_read.is_some(), sees.progress);
        assert_eq!(book.row.last_read.is_some(), sees.progress);
        assert_eq!(book.row.rating.is_some(), sees.rating);
        assert_eq!((book.review, book.reads.len()), (None, 0), "{sees:?}");
        assert_eq!(book.time_spent_seconds, None);
        assert_eq!(book.annotations, []);
        assert!(!rows.iter().any(|row| row.reviewed), "{sees:?}");

        let shelf: Vec<Library3dBook> = guest.ok(Call::Library3dBooks {
            library: library.clone(),
        });
        assert_eq!(shelf.iter().any(|b| b.status.is_some()), sees.status);
        assert_eq!(
            shelf.iter().any(|b| b.percent_read.is_some()),
            sees.progress
        );
        let page: SeriesPage = guest.ok(Call::SeriesPage {
            library: library.clone(),
            series: "Saga".into(),
        });
        let counted = sees.status || sees.progress;
        assert_eq!(page.read, counted.then_some(1), "{sees:?}");
        assert_eq!(
            places_shown(&mut guest, &read),
            [sees.progress; 3],
            "{sees:?}"
        );

        let facets: Facets = guest.ok(Call::Facets {
            library: library.clone(),
        });
        assert_eq!(facets.statuses.is_empty(), !sees.status);
        assert_eq!(facets.smart_shelves.is_empty(), !sees.status);
        let smart = Filter {
            smart_shelves: vec![read.smart.clone()],
            ..Filter::default()
        };
        for filter in [status(ReadingStatus::Read), smart] {
            let rows = guest.list(env, &filtered(filter));
            let found = if sees.status {
                vec![read.piranesi]
            } else {
                vec![]
            };
            assert_eq!(ids(&rows), found, "{sees:?}");
        }
        let by_rating = ids(&guest.list(env, &sorted(SortKey::Rating, true)));
        if sees.rating {
            assert_eq!(by_rating, [read.piranesi, read.ladies, read.jonathan]);
        } else {
            assert_eq!(by_rating[0], read.jonathan, "the newest book is first");
        }

        assert_eq!(
            reader.list(env, &BookQuery::default()),
            owner,
            "the choice is only for the level Guest"
        );
    }
}
