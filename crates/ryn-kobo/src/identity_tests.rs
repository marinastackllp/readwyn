use super::*;
use ryn_device::identity::DEVICE_ID_FILE;
use ryn_fixtures::kobo::write_device;
use std::fs;

const ID: &str = "6f1d2c3a-8b4e-4f5a-9c7d-0e1f2a3b4c5d";

fn device() -> (tempfile::TempDir, KoboDevice) {
    let root = tempfile::tempdir().unwrap();
    write_device(&root.path().join("KOBOeReader"), &[]);
    let device = crate::detect(root.path()).remove(0);
    (root, device)
}

#[test]
fn a_device_without_the_file_has_no_id_and_reading_writes_nothing() {
    let (_root, device) = device();
    assert_eq!(device.device_id(), None);
    assert!(!device.mount.join(".readwyn").exists());
}

#[test]
fn the_id_is_written_once_and_reads_back() {
    let (_root, device) = device();
    device.write_device_id(ID).unwrap();
    assert_eq!(device.device_id().as_deref(), Some(ID));
    assert_eq!(
        fs::read_to_string(device.mount.join(DEVICE_ID_FILE)).unwrap(),
        format!("{ID}\n")
    );
    let names: Vec<String> = fs::read_dir(device.mount.join(".readwyn"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["device-id"]);
    assert_eq!(device_key(ID), format!("kobo:{ID}"));
}

#[test]
fn only_a_uuid_is_an_id() {
    let (_root, device) = device();
    fs::create_dir_all(device.mount.join(".readwyn")).unwrap();
    for bad in [
        "../../etc",
        "not an id",
        "6f1d2c3a8b4e",
        "6f1d2c3a-8b4e-4f5a-9c7d",
        "zzzzzzzz-zzzz-zzzz-zzzz-zzzzzzzzzzzz",
    ] {
        assert!(device.write_device_id(bad).is_err(), "{bad}");
        fs::write(device.mount.join(DEVICE_ID_FILE), format!("{bad}\n")).unwrap();
        assert_eq!(device.device_id(), None, "{bad}");
    }
    fs::write(
        device.mount.join(DEVICE_ID_FILE),
        ID.to_ascii_uppercase() + "\r\n",
    )
    .unwrap();
    assert_eq!(device.device_id().as_deref(), Some(ID));
}

#[cfg(unix)]
#[test]
fn a_link_a_long_file_or_a_linked_folder_is_no_id() {
    let (root, device) = device();
    let folder = device.mount.join(".readwyn");
    fs::create_dir_all(&folder).unwrap();
    let outside = root.path().join("outside-id");
    fs::write(&outside, format!("{ID}\n")).unwrap();
    std::os::unix::fs::symlink(&outside, device.mount.join(DEVICE_ID_FILE)).unwrap();
    assert_eq!(device.device_id(), None);
    fs::remove_file(device.mount.join(DEVICE_ID_FILE)).unwrap();
    fs::write(
        device.mount.join(DEVICE_ID_FILE),
        format!("{ID}{}\n", " ".repeat(64)),
    )
    .unwrap();
    assert_eq!(device.device_id(), None);
    fs::remove_file(device.mount.join(DEVICE_ID_FILE)).unwrap();
    fs::remove_dir(&folder).unwrap();
    let elsewhere = root.path().join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    fs::write(elsewhere.join("device-id"), format!("{ID}\n")).unwrap();
    std::os::unix::fs::symlink(&elsewhere, &folder).unwrap();
    assert_eq!(device.device_id(), None);
    let other = "11111111-2222-4333-8444-555555555555";
    assert!(device.write_device_id(other).is_err());
    assert_eq!(
        fs::read_to_string(elsewhere.join("device-id")).unwrap(),
        format!("{ID}\n")
    );
    assert!(!elsewhere.join(".device-id.partial").exists());
}

#[cfg(unix)]
#[test]
fn a_link_at_a_temporary_name_is_never_followed() {
    let (root, device) = device();
    fs::create_dir_all(device.mount.join(".readwyn")).unwrap();
    let victim = root.path().join("victim");
    fs::write(&victim, b"keep").unwrap();
    for name in [".device-id.partial", ".device-id.99999999-1a.tmp"] {
        std::os::unix::fs::symlink(&victim, device.mount.join(".readwyn").join(name)).unwrap();
    }
    device.write_device_id(ID).unwrap();
    assert_eq!(fs::read(&victim).unwrap(), b"keep");
    assert_eq!(device.device_id().as_deref(), Some(ID));
    assert!(
        !fs::symlink_metadata(device.mount.join(DEVICE_ID_FILE))
            .unwrap()
            .file_type()
            .is_symlink()
    );
}
