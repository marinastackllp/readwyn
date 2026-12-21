//! The copy of an e-reader in the cache under a fault of the computer: it never makes its
//! root or a folder above the cache root again, an error of a path of this Mac gives the
//! fault of the Mac and never a fault of the e-reader, a copy that is not whole goes to no
//! server, and a copy of a second copy of the app that runs stays (`docs/storage.md`, "The
//! client and the server").

use super::device_write_back_bounds_its_downloads_tests::kobo_copy;
use super::*;

/// A Kobo at `base/media/KOBOeReader` with its version file.
fn kobo_mount(base: &Path) -> PathBuf {
    let mount = base.join("media/KOBOeReader");
    fs::create_dir_all(mount.join(".kobo")).unwrap();
    fs::write(mount.join(".kobo/version"), b"N000,4.38").unwrap();
    mount
}

#[test]
fn a_folder_of_a_copy_whose_root_is_gone_is_not_made_again() {
    let base = tempfile::tempdir().unwrap();
    let copy = kobo_copy(base.path());
    // The cache folder went away while this Mac copied the e-reader.
    fs::rename(base.path().join("copies"), base.path().join("away")).unwrap();

    let error = copy.make_copy_folder(&copy.root.join("Books")).unwrap_err();

    assert_eq!(error.message, Fault::FolderGone.message());
    assert!(!copy.root.exists(), "the root of the copy was made again");
    assert!(!base.path().join("copies").exists());
}

#[test]
fn a_folder_of_a_copy_is_made_under_its_root() {
    let base = tempfile::tempdir().unwrap();
    let copy = kobo_copy(base.path());

    copy.make_copy_folder(&copy.root.join("Books/Author"))
        .unwrap();

    assert!(copy.root.join("Books/Author").is_dir());
}

#[test]
fn a_copy_that_is_not_whole_goes_to_no_server() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kobo_copy(base.path());
    copy.hashes
        .insert(DATABASE.to_owned(), sha256_hex(b"the database"));

    let missing = copy.check_whole().unwrap_err();
    fs::create_dir_all(copy.root.join(".kobo")).unwrap();
    fs::write(copy.root.join(DATABASE), b"the database").unwrap();
    let whole = copy.check_whole();
    fs::rename(base.path().join("copies"), base.path().join("away")).unwrap();
    let gone = copy.check_whole().unwrap_err();

    assert_eq!(missing.message, Fault::FileGone.message());
    assert!(whole.is_ok());
    assert_eq!(gone.message, Fault::FolderGone.message());
}

#[cfg(unix)]
#[test]
fn an_error_of_a_path_of_this_mac_is_a_fault_of_the_mac() {
    let base = tempfile::tempdir().unwrap();
    let eio = || std::io::Error::from_raw_os_error(libc::EIO);
    let gone = base
        .path()
        .join("cache/Device copies/1-a/KOBOeReader/Books");
    let there = base.path().join("KoboReader.sqlite");

    let in_gone = io(&gone, eio());
    let missing = io(&gone, std::io::Error::from(std::io::ErrorKind::NotFound));
    let in_there = io(&there, eio());

    // A disk error that the system names stays a disk error, also in a folder that is gone;
    // a missing file in a folder that is gone is the folder that is gone.
    assert_eq!(in_gone.message, Fault::DiskError.message());
    assert_eq!(missing.message, Fault::FolderGone.message());
    assert_eq!(in_there.message, Fault::DiskError.message());
    assert_ne!(in_there.message, Fault::DeviceGone.message());
}

#[test]
fn a_copy_never_makes_a_folder_above_the_cache_root() {
    let base = tempfile::tempdir().unwrap();
    let mount = kobo_mount(base.path());
    // The home of the user is gone: the folder above the cache root.
    let home = base.path().join("home");
    let copies = home.join(".cache/readwyn/Device copies");

    let error = match DeviceCopy::make(&mount, &copies, &base.path().join("kobo-backups")) {
        Ok(_) => panic!("a copy without the folder above the cache root"),
        Err(error) => error,
    };

    assert_eq!(error.message, Fault::FolderGone.message());
    assert!(!home.exists(), "a folder above the cache root was made");
}

#[test]
fn a_copy_keeps_the_copy_of_a_process_that_runs_and_removes_the_others() {
    let base = tempfile::tempdir().unwrap();
    let mount = kobo_mount(base.path());
    let copies = base.path().join("cache/Device copies");
    // The copy of a process that runs: this process stands for a second copy of the app.
    let running = copies.join(format!("{}-other", std::process::id()));
    // A process ID above the limit of Linux and macOS: the process no longer runs.
    let stopped = copies.join("99999999-left");
    // A folder without a process in its name.
    let older = copies.join("0123456789abcdef");
    for folder in [&running, &stopped, &older] {
        fs::create_dir_all(folder.join("KOBOeReader/.kobo")).unwrap();
        fs::write(folder.join("KOBOeReader/.kobo/version"), b"N000").unwrap();
    }

    let copy = DeviceCopy::make(&mount, &copies, &base.path().join("kobo-backups")).unwrap();

    assert!(running.join("KOBOeReader/.kobo/version").is_file());
    assert!(!stopped.exists(), "the copy of a stopped process stayed");
    assert!(!older.exists(), "the folder without a process stayed");
    assert_eq!(
        fs::read(copy.root().join(".kobo/version")).unwrap(),
        b"N000,4.38"
    );
    assert!(copy.check_whole().is_ok());
}

#[cfg(unix)]
#[test]
fn a_read_error_of_a_staged_file_is_a_fault_of_the_mac() {
    let base = tempfile::tempdir().unwrap();
    let staged = base.path().join("staged");
    fs::write(&staged, b"a book").unwrap();
    // A handle that cannot read: each read fails.
    let mut source = fs::OpenOptions::new().write(true).open(&staged).unwrap();
    let mut file = fs::File::create(base.path().join("on the e-reader")).unwrap();
    let mut read_error = None;

    let copied = copy_staged(&mut source, &mut file, &mut read_error);

    assert!(copied.is_err());
    assert!(
        read_error.is_some(),
        "the read error of the Mac was not kept"
    );
    assert_eq!(
        fs::read(base.path().join("on the e-reader")).unwrap(),
        b"",
        "nothing went to the e-reader"
    );
}
