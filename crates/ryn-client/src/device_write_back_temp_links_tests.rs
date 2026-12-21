use super::*;

#[cfg(unix)]
#[test]
fn a_link_at_the_temporary_name_does_not_lead_the_write_out() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("Kindle");
    fs::create_dir_all(mount.join("system")).unwrap();
    let outside = base.path().join("outside-collections");
    // The temporary name of each write is new (`ryn_device::files::temp_file_of`, with the
    // ID of the process and a unique part), and the write makes it with `create_new`, so no
    // link can wait at it. The link here is at a fixed name: the write neither follows it
    // nor needs it.
    let temp = mount.join("system/.collections.json.readwyn-part");
    std::os::unix::fs::symlink(&outside, &temp).unwrap();
    let staged = base.path().join("staged.json");
    fs::write(&staged, b"{\"Zoo Shelf@en-US\":{\"items\":[]}}").unwrap();
    let changes = vec![("system/collections.json".to_owned(), Some(staged))];
    let unchanged = place_files(&mount, changes).unwrap();
    assert!(unchanged.is_empty());
    assert!(fs::symlink_metadata(&outside).is_err());
    let file = mount.join("system/collections.json");
    assert!(fs::symlink_metadata(&file).unwrap().is_file());
    assert!(fs::read_to_string(&file).unwrap().contains("Zoo Shelf"));
}

#[cfg(unix)]
#[test]
fn a_path_through_a_link_of_the_device_is_left_out() {
    let base = tempfile::tempdir().unwrap();
    let mount = base.path().join("Kindle");
    fs::create_dir_all(&mount).unwrap();
    let elsewhere = base.path().join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    std::os::unix::fs::symlink(&elsewhere, mount.join("system")).unwrap();
    let staged = base.path().join("staged.json");
    fs::write(&staged, b"{}").unwrap();
    let changes = vec![("system/collections.json".to_owned(), Some(staged))];
    place_files(&mount, changes).unwrap();
    assert!(!elsewhere.join("collections.json").exists());
}
