//! "Add books" reports its progress for each file (`BookCalls::add_progress`): the count
//! and the meter of its toast. This test reads the record through the call of `Core`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use ryn_api::AddStep;
use ryn_api::calls::*;
use ryn_host::add_files::AddMode;

use crate::Core;

/// The three files of a run (`ryn_fixtures::books::add_run_files`), each in the mode Check.
fn three_files(folder: &Path) -> Vec<(PathBuf, AddMode)> {
    ryn_fixtures::books::add_run_files(folder)
        .into_iter()
        .map(|path| (path, AddMode::Check))
        .collect()
}

fn core(home: &Path) -> Core {
    Core::new(
        crate::config::Paths::for_home(home),
        crate::Services {
            clock: Arc::new(ryn_store::SystemClock),
            secrets: Arc::new(crate::MemorySecrets::default()),
            http: Arc::new(ryn_http::FakeHttp::new()),
            metadata_sources: Vec::new(),
            sync_services: Vec::new(),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: Arc::new(ryn_speech::Silent),
        },
    )
    .unwrap()
}

/// `BookCalls::add_progress` of the core gives `None` while no run goes on, and the
/// progress of the run while it goes on.
#[test]
fn the_core_gives_the_progress_of_a_run_while_it_goes_on() {
    let home = tempfile::tempdir().unwrap();
    let core = core(&home.path().join("home"));
    core.ensure_a_library().unwrap();
    let library = core.libraries().unwrap()[0].id.clone();
    assert_eq!(core.add_progress(&library).unwrap(), None);
    let files = three_files(&home.path().join("files"));
    let mut inside = Vec::new();
    let (report, _) =
        ryn_add::doors::add_book_files_seen(core.as_add(), &library, &files, &mut |progress| {
            inside.push((progress, core.add_progress(&library).unwrap()));
        })
        .unwrap();
    assert_eq!(report.failed.len(), 1);
    // The record has each progress of the run when the run reports it.
    assert!(!inside.is_empty());
    for (progress, record) in &inside {
        assert_eq!(progress.total, 3);
        assert_eq!(*record, Some(*progress));
    }
    assert_eq!(inside.last().map(|(progress, _)| progress.done), Some(3));
    assert!(
        inside
            .iter()
            .any(|(progress, _)| progress.step == AddStep::Converting)
    );
    // The run ended: its share left the record.
    assert_eq!(core.add_progress(&library).unwrap(), None);
}
