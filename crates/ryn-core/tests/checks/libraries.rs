#[path = "../support/mod.rs"]
mod support;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use ryn_api::calls::*;
use ryn_api::{BookId, BookQuery, ErrorKind, LibraryId};
use support::Env;

fn snapshot(dir: &Path) -> BTreeMap<PathBuf, (Vec<u8>, SystemTime)> {
    let mut map = BTreeMap::new();
    let mut stack = vec![dir.to_owned()];
    while let Some(d) = stack.pop() {
        for entry in fs::read_dir(&d).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                let modified = fs::metadata(&path).unwrap().modified().unwrap();
                map.insert(path.clone(), (fs::read(&path).unwrap(), modified));
            }
        }
    }
    map
}

#[test]
fn the_app_starts_without_libraries() {
    let env = Env::new();
    assert!(env.core.libraries().unwrap().is_empty());
}

#[test]
fn each_library_has_its_own_data_folder() {
    let mut env = Env::new();
    let main = env.core.create_library("Main").unwrap();
    let tamil = env.core.create_library("Tamil Books").unwrap();
    env.core.rename_library(&main.id, "Fiction").unwrap();
    let again = env.core.create_library("Main").unwrap();
    assert_ne!(main.data_folder, tamil.data_folder);
    assert_ne!(main.data_folder, again.data_folder);
    assert_ne!(main.id, again.id);
    assert!(main.data_folder.join("library.json").is_file());
    env.restart();
    let names: Vec<String> = env
        .core
        .libraries()
        .unwrap()
        .into_iter()
        .map(|l| l.name)
        .collect();
    assert_eq!(names, ["Fiction", "Tamil Books", "Main"]);
    assert!(env.core.create_library("  ").is_err());
}

#[test]
fn two_libraries_never_have_the_same_name_in_any_case() {
    let env = Env::new();
    let mine = env.core.create_library("My library").unwrap();
    for name in ["my library", " MY LIBRARY ", "My library", "", "   "] {
        assert_eq!(
            env.core.create_library(name).unwrap_err().kind,
            ErrorKind::Invalid,
            "{name:?}"
        );
    }
    let comics = env.core.create_library("Comics").unwrap();
    assert_eq!(
        env.core
            .rename_library(&comics.id, "my Library")
            .unwrap_err()
            .kind,
        ErrorKind::Invalid
    );
    assert_eq!(
        env.core
            .rename_library(&mine.id, "my Library")
            .unwrap()
            .name,
        "my Library"
    );
    let names: Vec<String> = env
        .core
        .libraries()
        .unwrap()
        .into_iter()
        .map(|l| l.name)
        .collect();
    assert_eq!(names, ["my Library", "Comics"]);
}

#[test]
fn the_server_starts_with_one_empty_library_named_my_library() {
    let mut env = Env::new();
    let first = env.core.ensure_a_library().unwrap();
    let libraries = env.core.libraries().unwrap();
    assert_eq!(libraries.len(), 1);
    assert_eq!(libraries[0].name, "My library");
    assert_eq!(first, Some(libraries[0].clone()));
    assert_eq!(env.core.library_stats(&libraries[0].id).unwrap().books, 0);
    assert_eq!(env.core.ensure_a_library().unwrap(), None);
    env.restart();
    assert_eq!(env.core.ensure_a_library().unwrap(), None);
    assert_eq!(env.core.libraries().unwrap().len(), 1);
}

