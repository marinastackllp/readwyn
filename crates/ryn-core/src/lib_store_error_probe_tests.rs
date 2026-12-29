use ryn_api::calls::*;
use ryn_api::fault::Fault;

use crate::test_support::core;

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
    std::fs::create_dir_all(&core.paths.cache_root).unwrap();
    let data_folder = core.library(&id).unwrap().data_folder;
    let refined = core.refine_store_error(&id, &data_folder, Fault::DiskError.error());
    assert_eq!(refined.message, Fault::DiskError.message());
}

#[test]
fn a_cache_root_that_is_gone_is_a_folder_that_is_gone() {
    let home = tempfile::tempdir().unwrap();
    let core = core(home.path());
    let id = core.create_library("Shelf").unwrap().id;
    core.list_books(&id, &ryn_api::BookQuery::default())
        .unwrap();
    core.close_all();
    std::fs::remove_dir_all(&core.paths.cache_root).unwrap();
    let data_folder = core.library(&id).unwrap().data_folder;
    let refined = core.refine_store_error(&id, &data_folder, Fault::DiskError.error());
    assert_eq!(refined.message, Fault::FolderGone.message());
}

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
