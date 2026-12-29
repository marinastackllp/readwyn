#![cfg(unix)]

use ryn_api::{BookId, Timestamp};
use ryn_store::StepClock;
use ryn_store::{Event, Store};

#[test]
fn sec_compaction_does_not_rewrite_segments_behind_a_link() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let mine = root.join("my-library");
    let shared = root.join("shared-library");

    let my_segment = {
        let mut store = Store::open(
            &mine,
            &root.join("my-cache/index.db"),
            StepClock::at(1_000, 0),
            "owner-1",
        )
        .unwrap();
        store
            .append(vec![Event::BookAdded {
                book: BookId(5),
                title: "Dune".into(),
                authors: vec!["Frank Herbert".into()],
                added_at: Timestamp(5),
            }])
            .unwrap();
        store.current_segment().to_owned()
    };
    let before = std::fs::read(&my_segment).unwrap();

    std::fs::create_dir_all(shared.join("log")).unwrap();
    std::os::unix::fs::symlink(&my_segment, shared.join("log").join("000050.jsonl")).unwrap();
    std::os::unix::fs::symlink(
        my_segment.parent().unwrap(),
        shared.join("log").join("evil"),
    )
    .unwrap();

    {
        let mut attacker = Store::open(
            &shared,
            &root.join("attacker-cache/index.db"),
            StepClock::at(2_000, 0),
            "owner-1",
        )
        .unwrap();
        attacker
            .append(vec![Event::BookRemoved { book: BookId(5) }])
            .unwrap();
    }

    let mut owner = Store::open(
        &shared,
        &root.join("shared-cache/index.db"),
        StepClock::at(3_000, 0),
        "owner-1",
    )
    .unwrap();
    owner.compact().unwrap();

    let after = std::fs::read(&my_segment).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&after),
        String::from_utf8_lossy(&before),
        "compaction of the shared library rewrote the segment of My library through a \
         link"
    );
}
