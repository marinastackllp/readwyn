use ryn_api::{BookId, Timestamp};
use ryn_store::{BlobRef, Event, event};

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

#[test]
fn mut_an_unknown_or_broken_record_does_not_read() {
    assert!(event::decode(1, r#"{"type":"no_such_event","book":1}"#).is_err());
    // A known type with a missing field.
    assert!(event::decode(1, r#"{"type":"title_set","book":1}"#).is_err());
}

#[test]
fn mut_pages_of_a_comic_survive_the_log() {
    let event = Event::ReadingTimeRecorded {
        book: BookId(1),
        started: Timestamp(5),
        seconds: 60,
        sample_words: 0,
        sample_seconds: 60,
        sample_pages: 3,
    };
    let json = serde_json::to_string(&event).unwrap();
    assert!(json.contains("\"sample_pages\":3"), "{json}");
    assert_eq!(event::decode(1, &json).unwrap(), event);
}
