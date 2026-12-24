use super::*;

#[test]
fn a_failure_and_a_note_are_codes_in_kebab_case_with_their_values() {
    assert_eq!(
        serde_json::to_value(ConversionFailure::FileDoesNotRead).unwrap(),
        serde_json::json!({"code": "file-does-not-read"})
    );
    assert_eq!(
        serde_json::to_value(ConversionNote::DocumentTooLarge {
            document: "OEBPS/ch1.xhtml".into()
        })
        .unwrap(),
        serde_json::json!({"code": "document-too-large", "document": "OEBPS/ch1.xhtml"})
    );
    assert_eq!(
        serde_json::to_value(ConversionNote::ImagesOverLimit { count: 3 }).unwrap(),
        serde_json::json!({"code": "images-over-limit", "count": 3})
    );
}

#[test]
fn a_code_of_a_newer_version_shows_a_general_message() {
    let failure: ConversionFailure =
        serde_json::from_value(serde_json::json!({"code": "too-new"})).unwrap();
    assert_eq!(failure, ConversionFailure::Other);
    assert_eq!(failure.message(), ryn_text::text!("conversion-other"));
    let note: ConversionNote =
        serde_json::from_value(serde_json::json!({"code": "too-new", "page": 4})).unwrap();
    assert_eq!(note, ConversionNote::Other);
    assert_eq!(note.message(), ryn_text::text!("conversion-note-other"));
}

#[test]
fn each_code_shows_its_message_with_its_values() {
    let notes = [
        ConversionNote::Kf8PartLeftOut,
        ConversionNote::DocumentTooLarge {
            document: "a.xhtml".into(),
        },
        ConversionNote::DocumentTooComplex {
            document: "a.xhtml".into(),
        },
        ConversionNote::BookTooComplex {
            document: "a.xhtml".into(),
        },
        ConversionNote::DocumentLeftOut {
            document: "a.xhtml".into(),
        },
        ConversionNote::LinksLeftOut { page: 7 },
        ConversionNote::ImageLeftOut { page: 7 },
        ConversionNote::ImageMaskLeftOut { page: 7 },
        ConversionNote::ImagesOverLimit { count: 7 },
        ConversionNote::Other,
    ];
    for note in notes {
        let message = note.message();
        assert!(!message.contains("conversion-"), "{note:?}: {message}");
        match note {
            ConversionNote::DocumentTooLarge { .. }
            | ConversionNote::DocumentTooComplex { .. }
            | ConversionNote::BookTooComplex { .. }
            | ConversionNote::DocumentLeftOut { .. } => assert!(message.contains("a.xhtml")),
            ConversionNote::LinksLeftOut { .. }
            | ConversionNote::ImageLeftOut { .. }
            | ConversionNote::ImageMaskLeftOut { .. }
            | ConversionNote::ImagesOverLimit { .. } => assert!(message.contains('7')),
            _ => {}
        }
    }
    for failure in [
        ConversionFailure::FileDoesNotRead,
        ConversionFailure::ConverterFailed,
        ConversionFailure::Damaged,
        ConversionFailure::Drm,
        ConversionFailure::Unsupported,
        ConversionFailure::Other,
    ] {
        assert!(!failure.message().contains("conversion-"), "{failure:?}");
    }
}
