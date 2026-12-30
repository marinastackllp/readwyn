use std::sync::Arc;

use super::*;
use crate::support::no_spine;
use ryn_api::fault::Fault;

#[cfg(unix)]
fn zoo(folder: &Path, name: &str) -> PathBuf {
    let file = folder.join(name);
    let spec = ryn_fixtures::books::BookSpec::new("Zoo", "Ada Brook");
    std::fs::write(&file, ryn_fixtures::books::epub(&spec)).unwrap();
    file
}

fn add(home: &Path, files: Vec<PathBuf>) -> AddReport {
    let mut store = Store::open(
        &home.join("data"),
        &home.join("index.db"),
        Arc::new(ryn_store::SystemClock),
        "me",
    )
    .unwrap();
    let files: Vec<(PathBuf, AddMode)> = files
        .into_iter()
        .map(|file| (file, AddMode::Check))
        .collect();
    add_files_for(
        &mut store,
        &files,
        &[],
        no_spine,
        &mut |_, _| {},
        &mut |_| {},
        &mut |_| {},
    )
    .0
}

#[cfg(unix)]
fn pipe_and_book(folder: &Path) -> Vec<PathBuf> {
    let pipe = folder.join("a.epub");
    let status = std::process::Command::new("mkfifo")
        .arg(&pipe)
        .status()
        .unwrap();
    assert!(status.success());
    vec![pipe, zoo(folder, "b.epub")]
}

#[cfg(unix)]
fn soon<T: Send + 'static>(work: impl FnOnce() -> T + Send + 'static) -> T {
    let (sender, receiver) = std::sync::mpsc::channel();
    std::thread::spawn(move || sender.send(work()));
    receiver
        .recv_timeout(std::time::Duration::from_secs(20))
        .expect("the call waits for a writer of the pipe")
}

#[cfg(unix)]
#[test]
fn a_named_pipe_among_dropped_files_is_no_book_and_stops_nothing() {
    let home = tempfile::tempdir().unwrap();
    let files = pipe_and_book(home.path());
    let checks = soon(move || check_files(&files));
    let formats: Vec<Option<Format>> = checks.iter().map(|check| check.format).collect();
    assert_eq!(formats, [None, Some(Format::Epub)]);
}

#[cfg(unix)]
#[test]
fn a_named_pipe_among_added_files_fails_and_the_next_file_is_added() {
    let home = tempfile::tempdir().unwrap();
    let files = pipe_and_book(home.path());
    let pipe = files[0].clone();
    let folder = home.path().to_owned();
    let report = soon(move || add(&folder, files));
    assert_eq!(report.added.len(), 1, "{:?}", report.failed);
    let error = ApiError::invalid(text!("core-not-a-book-file"));
    assert_eq!(report.failed, [(pipe, error)]);
}

#[test]
fn a_file_that_is_gone_gives_its_fault_whatever_its_name() {
    let home = tempfile::tempdir().unwrap();
    for name in ["Dune", "Dune.kepub", "Dune.epub"] {
        let gone = home.path().join(name);
        let report = add(home.path(), vec![gone.clone()]);
        assert_eq!(report.failed, [(gone, Fault::FileGone.error())]);
    }
}

#[test]
fn a_folder_among_added_files_is_no_book() {
    let home = tempfile::tempdir().unwrap();
    let folder = home.path().join("Dune");
    std::fs::create_dir(&folder).unwrap();
    let report = add(home.path(), vec![folder.clone()]);
    let error = ApiError::invalid(text!("core-not-a-book-file"));
    assert_eq!(report.failed, [(folder, error)]);
}
