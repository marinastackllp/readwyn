//! The materials of the 3D library as a download (`docs/library/3d.md`, "Assets").

#[path = "../support/mod.rs"]
mod support;

use std::time::{Duration, Instant};

use ryn_api::DictionaryState;
use ryn_api::calls::*;
use ryn_library3d::Tier;
use ryn_library3d::materials::{MaterialFile, MaterialSet};
use support::Env;

fn set() -> MaterialSet {
    if cfg!(target_os = "macos") {
        MaterialSet::Mac
    } else {
        MaterialSet::Linux
    }
}

fn bytes<'a>(files: impl Iterator<Item = &'a MaterialFile>) -> u64 {
    files.map(|f| f.size).sum()
}

/// Puts a file of the right size for each of `files` into the folder, with the note of a
/// checked hash (`<file>.sha256`), as a download and its first check leave it. The bytes
/// are zeros: the real files are not in the repository.
fn put<'a>(folder: &str, files: impl Iterator<Item = &'a MaterialFile>) {
    for f in files {
        let path = std::path::Path::new(folder).join(f.path);
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("folder");
        std::fs::write(&path, vec![0u8; f.size as usize]).expect("file");
        std::fs::write(format!("{}.sha256", path.display()), f.sha256).expect("note");
    }
}

/// A file of the right size without the note is checked, and zeros are not the file.
#[test]
fn sec_a_file_of_the_right_size_with_other_bytes_is_missing() {
    let env = Env::new();
    let folder = env
        .core
        .library_3d_materials(None)
        .expect("materials")
        .folder;
    let first = set().tier_files(Tier::Nook).next().expect("a file");
    let path = std::path::Path::new(&folder).join(first.path);
    std::fs::create_dir_all(path.parent().expect("a folder")).expect("folder");
    std::fs::write(&path, vec![0u8; first.size as usize]).expect("file");
    let m = env.core.library_3d_materials(Some("nook")).expect("nook");
    assert_eq!(m.kept, 0);
    assert_eq!(m.missing, bytes(set().tier_files(Tier::Nook)));
}

#[test]
fn a_new_computer_has_no_materials_and_a_tier_needs_its_files() {
    let env = Env::new();
    let m = env
        .core
        .library_3d_materials(Some("nook"))
        .expect("materials");
    assert_eq!(m.missing, bytes(set().tier_files(Tier::Nook)));
    assert_eq!(m.kept, 0);
    assert!(!m.accepted);
    assert_eq!(m.download, DictionaryState::NotDownloaded);
    assert!(
        std::path::Path::new(&m.folder).ends_with(
            std::path::Path::new("3D Library")
                .join(ryn_library3d::materials::VERSION)
                .join(set().id())
        ),
        "{}",
        m.folder
    );
    // Without a tier: only the kept bytes.
    assert_eq!(
        env.core.library_3d_materials(None).expect("none").missing,
        0
    );
    assert!(env.core.library_3d_materials(Some("castle")).is_err());
}

#[test]
fn a_larger_library_needs_only_the_files_that_are_new_for_it() {
    let env = Env::new();
    let folder = env
        .core
        .library_3d_materials(None)
        .expect("materials")
        .folder;
    put(&folder, set().tier_files(Tier::Nook));
    let nook = env.core.library_3d_materials(Some("nook")).expect("nook");
    assert_eq!(nook.missing, 0);
    assert_eq!(nook.kept, bytes(set().tier_files(Tier::Nook)));
    let hall = env.core.library_3d_materials(Some("hall")).expect("hall");
    let new_for_the_hall = bytes(
        set()
            .tier_files(Tier::Hall)
            .filter(|f| !f.used_by(Tier::Nook)),
    );
    assert_eq!(hall.missing, new_for_the_hall);
    assert!(hall.missing < bytes(set().tier_files(Tier::Hall)));
}

#[test]
fn a_download_says_yes_and_a_failure_keeps_its_reason() {
    let env = Env::new();
    env.core
        .download_library_3d_materials("nook")
        .expect("the download starts");
    assert!(env.core.library_3d_settings().expect("settings").materials);
    let start = Instant::now();
    let message = loop {
        let m = env
            .core
            .library_3d_materials(Some("nook"))
            .expect("materials");
        assert!(m.accepted);
        if let DictionaryState::Failed { message } = m.download {
            break message;
        }
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "{:?}",
            m.download
        );
        std::thread::sleep(Duration::from_millis(10));
    };
    assert!(
        message.starts_with("The download stopped") || message.contains("server"),
        "{message}"
    );
    assert!(env.core.download_library_3d_materials("castle").is_err());
}

