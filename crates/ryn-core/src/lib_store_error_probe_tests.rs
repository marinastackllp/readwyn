//! The probe of an unclear error of a library step (`docs/storage.md`, "The probe of a
//! fault"): the open of a store makes the cache folder of the library, so a cache folder
//! that is not there yet is no folder that is gone.

use std::path::Path;
use std::sync::Arc;

use ryn_api::calls::*;
use ryn_api::fault::Fault;

use crate::Core;

fn core(home: &Path) -> Core {
    let http = Arc::new(ryn_http::FakeHttp::new());
    Core::new(
        crate::config::Paths::for_home(home),
        crate::Services {
            clock: Arc::new(ryn_store::SystemClock),
            secrets: Arc::new(crate::MemorySecrets::default()),
            http: http.clone(),
            metadata_sources: crate::default_metadata_sources(http.clone(), None),
            sync_services: crate::default_sync_services(
                http,
                ryn_sync::DeveloperKey {
                    key: "k".into(),
                    secret: "s".into(),
                },
            ),
            dictionaries: ryn_dict::Dictionaries::default(),
            speaker: Arc::new(ryn_speech::Silent),
        },
    )
    .unwrap()
}

/// A disk error at the first open of a library whose cache folder is not made yet stays a
/// disk error: the probe does not read the missing cache folder as a folder that is gone.
#[test]
fn a_cache_folder_that_is_not_made_yet_is_no_folder_that_is_gone() {
    let home = tempfile::tempdir().unwrap();
    let core = core(home.path());
    let id = core.create_library("Shelf").unwrap().id;
    core.close_all();
    let cache_folder = core.paths.cache_file(&id).parent().unwrap().to_owned();
    if cache_folder.exists() {
        std::fs::remove_dir_all(&cache_folder).unwrap();
    }
    // The first open of any library made the cache root.
    std::fs::create_dir_all(&core.paths.cache_root).unwrap();
    let data_folder = core.library(&id).unwrap().data_folder;
    let refined = core.refine_store_error(&id, &data_folder, Fault::DiskError.error());
    assert_eq!(refined.message, Fault::DiskError.message());
}

/// A cache root that is gone (the user removed the cache of the app) is a folder that is
/// gone.
#[test]
fn a_cache_root_that_is_gone_is_a_folder_that_is_gone() {
    let home = tempfile::tempdir().unwrap();
    let core = core(home.path());
    let id = core.create_library("Shelf").unwrap().id;
    // The library opens: its store makes the cache root, and the core sees it.
    core.list_books(&id, &ryn_api::BookQuery::default())
        .unwrap();
    core.close_all();
    std::fs::remove_dir_all(&core.paths.cache_root).unwrap();
    let data_folder = core.library(&id).unwrap().data_folder;
    let refined = core.refine_store_error(&id, &data_folder, Fault::DiskError.error());
    assert_eq!(refined.message, Fault::FolderGone.message());
}

/// A data folder that is gone still gives `fault-folder-gone`.
#[test]
fn a_data_folder_that_is_gone_is_a_folder_that_is_gone() {
    let home = tempfile::tempdir().unwrap();
    let core = core(home.path());
    let id = core.create_library("Shelf").unwrap().id;
    core.close_all();
    let data_folder = core.library(&id).unwrap().data_folder;
    let away = home.path().join("away");
    std::fs::rename(&data_folder, &away).unwrap();
    let refined = core.refine_store_error(&id, &data_folder, Fault::DiskError.error());
    assert_eq!(refined.message, Fault::FolderGone.message());
}

/// A cache root that this process never saw (the app starts after the user removed the
/// cache of the app) is no folder that is gone: the open makes it. A disk error stays a disk
/// error.
#[test]
fn a_cache_root_that_was_never_there_is_no_folder_that_is_gone() {
    let home = tempfile::tempdir().unwrap();
    let id = {
        let core = core(home.path());
        core.create_library("Shelf").unwrap().id
    };
    let paths = crate::config::Paths::for_home(home.path());
    if paths.cache_root.exists() {
        std::fs::remove_dir_all(&paths.cache_root).unwrap();
    }
    let core = core(home.path());
    let data_folder = core.library(&id).unwrap().data_folder;
    let refined = core.refine_store_error(&id, &data_folder, Fault::DiskError.error());
    assert_eq!(refined.message, Fault::DiskError.message());
}
