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
fn fuzz_placer_refuses_a_device_path_that_leaves_the_device() {
    let root = tempfile::tempdir().unwrap();
    let (device, outside) = device_and_outside_book(root.path());
    let hashes = ["hash"];
    let library = (outside.as_path(), &hashes[..]);
    for path in [
        "../outside/Secret.epub",
        "Books/../../outside/Secret.epub",
        outside.to_str().unwrap(),
    ] {
        let book = device_book(path);
        let opened = Placer::open(&device, &book, library);
        assert!(opened.is_err(), "{path} opened a file outside the device");
    }
}