#[test]
fn remove_takes_the_files_and_the_yes_back() {
    let env = Env::new();
    let folder = env
        .core
        .library_3d_materials(None)
        .expect("materials")
        .folder;
    put(&folder, set().tier_files(Tier::Nook).take(3));
    let mut settings = env.core.library_3d_settings().expect("settings");
    settings.materials = true;
    env.core.set_library_3d_settings(&settings).expect("save");
    assert!(env.core.library_3d_materials(None).expect("before").kept > 0);
    env.core.remove_library_3d_materials().expect("remove");
    let m = env.core.library_3d_materials(Some("nook")).expect("after");
    assert_eq!(m.kept, 0);
    assert!(!m.accepted);
    assert!(!std::path::Path::new(&folder).exists());
}

/// If the app folder is gone (a disk that left), the materials in it went away and are not
/// removed: the removal gives the message of the fault, and makes no folder
/// (`docs/storage.md`, "A folder that is gone").
#[test]
fn materials_in_an_app_folder_that_is_gone_give_the_message_of_the_fault() {
    let env = Env::new();
    let folder = env
        .core
        .library_3d_materials(None)
        .expect("materials")
        .folder;
    put(&folder, set().tier_files(Tier::Nook).take(1));
    let away = env.dir.path().join("away");
    std::fs::rename(&env.paths.app_support, &away).expect("move");
    let error = env.core.remove_library_3d_materials().unwrap_err();
    assert_eq!(
        error.message,
        ryn_api::fault::Fault::FolderGone.message(),
        "{error:?}"
    );
    assert!(!env.paths.app_support.exists());
}

/// A removal leaves nothing beside the folder of the materials: the renamed folder goes
/// too (`ryn_api::fs_temp::remove_folder`).
#[test]
fn removed_materials_leave_no_renamed_folder() {
    let env = Env::new();
    let folder = env
        .core
        .library_3d_materials(None)
        .expect("materials")
        .folder;
    put(&folder, set().tier_files(Tier::Nook).take(1));
    env.core.remove_library_3d_materials().expect("remove");
    let renamed: Vec<_> = std::fs::read_dir(&env.paths.app_support)
        .expect("app folder")
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains("3D Library") && !name.ends_with("download.lock"))
        .collect();
    assert!(renamed.is_empty(), "{renamed:?}");
}

/// A removal that a stop left after its rename goes at the next start; a folder of a process
/// that runs stays.
#[test]
fn the_start_deletes_the_materials_that_a_stopped_removal_renamed() {
    let mut env = Env::new();
    // A process ID that no process has.
    let stopped = env.paths.app_support.join(".3D Library.2147483000-1.tmp");
    std::fs::create_dir_all(stopped.join("nook")).expect("folder");
    std::fs::write(stopped.join("nook").join("a.bin"), b"a").expect("file");
    env.restart();
    assert!(!stopped.exists());
}

/// A file of the materials that does not read: the state says why, the file is not silently
/// missing.
#[cfg(unix)]
#[test]
fn a_material_file_that_does_not_read_says_why() {
    let env = Env::new();
    let folder = env
        .core
        .library_3d_materials(None)
        .expect("materials")
        .folder;
    let file = set().tier_files(Tier::Nook).next().expect("a file");
    let path = std::path::Path::new(&folder).join(file.path);
    std::fs::create_dir_all(path.parent().expect("a folder")).expect("folder");
    // A link to itself: each open of it fails.
    std::os::unix::fs::symlink(&path, &path).expect("link");
    let m = env.core.library_3d_materials(Some("nook")).expect("state");
    assert!(
        matches!(m.download, DictionaryState::Failed { .. }),
        "{:?}",
        m.download
    );
}

/// If the app folder is gone, the state of the materials says so.
#[test]
fn materials_in_an_app_folder_that_is_gone_say_why() {
    let env = Env::new();
    std::fs::rename(&env.paths.app_support, env.dir.path().join("away")).expect("move");
    let m = env.core.library_3d_materials(Some("nook")).expect("state");
    assert_eq!(
        m.download,
        DictionaryState::Failed {
            message: ryn_api::fault::Fault::FolderGone.message()
        }
    );
}

/// Settings that do not read: the removal fails with the fault, and keeps the materials and
/// the yes. Else the next start would find the yes without the materials.
#[test]
fn a_removal_with_settings_that_do_not_read_changes_nothing() {
    let env = Env::new();
    let folder = env
        .core
        .library_3d_materials(None)
        .expect("materials")
        .folder;
    put(&folder, set().tier_files(Tier::Nook).take(1));
    let mut settings = env.core.library_3d_settings().expect("settings");
    settings.materials = true;
    env.core.set_library_3d_settings(&settings).expect("save");
    let file = env.paths.app_support.join("settings.json");
    let kept = std::fs::read(&file).expect("settings");
    std::fs::remove_file(&file).expect("remove");
    std::fs::create_dir(&file).expect("a folder in its place");
    let error = env.core.remove_library_3d_materials().unwrap_err();
    assert_eq!(error.message, ryn_api::fault::Fault::DiskError.message());
    assert!(std::path::Path::new(&folder).exists());
    std::fs::remove_dir(&file).expect("the folder goes");
    std::fs::write(&file, kept).expect("settings back");
    assert!(env.core.library_3d_materials(None).expect("after").accepted);
}
