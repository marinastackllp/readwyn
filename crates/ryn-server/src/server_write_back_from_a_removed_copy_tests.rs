//! The write-back of a paired Mac reads "not found" of `GetFile` as a file that the sync
//! removed from the e-reader. So a file of a device copy that the server itself removed must
//! never be "not found": the write-back would delete the book from the e-reader.

use super::server_upload_space_and_cleanup_tests::{call, on_disk, pair, server, upload_folder};
use super::*;
use ryn_api::SyncDirection;

const BOOK: &str = "Frank Herbert/Dune.kepub.epub";

/// Uploads the Kobo in `volumes` into the upload folder `dir` and previews a sync of it, as
/// a paired Mac does. Gives the wire name of the copy.
fn sync(server: &Arc<Server>, session: &Session, volumes: &Path, dir: &str) -> PathBuf {
    let device = upload_folder(server, session, volumes, dir).join("KOBOeReader");
    let preview = Call::PreviewDeviceSync {
        library: server.core.libraries().unwrap().remove(0).id,
        device: device.clone(),
        direction: SyncDirection::FromDevice,
        options: Default::default(),
    };
    let answer = call(server, session, preview, &[]);
    assert!(matches!(answer, Reply::Ok(_)), "{answer:?}");
    device
}

/// A folder with a Kobo that holds [`BOOK`].
fn volumes(home: &Path) -> PathBuf {
    let volumes = home.join("volumes");
    let mount = volumes.join("KOBOeReader");
    ryn_fixtures::kobo::write_device(&mount, &[]);
    let book = mount.join(BOOK);
    fs::create_dir_all(book.parent().unwrap()).unwrap();
    fs::write(book, b"PK the old file").unwrap();
    volumes
}

fn changes(server: &Arc<Server>, session: &Session, device: &Path) -> Reply {
    let device = device.to_owned();
    call(server, session, Call::DeviceChanges { device }, &[])
}

fn error_of_file(server: &Arc<Server>, session: &Session, path: PathBuf) -> ApiError {
    match call(server, session, Call::GetFile { path }, &[]) {
        Reply::Err(error) => error,
        other => panic!("the server gave a file that is gone: {other:?}"),
    }
}

#[test]
fn a_file_of_a_copy_that_a_later_sync_replaced_is_not_a_removed_file() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Reading);
    let volumes = volumes(dir.path());

    // The write-back of the first sync knows its changes and starts to download them.
    let first = sync(&server, &session, &volumes, "one");
    fs::write(on_disk(&server, &first).join(BOOK), b"PK the new file").unwrap();
    match changes(&server, &session, &first) {
        Reply::Ok(value) => assert_eq!(value, serde_json::json!([BOOK])),
        other => panic!("the server gave no changes: {other:?}"),
    }
    // A second sync of the same Mac replaces the copy before the download of the book.
    sync(&server, &session, &volumes, "two");

    let error = error_of_file(&server, &session, first.join(BOOK));
    assert_ne!(
        error.kind,
        ErrorKind::NotFound,
        "the write-back deletes the changed book from the e-reader"
    );
    assert_eq!(error.message, text!("server-device-copy-unknown"));
    match changes(&server, &session, &first) {
        Reply::Err(again) => assert_eq!((again.kind, again.message), (error.kind, error.message)),
        other => panic!("a copy that is gone gave changes: {other:?}"),
    }
}

#[test]
fn a_file_that_the_sync_removed_from_its_copy_is_not_found() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let session = pair(&server, Level::Reading);
    let device = sync(&server, &session, &volumes(dir.path()), "one");
    fs::remove_dir_all(on_disk(&server, &device).join("Frank Herbert")).unwrap();

    let error = error_of_file(&server, &session, device.join(BOOK));
    assert_eq!(error.kind, ErrorKind::NotFound);
}
