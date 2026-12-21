//! The files of the recorded device paths of many books (`Core::device_files_of`, which a
//! send through another Mac calls for all the books of the send) are found through one
//! read of each folder (`ryn_device::files::FileFinder`): a large Kobo whose file names
//! macOS wrote in NFD, on a file system that compares names byte for byte (a client on
//! Linux or on Windows), does not make the lookup quadratic in the number of books
//! (`docs/security.md`, "A lookup in a list of the data uses a map or an index").

#[path = "../support/mod.rs"]
mod support;

use std::fs;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use support::Env;

/// The book files of the device, all in one folder.
const ON_DEVICE: usize = 20_000;

/// The recorded paths that the lookup finds.
const LOOKED_UP: usize = 2_000;

/// The time limit of the lookup in a debug build on the shared build server. A read of the
/// folder of 20,000 names for each path took far longer there.
const LIMIT: Duration = Duration::from_secs(60);

#[test]
fn the_files_of_many_books_named_in_nfd_are_found_in_time() {
    let (ready_tx, ready_rx) = mpsc::channel();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let env = Env::new();
        ryn_fixtures::kobo::write_device(&env.kobo(), &[]);
        let books = env.kobo().join("Books");
        fs::create_dir_all(&books).unwrap();
        for i in 0..ON_DEVICE {
            fs::write(books.join(format!("Cafe\u{301} {i:05}.epub")), b"x").unwrap();
        }
        let id = "00000000-0000-4000-8000-000000000001";
        let kobo = ryn_kobo::detect(&env.paths.mount_roots[0]).remove(0);
        kobo.write_device_id(id).unwrap();
        let key = ryn_kobo::identity::device_key(id);
        let paths: Vec<(String, String, String)> = (0..LOOKED_UP)
            .map(|i| {
                (
                    key.clone(),
                    format!("Books/Caf\u{e9} {i:05}.epub"),
                    "Kobo".to_owned(),
                )
            })
            .collect();
        let _ = ready_tx.send(());
        let found = env.core.device_files_of(&paths);
        let _ = tx.send(found.into_iter().map(|f| f.path).collect::<Vec<_>>());
    });
    ready_rx
        .recv_timeout(Duration::from_secs(600))
        .expect("the device of the test is ready");
    match rx.recv_timeout(LIMIT) {
        Ok(found) => {
            assert_eq!(found.len(), LOOKED_UP, "the file of each path is found");
            for (i, path) in found.iter().enumerate() {
                assert_eq!(*path, format!("Books/Caf\u{e9} {i:05}.epub"));
            }
        }
        Err(RecvTimeoutError::Timeout) => panic!(
            "the files of {LOOKED_UP} paths of a Kobo of {ON_DEVICE} books named in NFD were \
             not found in {LIMIT:?}"
        ),
        Err(RecvTimeoutError::Disconnected) => panic!("the lookup thread panicked"),
    }
}
