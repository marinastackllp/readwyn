//! My Words on a copy of the owner's Kobo image (`~/kobo/kobo.img`), with the owner's
//! calibre library. The test is ignored: it runs only on request, with the image mounted.
//!
//! - `RYN_IMAGE_MOUNT_ROOT`: the folder that holds the mounted volume (for example
//!   `/Volumes`). Reads only, so a read-only mount of the image on the host does.
//! - `RYN_IMAGE_CALIBRE`: the calibre library that the books came from.
//! - `RYN_IMAGE_WRITE=1`: also applies Device → Readwyn and Readwyn → Device. Only on a
//!   clone of the image in the test VM (`tools/readwyn-vm kobo ~/kobo/kobo.img`).
//!
//! `cargo test -p ryn-core --test checks kobo_image:: -- --ignored --nocapture`
//!
//! To run it in the VM on a clone of the image, with the calibre library: start the VM with
//! `RYN_VM_LIBRARY="$HOME/kobo/Calibre Library" tools/readwyn-vm kobo ~/kobo/kobo.img`, and
//! copy the test binary into the guest.

#[path = "../support/mod.rs"]
mod support;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use ryn_api::calls::*;
use ryn_api::{LibraryId, SyncAction, SyncChoices, SyncDirection, SyncItem, SyncPreview, word_key};
use support::Env;

#[derive(Debug, Clone, PartialEq, Eq)]
struct Row {
    text: String,
    volume: String,
    suffix: String,
}

fn word_list(mount: &Path) -> Vec<Row> {
    let uri = format!(
        "file:{}?mode=ro&immutable=1",
        mount.join(".kobo/KoboReader.sqlite").display()
    );
    let conn = rusqlite::Connection::open_with_flags(
        uri,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_URI,
    )
    .unwrap();
    let mut stmt = conn
        .prepare("SELECT Text, VolumeId, DictSuffix FROM WordList ORDER BY Text")
        .unwrap();
    stmt.query_map([], |r| {
        Ok(Row {
            text: r.get(0)?,
            volume: r.get(1)?,
            suffix: r.get::<_, Option<String>>(2)?.unwrap_or_default(),
        })
    })
    .unwrap()
    .collect::<Result<_, _>>()
    .unwrap()
}

fn word_rows(preview: &SyncPreview, merge: bool) -> Vec<(String, SyncAction, String)> {
    preview
        .rows
        .iter()
        .filter_map(|row| match &row.item {
            SyncItem::AddWord { word }
            | SyncItem::UpdateWord { word, .. }
            | SyncItem::TargetOnlyWord { word } => {
                Some((row.book_title.clone(), row.action(merge), word.clone()))
            }
            _ => None,
        })
        .collect()
}

fn apply(env: &Env, lib: &LibraryId, preview: &SyncPreview, merge: bool) -> ryn_api::SyncReport {
    env.core
        .apply_device_sync(
            lib,
            preview.id,
            &SyncChoices {
                merge,
                unchecked: Vec::new(),
            },
        )
        .unwrap()
}

