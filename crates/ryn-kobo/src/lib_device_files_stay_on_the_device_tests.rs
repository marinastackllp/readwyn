use super::*;
#[cfg(unix)]
use ryn_device::files::find_file;
use ryn_fixtures::kobo::{KoboBook, write_device};
#[cfg(unix)]
use std::os::unix::fs::symlink;
use std::sync::mpsc;
use std::time::Duration;

fn fix_device(root: &Path) -> KoboDevice {
    write_device(
        &root.join("KOBOeReader"),
        &[KoboBook::new("Books/A - B.kepub.epub", "B", "A")],
    );
    detect(root).remove(0)
}

fn fix_names(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(folder)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn fix_a_device_path_stays_inside_the_device() {
    assert!(ryn_device::files::is_device_path("Books/A - B.epub"));
    for bad in [
        "",
        "/Users/x/a.epub",
        "../a.epub",
        "Books/../a.epub",
        "Books/./a.epub",
        "Books//a.epub",
        "Books/",
        ".kobo/KoboReader.sqlite",
    ] {
        assert!(!ryn_device::files::is_device_path(bad), "{bad:?}");
    }
    assert!(stays_inside(".kobo/version"));
    assert!(!stays_inside("/x.epub"));
    assert!(!stays_inside("Books/../../x.epub"));
}

#[cfg(unix)]
#[test]
fn fix_write_book_never_writes_through_a_link_at_its_temporary_name() {
    let root = tempfile::tempdir().unwrap();
    let device = fix_device(root.path());
    let host = root.path().join("host-file");
    fs::write(&host, b"the user's file").unwrap();
    // A link with the name of a temporary file of a stopped write: no file of Readwyn, so
    // it stays, and the write never follows it.
    let link = ".C - D.kepub.epub.99999999-1a.tmp";
    symlink(&host, device.mount.join("Books").join(link)).unwrap();
    assert!(
        device
            .write_book(b"book", "Books/C - D.kepub.epub")
            .unwrap()
    );
    assert_eq!(fs::read(&host).unwrap(), b"the user's file");
    assert_eq!(
        fs::read(device.mount.join("Books/C - D.kepub.epub")).unwrap(),
        b"book"
    );
    assert_eq!(
        fix_names(&device.mount.join("Books")),
        [link, "A - B.kepub.epub", "C - D.kepub.epub"]
    );
}

#[cfg(unix)]
#[test]
fn fix_copy_book_never_writes_through_a_link_at_its_temporary_name() {
    let root = tempfile::tempdir().unwrap();
    let device = fix_device(root.path());
    let host = root.path().join("host-file");
    fs::write(&host, b"the user's file").unwrap();
    let source = root.path().join("source.epub");
    fs::write(&source, b"epub bytes").unwrap();
    let link = ".C - D.epub.99999999-1a.tmp";
    symlink(&host, device.mount.join("Books").join(link)).unwrap();
    assert!(device.copy_book(&source, "Books/C - D.epub").unwrap());
    assert_eq!(fs::read(&host).unwrap(), b"the user's file");
    assert_eq!(
        fs::read(device.mount.join("Books/C - D.epub")).unwrap(),
        b"epub bytes"
    );
    assert_eq!(
        fix_names(&device.mount.join("Books")),
        [link, "A - B.kepub.epub", "C - D.epub"]
    );
}

#[cfg(unix)]
#[test]
fn fix_a_book_file_that_is_a_link_is_neither_written_nor_removed() {
    let root = tempfile::tempdir().unwrap();
    let device = fix_device(root.path());
    let host = root.path().join("host.kepub.epub");
    fs::write(&host, b"the user's file").unwrap();
    symlink(&host, device.mount.join("Books/E.kepub.epub")).unwrap();
    assert!(device.write_book(b"book", "Books/E.kepub.epub").is_err());
    assert!(device.remove_book("Books/E.kepub.epub").is_err());
    assert_eq!(device.file_of("Books/E.kepub.epub"), None);
    assert!(!device.contains("Books/E.kepub.epub"));
    assert_eq!(fs::read(&host).unwrap(), b"the user's file");
}

#[cfg(unix)]
#[test]
fn fix_find_file_and_the_book_walk_never_leave_the_device() {
    let root = tempfile::tempdir().unwrap();
    let device = fix_device(root.path());
    let outside = root.path().join("outside");
    fs::create_dir_all(&outside).unwrap();
    fs::write(outside.join("x.epub"), b"a book of the Mac").unwrap();
    symlink(&outside, device.mount.join("Books/link")).unwrap();
    symlink(outside.join("x.epub"), device.mount.join("Books/y.epub")).unwrap();

    assert_eq!(find_file(&device.mount, "Books/link/x.epub"), None);
    assert_eq!(find_file(&device.mount, "Books/y.epub"), None);
    assert_eq!(find_file(&device.mount, "../outside/x.epub"), None);
    let absolute = outside.join("x.epub").to_string_lossy().into_owned();
    assert_eq!(find_file(&device.mount, &absolute), None);
    assert_eq!(
        find_file(&device.mount, "Books/A - B.kepub.epub"),
        Some(device.mount.join("Books/A - B.kepub.epub"))
    );
    assert_eq!(book_files(&device.mount), ["Books/A - B.kepub.epub"]);
}

#[test]
fn fix_rows_that_name_no_place_on_the_device_are_skipped() {
    let root = tempfile::tempdir().unwrap();
    let device = fix_device(root.path());
    {
        let conn = Connection::open(device.mount.join(".kobo/KoboReader.sqlite")).unwrap();
        for content_id in [
            "file:///mnt/onboard/../../Users/x/Dune.kepub.epub",
            "file:///mnt/onboard//Users/x/Dune.kepub.epub",
            "file:///mnt/sd/Books/../../x.epub",
            "FILE:///MNT/ONBOARD/Books/Upper.epub",
        ] {
            conn.execute(
                "INSERT INTO content (ContentID, ContentType, MimeType, BookID, Title, ___UserID)
                 VALUES (?1, '6', 'application/epub+zip', NULL, 'Dune', '')",
                [content_id],
            )
            .unwrap();
        }
    }
    let paths: Vec<String> = device
        .read_books()
        .unwrap()
        .into_iter()
        .map(|b| b.key())
        .collect();
    assert_eq!(paths, ["Books/A - B.kepub.epub"]);
}

#[cfg(unix)]
#[test]
fn fix_calibres_files_are_read_only_as_small_regular_files() {
    let root = tempfile::tempdir().unwrap();
    let card = root.path().join("CARD");
    fs::create_dir_all(&card).unwrap();

    symlink("/dev/zero", card.join("metadata.calibre")).unwrap();
    symlink("/dev/zero", card.join("driveinfo.calibre")).unwrap();
    assert!(read_calibre_list(&card, true).is_empty());
    assert_eq!(location_code(&card), None);

    // A file larger than the limit, sparse so that the test writes nothing.
    let large = root.path().join("LARGE");
    fs::create_dir_all(&large).unwrap();
    fs::File::create(large.join("metadata.calibre"))
        .unwrap()
        .set_len(ryn_device::calibre::MAX_CALIBRE_LIST + 1)
        .unwrap();
    assert!(read_calibre_list(&large, false).is_empty());

    // A pipe: the open must not wait for a writer.
    let pipe = root.path().join("PIPE");
    fs::create_dir_all(&pipe).unwrap();
    let status = std::process::Command::new("mkfifo")
        .arg(pipe.join("metadata.calibre"))
        .status()
        .expect("run mkfifo");
    assert!(status.success());
    let (tx, rx) = mpsc::channel();
    let folder = pipe.clone();
    std::thread::spawn(move || {
        let _ = tx.send(read_calibre_list(&folder, false).len());
    });
    let read = rx.recv_timeout(Duration::from_secs(10));
    if read.is_err() {
        // Free the blocked reader, so that the test binary can end.
        let _ = fs::OpenOptions::new()
            .write(true)
            .open(pipe.join("metadata.calibre"));
    }
    assert_eq!(read, Ok(0), "the read of a pipe did not return at once");

    fs::write(card.join("version-like"), b"1,2,3").unwrap();
    assert_eq!(
        read_device_file(&card.join("version-like"), MAX_SMALL_DEVICE_FILE),
        Some(b"1,2,3".to_vec())
    );
    assert_eq!(read_device_file(&card.join("version-like"), 2), None);
}

#[test]
fn fix_a_backup_refuses_a_file_that_is_not_a_small_regular_file() {
    let root = tempfile::tempdir().unwrap();
    assert!(write::check_backup_file(Path::new("/dev/zero")).is_err());
    let large = root.path().join("large.sqlite");
    fs::File::create(&large)
        .unwrap()
        .set_len(write::MAX_BACKUP_FILE + 1)
        .unwrap();
    assert!(write::check_backup_file(&large).is_err());
    let small = root.path().join("small.sqlite");
    fs::write(&small, b"SQLite format 3\0").unwrap();
    assert!(write::check_backup_file(&small).is_ok());
}

#[test]
fn fix_pruning_keeps_the_newest_backups_of_one_kind_only() {
    let root = tempfile::tempdir().unwrap();
    let backups = root.path().join("backups");
    // Each backup holds a file: a folder without a file is no backup.
    for day in 1..=25 {
        let folder = backups.join(format!("2026-10-{day:02}T00-00-00Z"));
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("KoboReader.sqlite"), b"db").unwrap();
    }
    fs::create_dir_all(backups.join("2026-09-01T00-00-00Z-kindle")).unwrap();
    fs::create_dir_all(backups.join("notes")).unwrap();
    // The folder of the write that runs is the oldest, as after a change of the clock.
    let keep = backups.join("2026-10-01T00-00-00Z");
    ryn_device::backups::prune_backups(&backups, "", &keep).unwrap();
    let names = fix_names(&backups);
    assert_eq!(
        names.len(),
        ryn_device::backups::KEEP_BACKUPS + 3,
        "{names:?}"
    );
    assert!(names.contains(&"2026-10-01T00-00-00Z".to_owned()));
    for day in 2..=5 {
        assert!(!names.contains(&format!("2026-10-{day:02}T00-00-00Z")));
    }
    for day in 6..=25 {
        assert!(names.contains(&format!("2026-10-{day:02}T00-00-00Z")));
    }
    assert!(names.contains(&"2026-09-01T00-00-00Z-kindle".to_owned()));
    assert!(names.contains(&"notes".to_owned()));
}

