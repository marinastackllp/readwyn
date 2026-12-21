// A FIFO is a file of Unix.
#![cfg(unix)]
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

#[test]
fn sec_detect_in_does_not_hang_on_a_fifo_driveinfo() {
    let root = std::env::temp_dir().join(format!(
        "ryn-kobo-sec-s29-3-{}-fifo-driveinfo",
        std::process::id()
    ));
    let volumes = root.join("Volumes");
    let card = volumes.join("CARD");
    fs::create_dir_all(&card).unwrap();
    let fifo = card.join("driveinfo.calibre");
    if fs::symlink_metadata(&fifo).is_err() {
        let status = std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .expect("run mkfifo");
        assert!(status.success(), "mkfifo failed");
    }

    let roots: Vec<PathBuf> = vec![volumes.clone()];
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let devices = ryn_kobo::detect_in(&roots);
        let _ = tx.send(devices.len());
    });

    match rx.recv_timeout(Duration::from_secs(10)) {
        Ok(count) => assert_eq!(count, 0, "no Kobo is mounted"),
        Err(_) => {
            // Free the blocked reader: an open for write pairs with the waiting open for
            // read, and the drop gives it end of file. Do it on its own thread, so that
            // the test cannot hang here.
            let fifo = fifo.clone();
            std::thread::spawn(move || {
                let _ = fs::OpenOptions::new().write(true).open(&fifo);
            });
            panic!(
                "detect_in did not return within 10 s: it blocks on the FIFO driveinfo.calibre at {}",
                fifo_display(&card)
            );
        }
    }
}

fn fifo_display(card: &std::path::Path) -> String {
    card.join("driveinfo.calibre").display().to_string()
}
