//! `GetFile` of a paired Mac gives the same answer for a path outside the libraries
//! whether a file is there or not. Else a Guest Mac learns which files and folders of the
//! owner's Mac exist (`docs/engine/server.md`, "Files of another server").

use super::server_upload_space_and_cleanup_tests::{call, pair, server};
use super::*;

fn error_of(server: &Arc<Server>, session: &Session, path: &Path) -> ApiError {
    match call(
        server,
        session,
        Call::GetFile {
            path: path.to_owned(),
        },
        &[],
    ) {
        Reply::Err(error) => error,
        other => panic!("a Guest Mac read a file outside the libraries: {other:?}"),
    }
}

#[test]
fn sec_a_guest_mac_cannot_tell_which_files_of_the_owner_exist() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let guest = pair(&server, Level::Guest);

    // A private file of the owner, outside the libraries, and a name where nothing is.
    let documents = dir.path().join("Documents");
    std::fs::create_dir_all(&documents).unwrap();
    let there = documents.join("Letter to my lawyer.pdf");
    std::fs::write(&there, b"%PDF-1.7 private").unwrap();
    let not_there = documents.join("No such letter.pdf");

    let for_there = error_of(&server, &guest, &there);
    let for_not_there = error_of(&server, &guest, &not_there);

    assert_eq!(
        for_there.kind,
        for_not_there.kind,
        "GetFile tells a Guest Mac that `{}` exists on the owner's Mac ({:?}) and that `{}` \
         does not ({:?})",
        there.display(),
        for_there.kind,
        not_there.display(),
        for_not_there.kind,
    );
    assert_eq!(
        for_there
            .message
            .replace(there.to_string_lossy().as_ref(), "<path>"),
        for_not_there
            .message
            .replace(not_there.to_string_lossy().as_ref(), "<path>"),
        "the message of GetFile tells a Guest Mac which file of the owner's Mac exists"
    );
}
