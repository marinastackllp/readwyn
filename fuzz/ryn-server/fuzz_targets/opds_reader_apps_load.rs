#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_api::Timestamp;
use ryn_server::opds::apps::ReaderAppStore;

// Input: the bytes of `reader-apps.json` of the app folder. The target writes them to one
// temporary file, which it overwrites on each run and never deletes.
fuzz_target!(|data: &[u8]| {
    let path =
        std::env::temp_dir().join(format!("opds_reader_apps_load-{}.json", std::process::id()));
    if std::fs::write(&path, data).is_err() {
        return;
    }
    let Ok(mut store) = ReaderAppStore::load(&path) else {
        return;
    };
    let apps = store.list();
    for app in &apps {
        // A wrong password never signs in, so the store does not write the file.
        let _ = store.sign_in(&app.user, "wrong-password", Timestamp(0));
    }
    let _ = store.sign_in("reader", "", Timestamp(i64::MAX));
});
