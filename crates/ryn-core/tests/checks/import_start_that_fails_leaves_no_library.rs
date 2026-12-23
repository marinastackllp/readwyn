#[path = "../support/mod.rs"]
mod support;

use ryn_api::ImportInto;
use ryn_api::calls::*;
use support::Env;

#[test]
fn an_import_job_whose_new_library_does_not_open_leaves_no_library() {
    let env = Env::new();
    let source = env.calibre_library();
    let caches = env.paths.cache_root.clone();
    let _ = std::fs::remove_dir_all(&caches);
    std::fs::create_dir_all(caches.parent().unwrap()).unwrap();
    std::fs::write(&caches, b"no folder").unwrap();
    let into = ImportInto::NewLibrary("Calibre".into());

    let result = env.core.start_import(Some(source.clone()), &into, &[]);

    assert!(result.is_err(), "the import started: {result:?}");
    let left = env.core.libraries().unwrap();
    assert!(
        left.is_empty(),
        "the failed import left its library: {left:?}"
    );
    let folders = std::fs::read_dir(&env.paths.libraries_root)
        .unwrap()
        .count();
    assert_eq!(folders, 0, "the failed import left a folder");

    std::fs::remove_file(&caches).unwrap();
    let job = env.core.start_import(Some(source), &into, &[]).unwrap();
    let libraries = env.core.libraries().unwrap();
    assert_eq!(libraries.len(), 1);
    assert_eq!(libraries[0].id, job.library);
    assert_eq!(libraries[0].name, "Calibre");
}

#[test]
fn an_import_job_that_does_not_start_keeps_a_library_of_the_user() {
    let env = Env::new();
    let source = env.calibre_library();
    let mine = env.core.ensure_a_library().unwrap().unwrap();
    let into = ImportInto::Library(mine.id.clone());
    env.core.hold_jobs(true);
    env.core
        .start_import(Some(source.clone()), &into, &[])
        .unwrap();

    let result = env.core.start_import(Some(source), &into, &[]);
    env.core.hold_jobs(false);

    assert!(result.is_err(), "a second import started: {result:?}");
    let libraries = env.core.libraries().unwrap();
    assert_eq!(libraries.len(), 1);
    assert_eq!(libraries[0].id, mine.id);
    assert!(mine.data_folder.join("library.json").is_file());
}
