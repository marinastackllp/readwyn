use ryn_api::BookId;
use ryn_store::{BlobRef, Event};

fn blob(c: char, ext: &str) -> BlobRef {
    format!("{}.{ext}", c.to_string().repeat(64))
        .parse()
        .unwrap()
}

#[test]
fn mut_a_cover_refers_to_its_blob() {
    let cover = blob('a', "jpg");
    let set = Event::CoverSet {
        book: BookId(1),
        cover: Some(cover.clone()),
        origin: None,
    };
    assert_eq!(set.blobs(), vec![&cover]);
    let cleared = Event::CoverSet {
        book: BookId(1),
        cover: None,
        origin: None,
    };
    assert!(cleared.blobs().is_empty());
}

#[test]
fn mut_a_conversion_refers_to_its_converted_blob() {
    let converted = blob('c', "epub");
    let event = Event::ConversionAdded {
        book: BookId(1),
        source: blob('b', "mobi"),
        blob: converted.clone(),
        size: 9,
        converter: 1,
        notes: Vec::new(),
    };
    assert_eq!(event.blobs(), vec![&converted]);
}
