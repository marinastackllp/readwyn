#[path = "../support/mod.rs"]
mod support;

use std::sync::atomic::{AtomicUsize, Ordering};

use ryn_api::calls::*;
use ryn_api::*;
use ryn_fixtures::calibre::{standard_books, standard_columns, write_library};
use ryn_view::book::BookChange;
use ryn_view::book::actions::send_field_change;
use ryn_view::many::actions::{begin_selection_shelf, begin_selection_status};
use ryn_view::many::state::SelectionTarget;
use ryn_view::open_stores::OpenStores;
use ryn_view::reader::place::{BookClose, CloseRequest};
use ryn_view::reader::source::Source;
use ryn_view::state::ViewState;
use ryn_view::store_order::StoreOrder;
use support::Env;

#[derive(Debug, Clone)]
enum Change {
    One(BookChange),
    ManyStatus(Option<ReadingStatus>),
    ManyShelf(bool),
    Place(u32),
}

type Store = Box<dyn Fn(&dyn Backend)>;

struct Book {
    library: LibraryId,
    id: BookId,
    chapter: String,
}

impl Book {
    fn begin(&self, stores: &OpenStores, change: &Change) -> Store {
        let target = SelectionTarget {
            library: self.library.clone(),
            books: vec![self.id],
        };
        let store = match change.clone() {
            Change::One(change) => {
                let mut state = ViewState::default();
                state.library.current = Some(self.library.clone());
                state.book.selected = Some(self.id);
                let request = state.begin_field_change(stores, change).unwrap();
                return Box::new(move |backend| send_field_change(backend, &request).unwrap());
            }
            Change::ManyStatus(status) => begin_selection_status(stores, target, status),
            Change::ManyShelf(on) => begin_selection_shelf(stores, target, "Dunes".into(), on),
            Change::Place(offset) => {
                let close = BookClose {
                    note: None,
                    save: None,
                    close: CloseRequest {
                        source: Source::Library(self.library.clone()),
                        book: self.id,
                        adding: false,
                        spent: None,
                        added: None,
                        position: Some(ReadingPosition {
                            chapter: self.chapter.clone(),
                            offset,
                        }),
                    },
                    turn: StoreOrder::default().next(),
                };
                close.begin(stores).store
            }
        };
        Box::new(move |backend| store.store(backend).unwrap())
    }

    fn after(&self, core: &dyn Backend, changes: [&Change; 2]) -> String {
        for change in changes {
            self.begin(&OpenStores::default(), change)(core);
        }
        let book = core.book(&self.library, self.id).unwrap();
        let row = &book.row;
        let reads = book.reads.iter();
        let reads: Vec<_> = reads.map(|r| (r.number, r.outcome, r.rating)).collect();
        format!(
            "{:?}, {:?} %, rating {:?}, reads {reads:?}, spoilers {}, shelves {:?}",
            row.status, row.percent_read, row.rating, book.review_spoilers, row.shelves
        )
    }
}

#[derive(Default)]
struct CountsStores(AtomicUsize);

