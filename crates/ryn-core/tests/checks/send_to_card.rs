//! "Send to device" of a book that a sync found on the SD card of a Kobo writes the book to
//! the card: the device key `card:<path>` is a path on the card, not a folder `card:Books`
//! on the main storage (a FAT volume refuses `:` in a name).

#[path = "../support/mod.rs"]
mod support;

use std::fs;

use ryn_api::calls::*;
use ryn_api::{BookId, SyncDirection};
use ryn_fixtures::kobo::{KoboBook, write_calibre_device_files, write_device};
use support::Env;

const DUNE: BookId = BookId(1);
const DUNE_PATH: &str = "Books/Dune - Frank Herbert.kepub.epub";
const OLD_COPY: &[u8] = b"an old copy of Dune on the card";

#[test]
fn sending_a_book_that_is_on_the_card_does_not_write_a_card_folder_on_the_main_storage() {
    let env = Env::new();
    let lib = env.imported();
    // A Kobo with an SD card. Dune is on the card, in the device database.
    let mut dune = KoboBook::new(DUNE_PATH, "Dune", "Frank Herbert");
    dune.on_card = true;
    write_device(&env.kobo(), &[dune]);
    let card = env.paths.mount_roots[0].join("KOBO SD");
    write_calibre_device_files(&card, "A", &[]);
    let on_card = card.join(DUNE_PATH);
    fs::create_dir_all(on_card.parent().unwrap()).unwrap();
    fs::write(&on_card, OLD_COPY).unwrap();
    let device = env.core.detect_device().unwrap().unwrap();
    assert_eq!(device.mount_point, env.kobo(), "the Kobo is found");

    // Device → Readwyn matches Dune and records its device key `card:Books/…`.
    env.sync(&lib, SyncDirection::FromDevice);

    // The reader sends Dune to the Kobo again (for example after an edit of the book).
    let report = env.core.send_to_device(&lib, &[DUNE]).unwrap();
    assert!(
        report.skipped.is_empty(),
        "the send must not fail: {report:?}"
    );

    let stray = env.kobo().join("card:Books");
    assert!(
        !stray.exists(),
        "bug: Send to device took the device key `card:{DUNE_PATH}` as a path on the main \
         storage and wrote the book to {}",
        stray.join("Dune - Frank Herbert.kepub.epub").display()
    );
    assert_ne!(
        fs::read(&on_card).unwrap(),
        OLD_COPY,
        "bug: the copy of Dune on the card was not updated"
    );
}
