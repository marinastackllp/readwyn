use super::*;

#[test]
fn a_volume_holds_the_whole_image_in_whole_mib() {
    assert_eq!(volume_mib(1 << 20), 1);
    assert_eq!(volume_mib((1 << 20) + 1), 2);
    assert_eq!(volume_mib(1_457_520_640), 1390);
}

#[test]
fn the_clone_is_named_by_the_test_vm() {
    assert_eq!(
        clone_name(&KOBO, "readwyn-win-test-1"),
        "readwyn-win-test-1-kobo"
    );
}

#[test]
fn the_write_finds_the_empty_disk_of_the_volume_size_and_takes_it_offline() {
    let script = write_script(r"C:\work\kindle.img.gz", 1_457_520_640, false);
    assert!(script.contains("$_.Size -eq 1457520640"));
    assert!(script.contains("-IsOffline $true"));
    assert!(script.contains(r"'C:\work\kindle.img.gz'"));
    assert!(script.contains("if ($total -ne 1457520640)"));
}

/// The MBR in front of an image without a partition table: one FAT32 partition (LBA) from
/// the first MiB over the sectors of the image, and the signature of a boot sector.
#[test]
fn the_mbr_holds_one_fat32_partition_over_the_image() {
    let bytes = 29_036_052_480u64;
    let mbr = mbr_sector(bytes);
    assert_eq!(mbr.len(), 512);
    assert_eq!(&mbr[510..512], &[0x55, 0xAA]);
    let entry = &mbr[446..462];
    assert_eq!(entry[0], 0x00, "not active");
    assert_eq!(entry[4], 0x0C, "FAT32 with LBA");
    let first = u32::from_le_bytes([entry[8], entry[9], entry[10], entry[11]]);
    let count = u32::from_le_bytes([entry[12], entry[13], entry[14], entry[15]]);
    assert_eq!(first, 2048, "the first MiB");
    assert_eq!(u64::from(count), bytes.div_ceil(512));
    // The other three entries are empty.
    assert!(mbr[462..510].iter().all(|b| *b == 0));
    assert!(mbr[..446].iter().all(|b| *b == 0));
}

/// The Kobo image has no partition table, and Windows mounts nothing of it: its volume
/// gets an MBR and one more MiB. The Kindle image has its own MBR.
#[test]
fn only_an_image_without_a_partition_table_gets_one() {
    assert_eq!(volume_mib_of(&KOBO, 1 << 20), 2);
    assert_eq!(volume_mib_of(&KINDLE, 1 << 20), 1);
    let script = write_script(r"C:\work\kobo.img.gz", 1 << 20, true);
    assert!(script.contains("$_.Size -eq 2097152"));
    assert!(script.contains("$out.Seek(1048576"));
    let plain = write_script(r"C:\work\kindle.img.gz", 1 << 20, false);
    assert!(!plain.contains("Seek"));
}
