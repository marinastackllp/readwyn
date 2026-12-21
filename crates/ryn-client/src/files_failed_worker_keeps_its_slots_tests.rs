use super::*;

#[core::prelude::v1::test]
fn a_worker_that_did_not_start_gives_nothing_for_each_path() {
    let refused: std::io::Result<thread::ScopedJoinHandle<'_, Vec<Option<PathBuf>>>> =
        Err(std::io::Error::from(std::io::ErrorKind::WouldBlock));
    assert_eq!(part_results(3, refused), vec![None, None, None]);
}

#[core::prelude::v1::test]
fn a_worker_that_panicked_gives_nothing_for_each_path() {
    thread::scope(|scope| {
        let worker = thread::Builder::new().spawn_scoped(scope, || -> Vec<Option<PathBuf>> {
            panic!("the worker stops")
        });
        assert_eq!(part_results(2, worker), vec![None, None]);
    });
}

#[core::prelude::v1::test]
fn a_worker_that_finished_gives_its_results() {
    let local = PathBuf::from("/cache/ab/cover.jpg");
    let expected = vec![Some(local.clone()), None];
    thread::scope(|scope| {
        let worker = thread::Builder::new().spawn_scoped(scope, move || vec![Some(local), None]);
        assert_eq!(part_results(2, worker), expected);
    });
}
