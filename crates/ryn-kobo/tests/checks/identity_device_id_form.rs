use std::fs;

use ryn_device::identity::{DEVICE_ID_FILE, read_device_id, write_device_id_at};

const ID: &str = "6f1d2c3a-8b4e-4f5a-9c7d-0e1f2a3b4c5d";

#[test]
fn mut_an_id_needs_the_uuid_groups_and_hex_digits() {
    let dir = tempfile::tempdir().unwrap();
    let mount = dir.path();
    assert!(write_device_id_at(mount, "6f1d2c3a8b4e").is_err());
    assert!(write_device_id_at(mount, "6f1d2c3a-8b4e-4f5a-9c7d").is_err());
    assert!(write_device_id_at(mount, "zzzzzzzz-zzzz-zzzz-zzzz-zzzzzzzzzzzz").is_err());
    fs::create_dir_all(mount.join(".readwyn")).unwrap();
    for text in [
        "6f1d2c3a8b4e\n",
        "6f1d2c3a-8b4e-4f5a-9c7d\n",
        "zzzzzzzz-zzzz-zzzz-zzzz-zzzzzzzzzzzz\n",
    ] {
        fs::write(mount.join(DEVICE_ID_FILE), text).unwrap();
        assert_eq!(read_device_id(mount), None, "{text:?}");
    }
    fs::write(mount.join(DEVICE_ID_FILE), format!("{ID}\n")).unwrap();
    assert_eq!(read_device_id(mount).as_deref(), Some(ID));
}
