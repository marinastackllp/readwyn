use ryn_api::calls::*;
use ryn_api::{LibraryId, SyncDirection};
use ryn_fixtures::kobo::write_device;

use crate::ereader_books::{QUOTE, Through, every_change, piranesi, piranesi_on_the_kobo, quote};
use crate::two_computers::Computer;

fn the_review_of_the_other_direction_applies(mac: &Computer, library: &LibraryId) {
    let mount = mac.mount("KOBOeReader");
    let [to_device, from_device] =
        [SyncDirection::ToDevice, SyncDirection::FromDevice].map(|direction| {
            let preview = mac.client.preview_device_sync(library, &mount, direction);
            preview.unwrap().id
        });
    let apply = |preview| {
        mac.client
            .apply_device_sync(library, preview, &every_change())
    };
    let report = apply(to_device).unwrap();
    assert_eq!(report.highlights_added, 1, "{report:?}");
    let kobo = ryn_kobo::detect(&mac.paths().mount_roots[0]).remove(0);
    let on_the_kobo = kobo.read_annotations().unwrap();
    let on_the_kobo: Vec<&str> = on_the_kobo.iter().map(|a| a.text.as_str()).collect();
    assert_eq!(on_the_kobo, [QUOTE]);
    let error = apply(from_device).unwrap_err();
    assert!(error.message.contains("out of date"), "{error}");
}

#[test]
fn the_review_of_the_other_direction_applies_on_this_mac() {
    let mac = Computer::new();
    let (library, book) = mac.library_with(&piranesi());
    mac.client
        .create_highlight(&library, book, &quote())
        .unwrap();
    write_device(&mac.mount("KOBOeReader"), &[piranesi_on_the_kobo()]);
    the_review_of_the_other_direction_applies(&mac, &library);
}

#[test]
fn the_review_of_the_other_direction_applies_through_another_mac() {
    let t = Through::new();
    t.a.client
        .create_highlight(&t.library, t.piranesi, &quote())
        .unwrap();
    write_device(&t.kobo(), &[piranesi_on_the_kobo()]);
    ryn_kobo::detect(&t.b.paths().mount_roots[0])
        .remove(0)
        .write_device_id("6f1d2c3b-4a5e-4f60-8b7c-9d0e1f2a3b4c")
        .unwrap();
    the_review_of_the_other_direction_applies(&t.b, &t.library);
}
