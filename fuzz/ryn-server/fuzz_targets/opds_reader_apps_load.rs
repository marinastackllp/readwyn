#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_api::Timestamp;
use ryn_server::opds::apps::ReaderAppStore;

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
        let _ = store.sign_in(&app.user, "wrong-password", Timestamp(0));
    }
    let _ = store.sign_in("reader", "", Timestamp(i64::MAX));
});
