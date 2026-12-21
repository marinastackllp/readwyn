//! Regression tests of the device path checks of `Ereader`: a device key from a device
//! database or from the log must not lead a sync record, a send, or a removal outside
//! the device.

use super::*;

#[cfg(unix)]
use std::fs;

#[cfg(unix)]
use ryn_kindle::Generation;

#[cfg(unix)]
fn kindle(mount: &Path) -> Ereader {
    Ereader::Kindle(KindleDevice {
        mount: mount.to_owned(),
        name: "Kindle".to_owned(),
        generation: Generation::Modern,
    })
}

#[cfg(unix)]
fn kobo(mount: &Path, card: Option<PathBuf>) -> Ereader {
    Ereader::Kobo(KoboDevice {
        mount: mount.to_owned(),
        name: "KOBOeReader".to_owned(),
        card,
    })
}

#[core::prelude::v1::test]
fn a_device_key_is_relative_and_never_climbs() {
    assert!(is_device_key("Books/Dune.kepub.epub"));
    assert!(is_device_key("documents/Dune - Frank Herbert.mobi"));
    assert!(!is_device_key(""));
    assert!(!is_device_key("../outside/victim.kepub.epub"));
    assert!(!is_device_key("Books/../../victim.kepub.epub"));
    assert!(!is_device_key("/Users/victim/Documents/notes.kepub.epub"));
    assert!(!is_device_key("Books//Dune.epub"));
    assert!(!is_device_key("Books/./Dune.epub"));
    assert!(!is_device_key(".kobo/KoboReader.sqlite"));
    assert!(!is_device_key("Books/Dune.epub/"));
    assert!(!is_device_key("Books\\..\\Dune.epub"));
    assert!(!is_device_key("Books/Du\0ne.epub"));
}

#[cfg(unix)]
#[core::prelude::v1::test]
fn a_symbolic_link_on_the_way_leaves_the_device() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    fs::create_dir_all(mount.join("documents/Real")).unwrap();
    fs::write(mount.join("documents/Real/Book.mobi"), b"BOOKMOBI").unwrap();
    let outside = root.path().join("Users/victim/Documents");
    fs::create_dir_all(&outside).unwrap();
    std::os::unix::fs::symlink("../../Users", mount.join("documents/x")).unwrap();
    std::os::unix::fs::symlink(
        root.path().join("Users/victim/Documents"),
        mount.join("documents/Linked.mobi"),
    )
    .unwrap();

    assert!(is_inside(&mount, "documents/Real/Book.mobi"));
    // A path that does not exist yet: a send makes it.
    assert!(is_inside(&mount, "documents/New Author/New Book.mobi"));
    assert!(!is_inside(&mount, "documents/x/victim/Documents/taxes.pdf"));
    assert!(!is_inside(&mount, "documents/x/victim/Documents/new.mobi"));
    assert!(!is_inside(&mount, "documents/Linked.mobi"));
    assert!(!is_inside(
        &mount,
        "documents/../../Users/victim/Documents/x.mobi"
    ));

    let device = kindle(&mount);
    assert!(device.is_safe_key("documents/Real/Book.mobi"));
    assert!(!device.is_safe_key("documents/x/victim/Documents/taxes.pdf"));
    assert!(!device.is_safe_key("card:documents/Real/Book.mobi"));
    assert_eq!(
        device.checked_path("documents/Real/Book.mobi"),
        Some(mount.join("documents/Real/Book.mobi"))
    );
    assert_eq!(
        device.checked_path("documents/x/victim/Documents/taxes.pdf"),
        None
    );
    assert_eq!(
        device
            .file_of_checked_with(
                "documents/x/victim/Documents/taxes.pdf",
                &mut ryn_device::files::FileFinder::new()
            )
            .unwrap(),
        None
    );
}

#[cfg(unix)]
#[core::prelude::v1::test]
fn remove_from_a_device_does_not_follow_a_link_off_the_device() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    fs::create_dir_all(mount.join("documents")).unwrap();
    fs::create_dir_all(mount.join("system")).unwrap();
    let host = root.path().join("Users/victim");
    fs::create_dir_all(host.join("Thesis.sdr")).unwrap();
    fs::write(host.join("Thesis.azw3"), b"the thesis").unwrap();
    fs::write(host.join("Thesis.sdr/notes"), b"notes").unwrap();
    std::os::unix::fs::symlink("../../Users", mount.join("documents/x")).unwrap();

    let device = kindle(&mount);
    let removed = device
        .remove_book("documents/x/victim/Thesis.azw3", None)
        .unwrap();
    assert!(!removed, "a key through a link is not on the device");
    assert!(host.join("Thesis.azw3").is_file());
    assert!(host.join("Thesis.sdr/notes").is_file());

    // The same for a Kobo, whose keys come from its database.
    let kobo_mount = root.path().join("KOBOeReader");
    fs::create_dir_all(kobo_mount.join(".kobo")).unwrap();
    std::os::unix::fs::symlink("../Users", kobo_mount.join("x")).unwrap();
    let device = kobo(&kobo_mount, None);
    assert!(!device.remove_book("x/victim/Thesis.azw3", None).unwrap());
    assert!(
        !device
            .remove_book("../Users/victim/Thesis.azw3", None)
            .unwrap()
    );
    assert!(host.join("Thesis.azw3").is_file());
}

#[cfg(unix)]
#[core::prelude::v1::test]
fn a_card_key_checks_the_card() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("KOBOeReader");
    let card = root.path().join("CARD");
    fs::create_dir_all(mount.join(".kobo")).unwrap();
    fs::create_dir_all(card.join("Books")).unwrap();
    std::os::unix::fs::symlink("..", card.join("up")).unwrap();

    // A card that is not mounted: the text of the key only.
    let unmounted = kobo(&mount, None);
    assert!(unmounted.is_safe_key("card:Books/Dune.kepub.epub"));
    assert!(!unmounted.is_safe_key("card:../Dune.kepub.epub"));
    assert_eq!(unmounted.checked_path("card:Books/Dune.kepub.epub"), None);

    let mounted = kobo(&mount, Some(card.clone()));
    assert!(mounted.is_safe_key("card:Books/Dune.kepub.epub"));
    assert!(!mounted.is_safe_key("card:up/KOBOeReader/x.kepub.epub"));
    assert_eq!(
        mounted.checked_path("card:Books/Dune.kepub.epub"),
        Some(card.join("Books/Dune.kepub.epub"))
    );
}
