use std::path::{Path, PathBuf};

use ryn_device::DeviceBook;
use ryn_fixtures::books::{BookSpec, epub};
use ryn_kobo::KoboDevice;
use ryn_kobo::position::Placer;

fn device_book(path: &str) -> DeviceBook {
    DeviceBook {
        path: path.to_owned(),
        on_card: false,
        title: "B".to_owned(),
        attribution: None,
        read_status: 0,
        percent_read: None,
        last_read: None,
        time_spent_seconds: None,
        rest_estimate_seconds: None,
        rating: None,
        in_database: true,
        content_id: String::new(),
    }
}

/// A device folder `KOBOeReader` with an empty `Books` folder, and a valid EPUB in the
/// folder `outside` next to it (not on the device).
fn device_and_outside_book(root: &Path) -> (KoboDevice, PathBuf) {
    let mount = root.join("KOBOeReader");
    std::fs::create_dir_all(mount.join("Books")).unwrap();
    std::fs::create_dir_all(mount.join(".kobo")).unwrap();
    let outside = root.join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    let file = outside.join("Secret.epub");
    let mut spec = BookSpec::new("B", "A");
    spec.chapters = vec![vec!["A text that is not on the device.".to_owned()]];
    std::fs::write(&file, epub(&spec)).unwrap();
    let device = KoboDevice {
        mount,
        name: "KOBOeReader".to_owned(),
        card: None,
    };
    (device, file)
}

#[test]
fn fuzz_placer_refuses_a_device_path_with_parent_folders() {
    let root = tempfile::tempdir().unwrap();
    let (device, outside) = device_and_outside_book(root.path());
    let book = device_book("../outside/Secret.epub");
    let hashes = ["hash"];
    let opened = Placer::open(&device, &book, (outside.as_path(), &hashes[..]));
    assert!(
        opened.is_err(),
        "a device path with `..` opened a file outside the device"
    );
}

#[test]
fn fuzz_placer_refuses_an_absolute_device_path() {
    let root = tempfile::tempdir().unwrap();
    let (device, outside) = device_and_outside_book(root.path());
    let absolute = outside.to_string_lossy().into_owned();
    let book = device_book(&absolute);
    let hashes = ["hash"];
    let opened = Placer::open(&device, &book, (outside.as_path(), &hashes[..]));
    assert!(
        opened.is_err(),
        "an absolute device path opened a file outside the device"
    );
}
