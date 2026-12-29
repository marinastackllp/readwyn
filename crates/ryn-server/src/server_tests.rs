#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

use super::*;

const USER: &str = "/var/folders/56/abc/T";

#[test]
fn an_answer_that_does_not_serialize_is_an_error_not_a_panic() {
    let value = BTreeMap::from([((1u8, 2u8), 3u8)]);
    let (answer, out) = ok(value);
    let answer = answer.into_reply();
    assert!(matches!(answer, Reply::Err(_)), "{answer:?}");
    assert!(out.is_none());
}

#[test]
fn a_short_app_folder_holds_the_socket() {
    let app = Path::new("/Users/sid/Library/Application Support/readwyn");
    assert_eq!(
        socket_path_in(app, None, Path::new(USER)),
        app.join("server.sock")
    );
}

#[test]
fn a_long_app_folder_puts_the_socket_in_the_folder_of_the_user() {
    let app = Path::new(
        "/Users/a-very-long-user-name/Library/Application Support/readwyn/and/more/folders/under/it",
    );
    let path = socket_path_in(app, None, Path::new(USER));
    assert_eq!(path.parent(), Some(Path::new(USER)));
    let name = path.file_name().unwrap().to_str().unwrap();
    assert!(
        name.starts_with("readwyn-") && name.ends_with(".sock"),
        "{name}"
    );
    assert_eq!(name.len(), "readwyn-".len() + 16 + ".sock".len());
    let other = socket_path_in(&app.join("x"), None, Path::new(USER));
    assert_ne!(path, other);
}

#[cfg(unix)]
#[test]
fn in_the_sandbox_a_long_app_folder_puts_the_socket_in_the_container() {
    // The App Sandbox does not allow `/tmp`.
    let home = Path::new("/Users/admin/Library/Containers/com.readwyn.Readwyn/Data");
    let app = home.join("Library/Application Support/readwyn");
    let path = socket_path_in(&app, Some(home), Path::new(USER));
    assert_eq!(path.parent(), Some(home));
    assert!(path.as_os_str().len() < 100, "{path:?}");
}

#[cfg(unix)]
fn folder_with_mode(mode: u32) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::set_permissions(dir.path(), fs::Permissions::from_mode(mode)).unwrap();
    dir
}

#[cfg(unix)]
#[test]
fn a_private_folder_of_the_user_holds_the_socket() {
    let dir = folder_with_mode(0o700);
    // SAFETY: geteuid has no preconditions.
    let uid = unsafe { libc::geteuid() };
    assert_eq!(choose_user_folder(Some(dir.path()), uid), dir.path());
}

#[cfg(unix)]
#[test]
fn a_folder_that_others_can_open_does_not_hold_the_socket() {
    let dir = folder_with_mode(0o755);
    // SAFETY: geteuid has no preconditions.
    let uid = unsafe { libc::geteuid() };
    assert_eq!(
        choose_user_folder(Some(dir.path()), uid),
        PathBuf::from(format!("/tmp/readwyn-{uid}"))
    );
}

#[cfg(unix)]
#[test]
fn a_missing_or_unknown_folder_gives_the_private_folder_in_tmp() {
    assert_eq!(
        choose_user_folder(Some(Path::new("/no/such/folder")), 501),
        Path::new("/tmp/readwyn-501")
    );
    assert_eq!(choose_user_folder(None, 501), Path::new("/tmp/readwyn-501"));

    let dir = folder_with_mode(0o700);
    let mut relative: PathBuf = std::env::current_dir()
        .unwrap()
        .components()
        .skip(1)
        .map(|_| "..")
        .collect();
    relative.push(dir.path().strip_prefix("/").unwrap());
    assert!(relative.is_dir(), "{relative:?}");
    // SAFETY: geteuid has no preconditions.
    let uid = unsafe { libc::geteuid() };
    assert_eq!(
        choose_user_folder(Some(&relative), uid),
        PathBuf::from(format!("/tmp/readwyn-{uid}"))
    );
}

#[cfg(unix)]
#[test]
fn a_folder_of_the_user_with_a_long_path_gives_the_private_folder_in_tmp() {
    let dir = folder_with_mode(0o700);
    let long = dir.path().join("a".repeat(90));
    fs::create_dir(&long).unwrap();
    fs::set_permissions(&long, fs::Permissions::from_mode(0o700)).unwrap();
    // SAFETY: geteuid has no preconditions.
    let uid = unsafe { libc::geteuid() };
    assert_eq!(
        choose_user_folder(Some(&long), uid),
        PathBuf::from(format!("/tmp/readwyn-{uid}"))
    );
}

#[cfg(unix)]
#[test]
fn a_folder_of_another_user_does_not_hold_the_socket() {
    let dir = folder_with_mode(0o700);
    // SAFETY: geteuid has no preconditions.
    let other = unsafe { libc::geteuid() } + 1;
    assert_eq!(
        choose_user_folder(Some(dir.path()), other),
        PathBuf::from(format!("/tmp/readwyn-{other}"))
    );
}

#[cfg(unix)]
#[test]
fn the_private_folder_is_made_with_the_mode_0700() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("readwyn-501");
    prepare_socket_folder(&folder).unwrap();
    let meta = fs::symlink_metadata(&folder).unwrap();
    assert!(meta.is_dir());
    assert_eq!(meta.permissions().mode() & 0o7777, 0o700);
    prepare_socket_folder(&folder).unwrap();
}

#[cfg(unix)]
#[test]
fn a_private_folder_with_another_mode_stops_the_socket() {
    let dir = folder_with_mode(0o755);
    let error = prepare_socket_folder(dir.path()).unwrap_err();
    assert!(error.contains("mode 755"), "{error}");
    let dir = folder_with_mode(0o1777);
    assert!(prepare_socket_folder(dir.path()).is_err());
}

#[cfg(unix)]
#[test]
fn a_link_in_place_of_the_private_folder_stops_the_socket() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("target");
    fs::create_dir(&target).unwrap();
    fs::set_permissions(&target, fs::Permissions::from_mode(0o700)).unwrap();
    let link = dir.path().join("readwyn-501");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    assert!(prepare_socket_folder(&link).is_err());
}

#[cfg(unix)]
#[test]
fn the_folder_of_the_user_of_this_process_is_private() {
    let folder = user_socket_folder();
    assert!(folder.is_absolute(), "{folder:?}");
    assert!(
        folder
            .join("readwyn-0123456789abcdef.sock")
            .as_os_str()
            .len()
            < 100
    );
    assert_ne!(folder, Path::new("/tmp"));
}
