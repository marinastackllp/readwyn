#[path = "../support/mod.rs"]
mod support;

use ryn_api::calls::*;
use ryn_api::{BookId, SyncDirection};
use ryn_fixtures::kobo::write_device;
use support::Env;

const PIRANESI: BookId = BookId(7);

#[test]
fn sec_kepub_send_stays_inside_the_device() {
    let env = Env::new();
    let lib = env.imported();
    write_device(&env.kobo(), &[]);
    // A crafted row: the title of a library book, and a ContentID whose path climbs out
    // of the device to a folder beside `Volumes` in the temporary folder of the test.
    let escape = "../../outside-s20_2/Piranesi.kepub.epub";
    let outside = env.dir.path().join("outside-s20_2");
    {
        let conn = rusqlite::Connection::open(env.kobo().join(".kobo/KoboReader.sqlite")).unwrap();
        conn.execute(
            "INSERT INTO content (ContentID, ContentType, MimeType, BookID, Title, Attribution, ___UserID)
             VALUES (?1, '6', 'application/x-kobo-epub+zip', NULL, 'Piranesi', 'Susanna Clarke', '')",
            rusqlite::params![format!("file:///mnt/onboard/{escape}")],
        )
        .unwrap();
    }
    assert!(!outside.exists());
    // The sync matches the row by title and may record its path.
    let _ = env
        .core
        .preview_device_sync(&lib, &env.kobo(), SyncDirection::FromDevice)
        .and_then(|preview| {
            env.core.apply_device_sync(
                &lib,
                preview.id,
                &ryn_api::SyncChoices {
                    merge: true,
                    unchecked: Vec::new(),
                },
            )
        });
    assert!(env.core.device_options().unwrap().convert_to_kepub);
    let _ = env.core.send_to_device(&lib, &[PIRANESI]);
    assert!(
        !outside.exists(),
        "the send wrote outside the device: {:?}",
        std::fs::read_dir(&outside)
            .map(|d| d
                .filter_map(|e| e.ok())
                .map(|e| e.file_name())
                .collect::<Vec<_>>())
            .unwrap_or_default()
    );
}
