use std::sync::{Arc, Mutex};

use crate::DeviceSync;
use crate::test_host::TestDeviceSyncHost;

#[test]
fn an_eject_takes_only_the_volume_of_its_e_reader_and_its_card() {
    let dir = tempfile::tempdir().unwrap();
    let mut host = ryn_host::TestHost::new();
    host.paths.mount_roots = vec![dir.path().join("Volumes")];
    let kobo = host.paths.mount_roots[0].join("KOBOeReader");
    let card = host.paths.mount_roots[0].join("KOBO SD");
    let kindle = host.paths.mount_roots[0].join("Kindle");
    ryn_fixtures::kindle::write_kindle(&kindle, &[]);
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
    core.eject(&kindle).unwrap();
    core.eject(&kobo).unwrap();
    assert_eq!(
        *ejected.lock().unwrap(),
        [(kindle, None), (kobo, Some(card))]
    );
}