#[test]
fn a_library_is_renamed_and_keeps_its_data_folder() {
    let mut env = Env::new();
    let main = env.core.create_library("Main").unwrap();
    let version = env.core.version(None).unwrap();
    let renamed = env
        .core
        .rename_library(&main.id, "  Fiction archive ")
        .unwrap();
    assert_eq!(renamed.name, "Fiction archive");
    assert_eq!(renamed.id, main.id);
    assert_eq!(renamed.data_folder, main.data_folder);
    assert_ne!(env.core.version(None).unwrap(), version);
    assert_eq!(
        env.core.rename_library(&main.id, " ").unwrap_err().kind,
        ErrorKind::Invalid
    );
    assert_eq!(
        env.core
            .rename_library(&LibraryId("nope".into()), "X")
            .unwrap_err()
            .kind,
        ErrorKind::NotFound
    );
    env.restart();
    assert_eq!(env.core.libraries().unwrap(), [renamed]);
}

fn size_of(dir: &Path) -> u64 {
    let mut size = 0;
    let mut stack = vec![dir.to_owned()];
    while let Some(d) = stack.pop() {
        for entry in fs::read_dir(&d).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                size += fs::metadata(&path).unwrap().len();
            }
        }
    }
    size
}

#[test]
fn the_stats_of_a_library_give_its_books_its_size_and_what_compaction_frees() {
    let env = Env::new();
    let lib = env.imported();
    let data = env.core.libraries().unwrap()[0].data_folder.clone();
    let books = env.core.list_books(&lib, &BookQuery::default()).unwrap();
    let stats = env.core.library_stats(&lib).unwrap();
    assert_eq!(stats.books as usize, books.len());
    assert_eq!(stats.size_bytes, size_of(&data));
    assert_eq!(stats.removed_books, 0);
    assert_eq!(stats.reclaimable_bytes, 0);
    assert_eq!(stats.compacted_at, None);
    assert_eq!(stats.volume, None);
    let detail = env.core.book(&lib, BookId(3)).unwrap();
    let files: u64 = detail.files.iter().map(|f| f.size).sum::<u64>()
        + detail
            .row
            .cover_path
            .as_ref()
            .map_or(0, |cover| fs::metadata(cover).unwrap().len());
    assert!(files > 0);
    env.core.remove_book(&lib, BookId(3)).unwrap();
    let stats = env.core.library_stats(&lib).unwrap();
    assert_eq!(stats.books as usize, books.len() - 1);
    assert_eq!(stats.removed_books, 1);
    assert_eq!(stats.reclaimable_bytes, files);
    env.core.compact(&lib).unwrap();
    let after = env.core.library_stats(&lib).unwrap();
    assert_eq!(after.removed_books, 0);
    assert_eq!(after.reclaimable_bytes, 0);
    assert!(after.compacted_at.is_some());
    assert_eq!(after.size_bytes, size_of(&data));
    assert!(after.size_bytes + files <= stats.size_bytes);
}

#[test]
fn import_uses_the_default_calibre_location_if_no_folder_is_selected() {
    let env = Env::new();
    env.calibre_library();
    assert_eq!(
        env.core.default_calibre_library(),
        env.home().join("Calibre Library")
    );
    let report = env.core.import_calibre(None).unwrap();
    assert_eq!(report.books_imported, 8);
    assert_eq!(report.library.name, "Calibre Library");
    assert_eq!(report.source, env.home().join("Calibre Library"));
    let books = env
        .core
        .list_books(&report.library.id, &BookQuery::default())
        .unwrap();
    assert_eq!(books.len(), 8);
}

#[test]
fn import_uses_the_selected_folder() {
    let env = Env::new();
    let source = env
        .dir
        .path()
        .join("elsewhere/Calibre Library - Tamil Books");
    ryn_fixtures::calibre::write_standard_library(&source);
    let report = env.core.import_calibre(Some(source.clone())).unwrap();
    assert_eq!(report.library.name, "Calibre Library - Tamil Books");
    assert_eq!(report.source, source);
}

#[test]
fn a_failed_import_leaves_no_library() {
    let env = Env::new();
    let empty = env.dir.path().join("not-a-library");
    fs::create_dir_all(&empty).unwrap();
    assert!(env.core.import_calibre(Some(empty)).is_err());
    assert!(env.core.import_calibre(None).is_err());
    assert!(env.core.libraries().unwrap().is_empty());
}

