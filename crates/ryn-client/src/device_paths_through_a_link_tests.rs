#[cfg(unix)]
use super::fake::{SIDECAR, kindle_copy, kobo_copy, wired_naming};
use super::*;

#[cfg(unix)]
fn outside_with(base: &Path, name: &str) -> PathBuf {
    let outside = base.join("outside");
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join(name), b"a file of this Mac").unwrap();
    outside
}

#[cfg(unix)]
#[test]
fn sec_a_write_back_never_writes_through_a_link_on_the_device() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kobo_copy(base.path());
    let outside = outside_with(base.path(), "Thesis.pdf");
    std::os::unix::fs::symlink(&outside, copy.mount.join("Books")).unwrap();
    for name in ["New.epub", "Thesis.pdf"] {
        let (wired, _asked) = wired_naming(vec![format!("Books/{name}")]);
        assert_eq!(
            copy.write_back(&wired),
            Err(ApiError::invalid(text!("client-device-link"))),
            "{name}"
        );
    }
    let names = fs::read_dir(&outside).unwrap().count();
    assert_eq!(names, 1, "the write-back made a file behind the link");
    assert_eq!(
        fs::read(outside.join("Thesis.pdf")).unwrap(),
        b"a file of this Mac"
    );
}

#[cfg(unix)]
#[test]
fn sec_the_kindle_check_names_a_link_and_backs_up_nothing_behind_it() {
    let copied: &[(&str, &[u8])] = &[(SIDECAR, b"a file of this Mac")];
    let new = Some(b"new positions".to_vec());
    for (case, link, recorded, change) in [
        ("a new file", "documents/Book.sdr", &[][..], new.clone()),
        ("a copied file", "documents/Book.sdr", copied, new.clone()),
        ("a linked file", SIDECAR, copied, new),
        ("a removal", SIDECAR, copied, None),
    ] {
        let base = tempfile::tempdir().unwrap();
        let mut copy = kindle_copy(base.path(), recorded);
        let outside = outside_with(base.path(), "Book.mbp");
        let place = copy.mount.join(link);
        fs::create_dir_all(place.parent().unwrap()).unwrap();
        let target = if link == SIDECAR {
            outside.join("Book.mbp")
        } else {
            outside
        };
        std::os::unix::fs::symlink(target, place).unwrap();
        assert_eq!(
            copy.check_and_back_up_kindle(&[(SIDECAR.to_owned(), change)]),
            Err(ApiError::invalid(text!("client-device-link"))),
            "{case}"
        );
        assert!(copy.backup().is_none(), "{case}: a file of this Mac");
    }
}

#[cfg(unix)]
#[test]
fn sec_a_kobo_database_behind_a_link_is_never_written() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kobo_copy(base.path());
    let outside = outside_with(base.path(), "KoboReader.sqlite");
    std::os::unix::fs::symlink(&outside, copy.mount.join(".kobo")).unwrap();
    let (wired, _asked) = wired_naming(vec![DATABASE.to_owned()]);
    assert_eq!(
        copy.write_back(&wired),
        Err(ApiError::invalid(text!("client-device-link")))
    );
    assert_eq!(
        fs::read(outside.join("KoboReader.sqlite")).unwrap(),
        b"a file of this Mac"
    );
    assert!(copy.backup().is_none());
}

#[cfg(unix)]
fn kobo_mount(base: &Path) -> PathBuf {
    let mount = base.join("media/KOBOeReader");
    fs::create_dir_all(mount.join(".kobo")).unwrap();
    fs::write(mount.join(".kobo/version"), b"N000,4.38").unwrap();
    mount
}

#[cfg(unix)]
#[test]
fn sec_a_named_pipe_as_a_book_does_not_stop_the_copy() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kindle_copy(base.path(), &[]);
    let pipe = copy.mount.join("documents/Book.mobi");
    let name = std::ffi::CString::new(pipe.as_os_str().as_encoded_bytes()).unwrap();
    // SAFETY: `name` is a path that ends with a zero byte.
    assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
    let (done, wait) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let result = copy.copy_head("documents/Book.mobi");
        let _ = done.send((result, copy.hashes.is_empty()));
    });
    let (result, no_hash) = wait
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("the copy waited for a writer of a named pipe");
    assert_eq!(result, Ok(()));
    assert!(no_hash, "a named pipe got the hash of a book");
}

#[cfg(unix)]
#[test]
fn sec_a_link_of_the_copy_time_names_the_link_at_each_write_back() {
    let base = tempfile::tempdir().unwrap();
    let mount = kobo_mount(base.path());
    let outside = base.path().join("outside");
    fs::create_dir_all(&outside).unwrap();
    std::os::unix::fs::symlink(&outside, mount.join("Books")).unwrap();
    let copies = base.path().join("cache/Device copies");
    let mut copy = DeviceCopy::make(&mount, &copies, &base.path().join("kobo-backups")).unwrap();
    copy.server = Some(PathBuf::from("/server/uploads/KOBOeReader"));
    for _ in 0..2 {
        let (wired, _asked) = wired_naming(vec!["Books/New.epub".to_owned()]);
        assert_eq!(
            copy.write_back(&wired),
            Err(ApiError::invalid(text!("client-device-link")))
        );
    }
    assert!(!outside.join("New.epub").exists());
}

#[cfg(unix)]
#[test]
fn sec_a_kobo_database_that_is_a_link_names_the_link() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kobo_copy(base.path());
    let outside = outside_with(base.path(), "KoboReader.sqlite");
    fs::create_dir_all(copy.mount.join(".kobo")).unwrap();
    std::os::unix::fs::symlink(outside.join("KoboReader.sqlite"), copy.mount.join(DATABASE))
        .unwrap();
    let (wired, _asked) = wired_naming(vec![format!("{DATABASE}-wal")]);
    assert_eq!(
        copy.write_back(&wired),
        Err(ApiError::invalid(text!("client-device-link")))
    );
    assert_eq!(
        fs::read(outside.join("KoboReader.sqlite")).unwrap(),
        b"a file of this Mac"
    );
}

#[cfg(unix)]
#[test]
fn sec_a_read_error_of_a_link_that_came_after_the_check_names_the_link() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("mount");
    fs::create_dir_all(&mount).unwrap();
    let outside = outside_with(base.path(), "Book.mbp");
    let link = mount.join("Book.mbp");
    std::os::unix::fs::symlink(outside.join("Book.mbp"), &link).unwrap();
    let loop_error = || std::io::Error::from_raw_os_error(libc::ELOOP);
    assert_eq!(
        device_read_error(&mount, &link, loop_error()),
        ApiError::invalid(text!("client-device-link"))
    );
    let file = mount.join("Other.mbp");
    fs::write(&file, b"a").unwrap();
    assert_ne!(
        device_read_error(&mount, &file, loop_error()),
        ApiError::invalid(text!("client-device-link"))
    );
}

#[test]
fn a_read_error_of_a_folder_that_came_after_the_check_is_a_change() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("mount");
    let folder = mount.join("Book.mbp");
    fs::create_dir_all(&folder).unwrap();
    let error = std::io::Error::new(std::io::ErrorKind::InvalidInput, "not a regular file");
    assert_eq!(
        device_read_error(&mount, &folder, error),
        ApiError::invalid(text!("client-device-changed"))
    );
}
