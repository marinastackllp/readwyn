// A FIFO is a file of Unix.
#![cfg(unix)]
//! The test uses a FIFO, because a link to `/dev/zero` would fill the memory of the host.

use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc;
use std::time::Duration;

use ryn_kindle::KindleDevice;

fn scratch(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "ryn-kindle-hardening-{}-{test}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("create the scratch folder");
    dir
}

#[test]
fn sec_clippings_fifo_does_not_hang() {
    let root = scratch("sec_clippings_fifo_does_not_hang");
    let mount = root.join("Kindle");
    std::fs::create_dir_all(mount.join("documents")).expect("create documents");
    std::fs::create_dir_all(mount.join("system")).expect("create system");
    let fifo = mount.join("documents/My Clippings.txt");
    if !fifo.exists() {
        let status = Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .expect("run mkfifo");
        assert!(status.success(), "mkfifo failed");
    }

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
