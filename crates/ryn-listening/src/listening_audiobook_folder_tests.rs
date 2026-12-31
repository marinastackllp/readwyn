use super::*;

pub(super) fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn audiobook(app: &Path) -> PathBuf {
    let dir = app.join("Audiobooks").join("lib").join("1");
    fs::create_dir_all(dir.join("cb")).unwrap();
    fs::write(dir.join("audiobook.json"), b"{}").unwrap();
    fs::write(dir.join("cb").join("cb00.opus"), b"OggS").unwrap();
    dir
}

#[test]
fn a_removed_audiobook_leaves_nothing_beside_it() {
    let app = tempfile::tempdir().unwrap();
    let dir = audiobook(app.path());
    remove_folder(&dir).unwrap();
    assert!(names(dir.parent().unwrap()).is_empty());
    remove_folder(&dir).unwrap();
}

#[test]
fn a_removal_beside_a_run_that_takes_its_empty_folder_away_does_not_fail() {
    let app = tempfile::tempdir().unwrap();
    let dir = app.path().join("1");
    let ends = AtomicBool::new(false);
    let start = std::sync::Barrier::new(2);
    let failed = std::thread::scope(|scope| {
        scope.spawn(|| {
            start.wait();
            while !ends.load(Ordering::SeqCst) {
                let _ = fs::create_dir(&dir);
                let _ = fs::remove_dir(&dir);
            }
        });
        start.wait();
        let failed = (0..1000).find_map(|_| remove_folder(&dir).err());
        ends.store(true, Ordering::SeqCst);
        failed
    });
    assert_eq!(failed, None);
}

#[test]
fn the_sweep_removes_an_audiobook_that_a_stopped_removal_renamed_and_nothing_else() {
    let app = tempfile::tempdir().unwrap();
    let dir = audiobook(app.path());
    let library = dir.parent().unwrap().to_owned();
    let stopped = library.join(".2.999999999-1.tmp");
    fs::create_dir_all(stopped.join("cb")).unwrap();
    fs::write(stopped.join("cb").join("cb00.opus"), b"OggS").unwrap();
    let running = library.join(ryn_api::fs_temp::temporary_name("3"));
    fs::create_dir(&running).unwrap();
    sweep_removed(&app.path().join("Audiobooks"));
    let mut kept = vec![
        "1".to_owned(),
        running.file_name().unwrap().to_string_lossy().into_owned(),
    ];
    kept.sort();
    assert_eq!(names(&library), kept);
    assert_eq!(names(&dir), ["audiobook.json", "cb"]);
}

#[test]
fn an_audiobook_folder_is_not_made_when_the_app_folder_went_away() {
    let home = tempfile::tempdir().unwrap();
    let app = home.path().join("readwyn");
    let dir = app.join("Audiobooks").join("lib").join("1");
    let error = make_audiobook_folder(&dir).unwrap_err();
    assert_eq!(error.message, ryn_api::fault::Fault::FolderGone.message());
    assert!(!app.exists());
    fs::create_dir(&app).unwrap();
    make_audiobook_folder(&dir).unwrap();
    assert!(dir.is_dir());
}

fn manifest() -> audiobook::Manifest {
    audiobook::Manifest {
        voice: "en-test".to_owned(),
        revision: "1".to_owned(),
    }
}

#[test]
fn a_run_whose_folder_went_away_at_its_end_fails() {
    let home = tempfile::tempdir().unwrap();
    let app = home.path().join("readwyn");
    let folder = Folder::new(app.join("Audiobooks").join("lib").join("1"));
    match at_its_place(Ok(Outcome::Done(manifest())), &folder) {
        Err(message) => assert_eq!(message, ryn_api::fault::Fault::FolderGone.message()),
        Ok(_) => panic!("a run without its folder ended as done"),
    }
    let dir = audiobook(&app);
    fs::write(
        dir.join(audiobook::MANIFEST),
        serde_json::to_vec(&manifest()).unwrap(),
    )
    .unwrap();
    let folder = Folder::new(dir);
    assert!(matches!(
        at_its_place(Ok(Outcome::Done(manifest())), &folder),
        Ok(Outcome::Done(_))
    ));
    assert!(matches!(
        at_its_place(Ok(Outcome::Stopped), &folder),
        Ok(Outcome::Stopped)
    ));
}

#[test]
fn sec_the_id_of_a_deleted_library_names_only_its_own_audiobooks() {
    let host = ryn_host::TestHost::new();
    let app = &host.paths.app_support;
    let dir = audiobook(app);
    let libraries = app.join("Libraries");
    fs::create_dir_all(&libraries).unwrap();
    let listening = Listening::default();
    for id in ["", ".", "..", "../Libraries", "lib/1", "lib/"] {
        let id = LibraryId(id.to_owned());
        listening.remove_audiobooks_of_library(&host, &id).unwrap();
        assert!(dir.is_dir() && libraries.is_dir(), "{id:?}");
    }
    let id = LibraryId("lib".to_owned());
    listening.remove_audiobooks_of_library(&host, &id).unwrap();
    assert!(names(&app.join("Audiobooks")).is_empty());
}

#[test]
fn the_sweep_removes_the_audiobooks_of_a_library_whose_deletion_stopped() {
    let app = tempfile::tempdir().unwrap();
    let kept = audiobook(app.path());
    let audiobooks = app.path().join("Audiobooks");
    let stopped = audiobooks.join(".gone.999999999-1.tmp");
    fs::create_dir_all(stopped.join("1")).unwrap();
    fs::write(stopped.join("1").join("cb00.opus"), b"OggS").unwrap();
    sweep_removed(&audiobooks);
    assert_eq!(names(&audiobooks), ["lib"]);
    assert_eq!(names(&kept), ["audiobook.json", "cb"]);
}

#[test]
fn a_removal_that_fails_without_a_known_fault_is_marked_as_a_complete_message() {
    let unknown = std::io::Error::other("no reason");
    let error = audiobook_stays(Path::new("/books/1"), &unknown);
    assert_eq!(error.message, text!("core-audiobook-not-removed"));
    assert_eq!(error.mark, Some(ryn_api::ErrorMark::SaysWhatFailed));
}
