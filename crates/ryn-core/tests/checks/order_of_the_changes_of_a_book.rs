use std::sync::atomic::{AtomicUsize, Ordering};

use crate::support::copies::paragraphs;
use crate::support::groups::{groups, pairs_of};
use crate::support::{self, Env};
use ryn_api::calls::*;
use ryn_api::*;
use ryn_view::book::BookChange;
use ryn_view::book::actions::send_field_change;
use ryn_view::many::actions::{begin_selection_shelf, begin_selection_status};
use ryn_view::many::state::SelectionTarget;
use ryn_view::open_stores::OpenStores;
use ryn_view::reader::place::{BookClose, CloseRequest};
use ryn_view::reader::source::Source;
use ryn_view::state::ViewState;
use ryn_view::store_order::StoreOrder;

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

    fn after<'a>(&self, core: &dyn Backend, changes: impl Iterator<Item = &'a Change>) -> String {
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

fn changes() -> Vec<Change> {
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
        Change::Place(20),
    ];
    for on in [true, false] {
        let name = "Dunes".into();
        changes.push(Change::One(BookChange::Shelf { name, on }));
        changes.push(Change::ManyShelf(on));
    }
    for status in statuses {
        changes.push(Change::One(BookChange::Status(status)));
        changes.push(Change::ManyStatus(status));
    }
    changes
}

type Start = fn(&dyn Backend, &LibraryId, BookId) -> ApiResult<()>;

const STARTS: [(&str, Start); 5] = [
    ("no status", |core, library, book| {
        core.set_status(library, book, None)
    }),
    ("reading", |core, library, book| {
        core.set_status(library, book, Some(ReadingStatus::CurrentlyReading))?;
        core.record_progress(library, book, 45.0)
    }),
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

struct Books {
    env: Env,
    library: LibraryId,
    chapter: String,
    ids: std::vec::IntoIter<BookId>,
}

impl Books {
    /// Copies of the records of one book: the import of each copy takes much longer.
    fn new(count: usize) -> Books {
        let mut env = Env::new();
        let library = env.home_library();
        let one = env.added_text(&library, "Harbour", &paragraphs("lighthouse", 4), 2);
        let chapter = env.core.open_reader(&library, one).unwrap().chapters[1].clone();
        env.core.close_reader(&library, one).unwrap();
        let data = env.core.libraries().unwrap().remove(0).data_folder;
        let log = ryn_store::log::read_all(&data.join("log")).unwrap();
        let records = log.iter().flat_map(|segment| &segment.records);
        let records: Vec<_> = records
            .map(|record| serde_json::to_value(&record.event).unwrap())
            .filter(|event| event["book"] == one.0)
            .collect();
        let ids: Vec<_> = (0..count as u64).map(|at| BookId(1_000 + at)).collect();
        let copy = |id: &BookId| {
            let mut copy = records.clone();
            copy.iter_mut()
                .for_each(|event| event["book"] = id.0.into());
            copy.into_iter()
        };
        let copies = ids.iter().flat_map(copy);
        let copies: Vec<_> = copies
            .map(|event| serde_json::from_value(event).unwrap())
            .collect();
        support::write_records(&data, Timestamp(support::START), &copies);
        env.restart();
        Books {
            env,
            library,
            chapter,
            ids: ids.into_iter(),
        }
    }

    fn differences(&mut self, (name, start): &(&str, Start), group: &[&Change]) -> Option<String> {
        let mut after = |last_first: bool| {
            let book = Book {
                library: self.library.clone(),
                id: self.ids.next().unwrap(),
                chapter: self.chapter.clone(),
            };
            let core = &self.env.core;
            start(core, &book.library, book.id).unwrap();
            let changes = group.iter().copied();
            if last_first {
                book.after(core, changes.rev())
            } else {
                book.after(core, changes)
            }
        };
        let (first, second) = (after(false), after(true));
        (first != second).then(|| format!("{name}: {group:?}:\n{first}\n{second}"))
    }
}

fn check_pairs(starts: &[(&str, Start)]) {
    let changes = changes();
    let groups = groups(changes.len(), |one, other| {
        !newer_waits_for_older(&changes[one], &changes[other])
    });
    let names = |group: &[usize]| group.iter().map(|at| &changes[*at]).collect::<Vec<_>>();
    let mut books = Books::new(2 * starts.len() * groups.len());
    let mut wrong = Vec::new();
    for start in starts {
        for group in &groups {
            if books.differences(start, &names(group)).is_some() {
                wrong.push((start, group));
            }
        }
    }
    let pairs: Vec<_> = wrong
        .iter()
        .flat_map(|(start, group)| pairs_of(group).map(move |pair| (*start, pair)))
        .collect();
    let mut books = Books::new(2 * pairs.len());
    let wrong_pairs: Vec<_> = pairs
        .iter()
        .filter_map(|(start, pair)| books.differences(start, &names(pair)))
        .collect();
    assert!(
        wrong.is_empty(),
        "{} wrong groups, with these wrong pairs:\n{}",
        wrong.len(),
        wrong_pairs.join("\n")
    );
}

#[test]
fn two_changes_of_a_rated_book_that_do_not_wait_store_the_same_in_each_order() {
    check_pairs(&STARTS[2..]);
}

#[test]
fn two_changes_of_an_unrated_book_that_do_not_wait_store_the_same_in_each_order() {
    check_pairs(&STARTS[..2]);
}
