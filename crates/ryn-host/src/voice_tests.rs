use super::*;

fn voice_of(language: Option<&str>, stored: Option<&str>, in_the_file: Option<&str>) -> Event {
    let mut metadata = EmbeddedMetadata::default();
    if let Some(isbn) = in_the_file {
        metadata.identifiers.insert("isbn".into(), isbn.into());
    }
    let stored = stored.map(str::to_owned);
    voice_event(BookId(1), language, stored.as_ref(), &metadata, "")
}

fn tag(event: Event) -> Option<String> {
    match event {
        Event::VoiceDetected { voice, .. } => voice,
        other => panic!("{other:?}"),
    }
}

#[test]
fn an_english_book_gets_the_voice_of_the_country_of_its_isbn() {
    // The prefixes 978-81 and 978-93 are the ones of India.
    for (stored, in_the_file) in [
        (Some("978-93-86850-49-2"), None),
        (None, Some("9789386850492")),
        (Some("81-7223-498-X"), None),
        (Some("not an ISBN"), Some("9789386850492")),
    ] {
        for language in [None, Some("en"), Some("eng"), Some("en-US")] {
            assert_eq!(
                tag(voice_of(language, stored, in_the_file)).as_deref(),
                Some("en-IN"),
                "{language:?} {stored:?} {in_the_file:?}"
            );
        }
    }
}

#[test]
fn a_book_in_another_language_gets_no_english_voice() {
    assert_eq!(tag(voice_of(Some("ta"), Some("9789386850492"), None)), None);
}
