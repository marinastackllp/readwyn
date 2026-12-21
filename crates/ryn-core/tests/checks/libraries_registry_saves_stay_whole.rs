use std::path::PathBuf;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use ryn_api::{LibraryId, LibraryInfo};
use ryn_core::config::{Paths, Registry};

fn registry(prefix: &str, count: usize) -> Registry {
    Registry {
        libraries: (0..count)
            .map(|i| LibraryInfo {
                id: LibraryId(format!("{prefix}-{i:04}")),
                name: format!("Library {prefix} number {i} with a long name to make the file long"),
                data_folder: PathBuf::from(format!("/tmp/readwyn-s24-2/{prefix}/{i}")),
            })
            .collect(),
        ..Registry::default()
    }
}

/// Two writers save `libraries.json` at the same time (the app and the background
/// server do this in two processes). Each save must succeed, and a reader must always
/// find a complete registry: the file is replaced atomically, never truncated in place.
#[test]
fn sec_concurrent_registry_saves_never_leave_a_torn_file() {
    let home = std::env::temp_dir().join(format!(
        "readwyn-sec-s24-2-{}-concurrent-registry-saves",
        std::process::id()
    ));
    let paths = Arc::new(Paths::for_home(&home));
    std::fs::create_dir_all(&paths.app_support).expect("the app folder");

    // A first complete file, so that a reader never sees a missing file.
    registry("seed", 3).save(&paths).expect("the first save");

    let stop = Arc::new(AtomicBool::new(false));
    let failures: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let deadline = Instant::now() + Duration::from_secs(4);

    let mut handles = Vec::new();
    for (writer, (long, short)) in [(40usize, 1usize), (25, 2)].into_iter().enumerate() {
        let paths = Arc::clone(&paths);
        let stop = Arc::clone(&stop);
        let failures = Arc::clone(&failures);
        handles.push(std::thread::spawn(move || {
            let a = registry(&format!("w{writer}a"), long);
            let b = registry(&format!("w{writer}b"), short);
            let mut turn = 0u64;
            while !stop.load(Ordering::Relaxed) && Instant::now() < deadline {
                let next = if turn.is_multiple_of(2) { &a } else { &b };
                turn += 1;
                if let Err(e) = next.save(&paths) {
                    failures
                        .lock()
                        .unwrap()
                        .push(format!("writer {writer}: save failed: {e:?}"));
                    stop.store(true, Ordering::Relaxed);
                }
            }
        }));
    }
    {
        let paths = Arc::clone(&paths);
        let stop = Arc::clone(&stop);
        let failures = Arc::clone(&failures);
        handles.push(std::thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) && Instant::now() < deadline {
                if let Err(e) = Registry::load(&paths) {
                    failures
                        .lock()
                        .unwrap()
                        .push(format!("reader: load failed: {e:?}"));
                    stop.store(true, Ordering::Relaxed);
                }
            }
        }));
    }
    for handle in handles {
        handle.join().expect("a test thread panicked");
    }

    let final_load = Registry::load(&paths);
    let failures = failures.lock().unwrap().clone();
    assert!(
        failures.is_empty(),
        "concurrent saves of libraries.json share one temporary file: {failures:?}"
    );
    assert!(
        final_load.is_ok(),
        "libraries.json is not a complete registry after concurrent saves: {final_load:?}"
    );
}
