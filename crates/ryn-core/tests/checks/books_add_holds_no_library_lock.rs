#![cfg(unix)]

#[path = "../support/mod.rs"]
mod support;

use std::ffi::CString;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use ryn_api::BookQuery;
use ryn_api::calls::*;
use ryn_core::Core;
use support::Env;

fn make_fifo(path: &Path) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let c_path = CString::new(path.as_os_str().as_bytes()).unwrap();
    // SAFETY: `c_path` is a valid NUL-terminated path that lives across the call.
    let status = unsafe { libc::mkfifo(c_path.as_ptr(), 0o600) };
    assert_eq!(status, 0, "mkfifo {} failed", path.display());
}

fn open_writer(path: PathBuf) -> mpsc::Receiver<std::fs::File> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        if let Ok(file) = std::fs::OpenOptions::new().write(true).open(&path) {
            let _ = tx.send(file);
        }
    });
    rx
}

#[test]
fn sec_add_books_does_not_hold_the_library_lock_while_it_reads_a_book_file() {
    let Env { dir, core, .. } = Env::new();
    // If the test fails, the threads of the add may never end, so their core lives for the rest of
    // the process.
    let core: &'static Core = Box::leak(Box::new(core));
    let lib = core.create_library("Lock").unwrap().id;
    // Open the store of the library first, so that the call below waits only on the lock.
    core.list_books(&lib, &BookQuery::default()).unwrap();

    let fifo = dir.path().join("incoming").join("book.pdf");
    make_fifo(&fifo);

    let add_done = Arc::new(AtomicBool::new(false));
    {
        let lib = lib.clone();
        let fifo = fifo.clone();
        let add_done = add_done.clone();
        std::thread::spawn(move || {
            let _ = core.add_books(&lib, &[fifo]);
            add_done.store(true, Ordering::SeqCst);
        });
    }

    let writer = open_writer(fifo.clone())
        .recv_timeout(Duration::from_secs(10))
        .expect("the add did not open the book file within 10 s");

    let (tx, rx) = mpsc::channel();
    {
        let lib = lib.clone();
        std::thread::spawn(move || {
            let _ = tx.send(core.list_books(&lib, &BookQuery::default()).is_ok());
        });
    }
    let answered = rx.recv_timeout(Duration::from_secs(10));

    // Open and close a writer for each later open of the file, so that each read of the add sees
    // the end of the file.
    drop(writer);
    {
        let fifo = fifo.clone();
        let add_done = add_done.clone();
        std::thread::spawn(move || {
            for _ in 0..20 {
                if add_done.load(Ordering::SeqCst) {
                    break;
                }
                if let Ok(writer) = open_writer(fifo.clone()).recv_timeout(Duration::from_secs(2)) {
                    drop(writer);
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        });
    }

    match answered {
        Ok(ok) => assert!(ok, "list_books failed while the add waited on the file"),
        Err(_) => panic!(
            "list_books on the library did not answer within 10 s while \"Add books\" \
             waited on one book file: add_file reads, parses, and converts the file with \
             the library lock held (Core::add_books -> with_store -> books::add_files), so \
             a slow book file blocks every caller of the library, and a parser panic \
             there poisons the lock"
        ),
    }
    drop(dir);
}
