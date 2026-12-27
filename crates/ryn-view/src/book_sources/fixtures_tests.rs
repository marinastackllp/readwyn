use std::collections::BTreeMap;

use ryn_api::{
    BookEntry, BookId, BookList, BookListState, BookQueue, BookQueueFault, BookQueueLibrary,
    BookQueueState, BookSource, Connection, FileHash, Level, LibraryId, LibraryInfo, QueuedBook,
    QueuedBookState, SourceFile, Target, Timestamp,
};

use super::QueueApplied;
use crate::state::{Screen, ViewState};

pub const HARBOUR: &str = "harbour";
pub const RIVERS: &str = "rivers";
pub const CLOCKS: &str = "clocks";
pub const ORCHARDS: &str = "orchards";

pub fn hash(n: usize) -> FileHash {
    FileHash::new(&format!("{n:064x}")).expect("64 digits")
}

fn file(n: usize, size: u64) -> SourceFile {
    SourceFile {
        sha256: hash(n),
        size,
    }
}

pub fn entry(n: usize, id: &str, title: &str, genres: &[&str], size: u64) -> BookEntry {
    BookEntry {
        id: id.to_owned(),
        title: title.to_owned(),
        subtitle: None,
        authors: vec!["Konrad Weissmann".to_owned()],
        translators: Vec::new(),
        year: Some(1874),
        language: "en".to_owned(),
        description: "One.\nTwo.".to_owned(),
        genres: genres.iter().map(|&genre| genre.to_owned()).collect(),
        words: 96_400,
        added: "2027-03-01".to_owned(),
        epub: file(n, size),
        cover: file(1_000 + n, 90_000),
    }
}

pub fn entries() -> Vec<BookEntry> {
    vec![
        entry(1, CLOCKS, "The Clocks of Lindau", &["Adventure"], 1_800_000),
        entry(2, HARBOUR, "The Harbour at Wexley", &["Mystery"], 2_000_000),
        entry(
            3,
            ORCHARDS,
            "The Miller’s Orchards",
            &["Mystery", "Adventure"],
            2_200_000,
        ),
        entry(4, RIVERS, "The Grammar of Rivers", &["Science"], 1_400_000),
    ]
}

pub fn list(state: BookListState, entries: Vec<BookEntry>) -> BookList {
    BookList {
        source: "classics".to_owned(),
        entries,
        state,
        arrived: None,
    }
}

pub fn home() -> LibraryId {
    LibraryId("home".to_owned())
}

pub fn work() -> LibraryId {
    LibraryId("work".to_owned())
}

pub fn libraries() -> Vec<LibraryInfo> {
    [(home(), "Home library"), (work(), "Work library")]
        .into_iter()
        .map(|(id, name)| LibraryInfo {
            id,
            name: name.to_owned(),
            data_folder: Default::default(),
        })
        .collect()
}

/// The page with four books, and no answer yet about the files of the library.
pub fn page() -> ViewState {
    let mut state = ViewState::default();
    state.set_libraries(libraries());
    state.book_sources.apply_sources(vec![BookSource {
        id: "classics".to_owned(),
        name: "Readwyn Classics".to_owned(),
        host: "books.example.com".to_owned(),
    }]);
    state.open_book_source();
    let seq = state.book_sources.list_request();
    state.apply_book_list(seq, Ok(list(BookListState::Fresh, entries())));
    state
}

pub fn own(state: &mut ViewState, books: &[(usize, u64)]) {
    let request = state.source_files_request().expect("a list and a library");
    let files: BTreeMap<FileHash, BookId> = books
        .iter()
        .map(|&(file, book)| (hash(file), BookId(book)))
        .collect();
    assert!(state.apply_source_files(&request, files));
}

pub fn queued(entry: &str, title: &str, state: QueuedBookState) -> QueuedBook {
    QueuedBook {
        source: "classics".to_owned(),
        entry: entry.to_owned(),
        title: title.to_owned(),
        epub: file(1, 1_800_000),
        library: home(),
        state,
    }
}

pub const PART: QueuedBookState = QueuedBookState::Downloading {
    done: 1_044_000,
    total: 1_800_000,
};

/// "Downloading 4 of 12 books": three arrived, one downloads, and eight wait.
pub fn queue(state: BookQueueState) -> BookQueue {
    let mut books = vec![queued(CLOCKS, "The Clocks of Lindau", PART)];
    books.push(queued(
        HARBOUR,
        "The Harbour at Wexley",
        QueuedBookState::Waiting,
    ));
    for n in 0..7 {
        books.push(queued(
            &format!("other-{n}"),
            "Another book",
            QueuedBookState::Waiting,
        ));
    }
    BookQueue {
        state,
        books,
        libraries: vec![library(3)],
        done: 7_400_000,
        total: 22_800_000,
        seconds_left: Some(52),
    }
}

pub fn library(added: u32) -> BookQueueLibrary {
    BookQueueLibrary {
        id: home(),
        name: "Home library".to_owned(),
        computer: None,
        added,
    }
}

pub fn far(mut queue: BookQueue) -> BookQueue {
    for library in &mut queue.libraries {
        library.computer = Some("Sid’s iMac".to_owned());
    }
    queue
}

pub fn one_book(state: BookQueueState, book: QueuedBookState) -> BookQueue {
    BookQueue {
        state,
        books: vec![queued(CLOCKS, "The Clocks of Lindau", book)],
        libraries: vec![library(0)],
        done: 1_044_000,
        total: 1_800_000,
        seconds_left: Some(20),
    }
}

/// Each book arrived or failed.
pub fn ended(added: u32, faults: &[BookQueueFault]) -> BookQueue {
    let titles = [
        (RIVERS, "The Grammar of Rivers"),
        (HARBOUR, "The Harbour at Wexley"),
        (ORCHARDS, "The Miller’s Orchards"),
    ];
    let books = faults.iter().enumerate().map(|(n, &fault)| {
        let (id, title) = titles.get(n).copied().unwrap_or(("other", "Another book"));
        queued(id, title, QueuedBookState::Failed(fault))
    });
    BookQueue {
        state: BookQueueState::Ended { shown: false },
        books: books.collect(),
        libraries: vec![library(added)],
        ..BookQueue::default()
    }
}

pub fn look(state: &mut ViewState, queue: BookQueue) -> QueueApplied {
    let seq = state.book_sources.ask_queue();
    state.apply_book_queue(seq, queue, false)
}

pub fn elsewhere(state: &mut ViewState) {
    state.go(Screen::Library);
}

pub fn now() -> Timestamp {
    Timestamp::now()
}

/// The window shows another computer, where the user can read and not add books.
pub fn reads_only() -> Connection {
    Connection {
        target: Target::AnotherMac {
            address: "host:1".to_owned(),
        },
        level: Some(Level::Reading),
        ..Connection::this_mac("Sid’s iMac")
    }
}