impl CountsStores {
    fn one(&self) -> ApiResult<()> {
        self.0.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

impl PartialBackend for CountsStores {
    fn set_rating(&self, _: &LibraryId, _: BookId, _: Option<u8>) -> ApiResult<()> {
        self.one()
    }
    fn set_status(&self, _: &LibraryId, _: BookId, _: Option<ReadingStatus>) -> ApiResult<()> {
        self.one()
    }
    fn set_shelf(&self, _: &LibraryId, _: BookId, _: &str, _: bool) -> ApiResult<()> {
        self.one()
    }
    fn record_progress(&self, _: &LibraryId, _: BookId, _: f32) -> ApiResult<()> {
        self.one()
    }
    fn set_review_spoilers(&self, _: &LibraryId, _: BookId, _: bool) -> ApiResult<()> {
        self.one()
    }
    fn set_books_status(
        &self,
        _: &LibraryId,
        _: &[BookId],
        _: Option<ReadingStatus>,
    ) -> ApiResult<()> {
        self.one()
    }
    fn set_books_shelf(&self, _: &LibraryId, _: &[BookId], _: &str, _: bool) -> ApiResult<()> {
        self.one()
    }
    fn set_reading_position(&self, _: &LibraryId, _: BookId, _: &ReadingPosition) -> ApiResult<()> {
        self.one()
    }
    fn close_reader(&self, _: &LibraryId, _: BookId) -> ApiResult<()> {
        Ok(())
    }
}

fn newer_waits_for_older(older: &Change, newer: &Change) -> bool {
    let book = Book {
        library: LibraryId("lib".into()),
        id: BookId(1),
        chapter: "c.xhtml".into(),
    };
    let (stores, library) = (OpenStores::default(), CountsStores::default());
    let _older = book.begin(&stores, older);
    book.begin(&stores, newer)(&library);
    library.0.into_inner() == 2
}

fn pairs_that_do_not_wait() -> Vec<(Change, Change)> {
    let statuses = [
        None,
        Some(ReadingStatus::ToRead),
        Some(ReadingStatus::NextUp),
        Some(ReadingStatus::CurrentlyReading),
        Some(ReadingStatus::Read),
        Some(ReadingStatus::DidNotFinish),
    ];
    let mut changes = vec![
        Change::One(BookChange::Rating(None)),
        Change::One(BookChange::Rating(Some(4))),
        Change::One(BookChange::Progress(0.0)),
        Change::One(BookChange::Progress(40.0)),
        Change::One(BookChange::Progress(100.0)),
        Change::One(BookChange::Spoilers(true)),
        Change::One(BookChange::Shelf {
            name: "Dunes".into(),
            on: true,
        }),
        Change::ManyShelf(true),
        Change::Place(20),
    ];
    for status in statuses {
        changes.push(Change::One(BookChange::Status(status)));
        changes.push(Change::ManyStatus(status));
    }
    let mut pairs = Vec::new();
    for (at, one) in changes.iter().enumerate() {
        for other in &changes[at + 1..] {
            if !newer_waits_for_older(one, other) {
                pairs.push((one.clone(), other.clone()));
            }
        }
    }
    pairs
}

type Start = fn(&dyn Backend, &LibraryId, BookId) -> ApiResult<()>;

const STARTS: [(&str, Start); 5] = [
    ("no status", |core, library, book| {
        core.set_status(library, book, None)
    }),
    ("as imported", |_, _, _| Ok(())),
    ("read and rated", |core, library, book| {
        core.set_status(library, book, Some(ReadingStatus::Read))?;
        core.set_rating(library, book, Some(8))
    }),
    ("to read and rated", |core, library, book| {
        core.set_status(library, book, Some(ReadingStatus::ToRead))?;
        core.set_rating(library, book, Some(12))
    }),
    ("read before, no status now", |core, library, book| {
        core.set_status(library, book, Some(ReadingStatus::Read))?;
        core.set_rating(library, book, Some(8))?;
        core.set_status(library, book, None)
    }),
];

fn wrong_pairs(name: &str, start: Start, pairs: &[(Change, Change)]) -> Vec<String> {
    let env = Env::new();
    let root = env.home().join("Calibre Library");
    let books = standard_books();
    let one = books.iter().find(|b| b.spec.title == "Children of Dune");
    let copies: Vec<_> = (1..=2 * pairs.len())
        .map(|number| {
            let mut copy = one.unwrap().clone();
            copy.id = number as i64;
            copy.spec.title = format!("Dune {number}");
            copy.path = format!("Frank Herbert/Dune ({number})");
            copy.identifiers.clear();
            copy
        })
        .collect();
    write_library(&root, &standard_columns(), &copies);
    let library = env.core.import_calibre(None).unwrap().library.id;
    let rows = env.core.list_books(&library, &BookQuery::default());
    let rows = rows.unwrap();
    let ids: Vec<_> = book_rows(&rows).map(|row| row.id).collect();
    assert_eq!(ids.len(), copies.len());
    let chapter = env.core.open_reader(&library, ids[0]).unwrap().chapters[1].clone();
    env.core.close_reader(&library, ids[0]).unwrap();
    let mut wrong = Vec::new();
    for ((one, other), ids) in pairs.iter().zip(ids.chunks(2)) {
        let [first, second] =
            [(ids[0], [one, other]), (ids[1], [other, one])].map(|(id, order)| {
                start(&env.core, &library, id).unwrap();
                let book = Book {
                    library: library.clone(),
                    id,
                    chapter: chapter.clone(),
                };
                book.after(&env.core, order)
            });
        if first != second {
            wrong.push(format!(
                "{name}: {one:?} and {other:?}: {first}, or {second}"
            ));
        }
    }
    wrong
}

#[test]
fn two_changes_of_a_book_that_do_not_wait_store_the_same_in_each_order() {
    let pairs = pairs_that_do_not_wait();
    let pairs = pairs.as_slice();
    let wrong: Vec<String> = std::thread::scope(|scope| {
        let starts =
            STARTS.map(|(name, start)| scope.spawn(move || wrong_pairs(name, start, pairs)));
        starts
            .into_iter()
            .flat_map(|start| start.join().unwrap())
            .collect()
    });
    assert!(
        wrong.is_empty(),
        "{} wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
