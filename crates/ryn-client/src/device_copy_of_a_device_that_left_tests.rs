use super::*;

#[test]
fn a_copy_of_a_device_that_left_gives_the_message_of_the_fault() {
    let dir = tempfile::tempdir().unwrap();
    let mount = dir.path().join("media").join("KOBOeReader");
    let error = match DeviceCopy::make(
        &mount,
        &dir.path().join("Device copies"),
        &dir.path().join("kobo-backups"),
    ) {
        Ok(_) => panic!("a copy of a device that left"),
        Err(error) => error,
    };
    assert_eq!(error.message, Fault::DeviceGone.message());
}
