//! A start of the download of the materials while a removal holds the lock of the download:
//! the work at the end saves the yes again under the lock, and downloads again the files that
//! the removal took, as the user asked for them last (`docs/storage.md`, "Faults of the
//! computer").

use super::*;

use std::time::{Duration, Instant};

use ryn_host::TestHost;

/// Puts every file of the tier Nook into `folder`, with the note of its checked hash.
fn put_tier(folder: &Path) {
    for f in here().tier_files(Tier::Nook) {
        let path = folder.join(f.path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, vec![0u8; usize::try_from(f.size).unwrap()]).unwrap();
        std::fs::write(note_of(&path), f.sha256).unwrap();
    }
}

/// Waits until the download of the materials does not run.
fn settled(materials: &Materials) {
    let end = Instant::now() + Duration::from_secs(10);
    let running = || {
        materials.job.lock().as_ref().is_some_and(|job| {
            matches!(
                *job.state.lock(),
                DictionaryState::Downloading { .. } | DictionaryState::Finishing { .. }
            )
        })
    };
    while running() {
        assert!(Instant::now() < end, "the download did not end");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn the_end_saves_the_yes_again_under_the_lock() {
    let host = TestHost::new();
    let http = host.http.clone();
    let materials = Materials::default();
    put_tier(&materials_folder(&host.paths));
    // A removal of a second copy of the app holds the lock and saves "no" after the start
    // saved its yes; it keeps the files (it stopped before its rename).
    let library = host.paths.library3d_folder();
    let removal = downloads::hold(&downloads::beside(&library), &AtomicBool::new(false))
        .unwrap()
        .unwrap();
    materials.start_library_3d_materials(&host, "nook").unwrap();
    let mut stored = config::Settings::read(&host.paths).unwrap();
    stored.library_3d.materials = false;
    stored.save(&host.paths, &[]).unwrap();
    drop(removal);
    settled(&materials);
    assert!(materials.job.lock().is_none(), "the download failed");
    assert!(config::Settings::load(&host.paths).library_3d.materials);
    assert!(
        http.requests().is_empty(),
        "a file that is there downloads again"
    );
}

#[test]
fn the_files_that_a_removal_took_download_again_and_a_failure_keeps_the_yes() {
    let host = TestHost::new();
    let http = host.http.clone();
    let materials = Materials::default();
    let folder = materials_folder(&host.paths);
    put_tier(&folder);
    // The removal of a second copy of the app holds the lock.
    let library = host.paths.library3d_folder();
    let removal = downloads::hold(&downloads::beside(&library), &AtomicBool::new(false))
        .unwrap()
        .unwrap();
    materials.start_library_3d_materials(&host, "nook").unwrap();
    assert!(config::Settings::load(&host.paths).library_3d.materials);
    // The removal saves "no" and takes the files, then frees the lock.
    let mut stored = config::Settings::read(&host.paths).unwrap();
    stored.library_3d.materials = false;
    stored.save(&host.paths, &[]).unwrap();
    std::fs::rename(&library, host.paths.app_support.join("removed")).unwrap();
    drop(removal);
    settled(&materials);
    // The files download again under the lock: the user asked for them last. The fake server
    // has none (404), so the download fails with the message of a file that the server does
    // not have.
    assert!(
        !http.requests().is_empty(),
        "the files did not download again"
    );
    let whole = here()
        .tier_files(Tier::Nook)
        .all(|f| checked(&folder, f).unwrap_or(false));
    assert!(!whole);
    assert_eq!(
        materials
            .job
            .lock()
            .as_ref()
            .map(|job| job.state.lock().clone()),
        Some(DictionaryState::Failed {
            message: text!("core-materials-gone").to_owned()
        })
    );
    // A failed download keeps the yes of the user, as any failed download does; the state
    // says why, and a new start downloads the files.
    assert!(config::Settings::load(&host.paths).library_3d.materials);
}

/// A file of the tier that does not read at the end fails the download with the message that
/// the file cannot be read, asks the server nothing, and keeps the yes that the end saved
/// first.
#[cfg(unix)]
#[test]
fn a_file_that_does_not_read_at_the_end_keeps_the_yes() {
    let host = TestHost::new();
    let http = host.http.clone();
    let materials = Materials::default();
    let folder = materials_folder(&host.paths);
    put_tier(&folder);
    let library = host.paths.library3d_folder();
    let removal = downloads::hold(&downloads::beside(&library), &AtomicBool::new(false))
        .unwrap()
        .unwrap();
    materials.start_library_3d_materials(&host, "nook").unwrap();
    // The removal saves "no", and one file of the tier no longer reads: a link to itself.
    let mut stored = config::Settings::read(&host.paths).unwrap();
    stored.library_3d.materials = false;
    stored.save(&host.paths, &[]).unwrap();
    let file = folder.join(here().tier_files(Tier::Nook).next().unwrap().path);
    std::fs::remove_file(&file).unwrap();
    std::os::unix::fs::symlink(&file, &file).unwrap();
    drop(removal);
    settled(&materials);
    let state = materials
        .job
        .lock()
        .as_ref()
        .map(|job| job.state.lock().clone());
    let Some(DictionaryState::Failed { message }) = state else {
        panic!("the download did not fail: {state:?}");
    };
    // The whole message, from the real error of the file: it holds in each language.
    let error = std::fs::metadata(&file).unwrap_err();
    let expected = downloads::disk(&file, &error, || text!("core-download-not-read").to_owned());
    assert_eq!(message, expected);
    assert!(
        http.requests().is_empty(),
        "the file that does not read downloaded"
    );
    assert!(config::Settings::load(&host.paths).library_3d.materials);
}
