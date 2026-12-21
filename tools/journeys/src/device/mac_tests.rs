use super::*;

const INFO: &str = "framework       : 671.140.2
driver          : 671.140.2
================================================
image-path      : /Users/admin/journeys-images/run/other.img
image-type      : raw read/write
/dev/disk5\t\t/Volumes/Other
================================================
image-path      : /Users/admin/journeys-images/run/kindle-classic.img
image-type      : raw read/write
writeable       : TRUE
/dev/disk4\tFDisk_partition_scheme\t
/dev/disk4s1\tWindows_FAT_32\t/Volumes/Kindle
";

#[test]
fn the_attached_copy_has_its_whole_disk_and_the_mount_of_its_volume() {
    let copy = Path::new("/Users/admin/journeys-images/run/kindle-classic.img");
    assert_eq!(
        attached_in(INFO, copy),
        Some(Attached {
            disk: "/dev/disk4".into(),
            mounts: vec![("/dev/disk4s1".into(), "/Volumes/Kindle".into())],
        })
    );
    let other = Path::new("/Users/admin/journeys-images/run/other.img");
    assert_eq!(
        attached_in(INFO, other),
        Some(Attached {
            disk: "/dev/disk5".into(),
            mounts: vec![("/dev/disk5".into(), "/Volumes/Other".into())],
        })
    );
    assert_eq!(
        attached_in(INFO, Path::new("/Users/admin/journeys-images/run/x.img")),
        None
    );
}
