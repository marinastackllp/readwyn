use super::*;

/// The caller gives the results to the rows by their order.
#[core::prelude::v1::test]
fn a_worker_gives_one_result_for_each_path_also_if_it_fails() {
    let cover = PathBuf::from("/cache/ab/cover.jpg");
    let start = |work: Box<dyn FnOnce() -> Vec<Option<PathBuf>> + Send>| {
        thread::scope(|scope| part_results(2, thread::Builder::new().spawn_scoped(scope, work)))
    };
    let found = vec![Some(cover), None];
    let result = found.clone();
    assert_eq!(start(Box::new(move || result)), found);
    assert_eq!(
        start(Box::new(|| panic!("the worker stops"))),
        [None, None],
        "a worker that panicked"
    );
    let refused = Err(std::io::Error::from(std::io::ErrorKind::WouldBlock));
    assert_eq!(
        part_results(2, refused),
        [None, None],
        "a worker that did not start"
    );
}
