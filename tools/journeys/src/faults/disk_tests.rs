use std::path::{Path, PathBuf};

use super::*;

fn folders() -> Folders {
    Folders {
        app: PathBuf::from("/home/ubuntu/.local/share/readwyn"),
        cache: PathBuf::from("/home/ubuntu/.cache/readwyn"),
        downloads: PathBuf::from("/home/ubuntu/Downloads"),
    }
}

#[cfg(target_os = "linux")]
#[test]
fn the_small_disk_holds_the_app_folder_and_the_cache_folder() {
    let script = mount_script(&folders(), 1000, 1000);
    assert!(script.starts_with("set -e\n"), "{script}");
    assert!(script.contains("truncate -s 256M /var/tmp/ryn-journeys-disk.img"));
    // No block is only for root: the user fills the disk to its end.
    assert!(script.contains("mkfs.ext4 -q -F -m 0 -E root_owner=1000:1000"));
    assert!(
        script
            .contains("mount --bind /run/ryn-journeys-disk/data /home/ubuntu/.local/share/readwyn")
    );
    assert!(
        script.contains("mount --bind /run/ryn-journeys-disk/cache /home/ubuntu/.cache/readwyn")
    );
}

#[cfg(target_os = "linux")]
#[test]
fn the_teardown_unmounts_the_folders_before_the_disk() {
    let script = teardown_script(&folders());
    let cache = script
        .find("umount -l /home/ubuntu/.cache/readwyn")
        .unwrap();
    let app = script
        .find("umount -l /home/ubuntu/.local/share/readwyn")
        .unwrap();
    let root = script.find("umount -l /run/ryn-journeys-disk;").unwrap();
    assert!(cache < root && app < root, "{script}");
    assert!(
        script.ends_with("rm -f /var/tmp/ryn-journeys-disk.img\n"),
        "{script}"
    );
    assert!(script.contains("if mountpoint -q /home/ubuntu/.cache/readwyn; then"));
}

#[cfg(target_os = "macos")]
#[test]
fn the_teardown_detaches_the_image_at_the_app_folder() {
    let script = teardown_script(&folders());
    assert!(script.contains("hdiutil detach -force /home/ubuntu/.local/share/readwyn"));
    assert!(
        script.ends_with("rm -f /tmp/ryn-journeys-disk.dmg\n"),
        "{script}"
    );
}

#[test]
fn a_folder_has_free_bytes() {
    let dir = tempfile::tempdir().unwrap();
    assert!(free_bytes(dir.path()).unwrap() > 0);
}

#[test]
fn a_disk_without_a_fill_file_frees_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let fill = dir.path().join("fill");
    std::fs::write(&fill, b"x").unwrap();
    let mut disk = Disk {
        fill: Some(fill.clone()),
        disk: 0,
        messages: Vec::new(),
    };
    disk.free().unwrap();
    assert!(!fill.exists());
    disk.free().unwrap();
}

#[test]
fn the_extra_fill_files_are_beside_the_fill_file() {
    let fill = Path::new("/run/ryn-journeys-disk/fill");
    assert_eq!(extra(fill, 3), Path::new("/run/ryn-journeys-disk/fill.3"));
}

#[test]
fn a_fill_outside_the_small_disk_is_refused() {
    let folder = tempfile::tempdir().unwrap();
    let inner = folder.path().join("app");
    std::fs::create_dir(&inner).unwrap();
    let e = small_disk(&inner, 64).unwrap_err();
    assert!(e.contains("no small disk"), "{e}");
    let fill = inner.join(".ryn-journeys-fill");
    let e = guard_fill(&fill, 0, 64).unwrap_err();
    assert!(e.contains("no small disk"), "{e}");
    assert!(!fill.exists());
}

#[test]
fn a_mount_of_the_small_disk_is_found_in_the_table_of_each_system() {
    let linux = "/dev/loop3 /run/ryn-journeys-disk ext4 rw,relatime 0 0\n";
    assert!(is_mounted(linux, Path::new("/run/ryn-journeys-disk")));
    assert!(!is_mounted(linux, Path::new("/run")));
    let spaced = "/dev/loop3 /home/a\\040b ext4 rw 0 0\n";
    assert!(is_mounted(spaced, Path::new("/home/a b")));
    let mac = "/dev/disk4s1 on /Users/admin/Library/Containers/com.readwyn.Readwyn/Data/Library/Application Support/readwyn (apfs, local, nodev, nosuid, journaled, nobrowse)\n";
    assert!(is_mounted(
        mac,
        Path::new(
            "/Users/admin/Library/Containers/com.readwyn.Readwyn/Data/Library/Application Support/readwyn"
        )
    ));
    assert!(!is_mounted(mac, Path::new("/Users/admin")));
}

#[test]
fn the_reserve_holds_the_first_steps_and_not_the_long_book() {
    let Some(root) = ryn_test_rules::tree::source_tree() else {
        return;
    };
    let path = root.join("tools/journeys/journeys/fault-disk.json");
    let journey = crate::journey::Journey::read(&path).unwrap();
    let book = |name: &str| {
        journey
            .books
            .iter()
            .find(|b| b.file == name)
            .unwrap()
            .clone()
    };
    let size = |book: &crate::journey::Book| crate::books::bytes_of(book).len() as u64;
    assert!(4 * size(&book("harbour-lights.cbz")) < RESERVE);
    let long = book("the-long-voyage.mobi");
    let tenth = crate::journey::Book {
        chapters: long.chapters / 10,
        ..long
    };
    assert!(10 * size(&tenth) > 2 * RESERVE);
}
