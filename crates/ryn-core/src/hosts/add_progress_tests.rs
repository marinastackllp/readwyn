use std::path::{Path, PathBuf};
use std::sync::Arc;

use ryn_api::AddStep;
use ryn_api::calls::*;
use ryn_host::add_files::AddMode;

use crate::Core;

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
    assert_eq!(core.add_progress(&library).unwrap(), None);
}
