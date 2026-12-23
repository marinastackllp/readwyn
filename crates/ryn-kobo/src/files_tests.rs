use super::*;

#[test]
fn each_path_is_in_the_folder_of_the_firmware() {
    assert_eq!(DATABASE, format!("{FOLDER}/{DATABASE_NAME}"));
    assert_eq!(DATABASE_WAL, format!("{FOLDER}/{DATABASE_WAL_NAME}"));
    assert_eq!(DATABASE_WAL_NAME, format!("{DATABASE_NAME}-wal"));
    assert_eq!(
        DATABASE_JOURNALS,
        [
            DATABASE_WAL,
            &format!("{DATABASE}-shm"),
            &format!("{DATABASE}-journal")
        ]
    );
    for (path, name) in DATABASE_CHANGES {
        assert_eq!(path, format!("{FOLDER}/{name}"));
    }
    for path in [VERSION, DICTIONARIES] {
        assert!(path.starts_with(&format!("{FOLDER}/")), "{path}");
    }
}

#[test]
fn the_probe_of_a_fault_of_the_e_reader_tries_the_database() {
    assert!(ryn_device::files::SYNCED_FILES.contains(&DATABASE));
}