/// The device database of `device` is not read and not written, and nothing of the Mac
/// changes: neither `host` nor the backup folder.
#[cfg(unix)]
fn fix_assert_database_untouched(device: &KoboDevice, root: &Path, host: &Path) {
    let before = fs::read(host).unwrap();
    assert!(device.checked_database().is_err());
    assert!(device.open_for_reading().is_err());
    assert!(device.read_books().is_err());
    let backups = root.join("backups");
    assert!(
        device
            .write_annotations(
                &write::DeviceWrite::default(),
                &backups,
                Timestamp(1_790_000_000_000),
            )
            .is_err()
    );
    assert_eq!(fs::read(host).unwrap(), before);
    assert!(!backups.exists());
}

#[cfg(unix)]
#[test]
fn fix_a_device_database_that_is_a_link_is_never_opened() {
    let root = tempfile::tempdir().unwrap();
    let device = fix_device(root.path());
    let database = device.mount.join(".kobo/KoboReader.sqlite");
    let host = root.path().join("host.sqlite");
    fs::rename(&database, &host).unwrap();
    symlink(&host, &database).unwrap();
    fix_assert_database_untouched(&device, root.path(), &host);
    assert!(write::check_backup_file(&database).is_err());
}

#[cfg(unix)]
#[test]
fn fix_a_kobo_folder_that_is_a_link_is_never_opened() {
    let root = tempfile::tempdir().unwrap();
    let device = fix_device(root.path());
    let folder = device.mount.join(".kobo");
    let host_folder = root.path().join("host-folder");
    fs::rename(&folder, &host_folder).unwrap();
    symlink(&host_folder, &folder).unwrap();
    fix_assert_database_untouched(&device, root.path(), &host_folder.join("KoboReader.sqlite"));
}

