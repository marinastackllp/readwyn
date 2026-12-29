use ryn_api::calls::*;
use ryn_fixtures::books::{BookSpec, epub};
use ryn_host::add_files::AddMode;

use crate::test_support::core;

#[test]
fn the_core_gives_the_progress_of_a_run_while_it_goes_on() {
    let dir = tempfile::tempdir().unwrap();
    let core = core(&dir.path().join("home"));
    let library = core.create_library("Home").unwrap().id;
    let other = core.create_library("Other").unwrap().id;
    let file = dir.path().join("piranesi.epub");
    std::fs::write(&file, epub(&BookSpec::new("Piranesi", "Susanna Clarke"))).unwrap();
    let mut seen = Vec::new();
    ryn_add::doors::add_book_files_seen(
        core.as_add(),
        &library,
        &[(file, AddMode::Check)],
        &mut |progress| {
            seen.push(progress);
            assert_eq!(core.add_progress(&library).unwrap(), Some(progress));
            assert_eq!(core.add_progress(&other).unwrap(), None);
        },
    )
    .unwrap();
    assert_eq!(seen.last().map(|p| (p.done, p.total)), Some((1, 1)));
    assert_eq!(core.add_progress(&library).unwrap(), None);
}
