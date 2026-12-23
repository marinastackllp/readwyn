//! A change of the list of libraries whose save fails: the call gives the error, and the list
//! in memory stays as the file has it.

#[path = "../support/mod.rs"]
mod support;

use std::fs;

use ryn_api::ApiResult;
use ryn_api::calls::*;
use ryn_api::fault::Fault;
use support::Env;

fn names(env: &Env) -> Vec<String> {
    let libraries = env.core.libraries().unwrap();
    libraries.into_iter().map(|l| l.name).collect()
}

/// `change` while the app folder takes no new file, so that no file of it is replaced. `None`
/// for the superuser, who writes every folder.
#[cfg(unix)]
fn without_a_save<T>(env: &Env, change: impl FnOnce() -> ApiResult<T>) -> Option<ApiResult<T>> {
    use std::os::unix::fs::PermissionsExt as _;
    let app = &env.paths.app_support;
    fs::set_permissions(app, fs::Permissions::from_mode(0o500)).unwrap();
    let writable = fs::write(app.join("probe"), b"").is_ok();
    let result = change();
    fs::set_permissions(app, fs::Permissions::from_mode(0o700)).unwrap();
    (!writable).then_some(result)
}

#[cfg(unix)]
#[test]
fn a_new_library_whose_list_does_not_save_leaves_nothing() {
    let env = Env::new();
    env.core.create_library("Kids").unwrap();
    let folder = env.paths.libraries_root.join("New");
    let Some(result) = without_a_save(&env, || env.core.create_library("New")) else {
        ryn_test_rules::skip("the test runs as the superuser, who writes every folder");
        return;
    };
    assert_eq!(result.unwrap_err().message, Fault::NoAccess.message());
    assert_eq!(names(&env), ["Kids"]);
    assert!(!folder.exists(), "the folder of the new library stayed");
    assert_eq!(env.core.create_library("New").unwrap().data_folder, folder);
}

#[cfg(unix)]
#[test]
fn an_import_whose_new_library_does_not_save_leaves_nothing() {
    let env = Env::new();
    env.core.create_library("Kids").unwrap();
    let source = env.calibre_library();
    let folders = || fs::read_dir(&env.paths.libraries_root).unwrap().count();
    let import = || env.core.import_calibre(Some(source.clone()));
    let Some(result) = without_a_save(&env, import) else {
        ryn_test_rules::skip("the test runs as the superuser, who writes every folder");
        return;
    };
    assert_eq!(result.unwrap_err().message, Fault::NoAccess.message());
    assert_eq!(names(&env), ["Kids"]);
    assert_eq!(folders(), 1);
    assert_eq!(import().unwrap().books_imported, 8);
}

/// Puts a folder in place of the list, so that no save replaces it.
fn block_the_list(env: &Env) {
    let list = env.paths.registry_file();
    fs::remove_file(&list).unwrap();
    fs::create_dir_all(list.join("in the way")).unwrap();
}

/// A list on the disk that does not read can name the new library: its folder stays, because
/// a list that names a library without its folder shows a library that does not open.
#[test]
fn a_new_library_keeps_its_folder_if_the_list_on_the_disk_does_not_read() {
    let env = Env::new();
    env.core.create_library("Kids").unwrap();
    block_the_list(&env);
    env.core.create_library("New").unwrap_err();
    assert_eq!(names(&env), ["Kids"]);
    assert!(env.paths.libraries_root.join("New").exists());
}

#[test]
fn a_rename_that_does_not_save_keeps_the_name() {
    let env = Env::new();
    let kids = env.core.create_library("Kids").unwrap().id;
    block_the_list(&env);
    env.core.rename_library(&kids, "Family").unwrap_err();
    assert_eq!(names(&env), ["Kids"]);
    fs::remove_dir_all(env.paths.registry_file()).unwrap();
    env.core.create_library("Family").unwrap();
    assert_eq!(names(&env), ["Kids", "Family"]);
}