#[cfg(unix)]
#[test]
fn fix_a_wal_or_shm_file_that_is_a_link_is_never_opened() {
    for suffix in ["-wal", "-shm", "-journal"] {
        let root = tempfile::tempdir().unwrap();
        let device = fix_device(root.path());
        let host = root.path().join("host-file");
        fs::write(&host, b"the user's file").unwrap();
        symlink(
            &host,
            device
                .mount
                .join(format!(".kobo/KoboReader.sqlite{suffix}")),
        )
        .unwrap();
        fix_assert_database_untouched(&device, root.path(), &host);
        assert_eq!(fs::read(&host).unwrap(), b"the user's file", "{suffix}");
    }
}

#[test]
fn fix_a_regular_database_with_its_wal_still_opens() {
    let root = tempfile::tempdir().unwrap();
    let device = fix_device(root.path());
    let database = device.mount.join(".kobo/KoboReader.sqlite");
    assert_eq!(device.checked_database().unwrap(), database);
    assert_eq!(device.read_books().unwrap().len(), 1);
}

#[test]
fn fix_a_read_of_an_endless_view_ends_in_bounded_time() {
    let root = tempfile::tempdir().unwrap();
    let device = fix_device(root.path());
    {
        // The `content` table becomes a view whose rows never end and never match.
        let conn = Connection::open(device.mount.join(".kobo/KoboReader.sqlite")).unwrap();
        conn.execute_batch(
            "DROP TABLE content;
             CREATE VIEW content AS
                 WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n)
                 SELECT 'file:///mnt/onboard/x.epub' AS ContentID, NULL AS Title,
                        NULL AS Attribution, 0 AS ReadStatus, 0 AS ___PercentRead,
                        NULL AS DateLastRead, 0 AS TimeSpentReading,
                        0 AS RestOfBookEstimate, 6 AS ContentType, NULL AS BookID
                 FROM n WHERE i < 0;",
        )
        .unwrap();
    }
    let (tx, rx) = mpsc::channel();
    let worker = device.clone();
    std::thread::spawn(move || {
        let _ = tx.send(worker.read_books().is_err());
    });
    let failed = rx
        .recv_timeout(READ_TIME_LIMIT + Duration::from_secs(30))
        .expect("a read of the device database ends after its time limit");
    assert!(failed, "an interrupted read is an error");
}