#[test]
fn libraries_do_not_share_books() {
    let env = Env::new();
    let imported = env.imported();
    let other = env.core.create_library("Other").unwrap();
    assert_eq!(
        env.core
            .list_books(&imported, &BookQuery::default())
            .unwrap()
            .len(),
        8
    );
    assert!(
        env.core
            .list_books(&other.id, &BookQuery::default())
            .unwrap()
            .is_empty()
    );
}

#[test]
fn the_cache_is_outside_the_data_folder() {
    let env = Env::new();
    let id = env.imported();
    let info = env.core.libraries().unwrap().remove(0);
    let cache = env.paths.cache_file(&id);
    assert!(cache.is_file());
    assert!(cache.starts_with(&env.paths.cache_root));
    assert!(!cache.starts_with(&info.data_folder));
    let mut top: Vec<String> = fs::read_dir(&info.data_folder)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    top.sort();
    assert_eq!(top, ["blobs", "library.json", "log"]);
}

#[test]
fn a_deleted_cache_is_rebuilt_at_the_next_start() {
    let mut env = Env::new();
    let id = env.imported();
    let before = env.core.list_books(&id, &BookQuery::default()).unwrap();
    env.restart();
    fs::remove_dir_all(&env.paths.cache_root).unwrap();
    assert_eq!(
        env.core.list_books(&id, &BookQuery::default()).unwrap(),
        before
    );
}

#[test]
fn a_restart_without_changes_writes_no_data_file() {
    let mut env = Env::new();
    let id = env.imported();
    let info = env.core.libraries().unwrap().remove(0);
    env.restart();
    let before = snapshot(&info.data_folder);
    let registry = fs::read(env.paths.registry_file()).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(20));
    env.restart();
    env.core.list_books(&id, &BookQuery::default()).unwrap();
    env.core.facets(&id).unwrap();
    env.restart();
    assert_eq!(snapshot(&info.data_folder), before);
    assert_eq!(fs::read(env.paths.registry_file()).unwrap(), registry);
}

#[test]
fn the_stats_say_whether_a_library_ever_had_a_book() {
    let env = Env::new();
    let fresh = env.core.create_library("Fresh").unwrap();
    assert!(!env.core.library_stats(&fresh.id).unwrap().had_books);
    let lib = env.imported();
    assert!(env.core.library_stats(&lib).unwrap().had_books);
    for row in env.core.list_books(&lib, &BookQuery::default()).unwrap() {
        env.core.remove_book(&lib, row.id).unwrap();
    }
    env.core.compact(&lib).unwrap();
    let stats = env.core.library_stats(&lib).unwrap();
    assert_eq!((stats.books, stats.removed_books), (0, 0));
    assert!(stats.had_books);
}

#[test]
fn an_import_from_a_folder_with_the_name_of_a_library_takes_a_free_name() {
    let env = Env::new();
    let first = env.core.create_library("My library").unwrap();
    let source = env.dir.path().join("elsewhere/my LIBRARY");
    ryn_fixtures::calibre::write_standard_library(&source);
    let report = env.core.import_calibre(Some(source)).unwrap();
    assert_eq!(report.library.name, "my LIBRARY 2");
    assert_ne!(report.library.id, first.id);
    assert_eq!(report.books_imported, 8);
    assert!(
        env.core
            .list_books(&first.id, &BookQuery::default())
            .unwrap()
            .is_empty()
    );
}

#[test]
fn an_import_names_its_library_without_the_hidden_characters_of_the_folder() {
    let env = Env::new();
    let source = env
        .dir
        .path()
        .join("elsewhere/Calibre \u{200B}Library \u{2066}\u{202E}exe.yrarbil");
    ryn_fixtures::calibre::write_standard_library(&source);
    let report = env.core.import_calibre(Some(source)).unwrap();
    assert_eq!(report.library.name, "Calibre Library exe.yrarbil");
}

