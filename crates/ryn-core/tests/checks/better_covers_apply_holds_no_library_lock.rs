//! "Apply" of the review of "Find better covers" (`Backend::apply_found_covers`) reads each
//! found cover and stores it as a blob without the library lock. The review can hold every
//! book of the library, so a read under the lock would block every other caller of the
//! library (other windows, other Macs over the server) until the last cover is stored.
//!
//! The test replaces the found cover file with a named pipe whose writer stays open and
//! writes nothing (as a cache folder on a disk that stalls). While "Apply" waits on the
//! file, another call on the same library must still get an answer.

#![cfg(unix)]

#[path = "../support/mod.rs"]
mod support;

use std::ffi::CString;
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use ryn_api::calls::*;
use ryn_api::{BookId, BookQuery, Job, JobId, JobState};
use ryn_core::Core;
use ryn_fixtures::books;
use ryn_http::{Method, Response};
use support::Env;

const DUNE: BookId = BookId(1);
const GOOGLE_SEARCH: &str = "https://www.googleapis.com/books/v1/volumes?q=";
const GOOGLE_COVER: &str = "https://books.google.com/books/content?id=g1";

fn make_fifo(path: &Path) {
    let c_path = CString::new(path.as_os_str().as_bytes()).unwrap();
    // SAFETY: `c_path` is a valid NUL-terminated path that lives across the call.
    let status = unsafe { libc::mkfifo(c_path.as_ptr(), 0o600) };
    assert_eq!(status, 0, "mkfifo {} failed", path.display());
}

/// Opens the writer side of the pipe. This waits until a reader opens the pipe.
fn open_writer(path: PathBuf) -> mpsc::Receiver<std::fs::File> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        if let Ok(file) = std::fs::OpenOptions::new().write(true).open(&path) {
            let _ = tx.send(file);
        }
    });
    rx
}

fn finished(core: &Core, id: JobId) -> Job {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let job = core
            .jobs()
            .unwrap()
            .into_iter()
            .find(|j| j.id == id)
            .expect("the job is listed");
        if job.state != JobState::Running {
            return job;
        }
        assert!(Instant::now() < deadline, "the job did not finish: {job:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn sec_apply_found_covers_does_not_hold_the_library_lock_while_it_reads_a_found_cover() {
    let env = Env::new();
    let lib = env.imported();
    env.core.set_cover_pace(Duration::ZERO);
    let cover = books::cover_jpeg_sized([200, 120, 40], [20, 20, 80], 400, 600);
    env.http.on(
        Method::Get,
        GOOGLE_SEARCH,
        Response::ok(format!(
            r#"{{"totalItems":1,"items":[{{"id":"g1","volumeInfo":{{"title":"Any","imageLinks":{{"thumbnail":"{GOOGLE_COVER}"}}}}}}]}}"#
        )),
    );
    env.http
        .on(Method::Get, GOOGLE_COVER, Response::ok(cover.clone()));

    let job = env.core.start_find_covers(&lib, &[DUNE]).unwrap();
    assert_eq!(finished(&env.core, job.id).state, JobState::Done);
    let found = env.core.found_covers(job.id).unwrap();
    assert_eq!(found.changes.len(), 1, "{found:?}");
    let file = found.changes[0].found.clone();
    let bytes = std::fs::read(&file).unwrap();
    std::fs::remove_file(&file).unwrap();
    make_fifo(&file);

    // If the test fails, the thread of "Apply" may never end: it gets a core that lives
    // for the rest of the test process.
    let Env { dir, core, .. } = env;
    let core: &'static Core = Box::leak(Box::new(core));
    // Open the store of the library first, so that the call below waits only on the lock.
    core.list_books(&lib, &BookQuery::default()).unwrap();

    let (applied_tx, applied) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = applied_tx.send(core.apply_found_covers(job.id, &[DUNE]));
    });

    // The writer opens when "Apply" opens the found cover to read it. The writer then
    // stays open and writes nothing, so the read of "Apply" waits.
    let mut writer = open_writer(file.clone())
        .recv_timeout(Duration::from_secs(10))
        .expect("\"Apply\" did not open the found cover within 10 s");

    let (tx, rx) = mpsc::channel();
    {
        let lib = lib.clone();
        std::thread::spawn(move || {
            let _ = tx.send(core.list_books(&lib, &BookQuery::default()).is_ok());
        });
    }
    let answered = rx.recv_timeout(Duration::from_secs(10));

    // Let "Apply" end: write the cover and close the writer.
    let _ = writer.write_all(&bytes);
    drop(writer);

    match answered {
        Ok(ok) => assert!(
            ok,
            "list_books failed while \"Apply\" waited on the found cover"
        ),
        Err(_) => panic!(
            "list_books on the library did not answer within 10 s while \"Apply\" of the \
             review of \"Find better covers\" waited on one found cover: apply_found reads \
             each found cover and stores its blob with the library lock held \
             (Core::apply_found -> with_store), so a slow cover file blocks every caller of \
             the library"
        ),
    }
    let applied = applied
        .recv_timeout(Duration::from_secs(10))
        .expect("\"Apply\" did not end within 10 s after the cover was written");
    assert_eq!(applied.unwrap(), 1);
    let stored = core.book(&lib, DUNE).unwrap().row.cover_path.unwrap();
    assert_eq!(std::fs::read(stored).unwrap(), bytes);
    // Keep the folder until the end of the test.
    drop(dir);
}
