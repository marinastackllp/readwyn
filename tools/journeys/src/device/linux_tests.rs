use super::*;

#[test]
fn a_usb_disk_has_the_address_of_its_scsi_host_and_another_disk_is_none() {
    let usb = "/sys/devices/pci0000:00/0000:00:01.0/0000:01:00.6/usb2/2-4/2-4:1.0/host7/target7:0:0/7:0:0:0/block/sdb";
    assert_eq!(
        usb_disk("sdb", usb),
        Some(Disk {
            name: "sdb".into(),
            address: Address {
                host: 7,
                channel: 0,
                target: 0,
                lun: 0
            }
        })
    );
    let root = "/sys/devices/pci0000:00/0000:00:01.1/0000:02:00.0/virtio2/host0/target0:0:0/0:0:0:1/block/sda";
    assert_eq!(usb_disk("sda", root), None);
    assert_eq!(usb_disk("loop0", "/sys/devices/virtual/block/loop0"), None);
}

#[test]
fn the_mounts_of_a_disk_are_its_own_and_those_of_its_partitions() {
    let mountinfo = "\
29 1 8:2 / / rw,relatime shared:1 - ext4 /dev/sda2 rw
511 30 8:16 / /media/ubuntu/KOBOeReader rw,nosuid shared:280 - vfat /dev/sdb rw,uid=1000
512 30 8:49 / /media/ubuntu/My\\040Kindle rw,nosuid shared:281 - vfat /dev/sdd1 rw,uid=1000
513 30 8:176 / /media/ubuntu/Other rw shared:282 - vfat /dev/sdb10x rw
";
    assert_eq!(
        mounts_in(mountinfo, "sdb"),
        [Mount {
            source: "/dev/sdb".into(),
            target: "/media/ubuntu/KOBOeReader".into()
        }]
    );
    assert_eq!(
        mounts_in(mountinfo, "sdd"),
        [Mount {
            source: "/dev/sdd1".into(),
            target: "/media/ubuntu/My Kindle".into()
        }]
    );
    assert!(mounts_in(mountinfo, "sda").len() == 1);
    assert!(mounts_in(mountinfo, "sdc").is_empty());
}

#[test]
fn only_a_folder_of_a_mount_root_is_where_the_app_looks() {
    assert!(in_mount_roots(Path::new("/media/ubuntu/Kindle")));
    assert!(in_mount_roots(Path::new("/run/media/ubuntu/Kindle")));
    assert!(!in_mount_roots(Path::new("/tmp/ryn-journeys-device")));
    assert!(!in_mount_roots(Path::new("/media/ubuntu")));
}

#[test]
fn only_the_disk_that_the_host_plugs_in_is_staged() {
    // The values that the desktop VM showed on 2026-12-18, padded as the kernel pads them.
    assert!(staged(
        "QEMU    ",
        "QEMU HARDDISK   ",
        "QEMU USB HARDDRIVE\n"
    ));
    // A real Kobo and a real Kindle on USB are never touched.
    assert!(!staged("Kobo    ", "eReader-4.45.23", "eReader"));
    assert!(!staged("Kindle  ", "Internal Storage", "Amazon Kindle"));
    // A QEMU disk that is not the USB drive of the host (another product).
    assert!(!staged("QEMU    ", "QEMU HARDDISK   ", "Another USB drive"));
}

#[test]
fn only_a_named_virtual_machine_is_a_vm() {
    assert!(is_vm("kvm\n"));
    assert!(!is_vm("none\n"));
    assert!(!is_vm(""));
}

/// A fake `/sys` under `root` with the USB disk `name` at the SCSI address `address`: its
/// folder `block/<name>` links to the folder of the disk below the USB device, as the
/// kernel links it.
fn fake_usb_disk(root: &Path, name: &str, address: &str, values: [&str; 3]) {
    let [vendor, model, product] = values;
    let host = address.split(':').next().unwrap();
    let usb = root.join(format!("devices/pci0000:00/0000:00:1d.0/usb2/2-{host}"));
    let disk = usb.join(format!(
        "2-{host}:1.0/host{host}/target{host}:0:0/{address}/block/{name}"
    ));
    std::fs::create_dir_all(disk.join("device")).unwrap();
    std::fs::write(usb.join("product"), format!("{product}\n")).unwrap();
    std::fs::write(disk.join("device/vendor"), vendor).unwrap();
    std::fs::write(disk.join("device/model"), model).unwrap();
    std::fs::create_dir_all(root.join("block")).unwrap();
    std::os::unix::fs::symlink(&disk, root.join("block").join(name)).unwrap();
}

#[test]
fn of_a_qemu_disk_a_kobo_and_a_kindle_only_the_qemu_disk_is_staged() {
    let sys = tempfile::tempdir().unwrap();
    let root = sys.path();
    fake_usb_disk(
        root,
        "sdb",
        "7:0:0:0",
        ["QEMU    ", "QEMU HARDDISK   ", "QEMU USB HARDDRIVE"],
    );
    fake_usb_disk(
        root,
        "sdc",
        "8:0:0:0",
        ["Kobo    ", "eReader-4.45.23", "eReader"],
    );
    fake_usb_disk(
        root,
        "sdd",
        "9:0:0:0",
        ["Kindle  ", "Internal Storage", "Amazon Kindle"],
    );
    let disks = staged_disks(&root.join("block")).unwrap();
    let names: Vec<&str> = disks.iter().map(|d| d.name.as_str()).collect();
    assert_eq!(names, ["sdb"]);
    assert_eq!(
        disks[0].address,
        Address {
            host: 7,
            channel: 0,
            target: 0,
            lun: 0
        }
    );
}

/// The plug-back of the fault E scans the address of the e-reader and ends well only if
/// the address has a disk again: a scan that finds no disk fails, so a teardown keeps the
/// state and the leftovers name the e-reader that is out.
#[test]
fn the_plug_back_script_fails_unless_the_address_has_a_disk_again() {
    let sys = tempfile::tempdir().unwrap();
    let host = sys.path().join("class/scsi_host/host7");
    std::fs::create_dir_all(&host).unwrap();
    let address = Address {
        host: 7,
        channel: 0,
        target: 0,
        lun: 0,
    };
    let run = |script: &str| {
        std::process::Command::new("/bin/sh")
            .args(["-c", script])
            .status()
            .unwrap()
            .success()
    };
    let script = scan_script_in(sys.path(), address, 3);
    assert!(!run(&script), "a scan without a disk ended well");
    assert_eq!(
        std::fs::read_to_string(host.join("scan")).unwrap(),
        "0 0 0\n"
    );
    std::fs::create_dir_all(
        sys.path()
            .join("class/scsi_device/7:0:0:0/device/block/sdb"),
    )
    .unwrap();
    assert!(run(&script), "a scan with the disk back failed");
    assert!(scan_script(address).contains("/sys/class/scsi_host/host7/scan"));
}
