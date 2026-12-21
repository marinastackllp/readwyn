use super::*;

#[cfg(target_os = "macos")]
#[test]
fn a_folder_under_volumes_names_its_volume() {
    assert_eq!(
        volume_of_real(Path::new("/Volumes/Shelf/Readwyn/Fiction archive")),
        Some("Shelf".to_owned())
    );
    assert_eq!(
        volume_of_real(Path::new(
            "/Users/sid/Library/Application Support/readwyn/Libraries/Home"
        )),
        None
    );
    assert_eq!(volume_of_real(Path::new("/Volumes")), None);
    assert_eq!(volume_of_real(Path::new("Volumes/Shelf")), None);
}

#[cfg(target_os = "linux")]
#[test]
fn a_folder_under_a_removable_mount_point_names_its_volume() {
    assert_eq!(
        volume_of_real(Path::new("/media/sid/Shelf/Readwyn/Fiction archive")),
        Some("Shelf".to_owned())
    );
    assert_eq!(
        volume_of_real(Path::new("/run/media/sid/KOBOeReader")),
        Some("KOBOeReader".to_owned())
    );
    assert_eq!(
        volume_of_real(Path::new("/home/sid/.local/share/readwyn/Libraries/Home")),
        None
    );
    assert_eq!(volume_of_real(Path::new("/media/sid")), None);
    assert_eq!(volume_of_real(Path::new("/Volumes/Shelf")), None);
}

#[test]
fn a_link_to_the_start_up_disk_is_not_another_volume() {
    let dir = tempfile::tempdir().unwrap();
    // The temporary folder is on the start-up disk.
    assert_eq!(volume_of(dir.path()), None);
}
