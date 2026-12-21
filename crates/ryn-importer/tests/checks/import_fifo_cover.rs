//! A FIFO in place of `cover.jpg` (a tar archive can hold one) must not block the import
//! in `open` for ever. The import finishes and skips the cover with a warning.

#![cfg(unix)]

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc;
use std::time::Duration;

use ryn_fixtures::calibre;
use ryn_store::{Store, SystemClock};

fn unique_dir(test: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!(
        "ryn-importer-{test}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn sec_import_does_not_hang_on_a_fifo_cover() {
    let dir = unique_dir("sec_s00_1");
    let source = dir.join("Calibre Library");
    calibre::write_standard_library(&source);

    // Put a FIFO where the cover of Dune is. The real cover moves aside; nothing is
    // deleted.
    let cover = source.join("Frank Herbert/Dune (1)/cover.jpg");
    assert!(
        cover.is_file(),
        "the fixture has no cover at {}",
        cover.display()
    );
    std::fs::rename(&cover, dir.join("dune-cover-moved.jpg")).unwrap();
    let status = std::process::Command::new("mkfifo")
        .arg(&cover)
        .status()
        .expect("mkfifo runs");
    assert!(status.success(), "mkfifo failed");

    let mut store = Store::open(
        &dir.join("data"),
        &dir.join("cache/index.db"),
        Arc::new(SystemClock),
        "owner-1",
    )
    .unwrap();

    let (tx, rx) = mpsc::channel();
    let import_source = source.clone();
    std::thread::spawn(move || {
        let result =
            ryn_importer::import_library(&import_source, &mut store).map_err(|e| e.to_string());
        let _ = tx.send(result);
    });

    match rx.recv_timeout(Duration::from_secs(10)) {
        Ok(result) => {
            let summary = result.expect("the import succeeds");
            assert!(summary.books > 0, "the import imported no book");
            assert!(
                summary.warnings.iter().any(|w| w.contains("cover.jpg")),
                "the import gave no warning for the FIFO cover: {:?}",
                summary.warnings
            );
        }
        Err(_) => {
            // Release the blocked reader: an open for writing pairs with the open of
            // the importer. Do it on its own thread, so the test cannot hang here.
            let fifo = cover.clone();
            std::thread::spawn(move || {
                let _ = std::fs::OpenOptions::new().write(true).open(&fifo);
            });
            panic!(
                "the import did not finish within 10 s: it blocks on the FIFO at {}",
                cover.display()
            );
        }
    }
}
