#![no_main]

use std::fs;
use std::fs::OpenOptions;

use libfuzzer_sys::fuzz_target;
use ryn_kindle::KindleDevice;
use ryn_kindle::vocab::VOCAB_DB;

fuzz_target!(|data: &[u8]| {
    let mount = std::env::temp_dir()
        .join(format!("ryn-fuzz-{}-vocab_read_words", std::process::id()))
        .join("Kindle");
    if fs::create_dir_all(mount.join("documents")).is_err()
        || fs::create_dir_all(mount.join("system/vocabulary")).is_err()
    {
        return;
    }
    let db = mount.join(VOCAB_DB);
    // A side file of an earlier run would change how SQLite reads this database.
    for suffix in ["-wal", "-shm", "-journal"] {
        let mut name = db.clone().into_os_string();
        name.push(suffix);
        if fs::metadata(&name).is_ok() {
            let _ = OpenOptions::new().write(true).truncate(true).open(&name);
        }
    }
    if fs::write(&db, data).is_err() {
        return;
    }
    let Some(device) = KindleDevice::at(&mount) else {
        return;
    };
    if let Ok(Some(words)) = device.read_words() {
        for word in &words {
            assert!(!word.text.is_empty());
            assert_eq!(word.text.trim(), word.text);
        }
    }
});
