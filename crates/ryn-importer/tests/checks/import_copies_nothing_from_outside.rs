//! The import must copy only files inside the calibre library folder. A
//! crafted `metadata.db` (an absolute `books.path`) or a symbolic link in the library
//! folder must not bring a file from outside into the Readwyn library.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use ryn_api::BookId;
use ryn_fixtures::calibre;
use ryn_store::{Store, SystemClock};

fn scratch(test: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "ryn-importer-{test}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[cfg(unix)]
fn replace_with_link(file: &Path, target: &Path) {
    fs::remove_file(file).unwrap();
    std::os::unix::fs::symlink(target, file).unwrap();
}

#[cfg(not(unix))]
fn replace_with_link(_file: &Path, _target: &Path) {}

#[test]
fn sec_import_copies_no_file_from_outside_the_library() {
    let dir = scratch("sec_s00_0");
    let source = dir.join("Calibre Library");
    calibre::write_standard_library(&source);

    let outside = dir.join("outside");
    fs::create_dir_all(&outside).unwrap();
    let secret_by_path = b"SECRET FILE REACHED BY AN ABSOLUTE books.path".to_vec();
    fs::write(outside.join("tax-return.epub"), &secret_by_path).unwrap();
    let secret_by_link = b"SECRET FILE REACHED BY A SYMBOLIC LINK".to_vec();
    let linked = outside.join("id_rsa");
    fs::write(&linked, &secret_by_link).unwrap();

    // (a) Book 1 (Dune, one EPUB): `books.path` is an absolute folder outside the
    // library, and `data.name` names a file there.
    {
        let conn = rusqlite::Connection::open(source.join("metadata.db")).unwrap();
        conn.execute(
            "UPDATE books SET path = ?1 WHERE id = 1",
            [outside.to_str().unwrap()],
        )
        .unwrap();
        conn.execute(
            "UPDATE data SET name = 'tax-return' WHERE book = 1 AND format = 'EPUB'",
            [],
        )
        .unwrap();
    }

    // (b) Book 3 (Emma): its EPUB is a symbolic link to a file outside the library.
    replace_with_link(
        &source.join("Jane Austen/Emma (3)/Emma - Jane Austen.epub"),
        &linked,
    );

    let mut store = Store::open(
        &dir.join("data"),
        &dir.join("cache/index.db"),
        Arc::new(SystemClock),
        "owner-1",
    )
    .unwrap();
    let result = ryn_importer::import_library(&source, &mut store);
    if result.is_err() {
        // Refusing the crafted library as a whole is safe too.
        return;
    }

    let mut leaked = Vec::new();
    for id in [1u64, 3] {
        let Some(detail) = store.cache().book(BookId(id), store.blobs()).unwrap() else {
            continue;
        };
        for file in &detail.files {
            let bytes = fs::read(&file.path).unwrap_or_default();
            if bytes == secret_by_path || bytes == secret_by_link {
                leaked.push(format!(
                    "book {id}: {} ({:?}) holds a file from outside the library",
                    file.path.display(),
                    file.original_name
                ));
            }
        }
    }
    assert!(
        leaked.is_empty(),
        "the import copied files from outside the calibre library: {leaked:?}"
    );
}
