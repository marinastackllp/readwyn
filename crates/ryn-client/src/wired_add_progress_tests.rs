use super::*;
use crate::conn::fake;

fn wired_without_a_server(cache: &Path) -> Wired {
    let (_, address) = fake::listen();
    Wired::remote(fake::pool_to(address), cache.to_owned())
}

fn uploading(done: u32, total: u32) -> Option<AddProgress> {
    Some(AddProgress {
        done,
        total,
        step: AddStep::Uploading,
    })
}

#[test]
fn the_upload_of_a_run_gives_its_progress_without_a_call() {
    let cache = tempfile::tempdir().unwrap();
    let wired = wired_without_a_server(cache.path());
    let library = LibraryId("l".into());
    let mut first = wired.start_upload(&library, 3).unwrap();
    assert_eq!(wired.add_progress(&library).unwrap(), uploading(0, 3));
    first.one_done();
    assert_eq!(wired.add_progress(&library).unwrap(), uploading(1, 3));
    let second = wired.start_upload(&library, 2).unwrap();
    assert_eq!(wired.add_progress(&library).unwrap(), uploading(1, 5));
    assert_eq!(wired.uploads.get(&LibraryId("m".into())), None);
    drop(first);
    assert_eq!(wired.add_progress(&library).unwrap(), uploading(0, 2));
    drop(second);
    assert_eq!(wired.uploads.get(&library), None);
    assert!(wired.add_progress(&library).is_err());
}

#[test]
fn the_upload_of_a_run_that_fails_leaves_no_share() {
    let cache = tempfile::tempdir().unwrap();
    let wired = wired_without_a_server(cache.path());
    let library = LibraryId("l".into());
    let missing = cache.path().join("missing.epub");
    assert!(
        wired
            .add_books(&library, std::slice::from_ref(&missing))
            .is_err()
    );
    assert_eq!(wired.uploads.get(&library), None);
    let choice = ryn_api::health::AddChoice {
        path: missing,
        action: ryn_api::health::AddAction::NewBook,
    };
    assert!(wired.add_reviewed(&library, &[choice]).is_err());
    assert_eq!(wired.uploads.get(&library), None);
}