#[test]
fn imports_of_one_folder_at_once_each_take_a_free_name() {
    let env = Env::new();
    let source = env.dir.path().join("elsewhere/Calibre Library");
    ryn_fixtures::calibre::write_standard_library(&source);
    let start = std::sync::Barrier::new(6);
    let names: Vec<String> = std::thread::scope(|scope| {
        let imports: Vec<_> = (0..6)
            .map(|_| {
                scope.spawn(|| {
                    start.wait();
                    env.core
                        .import_calibre(Some(source.clone()))
                        .map(|r| r.library.name)
                })
            })
            .collect();
        imports
            .into_iter()
            .map(|import| import.join().unwrap().unwrap())
            .collect()
    });
    let mut unique = names.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), 6, "{names:?}");
}

fn names(env: &Env) -> Vec<String> {
    env.core
        .libraries()
        .unwrap()
        .into_iter()
        .map(|l| l.name)
        .collect()
}

#[test]
fn a_deleted_library_leaves_the_list_and_its_files_go() {
    let mut env = Env::new();
    let id = env.imported();
    let other = env.core.create_library("Other").unwrap();
    env.core.compact(&id).unwrap();
    let info = env.core.libraries().unwrap().remove(0);
    let cache = env.paths.cache_root.join(&id.0);
    let light = env.paths.light_cache().join(&id.0).join("day");
    fs::create_dir_all(&light).unwrap();
    fs::write(light.join("light-1.bin"), b"light").unwrap();
    assert!(cache.is_dir());
    let version = env.core.version(None).unwrap();

    env.core.delete_library(&id).unwrap();

    assert_eq!(env.core.libraries().unwrap(), std::slice::from_ref(&other));
    assert!(!info.data_folder.exists());
    assert!(!cache.exists());
    assert!(!env.paths.light_cache().join(&id.0).exists());
    assert_ne!(env.core.version(None).unwrap(), version);
    assert_eq!(
        env.core
            .list_books(&id, &BookQuery::default())
            .unwrap_err()
            .kind,
        ErrorKind::NotFound
    );
    let registry = fs::read_to_string(env.paths.registry_file()).unwrap();
    assert!(!registry.contains(&id.0), "{registry}");
    env.restart();
    assert_eq!(env.core.libraries().unwrap(), [other]);
    env.core.create_library(&info.name).unwrap();
}

