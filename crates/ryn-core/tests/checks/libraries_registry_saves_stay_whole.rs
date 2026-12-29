use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use ryn_api::{LibraryId, LibraryInfo};
use ryn_core::config::{Paths, Registry};

fn registry(prefix: &str, count: usize) -> Registry {
    Registry {
        libraries: (0..count)
            .map(|i| LibraryInfo {
                id: LibraryId(format!("{prefix}-{i:04}")),
                name: format!("Library {prefix} number {i} with a long name to make the file long"),
                data_folder: PathBuf::from(format!("/tmp/readwyn/{prefix}/{i}")),
            })
            .collect(),
        ..Registry::default()
    }
}

#[test]
fn sec_concurrent_registry_saves_never_leave_a_torn_file() {
    const SAVES: usize = 40;
    let home = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(home.path());
    std::fs::create_dir_all(&paths.app_support).unwrap();
    registry("seed", 3).save(&paths).expect("the first save");

    let writers = AtomicUsize::new(2);
    std::thread::scope(|scope| {
        for (writer, long, short) in [("one", 40, 1), ("two", 25, 2)] {
            let (paths, writers) = (&paths, &writers);
            scope.spawn(move || {
                let saves = [registry(writer, long), registry(writer, short)];
                let failed = (0..SAVES).find_map(|turn| saves[turn % 2].save(paths).err());
                writers.fetch_sub(1, Ordering::Release);
                assert!(failed.is_none(), "a save beside another save: {failed:?}");
            });
        }
        while writers.load(Ordering::Acquire) > 0 {
            Registry::load(&paths).expect("libraries.json is whole while two saves run");
        }
    });
    Registry::load(&paths).expect("libraries.json is whole after the saves");
}
