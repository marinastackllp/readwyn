#![no_main]

use libfuzzer_sys::fuzz_target;
use ryn_kobo::KoboDevice;

// Input: the bytes of the device database `.kobo/KoboReader.sqlite`. The target reads the
// books of the collections that the user made (`KoboDevice::read_collections`). The
// device folder is one folder in the temporary folder, overwritten on each run and never
// deleted.
fuzz_target!(|data: &[u8]| {
    let mount = std::env::temp_dir().join(format!(
        "ryn-kobo-fuzz-{}-position_read_collections",
        std::process::id()
    ));
    let kobo = mount.join(".kobo");
    if std::fs::create_dir_all(&kobo).is_err() {
        return;
    }
    let database = kobo.join("KoboReader.sqlite");
    // Empty side files, so that a `-wal` or `-journal` of an earlier run does not change
    // this run.
    for side in [
        "KoboReader.sqlite-wal",
        "KoboReader.sqlite-shm",
        "KoboReader.sqlite-journal",
    ] {
        let _ = std::fs::write(kobo.join(side), b"");
    }
    if std::fs::write(&database, data).is_err() {
        return;
    }
    let device = KoboDevice {
        mount,
        name: "KOBOeReader".to_owned(),
        card: None,
    };
    let _ = device.read_collections();
});
