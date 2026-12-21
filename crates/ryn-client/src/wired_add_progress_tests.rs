//! While `Wired` sends the files of a run of "Add books" to another Mac, it answers the
//! progress of the upload itself (`BookCalls::add_progress`).

use std::net::TcpListener;

use super::*;
use crate::conn::{Endpoint, Identity, fake};

/// A `Wired` of another Mac whose server does not answer: each call fails.
fn wired_without_a_server(cache: &Path) -> Wired {
    let address = {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.local_addr().unwrap().to_string()
    };
    let pool = Pool::new(
        Endpoint::Tcp(address),
        Identity {
            mac_id: "b".into(),
            mac_name: "Mac B".into(),
        },
        Some(fake::paired("a")),
    );
    Wired::remote(pool, cache.to_owned())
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
    // Two runs in one library add up.
    let second = wired.start_upload(&library, 2).unwrap();
    assert_eq!(wired.add_progress(&library).unwrap(), uploading(1, 5));
    // The upload of another library is no progress of this one.
    assert_eq!(wired.uploads.get(&LibraryId("m".into())), None);
    // The end of an upload removes its share only.
    drop(first);
    assert_eq!(wired.add_progress(&library).unwrap(), uploading(0, 2));
    drop(second);
    assert_eq!(wired.uploads.get(&library), None);
    // Without an upload, the server answers: this one does not.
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