/// The variable that makes [`fix_stopped_write_child`] write: the folder of its device.
#[cfg(unix)]
const STOPPED_WRITE: &str = "RYN_KOBO_STOPPED_WRITE";

/// A write that stops in the middle (a pulled cable, a kill, a power loss) runs no code of
/// the app after it: the bytes that arrived stay where the write put them. The child process
/// writes a book of 1 MiB under a file size limit of 4 KiB, so the system ends it
/// (`SIGXFSZ`) in the middle of the write. No file is at the real name then: a removed
/// e-reader never holds a partial book that it shows as a book.
#[cfg(unix)]
#[test]
fn fix_a_write_that_stops_in_the_middle_leaves_no_file_at_the_real_name() {
    use std::os::unix::process::ExitStatusExt;
    let root = tempfile::tempdir().unwrap();
    let device = fix_device(root.path());
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "device_files_stay_on_the_device_tests::fix_stopped_write_child",
            "--nocapture",
        ])
        .env(STOPPED_WRITE, root.path())
        .status()
        .unwrap();
    assert_eq!(
        status.signal(),
        Some(libc::SIGXFSZ),
        "the write did not stop in the middle: {status}"
    );
    let books = device.mount.join("Books");
    assert!(
        !books.join("C - D.kepub.epub").exists(),
        "a stopped write left a partial book at the real name"
    );
    let names = fix_names(&books);
    let partial: Vec<&String> = names
        .iter()
        .filter(|n| n.starts_with(".C - D.kepub.epub.") && n.ends_with(".tmp"))
        .collect();
    assert_eq!(partial.len(), 1, "{names:?}");
    assert_eq!(fs::metadata(books.join(partial[0])).unwrap().len(), 4096);
}

/// The body of the child process of
/// [`fix_a_write_that_stops_in_the_middle_leaves_no_file_at_the_real_name`]. Without its
/// variable it does nothing.
#[cfg(unix)]
#[test]
fn fix_stopped_write_child() {
    let Some(root) = std::env::var_os(STOPPED_WRITE) else {
        return;
    };
    let device = detect(Path::new(&root)).remove(0);
    let no_core = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    let limit = libc::rlimit {
        rlim_cur: 4096,
        rlim_max: 4096,
    };
    // SAFETY: `setrlimit` reads the limit and changes only the limits of this process.
    unsafe {
        assert_eq!(libc::setrlimit(libc::RLIMIT_CORE, &no_core), 0);
        assert_eq!(libc::setrlimit(libc::RLIMIT_FSIZE, &limit), 0);
    }
    let _ = device.write_book(&vec![7; 1 << 20], "Books/C - D.kepub.epub");
    panic!("the write of 1 MiB ended under a limit of 4 KiB");
}
