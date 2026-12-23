use ryn_host::Host;

use super::*;
use crate::support::TestAddHost;

/// The first file makes the match index of the run while the library still has "Dune".
#[test]
fn a_file_that_matches_a_book_removed_meanwhile_comes_in_as_a_new_book() {
    let home = tempfile::tempdir().unwrap();
    let host = TestAddHost::new();
    let library = host.host.add_library("main");
    let add: &dyn AddHost = &host;
    let file = |name: &str, title: &str, words: &str| {
        let mut spec = ryn_fixtures::books::BookSpec::new(title, "Frank Herbert");
        spec.chapters = vec![ryn_fixtures::books::paragraphs(4, 20, words)];
        let path = home.path().join(name);
        std::fs::write(&path, ryn_fixtures::books::epub(&spec)).unwrap();
        (path, AddMode::Check)
    };
    let (report, _) = add
        .add_book_files(&library, &[file("dune.epub", "Dune", "spice")])
        .unwrap();
    let dune = report.added[0];

    let files = [
        file("whipping-star.epub", "Whipping Star", "star"),
        file("dune-new.epub", "Dune", "melange"),
    ];
    let mut removed = false;
    let (report, reviews) = add
        .add_book_files_seen(&library, &files, &mut |progress| {
            if progress.done == 1 && !removed {
                removed = true;
                let store = host.store(&library).unwrap();
                let event = Event::BookRemoved { book: dune };
                lock_store(&store).unwrap().append(vec![event]).unwrap();
            }
        })
        .unwrap();
    assert!(removed);
    let waiting: Vec<_> = reviews.iter().map(|(path, r)| (path, r.book)).collect();
    assert!(waiting.is_empty(), "{waiting:?}");
    assert_eq!(report.added.len(), 2, "{:?}", report.failed);
}
