use std::path::Path;

use super::mount_source;

const MOUNTINFO: &str = "\
22 1 252:1 / / rw,relatime shared:1 - ext4 /dev/vda1 rw
24 22 0:5 / /dev rw,nosuid shared:2 - devtmpfs udev rw,size=4000000k
31 22 252:15 / /boot/efi rw,relatime shared:3 - vfat /dev/vda15 rw,fmask=0077
512 22 8:17 / /media/admin/Kindle rw,nosuid,nodev,relatime shared:280 - vfat /dev/sdb1 rw,uid=1000,gid=1000
513 22 8:33 / /media/admin/KOBO\\040eReader rw,nosuid,nodev,relatime shared:281 master:4 - vfat /dev/sdc1 rw,uid=1000
";

#[test]
fn the_source_of_a_mount_point_is_its_device() {
    let at = |name: &str| Path::new("/media").join("admin").join(name);
    let kindle = at("Kindle");
    let point = kindle.display();
    let with = |line: &[u8]| [MOUNTINFO.as_bytes(), line].concat();
    let table = with(b"");
    let stacked =
        with(format!("600 512 8:49 / {point} rw,relatime - vfat /dev/sdd1 rw\n").as_bytes());
    let not_utf_8 = with(b"514 22 252:1 /x /mnt/caf\xe9 rw,relatime - ext4 /dev/vda1 rw\n");
    let no_separator = format!("512 22 8:17 / {point} rw vfat /dev/sdb1 rw\n").into_bytes();
    for (case, mountinfo, mount, source) in [
        ("a mount point", &table, &kindle, Some("/dev/sdb1")),
        (
            "a space, which the kernel writes in octal",
            &table,
            &at("KOBO eReader"),
            Some("/dev/sdc1"),
        ),
        ("a folder above", &table, &at(""), None),
        ("a folder below", &table, &kindle.join("documents"), None),
        (
            "two mounts on one point",
            &stacked,
            &kindle,
            Some("/dev/sdd1"),
        ),
        (
            "another mount not in UTF-8",
            &not_utf_8,
            &kindle,
            Some("/dev/sdb1"),
        ),
        ("a line without the separator", &no_separator, &kindle, None),
        ("no mounts", &Vec::new(), &kindle, None),
    ] {
        let found = mount_source(mountinfo, mount);
        assert_eq!(found.as_deref(), source, "{case}");
    }
}

#[test]
fn a_busy_device_of_udisks_says_that_another_program_uses_it() {
    let busy = super::Failure::Failed(
        "Error unmounting /dev/sdb: GDBus.Error:org.freedesktop.UDisks2.Error.DeviceBusy: \
         Error unmounting /dev/sdb: target is busy"
            .to_owned(),
    );
    assert!(busy.is_busy());
    assert_eq!(busy.error().message, ryn_text::text!("core-device-in-use"));
    let complete = Some(ryn_api::ErrorMark::SaysWhatFailed);
    assert_eq!(busy.error().mark, complete);
    let other = super::Failure::Failed("Error looking up object for device".to_owned());
    assert!(!other.is_busy());
    assert_eq!(
        other.error().message,
        ryn_text::text!("core-device-not-ejected")
    );
    assert_eq!(other.error().mark, complete);
    assert!(!super::Failure::NotStarted("udisksctl: not found".to_owned()).is_busy());
}

#[test]
fn a_busy_unmount_tries_again_for_about_ten_seconds() {
    let unmount = ["unmount", "/dev/sdb"];
    let (result, calls) = eject_calls(KOBO_WITH_CARD, Path::new(""), None, Some(unmount));
    assert_eq!(
        result.unwrap_err().message,
        ryn_text::text!("core-device-in-use")
    );
    assert!(calls.iter().all(|call| call == &unmount), "{calls:?}");
    let pauses = super::UNMOUNT_PAUSE * (calls.len() as u32 - 1);
    assert_eq!(pauses, std::time::Duration::from_secs(10));
}

#[test]
fn a_busy_refusal_of_disk_arbitration_says_that_another_program_uses_it() {
    for status in [super::DA_RETURN_BUSY, super::DA_UNIX_EBUSY] {
        let busy = super::Failure::Refused { status, text: None };
        assert!(busy.is_busy());
        assert_eq!(busy.error().message, ryn_text::text!("core-device-in-use"));
    }
    let refused = super::Failure::Refused {
        status: 0xF8DA_0008_u32 as i32,
        text: None,
    };
    assert!(!refused.is_busy());
    assert_eq!(
        refused.error().message,
        ryn_text::text!("core-device-not-ejected")
    );
    let with_text = super::Failure::Refused {
        status: 0xF8DA_000C_u32 as i32,
        text: Some("not removable".to_owned()),
    };
    assert_eq!(
        with_text.error().message,
        ryn_text::text!("core-device-not-ejected")
    );
}

#[test]
fn a_status_of_disk_arbitration_without_a_name_shows_its_number() {
    assert_eq!(
        super::da_status_name(0xF8DA_0001_u32 as i32),
        "kDAReturnError"
    );
    assert_eq!(super::da_status_name(0xF8DA_000D_u32 as i32), "0xf8da000d");
    assert_eq!(super::da_status_name(0xC010), "0x0000c010");
}