#[test]
fn the_last_library_and_a_library_with_a_running_job_stay() {
    let env = Env::new();
    let lib = env.imported();
    assert_eq!(
        env.core.delete_library(&lib).unwrap_err().kind,
        ErrorKind::Invalid
    );
    let other = env.core.create_library("Other").unwrap();
    env.core.remove_book(&lib, BookId(3)).unwrap();
    env.core.hold_jobs(true);
    let job = env.core.start_compact(&lib).unwrap();
    assert_eq!(
        env.core.delete_library(&lib).unwrap_err().kind,
        ErrorKind::Invalid
    );
    env.core.stop_job(job.id).unwrap();
    env.core.hold_jobs(false);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    while env
        .core
        .jobs()
        .unwrap()
        .iter()
        .any(|j| j.id == job.id && j.state == ryn_api::JobState::Running)
    {
        assert!(
            std::time::Instant::now() < deadline,
            "the compaction did not stop"
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(names(&env), ["Calibre Library", "Other"]);
    env.core.delete_library(&lib).unwrap();
    assert_eq!(names(&env), ["Other"]);
    assert_eq!(
        env.core.delete_library(&other.id).unwrap_err().kind,
        ErrorKind::Invalid
    );
    assert_eq!(
        env.core
            .delete_library(&LibraryId("nope".into()))
            .unwrap_err()
            .kind,
        ErrorKind::NotFound
    );
}

#[test]
fn a_folder_of_another_library_stays_when_its_entry_is_deleted() {
    let env = Env::new();
    let main = env.core.create_library("Main").unwrap();
    env.core.create_library("Other").unwrap();
    let identity = main.data_folder.join("library.json");
    fs::write(&identity, br#"{"id":"someone-else","format":1}"#).unwrap();
    env.core.delete_library(&main.id).unwrap();
    assert_eq!(names(&env), ["Other"]);
    assert!(identity.is_file());
}

#[cfg(unix)]
fn moved_to_a_disk(env: &Env, folder: &Path) -> PathBuf {
    let disk = env.dir.path().canonicalize().unwrap().join("disk");
    fs::create_dir_all(&disk).unwrap();
    let real = disk.join("Moved");
    fs::rename(folder, &real).unwrap();
    std::os::unix::fs::symlink(&real, folder).unwrap();
    real
}

#[cfg(unix)]
#[test]
fn a_deleted_library_on_another_disk_leaves_no_books_there() {
    let mut env = Env::new();
    let id = env.imported();
    env.core.create_library("Other").unwrap();
    let folder = env.core.libraries().unwrap().remove(0).data_folder;
    env.core.close_all();
    let real = moved_to_a_disk(&env, &folder);
    let beside = real.with_file_name("beside.txt");
    fs::write(&beside, b"mine").unwrap();
    env.restart();
    assert_eq!(
        env.core
            .list_books(&id, &BookQuery::default())
            .unwrap()
            .len(),
        8
    );

    env.core.delete_library(&id).unwrap();

    assert_eq!(names(&env), ["Other"]);
    assert!(!real.exists(), "the books stay on the disk");
    assert!(folder.symlink_metadata().is_err(), "the link stays");
    assert!(beside.is_file());
}

#[cfg(unix)]
#[test]
fn a_deleted_library_on_a_disk_that_is_away_names_the_folder_that_stays() {
    let env = Env::new();
    let main = env.core.create_library("Main").unwrap();
    env.core.create_library("Other").unwrap();
    let real = moved_to_a_disk(&env, &main.data_folder);
    let disk = real.parent().unwrap();
    let away = disk.with_file_name("away");
    fs::rename(disk, &away).unwrap();
    let caches = [
        env.paths.cache_root.join(&main.id.0),
        env.paths.light_cache().join(&main.id.0),
    ];
    for cache in &caches {
        fs::create_dir_all(cache).unwrap();
    }

    let error = env.core.delete_library(&main.id).unwrap_err();

    assert_eq!(
        error.message,
        ryn_text::text!(
            "core-library-folder-stays",
            folder = real.display().to_string()
        )
    );
    assert_eq!(names(&env), ["Other"]);
    assert!(away.join("Moved/library.json").is_file());
    assert!(caches.iter().all(|cache| !cache.exists()));
}

/// `/proc/<pid>/mem` opens, and its read fails with a disk error.
#[cfg(target_os = "linux")]
#[test]
fn a_deleted_library_whose_folder_does_not_read_names_the_folder_that_stays() {
    let env = Env::new();
    let main = env.core.create_library("Main").unwrap();
    env.core.create_library("Other").unwrap();
    let identity = main.data_folder.join("library.json");
    fs::remove_file(&identity).unwrap();
    let memory = format!("/proc/{}/mem", std::process::id());
    std::os::unix::fs::symlink(memory, &identity).unwrap();

    let error = env.core.delete_library(&main.id).unwrap_err();

    assert_eq!(
        error.message,
        ryn_text::text!(
            "core-library-folder-stays",
            folder = main.data_folder.display().to_string()
        )
    );
    assert!(identity.symlink_metadata().is_ok());
}

#[test]
fn the_libraries_keep_the_order_that_the_user_sets() {
    let mut env = Env::new();
    let a = env.core.create_library("A").unwrap();
    let b = env.core.create_library("B").unwrap();
    let c = env.core.create_library("C").unwrap();
    let version = env.core.version(None).unwrap();
    env.core
        .set_library_order(&[c.id.clone(), a.id.clone()])
        .unwrap();
    assert_eq!(names(&env), ["C", "A", "B"]);
    assert_ne!(env.core.version(None).unwrap(), version);
    env.core
        .set_library_order(&[
            LibraryId("nope".into()),
            b.id.clone(),
            c.id.clone(),
            b.id.clone(),
        ])
        .unwrap();
    assert_eq!(names(&env), ["B", "C", "A"]);
    env.restart();
    assert_eq!(names(&env), ["B", "C", "A"]);
}

#[test]
fn a_library_of_a_newer_format_does_not_open() {
    let mut env = Env::new();
    let newer = env.core.create_library("Newer").unwrap();
    let current = env.core.create_library("Current").unwrap();
    let file = newer.data_folder.join("library.json");
    let mut identity: serde_json::Value =
        serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    identity["format"] = 2.into();
    fs::write(&file, serde_json::to_vec(&identity).unwrap()).unwrap();
    env.restart();
    let before = snapshot(&newer.data_folder);

    let error = env
        .core
        .list_books(&newer.id, &BookQuery::default())
        .unwrap_err();

    assert_eq!(error.message, ryn_text::text!("core-library-newer"));
    assert_eq!(snapshot(&newer.data_folder), before);
    env.core
        .list_books(&current.id, &BookQuery::default())
        .unwrap();
}

#[test]
fn a_library_that_does_not_read_stops_no_start() {
    let env = Env::new();
    let main = env.core.create_library("Main").unwrap();
    env.core.create_library("Comics").unwrap();
    let file = env.paths.registry_file();
    let mut list: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    let comics = list["libraries"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|entry| entry["name"] == "Comics")
        .unwrap();
    comics.as_object_mut().unwrap().remove("data_folder");
    let unread = comics.clone();
    fs::write(&file, serde_json::to_vec_pretty(&list).unwrap()).unwrap();

    let core = Env::core_with(&env.paths, &env.http, &env.secrets);
    let names: Vec<String> = core
        .libraries()
        .unwrap()
        .into_iter()
        .map(|l| l.name)
        .collect();
    assert_eq!(names, ["Main"]);
    assert_eq!(
        core.unread_libraries().unwrap(),
        [ryn_text::text!("core-library-unread", name = "Comics")]
    );
    core.rename_library(&main.id, "Main books").unwrap();
    core.create_library("Essays").unwrap();
    let after: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    let entries = after["libraries"].as_array().unwrap();
    assert_eq!(entries.len(), 3, "{after}");
    assert!(entries.contains(&unread), "{after}");
}

#[test]
fn the_data_folder_of_a_library_that_does_not_read_stays() {
    let env = Env::new();
    env.core.create_library("Main").unwrap();
    let comics = env.core.create_library("Comics").unwrap();
    let folder = env
        .core
        .libraries()
        .unwrap()
        .into_iter()
        .find(|l| l.id == comics.id)
        .unwrap()
        .data_folder;
    let identity = format!(
        r#"{{"id": "{}", "format": 1, "importing": true, "importer": 4294967295}}"#,
        comics.id.0
    );
    fs::write(folder.join("library.json"), identity).unwrap();
    fs::write(folder.join("book.txt"), b"kept").unwrap();
    let file = env.paths.registry_file();
    let mut list: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    for entry in list["libraries"].as_array_mut().unwrap() {
        if entry["name"] == "Comics" {
            entry.as_object_mut().unwrap().remove("name");
        }
    }
    fs::write(&file, serde_json::to_vec_pretty(&list).unwrap()).unwrap();

    let core = Env::core_with(&env.paths, &env.http, &env.secrets);
    assert_eq!(core.libraries().unwrap().len(), 1);
    assert_eq!(fs::read(folder.join("book.txt")).unwrap(), b"kept");
}
