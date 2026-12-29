use std::time::{Duration, Instant};

use crate::support::Env;
use ryn_api::calls::*;
use ryn_api::{BookId, BookOrigin, BookQuery, ImportInto, Job, JobId, JobState, LibraryId};
use ryn_fixtures::books::{self, BookSpec};

fn finished(env: &Env, id: JobId) -> Job {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let job = env
            .core
            .jobs()
            .unwrap()
            .into_iter()
            .find(|j| j.id == id)
            .expect("the job is listed");
        if job.state != JobState::Running {
            return job;
        }
        assert!(Instant::now() < deadline, "the job did not finish: {job:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn ids(env: &Env, library: &LibraryId) -> Vec<BookId> {
    let mut ids: Vec<BookId> = env
        .core
        .list_books(library, &BookQuery::default())
        .unwrap()
        .into_iter()
        .map(|row| row.id)
        .collect();
    ids.sort();
    ids
}

#[test]
fn a_scan_lists_each_book_with_its_details_and_its_estimate() {
    let env = Env::new();
    env.calibre_library();
    let scan = env.core.scan_calibre(None).unwrap();
    assert_eq!(scan.list.len(), scan.books as usize);
    let dune = scan
        .list
        .iter()
        .find(|b| b.title == "Dune")
        .expect("Dune is listed");
    assert_eq!(dune.id, BookId(1));
    assert_eq!(dune.authors, ["Frank Herbert"]);
    assert_eq!(
        dune.identifiers.get("isbn").map(String::as_str),
        Some("9780441013593")
    );
    assert!(!dune.identifiers.contains_key("goodreads"));
    assert!(dune.uuid.is_some());
    assert!(!dune.comic);
    assert!(scan.list.iter().all(|b| b.seconds > 0.0));
    let sum: f64 = scan.list.iter().map(|b| b.seconds).sum();
    assert_eq!(scan.seconds, (sum.ceil() as u64).max(1));
}

#[test]
fn a_library_has_the_books_of_an_earlier_import_and_the_books_that_match() {
    let env = Env::new();
    let imported = env.imported_books(&[BookId(1), BookId(3)]);
    let scan = env.core.scan_calibre(None).unwrap();
    let matches = env.core.calibre_matches(&imported, &scan.list).unwrap();
    assert_eq!(matches, vec![true; scan.list.len()]);

    let home = env.core.create_library("Home").unwrap().id;
    let emma = env.file(
        "emma.epub",
        &books::epub(&BookSpec::new("Emma", "Jane Austen")),
    );
    let added = env.core.add_books(&home, &[emma]).unwrap().added;
    assert_eq!(added.len(), 1);
    let matches = env.core.calibre_matches(&home, &scan.list).unwrap();
    let have: Vec<&str> = scan
        .list
        .iter()
        .zip(&matches)
        .filter(|(_, have)| **have)
        .map(|(book, _)| book.title.as_str())
        .collect();
    assert_eq!(have, ["Emma"]);

    env.core.remove_book(&home, added[0]).unwrap();
    let matches = env.core.calibre_matches(&home, &scan.list).unwrap();
    assert!(matches.iter().all(|have| !have));
}

#[test]
fn an_import_into_a_library_with_books_gives_new_ids_and_leaves_out_the_skipped_books() {
    let env = Env::new();
    let library = env.imported_books(&[BookId(1), BookId(3)]);
    let before = ids(&env, &library);
    let highest = before.iter().max().copied().unwrap();
    let scan = env.core.scan_calibre(None).unwrap();
    let skip: Vec<BookId> = scan
        .list
        .iter()
        .filter(|b| b.title != "Dune")
        .map(|b| b.id)
        .collect();

    let job = env
        .core
        .start_import(None, &ImportInto::Library(library.clone()), &skip)
        .unwrap();
    assert_eq!(job.total, 1);
    let done = finished(&env, job.id);
    assert_eq!(done.state, JobState::Done, "{done:?}");
    assert_eq!((done.done, done.total, done.percent), (1, 1, 100));

    let after = ids(&env, &library);
    assert_eq!(after.len(), before.len() + 1);
    let new: Vec<BookId> = after
        .iter()
        .filter(|id| !before.contains(id))
        .copied()
        .collect();
    assert_eq!(new, [BookId(highest.0 + 1)]);
    let copy = env.core.book(&library, new[0]).unwrap();
    assert_eq!(copy.row.title, "Dune");
    assert_eq!(copy.origin, BookOrigin::Calibre { book: 1 });
    assert_eq!(
        env.core.book(&library, BookId(1)).unwrap().row.title,
        "Dune"
    );
}
