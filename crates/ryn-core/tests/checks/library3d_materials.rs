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

fn put<'a>(folder: &str, files: impl Iterator<Item = &'a MaterialFile>) {
    for f in files {
        let path = std::path::Path::new(folder).join(f.path);
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("folder");
        std::fs::write(&path, vec![0u8; f.size as usize]).expect("file");
        std::fs::write(format!("{}.sha256", path.display()), f.sha256).expect("note");
    }
}

fn say_yes(env: &Env) {
    ryn_host::config::Settings::update(&env.paths, |stored| {
        stored.library_3d.materials = true;
        Ok(())
    })
    .expect("the yes");
}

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
    say_yes(&env);
    assert!(env.core.library_3d_materials(None).expect("before").kept > 0);
    env.core.remove_library_3d_materials().expect("remove");
    let m = env.core.library_3d_materials(Some("nook")).expect("after");
    assert_eq!(m.kept, 0);
    assert!(!m.accepted);
    assert!(!std::path::Path::new(&folder).exists());
}

#[test]
fn a_save_of_an_old_copy_of_the_settings_does_not_change_the_yes() {
    let env = Env::new();
    let mut before_the_yes = env.core.library_3d_settings().expect("settings");
    say_yes(&env);
    let mut with_the_yes = env.core.library_3d_settings().expect("settings");
    env.core.remove_library_3d_materials().expect("remove");
    with_the_yes.look_speed = 0.004;
    env.core
        .set_library_3d_settings(&with_the_yes)
        .expect("save");
    let accepted = || {
        let materials = env.core.library_3d_materials(None).expect("materials");
        materials.accepted
    };
    assert!(!accepted(), "the next visit asks again");
    let look_speed = || env.core.library_3d_settings().expect("settings").look_speed;
    assert_eq!(look_speed(), 0.004);

    say_yes(&env);
    before_the_yes.look_speed = 0.003;
    env.core
        .set_library_3d_settings(&before_the_yes)
        .expect("save");
    assert!(accepted(), "the next visit does not ask again");
    assert_eq!(look_speed(), 0.003);
}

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

#[test]
fn the_start_deletes_the_materials_that_a_stopped_removal_renamed() {
    let mut env = Env::new();
    let stopped = env.paths.app_support.join(".3D Library.2147483000-1.tmp");
    std::fs::create_dir_all(stopped.join("nook")).expect("folder");
    std::fs::write(stopped.join("nook").join("a.bin"), b"a").expect("file");
    env.restart();
    assert!(!stopped.exists());
}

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
    std::os::unix::fs::symlink(&path, &path).expect("link");
    let m = env.core.library_3d_materials(Some("nook")).expect("state");
    assert!(
        matches!(m.download, DictionaryState::Failed { .. }),
        "{:?}",
        m.download
    );
}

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

#[test]
fn a_removal_with_settings_that_do_not_read_changes_nothing() {
    let env = Env::new();
    let folder = env
        .core
        .library_3d_materials(None)
        .expect("materials")
        .folder;
    put(&folder, set().tier_files(Tier::Nook).take(1));
    say_yes(&env);
    let file = env.paths.app_support.join("settings.json");
    let kept = std::fs::read(&file).expect("settings");
    std::fs::remove_file(&file).expect("remove");
    std::fs::create_dir(&file).expect("a folder in its place");
    let error = env.core.remove_library_3d_materials().unwrap_err();
    // Windows refuses a folder that a program opens as a file with "Access is denied".
    let fault = if cfg!(windows) {
        ryn_api::fault::Fault::NoAccess
    } else {
        ryn_api::fault::Fault::DiskError
    };
    assert_eq!(error.message, fault.message());
    assert!(std::path::Path::new(&folder).exists());
    std::fs::remove_dir(&file).expect("the folder goes");
    std::fs::write(&file, kept).expect("settings back");
    assert!(env.core.library_3d_materials(None).expect("after").accepted);
}