#[test]
#[ignore = "on request, the images of the owner: needs the Kobo image and the calibre library of the owner"]
fn my_words_sync_with_the_kobo_image() {
    let (Some(root), Some(calibre)) = (
        std::env::var_os("RYN_IMAGE_MOUNT_ROOT").map(PathBuf::from),
        std::env::var_os("RYN_IMAGE_CALIBRE").map(PathBuf::from),
    ) else {
        panic!("set RYN_IMAGE_MOUNT_ROOT and RYN_IMAGE_CALIBRE");
    };
    let write = std::env::var_os("RYN_IMAGE_WRITE").is_some();
    let mut env = Env::new();
    env.paths.mount_roots = vec![root.clone()];
    env.restart();
    let lib = env.core.import_calibre(Some(calibre)).unwrap().library.id;
    let device = env.core.detect_devices().unwrap().remove(0);
    let mount = device.mount_point.clone();
    let before = word_list(&mount);
    println!("WordList rows: {}", before.len());

    let preview = env
        .core
        .preview_device_sync(&lib, &mount, SyncDirection::FromDevice)
        .unwrap();
    let rows = word_rows(&preview, true);
    let added: Vec<&(String, SyncAction, String)> =
        rows.iter().filter(|r| r.1 == SyncAction::Add).collect();
    println!(
        "Device → Readwyn: {} words to add, {} left out",
        added.len(),
        preview.left_out.len()
    );
    let mut by_book: HashMap<&str, usize> = HashMap::new();
    for (title, _, _) in &added {
        *by_book.entry(title.as_str()).or_default() += 1;
    }
    let mut books: Vec<_> = by_book.into_iter().collect();
    books.sort();
    for (title, count) in &books {
        println!("  {count:3}  {title}");
    }
    let mut reasons: HashMap<&str, usize> = HashMap::new();
    for word in &preview.left_out {
        *reasons.entry(word.reason.as_str()).or_default() += 1;
    }
    for (reason, count) in &reasons {
        println!("  left out {count:3}: {reason}");
    }
    let keys: HashSet<String> = before.iter().map(|r| word_key(&r.text)).collect();
    let duplicates = before.len() - keys.len();
    assert_eq!(
        added.len() + preview.left_out.len() + duplicates,
        before.len(),
        "every row is a word to add or a word left out"
    );
    assert!(rows.iter().all(|r| r.1 == SyncAction::Add));
    assert_eq!(word_list(&mount), before);
    assert_eq!(env.core.my_words(None).unwrap().total, 0);
    if !write {
        return;
    }

    let report = apply(&env, &lib, &preview, true);
    assert_eq!(report.words_added as usize, added.len());
    let words = env.core.my_words(None).unwrap();
    assert_eq!(words.total as usize, added.len());
    assert!(
        words
            .groups
            .iter()
            .flat_map(|g| &g.terms)
            .all(|t| t.book_title.is_some()),
        "each word has its book"
    );
    println!("My Words after Device → Readwyn: {}", words.total);

    let contents = env.core.device_books(&lib).unwrap();
    let on_device: HashSet<ryn_api::BookId> = contents.in_library.iter().copied().collect();
    let all = env.core.list_books(&lib, &Default::default()).unwrap();
    let synced = all
        .iter()
        .find(|b| on_device.contains(&b.id))
        .expect("a library book is on the device");
    // Every book of the owner's library is on the device: a new book is not.
    let file = env.file(
        "Not on the Kobo.epub",
        &ryn_fixtures::books::epub(&ryn_fixtures::books::BookSpec::new(
            "Not on the Kobo",
            "Readwyn Test",
        )),
    );
    let elsewhere = env.core.add_books(&lib, &[file]).unwrap().added[0];
    let existing = before
        .iter()
        .find(|r| r.text.chars().any(char::is_lowercase))
        .unwrap();
    let other_case = existing.text.to_uppercase();
    env.core
        .remove_words(std::slice::from_ref(&existing.text))
        .unwrap();
    env.core.save_word("readwynword", &lib, synced.id).unwrap();
    env.core
        .save_word("readwyn phrase", &lib, synced.id)
        .unwrap();
    env.core.save_word(&other_case, &lib, synced.id).unwrap();
    env.core
        .save_word("readwynelsewhere", &lib, elsewhere)
        .unwrap();
    let preview = env
        .core
        .preview_device_sync(&lib, &mount, SyncDirection::ToDevice)
        .unwrap();
    let rows = word_rows(&preview, true);
    println!("Readwyn → Device: {rows:?}");
    println!("  left out: {:?}", preview.left_out);
    let adds: HashSet<&str> = rows
        .iter()
        .filter(|r| r.1 == SyncAction::Add)
        .map(|r| r.2.as_str())
        .collect();
    assert_eq!(adds, HashSet::from(["readwynword", "readwyn phrase"]));
    assert!(
        preview
            .left_out
            .iter()
            .any(|w| w.word == "readwynelsewhere" && w.reason.contains("not on the device"))
    );
    let report = apply(&env, &lib, &preview, true);
    assert_eq!(report.words_added, 2);
    let after = word_list(&mount);
    assert_eq!(after.len(), before.len() + 2);
    assert!(!after.iter().any(|r| r.text == other_case));
    for row in after.iter().filter(|r| r.text.starts_with("readwyn")) {
        println!("  written: {row:?}");
        assert!(row.suffix == "-en" || row.suffix.ends_with("-en"));
    }
    assert!(!after.iter().any(|r| r.text == "readwynelsewhere"));

    env.core.remove_words(&["readwynword".to_owned()]).unwrap();
    let merged = env
        .core
        .preview_device_sync(&lib, &mount, SyncDirection::ToDevice)
        .unwrap();
    assert!(
        word_rows(&merged, true)
            .iter()
            .any(|r| r.2 == "readwynword" && r.1 == SyncAction::Keep)
    );
    apply(&env, &lib, &merged, true);
    assert_eq!(word_list(&mount).len(), before.len() + 2);
    let replaced = env
        .core
        .preview_device_sync(&lib, &mount, SyncDirection::ToDevice)
        .unwrap();
    let deletes: Vec<String> = word_rows(&replaced, false)
        .into_iter()
        .filter(|r| r.1 == SyncAction::Delete)
        .map(|r| r.2)
        .collect();
    assert_eq!(deletes, ["readwynword"]);
    let report = apply(&env, &lib, &replaced, false);
    assert_eq!(report.words_deleted, 1);
    let last = word_list(&mount);
    assert_eq!(last.len(), before.len() + 1);
    assert!(!last.iter().any(|r| r.text == "readwynword"));
    let db = mount.join(".kobo/KoboReader.sqlite");
    let check: String = rusqlite::Connection::open(&db)
        .unwrap()
        .query_row("PRAGMA integrity_check", [], |r| r.get(0))
        .unwrap();
    assert_eq!(check, "ok");
    assert!(!db.with_extension("sqlite-wal").exists());
    assert!(!db.with_extension("sqlite-shm").exists());
    println!("integrity_check: {check}; WordList rows: {}", last.len());
}
