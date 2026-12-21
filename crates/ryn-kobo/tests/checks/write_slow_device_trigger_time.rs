use std::fs;
use std::sync::mpsc;
use std::time::Duration;

use rusqlite::Connection;
use ryn_api::Timestamp;
use ryn_device::facts;
use ryn_fixtures::kobo::{KoboBook, write_device};
use ryn_kobo::write::{DeviceWrite, NewWord};

#[test]
fn sec_write_with_a_slow_device_trigger_ends_in_bounded_time() {
    let root = std::env::temp_dir().join(format!(
        "ryn-kobo-sec-s30-0-{}-slow-trigger",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let mount = root.join("KOBOeReader");
    let book = KoboBook::new("Books/A - B.kepub.epub", "B", "A");
    write_device(&mount, &[book]);

    {
        let conn = Connection::open(mount.join(".kobo/KoboReader.sqlite")).unwrap();
        conn.execute_batch(
            "CREATE TABLE pad (x INTEGER);
             WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 1000)
             INSERT INTO pad (x) SELECT i FROM n;
             CREATE TRIGGER t AFTER INSERT ON WordList BEGIN
                 SELECT count(*) FROM pad a, pad b, pad c, pad d, pad e, pad f;
             END;",
        )
        .unwrap();
    }

    let device = ryn_kobo::detect(&root)
        .into_iter()
        .find(|d| d.mount == mount)
        .expect("the device is found");
    let backups = root.join("backups");
    let write = DeviceWrite {
        word_inserts: vec![NewWord {
            text: "ephemeral".to_owned(),
            volume_id: "file:///mnt/onboard/Books/A - B.kepub.epub".to_owned(),
            dict_suffix: "-en".to_owned(),
            created: Timestamp(1_790_000_000_000),
        }],
        ..DeviceWrite::default()
    };

    let (tx, rx) = mpsc::channel();
    let worker_device = device.clone();
    std::thread::spawn(move || {
        let result =
            worker_device.write_annotations(&write, &backups, Timestamp(1_790_000_100_000));
        let _ = tx.send(format!("{:?}", result.map(|_| ())));
    });

    let outcome = rx.recv_timeout(Duration::from_secs(10));
    assert!(
        outcome.is_ok(),
        "the write to the device did not end within 10 s: a trigger of the device database \
         runs without a progress handler or a time limit"
    );
    assert!(
        !facts::is_writing(&device.mount),
        "the device is still marked as being written after the write returned"
    );
}
