//! Two changes of `settings.json` at the same time keep both changes: each change loads,
//! changes, and saves the file under the lock of the settings ([`Settings::update`]).

use super::*;

/// Two threads that each add 40 languages to the closed offers at the same time: the file
/// keeps all 80. A load and a save without a lock lose the changes of the other thread.
#[test]
fn two_changes_of_the_settings_at_the_same_time_keep_both() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    fs::create_dir_all(&paths.app_support).unwrap();
    let threads: Vec<_> = ["a", "b"]
        .into_iter()
        .map(|name| {
            let paths = paths.clone();
            std::thread::spawn(move || {
                for i in 0..40 {
                    Settings::update(&paths, |stored| {
                        stored.language_offers_closed.push(format!("{name}{i}"));
                        Ok(())
                    })
                    .unwrap();
                }
            })
        })
        .collect();
    for thread in threads {
        thread.join().unwrap();
    }
    let mut closed = Settings::load(&paths).language_offers_closed;
    closed.sort();
    let mut expected: Vec<String> = (0..40)
        .flat_map(|i| [format!("a{i}"), format!("b{i}")])
        .collect();
    expected.sort();
    assert_eq!(closed, expected);
}

/// A change waits while another process (the app or the background server) holds the lock
/// of the settings, and then changes the file that the other process saved.
#[test]
fn a_change_waits_for_the_lock_of_another_process() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    fs::create_dir_all(&paths.app_support).unwrap();
    // The other process: its own open file of the lock, so its own lock.
    let other = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(settings_lock_path(&paths))
        .unwrap();
    other.lock().unwrap();
    let thread = {
        let paths = paths.clone();
        std::thread::spawn(move || {
            Settings::update(&paths, |s| {
                s.language_offers_closed.push("de".into());
                Ok(())
            })
        })
    };
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert!(
        !thread.is_finished(),
        "the change did not wait for the lock"
    );
    // The other process saves its change, then lets the lock go.
    let mut theirs = Settings::load(&paths);
    theirs.language_offers_closed.push("fr".into());
    theirs.save(&paths, &[]).unwrap();
    other.unlock().unwrap();
    thread.join().unwrap().unwrap();
    assert_eq!(Settings::load(&paths).language_offers_closed, ["fr", "de"]);
}

/// A change that changes nothing writes nothing, also when the file does not read: the
/// step gives no error, as before the lock.
#[test]
fn a_change_that_changes_nothing_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    fs::create_dir_all(paths.settings_file()).unwrap();
    Settings::update(&paths, |_| Ok(())).unwrap();
    assert!(paths.settings_file().is_dir());
}

/// A change that fails saves nothing.
#[test]
fn a_change_that_fails_saves_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    fs::create_dir_all(&paths.app_support).unwrap();
    let error = Settings::update(&paths, |s| -> ApiResult<()> {
        s.language_offers_closed.push("de".into());
        Err(ApiError::other("no"))
    })
    .unwrap_err();
    assert_eq!(error.message, "no");
    assert!(!paths.settings_file().exists());
}

/// A call that sets a group of settings (the options of the e-readers) and changes no value
/// of it sets the group as the user sees it: each value goes into the file, also a value
/// that this version read in place of a value of a newer version. A key of a newer version
/// in the group stays (`crate::kept_json`).
#[test]
fn a_set_of_the_value_read_in_place_of_a_newer_value_goes_into_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    fs::create_dir_all(&paths.app_support).unwrap();
    let newer = serde_json::json!({
        "device": {
            "convert_to_kepub": false,
            "merge": true,
            "kindle_content_type": "kfx",
            "future": 1
        }
    });
    fs::write(paths.settings_file(), serde_json::to_vec(&newer).unwrap()).unwrap();
    let options = Settings::read(&paths).unwrap().device;
    assert_eq!(
        options.kindle_content_type,
        ryn_api::KindleContentType::Ebok
    );

    // As `set_device_options` sets them.
    Settings::update_set(&paths, &["/device".to_owned()], |settings| {
        settings.device = options;
        Ok(())
    })
    .unwrap();

    let file: serde_json::Value =
        serde_json::from_slice(&fs::read(paths.settings_file()).unwrap()).unwrap();
    assert_eq!(file["device"]["kindle_content_type"], "ebok", "{file}");
    assert_eq!(file["device"]["convert_to_kepub"], false, "{file}");
    assert_eq!(file["device"]["future"], 1, "{file}");
}

/// A call that sets a group of settings and changes one value of it sets only that value:
/// a value of a newer version beside it stays, also if this version read another value in
/// its place. The UI sends the whole group for a change of one value.
#[test]
fn a_change_of_one_value_of_a_group_keeps_a_newer_value_beside_it() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::for_home(dir.path());
    fs::create_dir_all(&paths.app_support).unwrap();
    let newer = serde_json::json!({
        "device": {"convert_to_kepub": false, "kindle_content_type": "kfx"}
    });
    fs::write(paths.settings_file(), serde_json::to_vec(&newer).unwrap()).unwrap();
    let mut options = Settings::read(&paths).unwrap().device;
    options.convert_to_kepub = true;

    Settings::update_set(&paths, &["/device".to_owned()], |settings| {
        settings.device = options;
        Ok(())
    })
    .unwrap();

    let file: serde_json::Value =
        serde_json::from_slice(&fs::read(paths.settings_file()).unwrap()).unwrap();
    assert_eq!(file["device"]["convert_to_kepub"], true, "{file}");
    assert_eq!(file["device"]["kindle_content_type"], "kfx", "{file}");
}