#[cfg(unix)]
#[test]
fn a_mount_point_that_a_link_reaches_has_its_source() {
    let dir = tempfile::tempdir().unwrap();
    let run_media = dir.path().join("run-media");
    std::fs::create_dir_all(run_media.join("KOBOeReader")).unwrap();
    let media = dir.path().join("media");
    std::os::unix::fs::symlink(&run_media, &media).unwrap();
    let point = run_media.join("KOBOeReader").canonicalize().unwrap();
    let mountinfo = format!(
        "512 22 8:17 / {} rw,relatime shared:280 - vfat /dev/sdb1 rw\n",
        point.display()
    );
    assert_eq!(
        mount_source(mountinfo.as_bytes(), &media.join("KOBOeReader")),
        Some("/dev/sdb1".to_owned())
    );
}

const CARD: &str = "/media/admin/KOBO SD";

const KOBO_WITH_CARD: &str = "\
512 22 8:16 / /media/admin/KOBOeReader rw,relatime shared:280 - vfat /dev/sdb rw
513 22 8:33 / /media/admin/KOBO\\040SD rw,relatime shared:281 - vfat /dev/sdc1 rw
";

/// 500 MB of buffered data, to a card that takes 5 MB in a second.
const FULL_BUFFER: std::time::Duration = std::time::Duration::from_secs(100);

fn eject_calls(
    mountinfo: &str,
    sysfs: &Path,
    card: Option<&str>,
    in_use: Option<[&str; 2]>,
) -> (ryn_api::ApiResult<()>, Vec<[String; 2]>) {
    let calls = std::cell::RefCell::new(Vec::new());
    let result = super::udisks_eject_with(
        mountinfo.as_bytes(),
        sysfs,
        Path::new("/media/admin/KOBOeReader"),
        card.map(Path::new),
        std::time::Duration::ZERO,
        |args, deadline| {
            let word = |arg: &std::ffi::OsStr| arg.to_str().unwrap().to_owned();
            let call = [word(args[0]), word(args[args.len() - 1])];
            if call[0] == "unmount" {
                assert!(deadline >= FULL_BUFFER, "{deadline:?}");
            }
            let busy = in_use.is_some_and(|refused| call == refused);
            calls.borrow_mut().push(call);
            if busy {
                let error = "GDBus.Error:org.freedesktop.UDisks2.Error.DeviceBusy: in use";
                return Err(super::Failure::Failed(error.to_owned()));
            }
            Ok(())
        },
    );
    (result, calls.into_inner())
}

#[test]
fn the_card_of_a_kobo_unmounts_before_the_power_off() {
    let (result, calls) = eject_calls(KOBO_WITH_CARD, Path::new(""), Some(CARD), None);
    result.unwrap();
    assert_eq!(
        calls,
        [
            ["unmount", "/dev/sdc1"],
            ["unmount", "/dev/sdb"],
            ["power-off", "/dev/sdb"],
        ]
    );
}

#[test]
fn a_card_in_use_stops_the_eject_before_the_kobo_unmounts() {
    let (result, calls) = eject_calls(
        KOBO_WITH_CARD,
        Path::new(""),
        Some(CARD),
        Some(["unmount", "/dev/sdc1"]),
    );
    assert_eq!(
        result.unwrap_err().message,
        ryn_text::text!("core-device-in-use")
    );
    assert!(calls.iter().all(|call| call == &["unmount", "/dev/sdc1"]));
}

#[test]
fn a_drive_that_does_not_power_off_counts_as_ejected() {
    let no_power_off = Some(["power-off", "/dev/sdb"]);
    let (result, _) = eject_calls(KOBO_WITH_CARD, Path::new(""), Some(CARD), no_power_off);
    result.unwrap();
}

#[test]
fn a_card_that_is_not_mounted_does_not_stop_the_eject() {
    let kobo = KOBO_WITH_CARD.lines().next().unwrap();
    let (result, calls) = eject_calls(kobo, Path::new(""), Some(CARD), None);
    result.unwrap();
    assert_eq!(calls, [["unmount", "/dev/sdb"], ["power-off", "/dev/sdb"]]);
}

#[cfg(unix)]
#[test]
fn a_card_that_readwyn_does_not_know_unmounts_and_another_usb_stick_stays() {
    let sysfs = tempfile::tempdir().unwrap();
    let class = sysfs.path().join("class/block");
    std::fs::create_dir_all(&class).unwrap();
    for block in [
        "host6/target6:0:0/6:0:0:0/block/sdb",
        "host6/target6:0:0/6:0:0:1/block/sdc/sdc1",
        "host7/target7:0:0/7:0:0:0/block/sdd/sdd1",
    ] {
        let device = sysfs.path().join("devices/usb1").join(block);
        std::fs::create_dir_all(&device).unwrap();
        std::os::unix::fs::symlink(&device, class.join(device.file_name().unwrap())).unwrap();
    }
    let mountinfo = format!(
        "{KOBO_WITH_CARD}514 22 8:49 / /media/admin/STICK rw,relatime - vfat /dev/sdd1 rw\n"
    );
    for card in [None, Some(CARD)] {
        let (result, calls) = eject_calls(&mountinfo, sysfs.path(), card, None);
        result.unwrap();
        assert_eq!(
            calls,
            [
                ["unmount", "/dev/sdc1"],
                ["unmount", "/dev/sdb"],
                ["power-off", "/dev/sdb"],
            ],
            "{card:?}"
        );
    }
}
