use std::sync::{Arc, Mutex};

use crate::DeviceSync;
use crate::test_host::TestDeviceSyncHost;

#[test]
fn the_eject_of_a_kobo_takes_its_sd_card() {
    let dir = tempfile::tempdir().unwrap();
    let mut host = ryn_host::TestHost::new();
    host.paths.mount_roots = vec![dir.path().join("Volumes")];
    let kobo = host.paths.mount_roots[0].join("KOBOeReader");
    let card = host.paths.mount_roots[0].join("KOBO SD");
    ryn_fixtures::kobo::write_device(&kobo, &[]);
    ryn_fixtures::kobo::write_calibre_device_files(&card, "A", &[]);
    let host = TestDeviceSyncHost::new(host);
    let core = DeviceSync::new(&host);

    let ejected = Arc::new(Mutex::new(Vec::new()));
    let seen = ejected.clone();
    core.set_ejector(Box::new(move |mount, card| {
        seen.lock()
            .unwrap()
            .push((mount.to_owned(), card.map(|card| card.to_owned())));
        Ok(())
    }));
    core.eject(&kobo).unwrap();
    assert_eq!(*ejected.lock().unwrap(), [(kobo, Some(card))]);
}
