use super::*;

fn store() -> (tempfile::TempDir, ReaderAppStore) {
    let dir = tempfile::tempdir().unwrap();
    let store = ReaderAppStore::load(&dir.path().join("reader-apps.json")).unwrap();
    (dir, store)
}

#[test]
fn a_new_reader_app_signs_in_with_its_password_only() {
    let (dir, mut store) = store();
    let (app, password) = store
        .add("Kindle Scribe KOReader", false, Timestamp(1))
        .unwrap();
    assert_eq!(app.user, "kindle-scribe-koreader");
    assert!(!app.currently_reading);
    assert!(store.sign_in(&app.user, &password, Timestamp(2)).is_some());
    assert!(store.sign_in(&app.user, "wrong", Timestamp(3)).is_none());
    assert!(store.sign_in("someone", &password, Timestamp(4)).is_none());
    let text = fs::read_to_string(dir.path().join("reader-apps.json")).unwrap();
    assert!(!text.contains(&password), "{text}");
    let mut again = ReaderAppStore::load(&dir.path().join("reader-apps.json")).unwrap();
    assert!(again.sign_in(&app.user, &password, Timestamp(5)).is_some());
}

#[test]
fn a_password_has_four_groups_of_characters_that_do_not_look_alike() {
    for _ in 0..200 {
        let password = new_password();
        assert_eq!(password.len(), 19, "{password}");
        let groups: Vec<&str> = password.split('-').collect();
        assert_eq!(groups.len(), 4, "{password}");
        for group in groups {
            assert_eq!(group.len(), 4);
            assert!(
                group
                    .chars()
                    .all(|c| matches!(c, 'a'..='z' | '2'..='9') && !"ilo".contains(c)),
                "{password}"
            );
        }
    }
    assert_ne!(new_password(), new_password());
}

#[test]
fn removal_stops_a_reader_app_at_once() {
    let (_dir, mut store) = store();
    let (app, password) = store.add("Boox", false, Timestamp(1)).unwrap();
    store.remove(&app.id).unwrap();
    assert!(store.sign_in(&app.user, &password, Timestamp(2)).is_none());
    assert!(store.list().is_empty());
    assert!(store.remove(&app.id).is_err());
}

#[test]
fn each_reader_app_gets_its_own_user_name() {
    let (_dir, mut store) = store();
    let (a, _) = store.add("Boox Note Air", false, Timestamp(1)).unwrap();
    let (b, _) = store.add("Boox note-air", true, Timestamp(2)).unwrap();
    let (c, _) = store.add("பொன்னியின்", false, Timestamp(3)).unwrap();
    assert_eq!(a.user, "boox-note-air");
    assert_eq!(b.user, "boox-note-air-2");
    assert_eq!(c.user, "reader");
    assert!(b.currently_reading);
    assert_eq!(
        user_name("A very long name of a reader app on a tablet"),
        "a-very-long-name-of-a"
    );
    assert_eq!(
        user_name("Supercalifragilisticexpialidocious"),
        "supercalifragilisticexpi"
    );
    assert!(store.add("  ", false, Timestamp(4)).is_err());
}

#[test]
fn a_sign_in_notes_the_time_of_the_connection() {
    let (dir, mut store) = store();
    let (app, password) = store.add("Thorium", false, Timestamp(1)).unwrap();
    let path = dir.path().join("reader-apps.json");
    let after_a_restart = || ReaderAppStore::load(&path).unwrap().list()[0].last_connected;
    for (signs_in, saved) in [(5_000, 5_000), (64_999, 5_000), (65_000, 65_000)] {
        store
            .sign_in(&app.user, &password, Timestamp(signs_in))
            .unwrap();
        assert_eq!(store.list()[0].last_connected, Some(Timestamp(signs_in)));
        assert_eq!(after_a_restart(), Some(Timestamp(saved)), "{signs_in}");
    }
}

#[test]
fn a_rewrite_of_reader_apps_json_keeps_the_keys_of_a_newer_version() {
    let (dir, mut store) = store();
    let path = dir.path().join("reader-apps.json");
    let (app, _) = store.add("Reader", false, Timestamp(1)).unwrap();
    let mut file: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    file["future"] = serde_json::json!(1);
    file["apps"][0]["future"] = serde_json::json!(2);
    fs::write(&path, serde_json::to_vec(&file).unwrap()).unwrap();
    let mut store = ReaderAppStore::load(&path).unwrap();
    store.set_currently_reading(&app.id, true).unwrap();
    store.add("Other reader", false, Timestamp(2)).unwrap();
    let file: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(file["future"], 1, "{file}");
    assert_eq!(file["apps"][0]["future"], 2, "{file}");
    assert_eq!(file["apps"][0]["currently_reading"], true, "{file}");
    assert_eq!(file["apps"].as_array().unwrap().len(), 2, "{file}");
}

fn with_failed_writes<T>(folder: &Path, change: impl FnOnce() -> T) -> T {
    let away = folder.with_extension("away");
    fs::rename(folder, &away).unwrap();
    let result = change();
    fs::rename(&away, folder).unwrap();
    result
}

fn store_in_a_folder() -> (tempfile::TempDir, PathBuf, ReaderAppStore) {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("app");
    fs::create_dir(&folder).unwrap();
    let store = ReaderAppStore::load(&folder.join("reader-apps.json")).unwrap();
    (dir, folder, store)
}

#[test]
fn sec_a_removal_that_was_not_saved_keeps_the_row_and_a_retry_saves_it() {
    let (_dir, folder, mut store) = store_in_a_folder();
    let (app, password) = store.add("Boox", false, Timestamp(1)).unwrap();
    let removed = with_failed_writes(&folder, || store.remove(&app.id));
    assert!(removed.is_err());
    assert_eq!(store.list(), std::slice::from_ref(&app));

    store.remove(&app.id).unwrap();
    assert!(store.list().is_empty());
    let mut again = ReaderAppStore::load(&folder.join("reader-apps.json")).unwrap();
    assert!(again.list().is_empty());
    assert!(again.sign_in(&app.user, &password, Timestamp(2)).is_none());
}

#[test]
fn sec_a_change_of_currently_reading_that_was_not_saved_does_not_show() {
    let (_dir, folder, mut store) = store_in_a_folder();
    let (app, _) = store.add("Boox", true, Timestamp(1)).unwrap();
    let changed = with_failed_writes(&folder, || store.set_currently_reading(&app.id, false));
    assert!(changed.is_err());
    assert!(store.list()[0].currently_reading);

    store.set_currently_reading(&app.id, false).unwrap();
    let again = ReaderAppStore::load(&folder.join("reader-apps.json")).unwrap();
    assert!(!again.list()[0].currently_reading);
}

#[test]
fn a_reader_app_that_was_not_saved_is_not_in_the_list() {
    let (_dir, folder, mut store) = store_in_a_folder();
    let added = with_failed_writes(&folder, || store.add("Boox", false, Timestamp(1)));
    assert!(added.is_err());
    assert_eq!(store.list(), []);

    let (app, _) = store.add("Boox", false, Timestamp(2)).unwrap();
    assert_eq!(app.user, "boox");
    assert_eq!(store.list(), [app]);
}
