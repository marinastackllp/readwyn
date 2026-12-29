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
    assert_eq!(failure.message(), "the file did not convert");
    let note: ConversionNote =
        serde_json::from_value(serde_json::json!({"code": "too-new", "page": 4})).unwrap();
    assert_eq!(note, ConversionNote::Other);
    assert_eq!(note.message(), "a part of the book did not convert");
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
    let mut messages = std::collections::BTreeSet::new();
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
        assert!(messages.insert(message.clone()), "two notes say: {message}");
    }
    for (failure, words) in [
        (ConversionFailure::FileDoesNotRead, "not a whole book"),
        (ConversionFailure::ConverterFailed, "converter failed"),
        (ConversionFailure::Damaged, "is damaged"),
        (ConversionFailure::Drm, "DRM"),
        (ConversionFailure::Unsupported, "this kind of file"),
        (ConversionFailure::Other, "did not convert"),
    ] {
        let message = failure.message();
        assert!(message.contains(words), "{failure:?}: {message}");
    }
}
