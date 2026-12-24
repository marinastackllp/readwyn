#[path = "../support/mod.rs"]
mod support;

use std::path::PathBuf;
use std::sync::{Arc, mpsc};
use std::time::Duration;

use ryn_api::calls::*;
use ryn_api::{AddStep, BookQuery};
use ryn_host::add_files::AddMode;
use support::Env;

#[test]
fn sec_add_books_does_not_hold_the_library_lock_while_it_reads_a_book_file() {
    let Env { dir, core, .. } = Env::new();
    let core = Arc::new(core);
    let lib = core.create_library("Lock").unwrap().id;
    // Open the store of the library first, so that the calls below wait only on the lock.
    core.list_books(&lib, &BookQuery::default()).unwrap();
    let files: Vec<(PathBuf, AddMode)> =
        ryn_fixtures::books::add_run_files(&dir.path().join("incoming"))
            .into_iter()
            .map(|file| (file, AddMode::Check))
            .collect();

    let mut steps = Vec::new();
    let (report, _) =
        ryn_add::doors::add_book_files_seen(core.as_ref(), &lib, &files, &mut |progress| {
            let (sender, receiver) = mpsc::channel();
            let (core, lib) = (core.clone(), lib.clone());
            std::thread::spawn(move || {
                let _ = sender.send(core.list_books(&lib, &BookQuery::default()).is_ok());
            });
            let answered = receiver.recv_timeout(Duration::from_secs(10));
            assert_eq!(
                answered,
                Ok(true),
                "list_books waits on the library while \"Add books\" works on a file: {progress:?}"
            );
            steps.push(progress.step);
        })
        .unwrap();
    assert_eq!(report.added.len(), 2, "{:?}", report.failed);
    assert!(steps.contains(&AddStep::Converting), "{steps:?}");
}
