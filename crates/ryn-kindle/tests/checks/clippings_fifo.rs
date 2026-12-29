#![cfg(unix)]
//! The test uses a FIFO, because a link to `/dev/zero` would fill the memory of the host.

use std::process::Command;
use std::sync::mpsc;
use std::time::Duration;

use ryn_kindle::KindleDevice;

#[test]
fn sec_clippings_fifo_does_not_hang() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    std::fs::create_dir_all(mount.join("documents")).expect("create documents");
    std::fs::create_dir_all(mount.join("system")).expect("create system");
    let fifo = mount.join("documents/My Clippings.txt");
    let status = Command::new("mkfifo")
        .arg(&fifo)
        .status()
        .expect("run mkfifo");
    assert!(status.success(), "mkfifo failed");

    let (tx, rx) = mpsc::channel();
    let thread_mount = mount.clone();
    std::thread::spawn(move || {
        let device = KindleDevice::at(&thread_mount).expect("the folder is a Kindle");
        let clippings = device.clippings();
        let _ = tx.send(clippings.len());
    });

    match rx.recv_timeout(Duration::from_secs(10)) {
        Ok(count) => assert_eq!(count, 0, "a FIFO is not a clippings file"),
        Err(_) => panic!(
            "KindleDevice::clippings did not return within 10 s: it opened the FIFO \
             documents/My Clippings.txt and blocks for ever"
        ),
    }
}
