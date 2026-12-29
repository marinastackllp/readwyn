use super::server_upload_space_and_cleanup_tests::{call, pair, server};
use super::*;

#[test]
fn sec_a_guest_mac_cannot_tell_which_files_of_the_owner_exist() {
    let dir = tempfile::tempdir().unwrap();
    let server = server(&dir.path().join("home"));
    let guest = pair(&server, Level::Guest);
    let library = server.core.libraries().unwrap().remove(0);
    let private = library.data_folder.join("private");
    fs::create_dir_all(&private).unwrap();
    fs::write(private.join("there"), b"private").unwrap();

    let error_of = |name: &str| {
        let path = Path::new("library")
            .join(&library.id.0)
            .join("private")
            .join(name);
        match call(&server, &guest, Call::GetFile { path }, &[]) {
            Reply::Err(error) => (error.kind, error.message),
            other => panic!("a Guest Mac read a private file: {other:?}"),
        }
    };

    assert_eq!(error_of("there").0, ErrorKind::Forbidden);
    assert_eq!(error_of("there"), error_of("not there"));
}
