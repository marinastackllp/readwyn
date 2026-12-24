use std::path::{Path, PathBuf};

use ryn_api::fault::Fault;
use ryn_api::{BookId, LibraryId, Timestamp};
use ryn_store::Event;

use crate::DeviceSync;
use crate::test_host::TestDeviceSyncHost;

const BOOK: BookId = BookId(1);
const ID: &str = "0b8f2a54-3c1d-4e6f-8a7b-9c0d1e2f3a4b";

struct Fixture {
    dir: tempfile::TempDir,
    host: TestDeviceSyncHost,
    library: LibraryId,
    kobo: PathBuf,
    card: PathBuf,
    key: String,
}

fn fixture(path: &str) -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let mut host = ryn_host::TestHost::new();
    host.paths.mount_roots = vec![dir.path().join("Volumes")];
    let kobo = host.paths.mount_roots[0].join("KOBOeReader");
    let card = host.paths.mount_roots[0].join("KOBO SD");
    ryn_fixtures::kobo::write_device(&kobo, &[]);
    ryn_fixtures::kobo::write_calibre_device_files(&card, "A", &[]);
    ryn_device::identity::write_device_id_at(&kobo, ID).unwrap();
    for root in [&kobo, &card] {
        std::fs::create_dir_all(root.join("Books")).unwrap();
        std::fs::write(root.join("Books/Dune.epub"), b"Dune").unwrap();
    }
    let library = host.add_library("Home");
    let key = ryn_kobo::identity::device_key(ID);
    ryn_host::with_store(&host, &library, |store| {
        ryn_host::store::append(
            store,
            vec![
                Event::BookAdded {
                    book: BOOK,
                    title: "Dune".into(),
                    authors: Vec::new(),
                    added_at: Timestamp(0),
                },
                Event::DevicePathSet {
                    book: BOOK,
                    device: key.clone(),
                    path: Some(path.into()),
                },
            ],
        )
    })
    .unwrap();
    Fixture {
        dir,
        host: TestDeviceSyncHost::new(host),
        library,
        kobo,
        card,
        key,
    }
}

fn recorded(at: &Fixture) -> Option<String> {
    ryn_host::with_store(&at.host, &at.library, |store| {
        store
            .cache()
            .device_path(BOOK, &at.key)
            .map_err(crate::store_error)
    })
    .unwrap()
}

fn unplug(volume: &Path, away: &Path) {
    std::fs::rename(volume, away).unwrap();
}

#[test]
fn a_kobo_that_leaves_before_the_removal_of_a_book_keeps_the_record_of_the_book() {
    let at = fixture("Books/Dune.epub");
    let (kobo, away) = (at.kobo.clone(), at.dir.path().join("away"));
    let gone = away.clone();
    at.host
        .host
        .after_store_calls(0, move |_| unplug(&kobo, &gone));
    let error = DeviceSync::new(&at.host)
        .remove_from_device_at(&at.library, BOOK, &at.kobo)
        .unwrap_err();
    assert_eq!(error.message, Fault::DeviceGone.message());
    assert_eq!(recorded(&at).as_deref(), Some("Books/Dune.epub"));
    assert!(away.join("Books/Dune.epub").is_file());
}

#[test]
fn a_card_that_leaves_before_the_removal_of_a_book_keeps_the_record_of_the_book() {
    let at = fixture("card:Books/Dune.epub");
    let (card, away) = (at.card.clone(), at.dir.path().join("away"));
    let gone = away.clone();
    at.host
        .host
        .after_store_calls(0, move |_| unplug(&card, &gone));
    DeviceSync::new(&at.host)
        .remove_from_device_at(&at.library, BOOK, &at.kobo)
        .unwrap_err();
    assert_eq!(recorded(&at).as_deref(), Some("card:Books/Dune.epub"));
    assert!(away.join("Books/Dune.epub").is_file());
}

#[test]
fn a_kobo_that_leaves_before_the_removal_for_a_library_of_another_computer_is_an_error() {
    let at = fixture("Books/Dune.epub");
    let away = at.dir.path().join("away");
    let error = DeviceSync::new(&at.host)
        .remove_recorded(&at.kobo, |_| {
            unplug(&at.kobo, &away);
            Ok(Some("Books/Dune.epub".into()))
        })
        .unwrap_err();
    assert_eq!(error.message, Fault::DeviceGone.message());
}
