use super::*;

/// The encoder never writes `null` for the number of a series: an infinite number (a
/// calibre library can hold one) goes into the log as the nearest finite number, NaN
/// as 1, and the record reads again.
#[test]
fn a_non_finite_series_number_is_written_as_a_finite_number() {
    for (value, expected) in [
        (f64::INFINITY, f64::MAX),
        (f64::NEG_INFINITY, f64::MIN),
        (f64::NAN, 1.0),
        (2.5, 2.5),
    ] {
        let event = Event::SeriesSet {
            book: BookId(1),
            series: Some(SeriesRef {
                name: "Dune".into(),
                index: value,
            }),
        };
        let text = serde_json::to_string(&event).unwrap();
        assert!(!text.contains("null"), "{text}");
        assert_eq!(
            decode(CURRENT_VERSION, &text).unwrap(),
            Event::SeriesSet {
                book: BookId(1),
                series: Some(SeriesRef {
                    name: "Dune".into(),
                    index: expected,
                }),
            }
        );
    }
    let none = Event::SeriesSet {
        book: BookId(1),
        series: None,
    };
    let text = serde_json::to_string(&none).unwrap();
    assert_eq!(text, r#"{"type":"series_set","book":1,"series":null}"#);
    assert_eq!(decode(CURRENT_VERSION, &text).unwrap(), none);
}

#[test]
fn a_record_without_a_field_that_every_writer_writes_does_not_read() {
    let colour = r#""color":"yellow""#;
    let anchor = r#""anchor":{"chapter":"c","start":0,"end":1,"rules":1,"book_hash":"aa","before":"b","after":"a"}"#;
    let highlight = |fields: &str| {
        format!(
            r#"{{"type":"annotation_set","book":1,"id":"a","kind":"highlight","text":"t","note":null,"chapter_title":null,"chapter_index":null,"chapter_progress":0,"position":"","created":null,"modified":null,"source":"mac"{fields}}}"#
        )
    };
    assert!(decode(CURRENT_VERSION, &highlight(&format!(",{colour},{anchor}"))).is_ok());
    assert!(decode(CURRENT_VERSION, &highlight(&format!(",{colour}"))).is_ok());
    assert!(decode(CURRENT_VERSION, &highlight("")).is_err());
    for field in ["rules", "book_hash", "before", "after"] {
        let cut = anchor.replace(&format!("\"{field}\":"), "\"other\":");
        assert!(
            decode(CURRENT_VERSION, &highlight(&format!(",{colour},{cut}"))).is_err(),
            "{field}"
        );
    }
    for raw in [
        r#"{"type":"series_set","book":1}"#,
        r#"{"type":"sync_applied","peer":"kobo:a","changes":1,"left_out":0,"at":5}"#,
        r#"{"type":"sync_applied","peer":"kobo:a","changes":1,"unticked":0,"at":5}"#,
        r#"{"type":"word_saved","term":"a","book":1,"saved_at":5}"#,
        r#"{"type":"word_saved","term":"a","library":"l","saved_at":5}"#,
    ] {
        assert!(decode(CURRENT_VERSION, raw).is_err(), "{raw}");
    }
}

#[test]
fn a_spine_set_round_trips() {
    let blob: BlobRef = "abababababababababababababababababababababababababababababababab.jpg"
        .parse()
        .unwrap();
    let event = Event::SpineSet {
        book: BookId(7),
        spine: Some(blob.clone()),
        origin: Some(ryn_api::SpineOrigin::BookFile),
        width: 95,
        height: 480,
    };
    let text = serde_json::to_string(&event).unwrap();
    assert_eq!(
        text,
        r#"{"type":"spine_set","book":7,"spine":"abababababababababababababababababababababababababababababababab.jpg","origin":"book-file","width":95,"height":480}"#
    );
    assert_eq!(decode(CURRENT_VERSION, &text).unwrap(), event);
    assert_eq!(event.blobs(), vec![&blob]);
    assert_eq!(event.book(), Some(BookId(7)));
    let none = Event::SpineSet {
        book: BookId(7),
        spine: None,
        origin: None,
        width: 0,
        height: 0,
    };
    let text = serde_json::to_string(&none).unwrap();
    assert_eq!(text, r#"{"type":"spine_set","book":7,"spine":null}"#);
    assert_eq!(decode(CURRENT_VERSION, &text).unwrap(), none);
    assert!(none.blobs().is_empty());
}

/// A number outside the range of `f32` reads as the nearest finite value, and the
/// record reads again after the log writes it again.
#[test]
fn an_out_of_range_float_reads_as_the_nearest_finite_value() {
    let raw = r#"{"type":"progress_recorded","book":1,"percent":1e39,"at":5}"#;
    let event = decode(CURRENT_VERSION, raw).unwrap();
    assert_eq!(
        event,
        Event::ProgressRecorded {
            book: BookId(1),
            percent: f32::MAX,
            at: Timestamp(5),
            source: None,
        }
    );
    let again = serde_json::to_string(&event).unwrap();
    assert_eq!(decode(CURRENT_VERSION, &again).unwrap(), event);

    let raw = r#"{"type":"annotation_set","book":42,"id":"a","kind":"highlight","text":"t","note":null,"chapter_title":null,"chapter_index":null,"chapter_progress":-1e40,"position":"p","created":null,"modified":null,"source":"kobo","color":"yellow","location":{"position":1e39}}"#;
    let event = decode(CURRENT_VERSION, raw).unwrap();
    let Event::AnnotationSet {
        chapter_progress,
        location,
        ..
    } = &event
    else {
        panic!("{event:?}");
    };
    assert_eq!(*chapter_progress, f32::MIN);
    assert_eq!(location.as_ref().map(|l| l.position), Some(f32::MAX));
    let again = serde_json::to_string(&event).unwrap();
    assert_eq!(decode(CURRENT_VERSION, &again).unwrap(), event);
}

#[test]
fn a_float_in_range_reads_unchanged() {
    let raw = r#"{"type":"progress_recorded","book":1,"percent":42.5,"at":5}"#;
    let Event::ProgressRecorded { percent, .. } = decode(CURRENT_VERSION, raw).unwrap() else {
        panic!("not a progress record");
    };
    assert_eq!(percent, 42.5);
    let raw = r#"{"type":"progress_recorded","book":1,"percent":100,"at":5}"#;
    let Event::ProgressRecorded { percent, .. } = decode(CURRENT_VERSION, raw).unwrap() else {
        panic!("not a progress record");
    };
    assert_eq!(percent, 100.0);
}

#[test]
fn a_non_finite_float_is_written_as_a_finite_number() {
    for (value, expected) in [
        (f32::INFINITY, f32::MAX),
        (f32::NEG_INFINITY, f32::MIN),
        (f32::NAN, 0.0),
    ] {
        let event = Event::ProgressRecorded {
            book: BookId(1),
            percent: value,
            at: Timestamp(5),
            source: None,
        };
        let text = serde_json::to_string(&event).unwrap();
        assert!(!text.contains("null"), "{text}");
        let Event::ProgressRecorded { percent, .. } = decode(CURRENT_VERSION, &text).unwrap()
        else {
            panic!("not a progress record");
        };
        assert_eq!(percent, expected);
    }
}

/// A progress without a source is written without the field, and a progress of a sync
/// keeps the key of its device.
#[test]
fn a_progress_keeps_the_device_of_its_sync() {
    let plain = Event::ProgressRecorded {
        book: BookId(1),
        percent: 6.0,
        at: Timestamp(5),
        source: None,
    };
    let text = serde_json::to_string(&plain).unwrap();
    assert!(!text.contains("source"), "{text}");
    let raw = r#"{"type":"progress_recorded","book":1,"percent":6,"at":5}"#;
    assert_eq!(decode(CURRENT_VERSION, raw).unwrap(), plain);
    let synced = Event::ProgressRecorded {
        book: BookId(1),
        percent: 6.0,
        at: Timestamp(5),
        source: Some("kindle:B0A1".into()),
    };
    let text = serde_json::to_string(&synced).unwrap();
    assert_eq!(decode(CURRENT_VERSION, &text).unwrap(), synced);
}

/// A rating goes into the log in quarter stars, 1 to 20, as a whole number: the unit of
/// `ryn_api::rating`, of the cache, and of the protocol (`docs/storage.md`, "Ratings"). 15
/// is 3¾ stars. A number with a fraction does not read.
#[test]
fn a_rating_is_written_in_quarter_stars_as_a_whole_number() {
    for (quarters, text) in [
        (Some(16), r#""rating":16,"#),
        (Some(15), r#""rating":15,"#),
        (Some(1), r#""rating":1,"#),
        (None, r#""rating":null,"#),
    ] {
        let event = Event::RatingSet {
            book: BookId(1),
            rating: quarters,
            at: Timestamp(5),
        };
        let json = serde_json::to_string(&event).unwrap();
        assert!(json.contains(text), "{json}");
        assert_eq!(decode(CURRENT_VERSION, &json).unwrap(), event);
    }
    let read = Event::ReadSet {
        book: BookId(1),
        read: 1,
        started: None,
        finished: Some(Timestamp(5)),
        outcome: ryn_api::ReadOutcome::Finished,
        rating: Some(15),
    };
    let json = serde_json::to_string(&read).unwrap();
    assert!(json.contains(r#""rating":15"#), "{json}");
    assert_eq!(decode(CURRENT_VERSION, &json).unwrap(), read);
    for raw in [
        r#"{"type":"rating_set","book":1,"rating":7.5,"at":5}"#,
        r#"{"type":"rating_set","book":1,"rating":-1,"at":5}"#,
    ] {
        assert!(decode(CURRENT_VERSION, raw).is_err(), "{raw}");
    }
}

/// The value of an enum in a record is in kebab-case, as each other value of the log: the
/// direction of a sync and the origin of a cover (`docs/storage.md`, "Log").
#[test]
fn the_values_of_the_enums_of_a_record_are_in_kebab_case() {
    for (direction, text) in [
        (
            ryn_api::SyncDirection::FromDevice,
            r#""direction":"from-device""#,
        ),
        (
            ryn_api::SyncDirection::ToDevice,
            r#""direction":"to-device""#,
        ),
    ] {
        let event = Event::SyncApplied {
            peer: "kobo:a".into(),
            direction: Some(direction),
            changes: 1,
            unticked: 0,
            left_out: 0,
            at: Timestamp(5),
        };
        let json = serde_json::to_string(&event).unwrap();
        assert!(json.contains(text), "{json}");
        assert_eq!(decode(CURRENT_VERSION, &json).unwrap(), event);
    }
    let cover = Event::CoverSet {
        book: BookId(1),
        cover: None,
        origin: Some(ryn_api::CoverOrigin::BookFile),
    };
    let json = serde_json::to_string(&cover).unwrap();
    assert!(json.contains(r#""origin":"book-file""#), "{json}");
    assert_eq!(decode(CURRENT_VERSION, &json).unwrap(), cover);
}

/// A conversion records codes with their values, not text: the UI translates a code when it
/// shows it (`ryn_api::conversion`).
#[test]
fn a_conversion_records_codes_not_text() {
    let failed = Event::ConversionFailed {
        book: BookId(1),
        source: format!("{}.mobi", "a".repeat(64)).parse().unwrap(),
        converter: 1,
        reason: ryn_api::conversion::ConversionFailure::Drm,
    };
    let json = serde_json::to_value(&failed).unwrap();
    assert_eq!(json["reason"], serde_json::json!({"code": "drm"}));
    let added = Event::ConversionAdded {
        book: BookId(1),
        source: format!("{}.mobi", "a".repeat(64)).parse().unwrap(),
        blob: format!("{}.epub", "b".repeat(64)).parse().unwrap(),
        size: 1,
        converter: 1,
        notes: vec![ryn_api::conversion::ConversionNote::LinksLeftOut { page: 3 }],
    };
    let json = serde_json::to_value(&added).unwrap();
    assert_eq!(
        json["notes"],
        serde_json::json!([{"code": "links-left-out", "page": 3}])
    );
    assert_eq!(serde_json::from_value::<Event>(json).unwrap(), added);
}
