#![cfg(unix)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use ryn_api::{BookId, Format, Timestamp};
use ryn_store::StepClock;
use ryn_store::{Event, Store};

fn segments(log: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut all = BTreeMap::new();
    for segment in std::fs::read_dir(log).unwrap() {
        let segment = segment.unwrap().path();
        let bytes = std::fs::read(&segment).unwrap();
        all.insert(segment, bytes);
    }
    all
}

fn temp_root(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("ryn-hardening-{}-{}", std::process::id(), name));
    std::fs::create_dir_all(&root).unwrap();
    root
}

#[test]
fn sec_compaction_does_not_delete_blobs_of_another_library_through_a_link() {
    let root = temp_root("sec_s45_2");

    // The owner's own library "My library" keeps a book file.
    let mine_data = root.join("my-library");
    let victim_blob = {
        let mut mine = Store::open(
            &mine_data,
            &root.join("my-cache/index.db"),
            StepClock::at(1_000, 0),
            "owner-1",
        )
        .unwrap();
        let blob = mine
            .put_blob_bytes(b"a public EPUB that both libraries know", "epub")
            .unwrap();
        mine.append(vec![
            Event::BookAdded {
                book: BookId(1),
                title: "Dune".into(),
                authors: vec!["Frank Herbert".into()],
                added_at: Timestamp(5),
            },
            Event::FormatAdded {
                book: BookId(1),
                format: Format::Epub,
                blob: blob.clone(),
                size: 38,
                original_name: None,
            },
        ])
        .unwrap();
        blob
    };
    let victim_path = mine_data.join("blobs").join(victim_blob.file_name());
    assert!(
        victim_path.is_file(),
        "setup: the book file of My library exists"
    );

    // The attacker replaces `blobs/` of the shared library with a link to the blob
    // folder of My library.
    let shared_data = root.join("shared-library");
    std::fs::create_dir_all(&shared_data).unwrap();
    std::os::unix::fs::symlink(mine_data.join("blobs"), shared_data.join("blobs")).unwrap();

    // The attacker writes records into the shared library: book 9 with the file blob of My
    // library, then its removal.
    {
        let mut other = Store::open(
            &shared_data,
            &root.join("other-cache/index.db"),
            StepClock::at(2_000, 0),
            "owner-1",
        )
        .unwrap();
        other
            .append(vec![
                Event::BookAdded {
                    book: BookId(9),
                    title: "Bait".into(),
                    authors: vec!["Nobody".into()],
                    added_at: Timestamp(6),
                },
                Event::FormatAdded {
                    book: BookId(9),
                    format: Format::Epub,
                    blob: victim_blob.clone(),
                    size: 38,
                    original_name: None,
                },
                Event::BookRemoved { book: BookId(9) },
            ])
            .unwrap();
    }

    // The owner opens the shared library and runs Compact. The compaction refuses before
    // its commit point: no segment changes, so the library stays as it was. An error after
    // the commit point would leave rewritten segments under a cache that still holds the
    // purged books (`docs/storage.md`: compaction finishes after the commit point).
    let mut shared = Store::open(
        &shared_data,
        &root.join("shared-cache/index.db"),
        StepClock::at(3_000, 0),
        "owner-1",
    )
    .unwrap();
    let before = segments(&shared_data.join("log"));
    assert!(!before.is_empty(), "setup: the shared library has segments");
    let compacted = shared.compact();
    assert!(
        compacted.is_err(),
        "the compaction of a library whose blob folder is a symbolic link must refuse, \
         but it returned {compacted:?}"
    );
    assert_eq!(
        segments(&shared_data.join("log")),
        before,
        "the refused compaction rewrote a segment"
    );

    assert!(
        victim_path.is_file(),
        "compaction of the shared library deleted the book file {} of My library \
         through the symbolic link of its blob folder",
        victim_path.display()
    );
}
