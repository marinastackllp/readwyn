use super::fake::{copy_in, kobo_copy, wired_naming};
use super::*;

fn copy_with(base: &Path, kindle: bool, held: &[&str], hashed: &[&str]) -> DeviceCopy {
    let mut copy = copy_in(base, kindle);
    for relative in held {
        let file = copy.root.join(relative);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, b"").unwrap();
    }
    copy.hashes = hashed
        .iter()
        .map(|relative| ((*relative).to_owned(), sha256_hex(b"")))
        .collect();
    copy
}

#[test]
fn a_kobo_write_back_takes_only_the_files_of_the_sync() {
    let base = tempfile::tempdir().unwrap();
    let copy = copy_with(
        base.path(),
        false,
        &[
            DATABASE,
            ".kobo/KoboReader.sqlite-wal",
            ".kobo/KoboReader.sqlite-journal",
            ".kobo/version",
            ".kobo/dict/dicthtml-fr.zip",
            ".readwyn/device-id",
            "Books/Held - Book.epub",
        ],
        &[
            DATABASE,
            ".kobo/KoboReader.sqlite-wal",
            ".kobo/KoboReader.sqlite-journal",
            ".kobo/version",
            ".readwyn/device-id",
        ],
    );
    for (relative, write) in [
        (DATABASE, true),
        (".kobo/KoboReader.sqlite-wal", true),
        (".kobo/KoboReader.sqlite-shm", true),
        (".kobo/KoboReader.sqlite-wal", false),
        (".kobo/KoboReader.sqlite-journal", false),
        (".readwyn/device-id", true),
        ("Books/Herbert - Dune.kepub.epub", true),
        ("Books/Herbert - Dune.cbz", true),
        ("Books/Held - Book.epub", true),
        ("Books/Held - Book.epub", false),
    ] {
        assert!(
            copy.accepts(relative, write),
            "a change of {relative} (write {write}) of a sync was refused"
        );
    }
    for (relative, write) in [
        (".kobo/KoboRoot.tgz", true),
        (".kobo/Kobo/Kobo eReader.conf", true),
        (".kobo/Kobo/Kobo eReader.conf", false),
        (".kobo/dict/dicthtml-fr.zip", false),
        (".kobo/dict/dicthtml-fr.zip", true),
        (DATABASE, false),
        (".kobo/KoboReader.sqlite-journal", true),
        (".kobo/version", false),
        (".readwyn/device-id", false),
        (".kobo/kepub/store.epub", true),
        ("Books/Not Held.epub", false),
        ("Books/script.sh", true),
        ("./.kobo/KoboReader.sqlite", true),
        (".kobo//KoboReader.sqlite", true),
        ("Books/../.kobo/KoboRoot.tgz", true),
        ("../outside.epub", true),
        ("/etc/hosts", true),
        ("/Books/New.epub", true),
        ("", true),
    ] {
        assert!(
            !copy.accepts(relative, write),
            "a change of {relative:?} (write {write}) that the sync never makes was taken"
        );
    }
}

#[test]
fn a_kindle_write_back_takes_only_the_files_of_the_sync() {
    let base = tempfile::tempdir().unwrap();
    let copy = copy_with(
        base.path(),
        true,
        &[
            "documents/Dune - Frank Herbert.mobi",
            "documents/Dune - Frank Herbert.mbp",
            "documents/Emma.sdr/Emma.mbp1",
            "documents/My Clippings.txt",
            "system/version.txt",
            "system/vocabulary/vocab.db",
        ],
        &[
            "documents/Dune - Frank Herbert.mobi",
            "documents/Dune - Frank Herbert.mbp",
            "documents/Emma.sdr/Emma.mbp1",
            "documents/My Clippings.txt",
            "system/version.txt",
            "system/vocabulary/vocab.db",
            "system/vocabulary/vocab.db-wal",
            "system/vocabulary/vocab.db-shm",
        ],
    );
    for (relative, write) in [
        ("documents/Dune - Frank Herbert.mbp", true),
        ("documents/Emma.sdr/Emma.mbp1", true),
        (".readwyn/device-id", true),
        ("documents/A Sent Book - Readwyn Test.mobi", true),
        ("system/collections.json", true),
        ("documents/Dune - Frank Herbert.mobi", false),
        ("documents/Dune - Frank Herbert.mbp", false),
        ("documents/Emma.sdr/Emma.mbp1", false),
    ] {
        assert!(
            copy.accepts(relative, write),
            "a change of {relative} (write {write}) of a sync was refused"
        );
    }
    for (relative, write) in [
        ("A Sent Book.mobi", true),
        ("system/collections.json", false),
        ("system/userannotlog", true),
        ("system/version.txt", false),
        ("system/vocabulary/vocab.db", false),
        ("system/vocabulary/vocab.db", true),
        ("system/vocabulary/vocab.db-wal", true),
        ("system/vocabulary/vocab.db-wal", false),
        ("system/vocabulary/vocab.db-shm", true),
        ("system/vocabulary/vocab.db-shm", false),
        ("documents/My Clippings.txt", false),
        ("documents/Not Held.mobi", false),
        ("documents/Not Held.mbp", false),
        ("documents/.hidden/Book.mobi", true),
        ("documents/./Dune - Frank Herbert.mbp", true),
        ("../outside/secret.json", true),
    ] {
        assert!(
            !copy.accepts(relative, write),
            "a change of {relative:?} (write {write}) that the sync never makes was taken"
        );
    }
}

#[test]
fn the_kindle_check_reads_only_plain_paths_of_regular_files() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = copy_in(base.path(), true);
    let outside = base.path().join("secret.json");
    fs::write(&outside, b"a file of this Mac").unwrap();
    // A backup of `../../secret.json` would replace this file.
    let own = base.path().join("app/secret.json");
    fs::write(&own, b"a file of the app").unwrap();
    fs::create_dir_all(copy.mount.join("documents/Folder.mbp")).unwrap();
    let changes = [
        "../../secret.json",
        outside.to_str().unwrap(),
        "documents/Folder.mbp",
    ]
    .map(|path| (path.to_owned(), Some(b"new".to_vec())));
    copy.check_and_back_up_kindle(&changes).unwrap();
    assert!(copy.backup.is_none(), "{:?}", copy.backup);
    assert!(!copy.backups.exists());
    assert_eq!(fs::read(&own).unwrap(), b"a file of the app");
}

#[test]
fn the_write_back_downloads_only_the_changes_that_it_takes() {
    let base = tempfile::tempdir().unwrap();
    let mut copy = kobo_copy(base.path()).uploaded_to(Path::new("/server/uploads"));
    let changed = [
        ".kobo/KoboRoot.tgz",
        ".kobo/Kobo/Kobo eReader.conf",
        "/dev/zero",
        "../outside.epub",
        "Books/New.epub",
    ];
    let (wired, asked) = wired_naming(changed.map(str::to_owned).to_vec());
    copy.write_back(&wired).unwrap();

    let asked: Vec<PathBuf> = asked.try_iter().collect();
    let asked: Vec<_> = asked.iter().filter_map(|path| path.to_str()).collect();
    assert_eq!(asked, ["/server/uploads/KOBOeReader/Books/New.epub"]);
    assert_eq!(
        fs::read(copy.mount.join("Books/New.epub")).unwrap(),
        b"a book"
    );
    assert!(!copy.mount.join(".kobo/KoboRoot.tgz").exists());
}
