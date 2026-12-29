use std::sync::atomic::{AtomicBool, Ordering};

use ryn_api::calls::*;
use ryn_api::{ApiError, ErrorKind, ImportInto};
use ryn_protocol::wire::Call;
use ryn_server::server::interrupted_upload;

use crate::fake::{Answer, Fake, greeting};

#[test]
fn sec_an_interrupted_upload_fails_the_import_and_starts_no_import() {
    let calibre = tempfile::tempdir().unwrap();
    ryn_fixtures::calibre::write_standard_books(calibre.path(), &[1, 3, 7, 9]);
    let is_first = AtomicBool::new(true);
    let server = Fake::serve(greeting("server", "Mac A"), move |call| match call {
        Call::PutFile { name, dir, .. } => {
            if is_first.swap(false, Ordering::SeqCst) {
                let dir = dir.as_deref().unwrap();
                Answer::of(&format!("/uploads/{dir}/{name}"))
            } else {
                Answer::Fault(ApiError::invalid(interrupted_upload()))
            }
        }
        _ => Answer::nothing(),
    });
    let cache = tempfile::tempdir().unwrap();
    let into = ImportInto::NewLibrary("Imported".into());
    let wired = server.wired(cache.path().into());
    let folder = Some(calibre.path().to_owned());
    let error = wired.start_import(folder, &into, &[]).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Invalid);
    assert_eq!(error.message, interrupted_upload());
    // `PARALLEL` of `crates/ryn-client/src/files.rs` is 8: each connection can send one file before
    // a refusal reaches it, and the connection of the stored file one more.
    let sent = server.count(|call| matches!(call, Call::PutFile { .. }));
    assert!((2..=9).contains(&sent), "{sent} files");
    assert_eq!(server.count(|_| true), sent, "another call");
}
