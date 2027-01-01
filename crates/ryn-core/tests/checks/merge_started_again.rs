use crate::support::Env;
use crate::support::copies::paragraphs;
use ryn_api::calls::*;
use ryn_api::{BookId, LibraryId, ReadingStatus};
use ryn_fixtures::books::BookSpec;
use ryn_fixtures::calibre::{
    CalibreBook, CustomValue, FileFormat, standard_books, standard_columns, write_library,
};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    Open(u32),
    OpenAt30,
    Status(ReadingStatus),
}
use ReadingStatus::{CurrentlyReading, DidNotFinish, Read, ToRead};
use Step::{Open, OpenAt30, Status};

/// The manual: "not if you finished or stopped the kept book before and started it again".
fn started_again(closed_before: bool, steps: &[Step]) -> bool {
    let mut closed = closed_before;
    steps.iter().any(|step| match step {
        Status(Read | DidNotFinish) => {
            closed = true;
            false
        }
        Status(ToRead | ReadingStatus::NextUp) => false,
        Open(_) | OpenAt30 | Status(CurrentlyReading) => closed,
    })
}

fn take(env: &Env, lib: &LibraryId, book: BookId, steps: &[Step]) {
    for step in steps {
        match *step {
            Open(offset) => drop(env.read_to(lib, book, 0, offset)),
            OpenAt30 => drop(env.read_to(lib, book, 1, 60)),
            Status(status) => env.core.set_status(lib, book, Some(status)).unwrap(),
        }
    }
}

fn percent(env: &Env, lib: &LibraryId, book: BookId) -> Option<f32> {
    env.core.book(lib, book).unwrap().row.percent_read
}

fn stays(env: &Env, lib: &LibraryId, kept: BookId) -> bool {
    assert_eq!(percent(env, lib, kept), Some(0.0), "setup");
    let title = format!("Copy of {kept}");
    let other = env.added_text(lib, &title, &paragraphs(&title, 12), 3);
    env.read_to(lib, other, 2, 100);
    let further = percent(env, lib, other);
    env.merge(lib, kept, other, None);
    let after = percent(env, lib, kept);
    assert!(after == Some(0.0) || after == further, "{after:?}");
    after == Some(0.0)
}

const DATE: &str = "2024-03-01 20:15:00+00:00";

fn at_0_percent(id: i64, shelf: Option<ReadingStatus>, dated: bool) -> CalibreBook {
    let mut book = standard_books().swap_remove(0);
    let title = format!("Import {id}");
    book.id = id;
    book.spec = BookSpec::new(&title, "Mira Okafor");
    book.spec.chapters = paragraphs(&title, 12)
        .chunks(3)
        .map(<[String]>::to_vec)
        .collect();
    book.path = format!("Mira Okafor/{title} ({id})");
    book.file_stem = title;
    book.formats = vec![FileFormat::Epub];
    book.identifiers = Vec::new();
    book.custom = vec![("kobo_percent_read".to_owned(), CustomValue::Int(0))];
    if let Some(shelf) = shelf {
        let shelves = CustomValue::Texts(vec![shelf.as_str().to_owned()]);
        book.custom.push(("goodreads_shelves".to_owned(), shelves));
    }
    if dated {
        let date = CustomValue::Datetime(DATE.to_owned());
        book.custom.push(("kobo_last_read".to_owned(), date));
    }
    book
}

fn imported(env: &Env, books: &[CalibreBook]) -> LibraryId {
    let root = env.home().join("Calibre Library");
    write_library(&root, &standard_columns(), books);
    env.core.import_calibre(Some(root)).unwrap().library.id
}

#[test]
fn a_kept_book_at_0_percent_stays_only_if_the_user_started_it_again() {
    let histories: &[&[Step]] = &[
        &[Open(5)],
        &[Status(ToRead), Open(5)],
        &[Open(5), Status(DidNotFinish)],
        &[Open(5), Status(DidNotFinish), Status(ToRead)],
        &[
            Open(5),
            Status(DidNotFinish),
            Status(ToRead),
            Status(DidNotFinish),
        ],
        &[Status(Read), Status(CurrentlyReading)],
        &[Status(Read), Open(5)],
        &[Status(Read), Open(5), Status(DidNotFinish)],
        &[OpenAt30, Status(DidNotFinish), Open(5)],
        &[Open(5), Status(DidNotFinish), Open(9)],
        &[Open(5), Status(DidNotFinish), Status(CurrentlyReading)],
        &[
            Open(5),
            Status(DidNotFinish),
            Status(CurrentlyReading),
            Status(DidNotFinish),
        ],
    ];
    let env = Env::new();
    let lib = env.home_library();
    for (n, steps) in histories.iter().enumerate() {
        let title = format!("Kept {n}");
        let kept = env.added_text(&lib, &title, &paragraphs(&title, 12), 3);
        take(&env, &lib, kept, steps);
        assert_eq!(
            stays(&env, &lib, kept),
            started_again(false, steps),
            "{steps:?}"
        );
    }
}

#[test]
fn an_import_at_0_percent_stays_only_if_the_user_opened_it_after_the_import() {
    let shelves = [
        None,
        Some(ToRead),
        Some(CurrentlyReading),
        Some(Read),
        Some(DidNotFinish),
    ];
    let cases: Vec<(Option<ReadingStatus>, bool, &[Step])> = shelves
        .iter()
        .flat_map(|shelf| [(*shelf, false), (*shelf, true)])
        .flat_map(|(shelf, dated)| [(shelf, dated, &[][..]), (shelf, dated, &[Open(5)][..])])
        .collect();
    let env = Env::new();
    let books: Vec<CalibreBook> = cases
        .iter()
        .zip(1..)
        .map(|((shelf, dated, _), id)| at_0_percent(id, *shelf, *dated))
        .collect();
    let lib = imported(&env, &books);
    for (case, id) in cases.iter().zip(1..) {
        let (shelf, _, steps) = case;
        take(&env, &lib, BookId(id), steps);
        let closed = matches!(shelf, Some(Read | DidNotFinish));
        assert_eq!(
            stays(&env, &lib, BookId(id)),
            started_again(closed, steps),
            "{case:?}"
        );
    }
}
