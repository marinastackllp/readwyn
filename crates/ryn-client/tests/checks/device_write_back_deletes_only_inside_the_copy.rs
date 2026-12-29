use std::path::PathBuf;

use ryn_api::ApiError;
use ryn_client::Wired;
use ryn_client::device::DeviceCopy;
use ryn_protocol::wire::Call;

use crate::fake::{Answer, Fake};

const HELD: &str = "Books/Held.epub";
const NOT_HELD: &str = "Books/Not Held.epub";
const SENT: &str = "Books/Sent.epub";

#[test]
fn sec_write_back_does_not_delete_a_device_file_outside_the_copy() {
    let dir = tempfile::tempdir().unwrap();
    let mount = dir.path().join("KOBOeReader");
    let write = |path: &str, text: &str| {
        let file = mount.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    };
    write(".kobo/KoboReader.sqlite", "the database");
    write(HELD, "a book that the sync can remove");
    let copy = DeviceCopy::make(
        &mount,
        &dir.path().join("copies"),
        &dir.path().join("backups"),
    );
    let server_path = PathBuf::from("/server/uploads/KOBOeReader");
    let mut copy = copy.unwrap().with_server_path(server_path);
    write(NOT_HELD, "a book of the user");

    let server = Fake::hostile(|call| match call {
        Call::DeviceChanges { .. } => Answer::of(&[HELD, NOT_HELD, SENT]),
        Call::GetFile { path } if path.ends_with(SENT) => Answer::File(b"the sent book"),
        // The write-back takes `NotFound` as a file that the sync deleted.
        Call::GetFile { .. } => Answer::Fault(ApiError::not_found("no such file")),
        _ => Answer::nothing(),
    });
    copy.write_back(&Wired::local(server.pool())).unwrap();

    let is_asked = |call: &Call| matches!(call, Call::GetFile { path } if path.ends_with(NOT_HELD));
    assert_eq!(server.count(is_asked), 1);
    let on_the_kobo = |path: &str| std::fs::read_to_string(mount.join(path)).ok();
    assert_eq!(on_the_kobo(NOT_HELD).as_deref(), Some("a book of the user"));
    assert_eq!(on_the_kobo(HELD), None, "the control");
    assert_eq!(on_the_kobo(SENT).as_deref(), Some("the sent book"));
}
