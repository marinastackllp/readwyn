use super::*;
use ryn_api::SeriesRef;
use ryn_api::{BookRow, BookSection, Genre, SpeakLanguage, VoiceOption, VoiceQuality};
use std::collections::BTreeMap;

pub(super) fn middlemarch() -> BookDetail {
    let book = crate::book::tests::middlemarch();
    BookDetail {
        row: BookRow {
            title: "Middlemarch (Penguin Classics)".into(),
            cover_path: Some("/covers/m.jpg".into()),
            ..book.row
        },
        description: Some("<p>A provincial town.</p>".into()),
        publisher: Some("Penguin Classics".into()),
        pubdate: Some("2003-04-29".into()),
        identifiers: BTreeMap::from([
            ("goodreads".into(), "19089".into()),
            ("isbn".into(), "9780141439549".into()),
            ("uuid".into(), "0000".into()),
        ]),
        genres: vec!["Classics".into(), "Fiction".into()],
        ..book
    }
}

pub(super) fn form() -> EditForm {
    EditForm::new(
        library(),
        &middlemarch(),
        "A provincial town.",
        Some("Kobo".into()),
    )
}

#[test]
fn the_sheet_shows_the_stored_details_as_text() {
    let form = form();
    assert_eq!(
        form.heading,
        "Middlemarch (Penguin Classics) · George Eliot"
    );
    let v = &form.values;
    assert_eq!(v.title, "Middlemarch (Penguin Classics)");
    assert_eq!(v.published, "29 Apr 2003");
    assert_eq!(v.pages, "~880");
    assert_eq!(v.language.as_deref(), Some("eng"));
    assert_eq!(v.series, "");
    assert_eq!(v.description, "A provincial town.");
    assert_eq!(
        v.identifiers,
        [
            ("isbn".to_owned(), "9780141439549".to_owned()),
            ("goodreads".to_owned(), "19089".to_owned())
        ]
    );
    assert_eq!(form.changes(), 0);
    assert_eq!(form.note(&Field::Pages), Some("From the word count"));
    assert_eq!(form.summary(), "No changes");
    assert_eq!(form.save_label(), "Save");
    assert!(form.edit().unwrap().is_empty());
}

#[test]
fn a_book_without_an_author_opens_with_an_empty_authors_field() {
    let mut detail = middlemarch();
    detail.row.authors = vec!["Unknown".into()];
    let mut form = EditForm::new(library(), &detail, "A provincial town.", None);
    assert!(form.values.authors.is_empty());
    assert_eq!(form.heading, "Middlemarch (Penguin Classics)");
    assert_eq!(form.changes(), 0);
    form.values.authors.push("Euclid".into());
    assert_eq!(
        form.edit().unwrap().authors,
        Some(vec!["Euclid".to_owned()])
    );
}

#[test]
fn a_changed_field_shows_what_it_was_and_undo_restores_it() {
    let mut form = form();
    form.values.title = "Middlemarch".into();
    form.values.published = "1871".into();
    assert!(form.changed(&Field::Title));
    assert!(!form.changed(&Field::Publisher));
    assert_eq!(
        form.was(&Field::Title).as_deref(),
        Some("Middlemarch (Penguin Classics)")
    );
    assert_eq!(form.was(&Field::Published).as_deref(), Some("29 Apr 2003"));
    assert_eq!(form.was(&Field::Publisher), None);
    assert_eq!(form.changes(), 2);
    assert_eq!(
        form.summary(),
        "2 changes · your Kobo keeps the old details until you send the book again"
    );
    assert_eq!(form.save_label(), "Save 2 changes");
    form.undo(&Field::Published);
    assert_eq!(form.values.published, "29 Apr 2003");
    assert_eq!(form.save_label(), "Save 1 change");
    form.device = None;
    assert_eq!(form.summary(), "1 change");
}

#[test]
fn a_field_that_had_no_value_was_not_set() {
    let mut form = form();
    form.values.series = "Eliot's novels".into();
    form.values.language = Some("tam".into());
    assert_eq!(form.was(&Field::Series).as_deref(), Some("Not set"));
    assert_eq!(form.was(&Field::Language).as_deref(), Some("English"));
    form.values.language = None;
    form.stored.language = None;
    assert!(!form.changed(&Field::Language));
}

#[test]
fn a_typed_page_count_replaces_the_estimate() {
    let mut form = form();
    form.values.pages = "912".into();
    assert!(form.changed(&Field::Pages));
    assert_eq!(
        form.was(&Field::Pages).as_deref(),
        Some("~880 from the word count")
    );
    assert_eq!(form.note(&Field::Pages), None);
    assert_eq!(form.edit().unwrap().page_count, Some(Some(912)));
}

#[test]
fn the_edit_holds_the_changed_fields_only() {
    let mut form = form();
    form.values.title = "Middlemarch".into();
    form.values.published = "1871".into();
    form.values.series = "Eliot's novels".into();
    form.values.number = "7".into();
    form.values.tags = vec!["book club".into()];
    form.values.identifiers[1].1 = String::new();
    let edit = form.edit().unwrap();
    assert_eq!(edit.title.as_deref(), Some("Middlemarch"));
    assert_eq!(edit.pubdate, Some(Some("1871".into())));
    assert_eq!(
        edit.series,
        Some(Some(SeriesRef {
            name: "Eliot's novels".into(),
            index: 7.0
        }))
    );
    assert_eq!(edit.tags, Some(vec!["book club".to_owned()]));
    assert_eq!(
        edit.identifiers,
        BTreeMap::from([("goodreads".to_owned(), None)])
    );
    assert_eq!(edit.authors, None);
    assert_eq!(edit.genres, None);
    assert_eq!(edit.cover, None);
}

#[test]
fn a_new_or_removed_cover_is_one_change() {
    for cover in [None, Some(fetched_cover())] {
        let mut form = form();
        form.set_cover(cover.clone(), None);
        assert!(form.changed(&Field::Cover));
        assert_eq!(form.changes(), 1);
        assert_eq!(form.edit().unwrap().cover, Some(cover));
        form.undo(&Field::Cover);
        assert_eq!(form.cover, None);
    }
}

fn spine_preview(origin: ryn_api::SpineOrigin) -> ryn_api::SpinePreview {
    ryn_api::SpinePreview {
        bytes: vec![1, 2, 3],
        extension: "png".into(),
        width: 96,
        height: 480,
        origin,
    }
}

#[test]
fn each_new_spine_sends_its_source() {
    let sources = [
        (
            SpineSource::File("/images/spine.png".into()),
            SpineOrigin::Chosen,
        ),
        (SpineSource::Pasted(vec![9, 9]), SpineOrigin::Chosen),
        (SpineSource::BookFile, SpineOrigin::BookFile),
    ];
    for (source, origin) in sources {
        let mut form = form();
        form.set_spine(Some(NewSpine {
            source: source.clone(),
            preview: spine_preview(origin),
        }));
        assert!(form.changed(&Field::Spine));
        assert_eq!(form.changes(), 1);
        assert_eq!(form.edit().unwrap().spine, Some(Some(source)));
        assert_eq!(form.spine_line().as_deref(), Some("New spine"));
        assert_eq!(form.spine_size(), Some((96, 480)));
        form.undo(&Field::Spine);
        assert!(!form.changed(&Field::Spine));
        assert_eq!(form.edit().unwrap().spine, None);
    }
}

#[test]
fn remove_spine_sends_that_the_stored_spine_goes() {
    let mut detail = with_a_cover();
    detail.spine = Some(ryn_api::SpineInfo {
        thumb_path: "/spines/1.jpg".into(),
        origin: SpineOrigin::BookFile,
        width: 65,
        height: 500,
    });
    let mut form = EditForm::new(library(), &detail, "", None);
    assert_eq!(form.spine_origin(), "From the book file");
    assert_eq!(form.spine_size(), Some((65, 500)));
    assert!(form.has_spine());
    form.set_spine(None);
    assert_eq!(form.edit().unwrap().spine, Some(None));
    assert_eq!(form.spine_line().as_deref(), Some("No spine image"));
    assert_eq!(form.spine_origin(), "Made from the cover");
    assert_eq!(form.spine_size(), None);
    assert!(!form.has_spine());
    assert_eq!(form.discard_title(), "Discard 1 change?");
}

#[test]
fn without_a_stored_spine_remove_spine_undoes_a_new_spine() {
    let mut form = EditForm::new(library(), &with_a_cover(), "", None);
    assert_eq!(form.spine_origin(), "Made from the cover");
    assert!(!form.has_spine());
    form.set_spine(Some(NewSpine {
        source: ryn_api::SpineSource::Pasted(vec![1]),
        preview: spine_preview(ryn_api::SpineOrigin::Chosen),
    }));
    assert_eq!(form.spine_origin(), "Chosen image");
    assert!(form.has_spine());
    form.set_spine(None);
    assert!(!form.changed(&Field::Spine));
    assert_eq!(form.edit().unwrap().spine, None);
}

fn with_a_cover() -> BookDetail {
    let mut detail = middlemarch();
    detail.row.thumb_path = Some("/thumbs/m.jpg".into());
    detail
}

#[test]
fn the_spine_is_made_from_the_cover_only_while_the_form_has_a_cover() {
    let mut detail = middlemarch();
    detail.row.cover_path = None;
    let mut form = EditForm::new(library(), &detail, "", None);
    assert_eq!(form.spine_origin(), "No spine image");
    let cover = CoverImage {
        bytes: vec![9],
        extension: "jpg".into(),
        width: 600,
        height: 900,
        origin: ryn_api::CoverOrigin::Chosen,
        replaces: None,
    };
    form.set_cover(Some(cover), None);
    assert_eq!(form.spine_origin(), "Made from the cover");

    let mut form = EditForm::new(library(), &with_a_cover(), "", None);
    assert_eq!(form.spine_origin(), "Made from the cover");
    form.set_cover(None, None);
    assert_eq!(form.spine_origin(), "No spine image");
    form.undo(&Field::Cover);
    assert_eq!(form.spine_origin(), "Made from the cover");
}

#[test]
fn an_added_identifier_counts_once_it_has_a_value() {
    let mut form = form();
    assert_eq!(
        form.missing_identifiers(),
        ["google", "openlibrary", "amazon"]
    );
    form.add_identifier("google");
    assert_eq!(form.values.identifiers.len(), 3);
    assert!(!form.changed(&Field::Identifier("google".into())));
    form.values.identifiers[2].1 = "g1".into();
    assert!(form.changed(&Field::Identifier("google".into())));
    assert_eq!(
        form.was(&Field::Identifier("google".into())).as_deref(),
        Some("Not set")
    );
    form.undo(&Field::Identifier("google".into()));
    assert_eq!(form.values.identifiers.len(), 2);
}

#[test]
fn the_was_text_of_a_description_is_one_line() {
    let mut form = form();
    form.stored.description = "\nFirst paragraph.\r\nSecond paragraph.".into();
    form.values.description = "New.".into();
    let was = form.was(&Field::Description).unwrap();
    assert!(!was.contains(['\n', '\r']), "{was:?}");
    assert_eq!(was, "First paragraph. Second paragraph.");
}

#[test]
fn a_lookup_fills_genres_and_never_tags() {
    let mut form = form();
    form.values.pages = String::new();
    form.stored.pages = String::new();
    let lookup = MetadataLookup {
        sources_used: vec!["google".into()],
        description: Some("<p>A town.</p>".into()),
        page_count: Some(904),
        genres: vec!["Literary fiction".into()],
        identifiers: BTreeMap::from([
            ("google".into(), "g1".into()),
            ("isbn".into(), "000".into()),
        ]),
        cover: None,
        field_sources: BTreeMap::new(),
    };
    let filled = form.apply_lookup(&lookup, Some("A town.".into()));
    assert_eq!(filled, 4);
    assert_eq!(form.values.description, "A town.");
    assert_eq!(
        form.values.genres,
        ["Classics", "Fiction", "Literary fiction"]
    );
    assert_eq!(form.values.pages, "904");
    assert!(form.values.tags.is_empty());
    assert_eq!(form.values.identifier("isbn"), "9780141439549");
    assert_eq!(form.values.identifier("google"), "g1");
    let mut kept = self::form();
    kept.pages_estimated = false;
    kept.stored.pages = "912".into();
    kept.values.pages = "912".into();
    kept.apply_lookup(&lookup, None);
    assert_eq!(kept.values.pages, "912");
}

fn open_library_lookup() -> MetadataLookup {
    MetadataLookup {
        sources_used: vec!["openlibrary".into(), "google".into()],
        description: Some("<p>A Midlands town.</p>".into()),
        page_count: Some(880),
        genres: vec!["Classics".into(), "Victorian".into(), "Romance".into()],
        identifiers: BTreeMap::new(),
        cover: None,
        field_sources: BTreeMap::from([
            ("description".into(), "Open Library".into()),
            ("pages".into(), "Open Library".into()),
            ("genres".into(), "Open Library".into()),
        ]),
    }
}

#[test]
fn a_fetch_adds_genres_replaces_an_estimate_and_names_its_sources() {
    let mut form = form();
    let filled = form.apply_lookup(&open_library_lookup(), Some("A Midlands town.".into()));
    assert_eq!(filled, 3);
    assert_eq!(
        form.values.genres,
        ["Classics", "Fiction", "Victorian", "Romance"]
    );
    assert_eq!(
        form.added(&Field::Genres),
        Some(vec!["Victorian".to_owned(), "Romance".to_owned()])
    );
    assert_eq!(form.values.pages, "880");
    assert_eq!(
        form.was(&Field::Pages).as_deref(),
        Some("~880 from the word count")
    );
    assert_eq!(form.source(&Field::Pages), Some("Open Library"));
    assert_eq!(form.source(&Field::Title), None);
    assert_eq!(
        form.fetch_notice(),
        Some((
            "Fetched from Open Library. 3 fields changed.".to_owned(),
            "Check them, undo what you don’t want, then save. Tags are never changed by a fetch."
                .to_owned()
        ))
    );
    assert_eq!(form.edit().unwrap().fetched_from, ["openlibrary"]);
    for field in [Field::Pages, Field::Genres, Field::Description] {
        form.undo(&field);
    }
    assert_eq!(form.source(&Field::Pages), None);
    assert!(form.edit().unwrap().fetched_from.is_empty());
}

#[test]
fn a_second_fetch_replaces_what_the_first_fetch_filled_and_keeps_what_the_user_typed() {
    let mut form = form();
    let first = MetadataLookup {
        sources_used: vec!["google".into()],
        description: None,
        page_count: Some(904),
        genres: vec!["Literary fiction".into(), "Victorian".into()],
        identifiers: BTreeMap::from([
            ("google".into(), "g1".into()),
            ("openlibrary".into(), "OL1M".into()),
            ("amazon".into(), "B001".into()),
        ]),
        cover: None,
        field_sources: BTreeMap::new(),
    };
    assert_eq!(form.apply_lookup(&first, None), 5);
    assert_eq!(
        form.values.genres,
        ["Classics", "Fiction", "Literary fiction", "Victorian"]
    );
    assert_eq!(form.values.pages, "904");
    for (scheme, value) in &mut form.values.identifiers {
        if scheme == "amazon" {
            *value = "B999".into();
        }
    }
    let second = MetadataLookup {
        sources_used: vec!["openlibrary".into()],
        description: None,
        page_count: Some(912),
        genres: vec!["Romance".into()],
        identifiers: BTreeMap::from([("openlibrary".into(), "OL2M".into())]),
        cover: None,
        field_sources: BTreeMap::new(),
    };
    assert_eq!(form.apply_lookup(&second, None), 3);
    assert_eq!(form.values.genres, ["Classics", "Fiction", "Romance"]);
    assert_eq!(form.added(&Field::Genres), Some(vec!["Romance".to_owned()]));
    assert_eq!(form.values.pages, "912");
    assert_eq!(form.values.identifier("google"), "");
    assert!(!form.changed(&Field::Identifier("google".into())));
    assert_eq!(form.values.identifier("openlibrary"), "OL2M");
    assert_eq!(form.values.identifier("amazon"), "B999");
    assert_eq!(
        form.fetch_notice().map(|n| n.0).as_deref(),
        Some("Fetched from Open Library. 3 fields changed.")
    );
    let empty = MetadataLookup {
        sources_used: vec!["google".into()],
        ..MetadataLookup::default()
    };
    assert_eq!(form.apply_lookup(&empty, None), 0);
    assert_eq!(form.values.genres, form.stored.genres);
    assert_eq!(form.values.pages, form.stored.pages);
    assert_eq!(form.values.identifier("openlibrary"), "");
    assert_eq!(form.values.identifier("amazon"), "B999");
    assert_eq!(form.changes(), 1);
}

#[test]
fn a_second_fetch_keeps_a_value_that_the_user_changed_after_the_first() {
    let mut form = form();
    let first = MetadataLookup {
        sources_used: vec!["google".into()],
        page_count: Some(904),
        genres: vec!["Victorian".into()],
        ..MetadataLookup::default()
    };
    form.apply_lookup(&first, None);
    form.values.pages = "900".into();
    form.values.genres.retain(|g| g != "Fiction");
    let second = MetadataLookup {
        sources_used: vec!["openlibrary".into()],
        page_count: Some(912),
        genres: vec!["Romance".into()],
        ..MetadataLookup::default()
    };
    form.apply_lookup(&second, None);
    assert_eq!(form.values.pages, "900");
    assert_eq!(form.values.genres, ["Classics", "Victorian", "Romance"]);
}

#[test]
fn a_second_fetch_that_no_source_knows_removes_what_the_first_fetch_filled() {
    let mut form = form();
    let stored = form.values.clone();
    let cover = form.cover.clone();
    let asked = form.edit_book();
    let first = MetadataLookup {
        sources_used: vec!["google".into()],
        description: Some("<p>Another book.</p>".into()),
        page_count: Some(904),
        genres: vec!["Victorian".into()],
        identifiers: BTreeMap::from([("google".into(), "g1".into())]),
        cover: Some(fetched_cover()),
        ..MetadataLookup::default()
    };
    assert!(form.apply_metadata(&first, &asked));
    let filled = form.values.clone();
    assert_ne!(filled.pages, stored.pages);

    assert!(!form.apply_metadata_error(&ApiError::other("Google Books is busy."), &asked));
    assert_eq!(form.values.pages, filled.pages);

    assert!(form.apply_metadata_error(&ApiError::not_found("No source knows it."), &asked));
    assert_eq!(form.values.description, stored.description);
    assert_eq!(form.values.pages, stored.pages);
    assert_eq!(form.values.genres, stored.genres);
    assert_eq!(form.values.identifier("google"), "");
    assert_eq!(form.cover, cover);
    assert_eq!(form.fetch_notice(), None);
    assert_eq!(form.changes(), 0);
}

#[test]
fn a_fetch_with_nothing_new_says_so() {
    let mut form = form();
    let lookup = MetadataLookup {
        sources_used: vec!["google".into()],
        ..MetadataLookup::default()
    };
    assert_eq!(form.apply_lookup(&lookup, None), 0);
    assert_eq!(
        form.fetch_notice().map(|n| n.0).as_deref(),
        Some("Nothing new from Google Books.")
    );
}

#[test]
fn the_cover_line_names_the_new_cover_and_its_source() {
    let mut form = form();
    assert_eq!(form.cover_line(), None);
    form.cover = Some(None);
    assert_eq!(form.cover_line().as_deref(), Some("No cover"));
    let image = CoverImage {
        bytes: vec![1],
        extension: "jpg".into(),
        width: 10,
        height: 15,
        origin: ryn_api::CoverOrigin::Chosen,
        replaces: None,
    };
    form.set_cover(Some(image.clone()), None);
    assert_eq!(form.cover_line().as_deref(), Some("New cover"));
    form.set_cover(Some(image), Some("Open Library".into()));
    assert_eq!(
        form.cover_line().as_deref(),
        Some("New cover · Open\u{a0}Library")
    );
    form.undo(&Field::Cover);
    assert_eq!(form.cover_line(), None);
    assert_eq!(form.cover_from, None);
}

#[test]
fn a_cover_of_fetch_a_cover_shows_both_sizes() {
    let mut form = form();
    let fetched = CoverImage {
        bytes: vec![1],
        extension: "jpg".into(),
        width: 882,
        height: 1200,
        origin: ryn_api::CoverOrigin::Fetched("openlibrary".into()),
        replaces: Some(ryn_api::CoverSize {
            width: 320,
            height: 500,
        }),
    };
    form.set_cover(Some(fetched.clone()), Some("Open Library".into()));
    assert_eq!(
        form.cover_sizes(),
        Some((
            "882\u{a0}×\u{a0}1,200".to_owned(),
            ", now\u{a0}320\u{a0}×\u{a0}500".to_owned(),
            None
        ))
    );
    let smaller = CoverImage {
        width: 200,
        height: 300,
        ..fetched.clone()
    };
    form.set_cover(Some(smaller), Some("Open Library".into()));
    assert_eq!(
        form.cover_sizes().unwrap().2,
        Some("Smaller than the current cover.")
    );
    let chosen = CoverImage {
        origin: ryn_api::CoverOrigin::Chosen,
        replaces: None,
        ..fetched
    };
    form.set_cover(Some(chosen), None);
    assert_eq!(form.cover_sizes(), None);
}

#[test]
fn the_discard_alert_names_the_changed_fields() {
    let mut form = form();
    form.values.title = "Middlemarch".into();
    assert_eq!(form.discard_title(), "Discard 1 change?");
    assert_eq!(form.discard_text(), "The title goes back to what it was.");
    form.values.published = "1871".into();
    assert_eq!(form.discard_title(), "Discard 2 changes?");
    assert_eq!(
        form.discard_text(),
        "The title and the published date go back to what they were."
    );
    form.values.genres = vec![];
    assert_eq!(
        form.discard_text(),
        "The title, the published date and the genres go back to what they were."
    );
    form.values.tags = vec!["x".into()];
    form.values.publisher = "Norton".into();
    assert_eq!(
        form.discard_text(),
        "The title, the publisher and 3 other fields go back to what they were."
    );
    let mut one = self::form();
    one.values.authors = vec![];
    assert_eq!(one.discard_text(), "The authors go back to what they were.");
}

#[test]
fn the_footer_counts_the_changes_and_names_the_device() {
    let mut form = form();
    assert_eq!(form.summary_parts(), ("No changes.".to_owned(), None));
    form.values.title = "Middlemarch".into();
    form.values.published = "1871".into();
    assert_eq!(
        form.summary_parts(),
        (
            "2 changes.".to_owned(),
            Some("Your Kobo keeps the old details until you send the book again.".to_owned())
        )
    );
    form.device = None;
    assert_eq!(form.summary_parts().1, None);
}

fn speaker(id: &str, name: &str, tag: &str, accent: &str, quality: VoiceQuality) -> VoiceOption {
    VoiceOption {
        id: id.into(),
        name: name.into(),
        tag: tag.into(),
        accent: accent.into(),
        quality,
        pack: "natural".into(),
        ready: true,
        prepares_ahead: false,
        min_words: 0,
    }
}

fn english(chosen: Option<&str>) -> SpeakLanguage {
    let mut joe = speaker(
        "standard-joe",
        "Joe",
        "en-US",
        "American",
        VoiceQuality::Standard,
    );
    joe.ready = false;
    let voices = vec![
        speaker(
            "natural-heart",
            "Heart",
            "en-US",
            "American",
            VoiceQuality::Natural,
        ),
        speaker(
            "natural-fable",
            "Fable",
            "en-GB",
            "British",
            VoiceQuality::Natural,
        ),
        speaker(
            "standard-cori",
            "Cori",
            "en-GB",
            "British",
            VoiceQuality::Standard,
        ),
        joe,
    ];
    let voice = chosen.and_then(|id| voices.iter().find(|v| v.id == id).cloned());
    SpeakLanguage {
        language: "en".into(),
        voice: voice.clone().or_else(|| Some(voices[0].clone())),
        chosen: voice.is_some(),
        voices,
        offer: None,
    }
}

#[test]
fn the_voice_is_automatic_with_its_source_until_the_user_chooses_one() {
    let mut form = form();
    assert_eq!(form.voice_text(), "English");
    assert_eq!(
        form.voice_note().as_deref(),
        Some("Automatic · from the spelling")
    );
    form.set_listening(Some(english(None)));
    assert_eq!(form.voice_text(), "Fable");
    assert_eq!(
        form.voice_note().as_deref(),
        Some("Automatic · from the spelling")
    );
    assert!(!form.changed(&Field::Voice));
    form.set_voice(Some("natural-heart".into()));
    assert!(form.changed(&Field::Voice));
    assert_eq!(form.voice_text(), "Heart");
    assert_eq!(form.was(&Field::Voice).as_deref(), Some("Automatic"));
    assert_eq!(form.voice_note(), None);
    assert_eq!(
        form.edit().unwrap().voice,
        Some(Some("natural-heart".into()))
    );
    form.undo(&Field::Voice);
    assert!(!form.changed(&Field::Voice));
    assert_eq!(form.edit().unwrap().voice, None);
}

#[test]
fn the_voice_of_the_language_in_settings_wins_over_the_accent() {
    let mut form = form();
    form.set_listening(Some(english(Some("natural-heart"))));
    assert_eq!(form.voice_text(), "Heart");
    assert_eq!(
        form.voice_note().as_deref(),
        Some("Automatic · from Settings")
    );
    let menu = form.voice_menu();
    assert_eq!(menu.automatic, "Automatic · Heart");
    assert_eq!(menu.automatic_line, "The English voice in Settings");
    assert!(menu.automatic_chosen);
}

#[test]
fn the_menu_lists_the_ready_voices_by_quality_then_the_system_voice() {
    let mut form = form();
    form.set_listening(Some(english(None)));
    let menu = form.voice_menu();
    assert_eq!(menu.automatic, "Automatic · Fable");
    assert_eq!(menu.automatic_line, "The nearest accent of the book");
    let titles: Vec<&str> = menu.groups.iter().map(|g| g.title).collect();
    assert_eq!(titles, ["Natural", "Standard"]);
    let names: Vec<(&str, &str)> = menu.groups[0]
        .voices
        .iter()
        .map(|v| (v.name.as_str(), v.accent.as_str()))
        .collect();
    assert_eq!(names, [("Heart", "American"), ("Fable", "British")]);
    assert_eq!(menu.groups[1].voices.len(), 1);
    assert_eq!(menu.system_line, "Only for looked-up words · English (UK)");
    assert_eq!(
        menu.system, "en-GB",
        "the choice saves the accent of its line"
    );
    assert!(!menu.system_chosen);
}

#[test]
fn a_chosen_voice_reads_chosen_by_you_and_automatic_returns_to_the_detected_one() {
    let mut detail = middlemarch();
    detail.voice.chosen = Some("natural-heart".into());
    let mut form = EditForm::new(library(), &detail, "", None);
    form.set_listening(Some(english(None)));
    assert_eq!(form.voice_text(), "Heart");
    assert_eq!(form.voice_note().as_deref(), Some("Chosen by you"));
    form.set_voice(None);
    assert_eq!(form.voice_text(), "Fable");
    assert_eq!(form.was(&Field::Voice).as_deref(), Some("Heart"));
    assert_eq!(form.edit().unwrap().voice, Some(None));
}

#[test]
fn the_system_voice_speaks_only_looked_up_words() {
    let mut detail = middlemarch();
    detail.voice.chosen = Some("en-GB".into());
    let mut form = EditForm::new(library(), &detail, "", None);
    form.set_listening(Some(english(None)));
    assert_eq!(form.voice_text(), "System voice");
    assert_eq!(
        form.voice_note().as_deref(),
        Some("Chosen by you · only for looked-up words")
    );
    assert!(form.voice_menu().system_chosen);
}

#[test]
fn the_note_says_when_this_mac_has_no_voice_for_the_language() {
    let mut detail = middlemarch();
    detail.voice = BookVoice::default();
    let mut form = EditForm::new(library(), &detail, "", None);
    assert_eq!(form.voice_text(), "English");
    assert_eq!(form.voice_note().as_deref(), Some("Automatic"));
    let mut none = english(None);
    none.voice = None;
    for voice in &mut none.voices {
        voice.ready = false;
    }
    form.set_listening(Some(none));
    assert_eq!(form.voice_text(), "English");
    assert_eq!(
        form.voice_note().as_deref(),
        Some(ryn_api::system::words("Automatic · no English voice on this Mac yet").as_ref())
    );
    let menu = form.voice_menu();
    assert_eq!(menu.automatic, "Automatic");
    assert!(menu.groups.is_empty());
}

#[test]
fn a_change_of_language_sets_the_voice_back_to_automatic() {
    let mut detail = middlemarch();
    detail.voice.chosen = Some("natural-heart".into());
    let mut form = EditForm::new(library(), &detail, "", None);
    form.set_language(Some("tam".into()));
    assert!(form.changed(&Field::Voice));
    assert_eq!(form.values.voice, None);
    assert_eq!(form.voice_text(), "Tamil");
    assert_eq!(form.voice_note().as_deref(), Some("Automatic"));
}

fn literary() -> BookDetail {
    let mut detail = middlemarch();
    detail.section = BookSection {
        automatic: Genre::LiteraryFiction,
        chosen: None,
    };
    detail
}

#[test]
fn the_section_is_automatic_with_its_genre_until_the_owner_chooses_one() {
    let mut form = EditForm::new(library(), &literary(), "", None);
    assert_eq!(form.section_text(), "Automatic (Literary fiction)");
    assert!(form.fields().contains(&Field::Section));
    assert!(!form.changed(&Field::Section));
    assert_eq!(form.edit().unwrap().section, None);
    form.set_section(Some(Genre::HistoricalFiction));
    assert!(form.changed(&Field::Section));
    assert_eq!(form.section_text(), "Historical fiction");
    assert_eq!(
        form.was(&Field::Section).as_deref(),
        Some("Automatic (Literary fiction)")
    );
    assert_eq!(
        form.edit().unwrap().section,
        Some(Some(Genre::HistoricalFiction))
    );
    assert_eq!(
        form.discard_text(),
        "The section in the 3D library goes back to what it was."
    );
    form.undo(&Field::Section);
    assert!(!form.changed(&Field::Section));
    assert_eq!(form.edit().unwrap().section, None);
}

#[test]
fn automatic_clears_the_owners_choice() {
    let mut detail = literary();
    detail.section.chosen = Some(Genre::Fantasy);
    let mut form = EditForm::new(library(), &detail, "", None);
    assert_eq!(form.section_text(), "Fantasy");
    assert!(!form.changed(&Field::Section));
    form.set_section(None);
    assert_eq!(form.section_text(), "Automatic (Literary fiction)");
    assert_eq!(form.was(&Field::Section).as_deref(), Some("Fantasy"));
    assert_eq!(form.edit().unwrap().section, Some(None));
}

#[test]
fn the_section_menu_offers_automatic_then_the_families_then_other() {
    let mut form = EditForm::new(library(), &literary(), "", None);
    let items = form.section_menu();
    assert_eq!(
        items[..4],
        [
            SectionItem::Automatic {
                label: "Automatic (Literary fiction)".into(),
                chosen: true
            },
            SectionItem::Rule,
            SectionItem::Family("Fiction"),
            SectionItem::Genre {
                genre: Genre::LiteraryFiction,
                chosen: false
            },
        ]
    );
    let families: Vec<&str> = items
        .iter()
        .filter_map(|item| match item {
            SectionItem::Family(name) => Some(*name),
            _ => None,
        })
        .collect();
    assert_eq!(
        families,
        [
            "Fiction",
            "Speculative",
            "Young readers",
            "Poetry, drama & comics",
            "Nonfiction"
        ]
    );
    let genres: Vec<Genre> = items
        .iter()
        .filter_map(|item| match item {
            SectionItem::Genre { genre, .. } => Some(*genre),
            _ => None,
        })
        .collect();
    assert_eq!(genres, Genre::ALL);
    assert_eq!(
        items[items.len() - 2..],
        [
            SectionItem::Rule,
            SectionItem::Genre {
                genre: Genre::Other,
                chosen: false
            }
        ]
    );
    form.set_section(Some(Genre::Manga));
    let items = form.section_menu();
    assert!(matches!(
        items[0],
        SectionItem::Automatic { chosen: false, .. }
    ));
    let checked: Vec<&SectionItem> = items
        .iter()
        .filter(|item| matches!(item, SectionItem::Genre { chosen: true, .. }))
        .collect();
    assert_eq!(
        checked,
        [&SectionItem::Genre {
            genre: Genre::Manga,
            chosen: true
        }]
    );
}

fn fetched_cover() -> CoverImage {
    CoverImage {
        bytes: vec![1, 2, 3],
        extension: "png".into(),
        width: 300,
        height: 450,
        origin: Default::default(),
        replaces: None,
    }
}

fn library() -> LibraryId {
    LibraryId("books".into())
}

const OTHER_BOOK: BookId = BookId(2);

fn other_book(form: &EditForm) -> EditBook {
    EditBook {
        book: OTHER_BOOK,
        ..form.edit_book()
    }
}

fn other_library(form: &EditForm) -> EditBook {
    EditBook {
        library: LibraryId("other".into()),
        ..form.edit_book()
    }
}

#[test]
fn the_voice_request_asks_for_the_chosen_language_or_the_default() {
    let mut form = form();
    form.values.language = Some("fra".into());
    let request = form.voice_request(library());
    assert_eq!(request.language, "fra");
    assert_eq!(request.book, form.book);
    form.values.language = None;
    assert_eq!(form.voice_request(library()).language, "eng");
}

#[test]
fn a_voice_reply_for_the_book_of_the_sheet_fills_the_voice_field() {
    let mut form = form();
    let reply = VoiceReply {
        voice: BookVoice {
            automatic: Some("en-AU".into()),
            source: Some(VoiceSource::Isbn),
            chosen: None,
        },
        listen: Some(english(None)),
        audiobook: None,
    };
    let mut other = form.voice_request(library());
    other.book = OTHER_BOOK;
    form.apply_voice(reply.clone(), &other);
    assert_eq!(form.voice_auto.as_deref(), Some("en-GB"));
    assert_eq!(form.listen, None);
    let mut elsewhere = form.voice_request(library());
    elsewhere.library = LibraryId("other".into());
    form.apply_voice(reply.clone(), &elsewhere);
    assert_eq!(form.listen, None);
    let asked = form.voice_request(library());
    form.apply_voice(reply, &asked);
    assert_eq!(form.voice_auto.as_deref(), Some("en-AU"));
    assert_eq!(form.voice_source, Some(VoiceSource::Isbn));
    assert_eq!(form.listen, Some(english(None)));
}

#[test]
fn a_cover_request_names_the_source_of_a_fetched_cover_only() {
    let mut form = form();
    let fetched = form.cover_request(library(), fetch_from("openlibrary"));
    assert_eq!(fetched.from, Some("Open Library".to_owned()));
    assert_eq!(fetched.book, form.book);
    let file = form.cover_request(library(), CoverSource::BookFile);
    assert_eq!(file.from, None);
}

fn fetch_from(source: &str) -> CoverSource {
    CoverSource::FetchFrom {
        source: source.into(),
        query: None,
    }
}

fn typed_form() -> EditForm {
    let mut form = form();
    form.values.title = "  Middlemarch  ".into();
    form.values.authors = vec!["Mary Ann Evans".into()];
    form
}

fn typed_query() -> FetchQuery {
    FetchQuery {
        title: "Middlemarch".into(),
        authors: vec!["Mary Ann Evans".into()],
    }
}

#[test]
fn fetch_a_cover_sends_the_typed_title_and_authors() {
    let mut form = typed_form();

    let fetched = form.cover_request(library(), fetch_from("google"));

    assert_eq!(
        fetched.source,
        CoverSource::FetchFrom {
            source: "google".into(),
            query: Some(typed_query()),
        }
    );
    let all = form.cover_request(library(), CoverSource::Fetch { query: None });
    assert_eq!(
        all.source,
        CoverSource::Fetch {
            query: Some(typed_query()),
        }
    );
}

#[test]
fn fetch_details_sends_the_typed_title_and_authors() {
    let form = typed_form();

    let request = form.metadata_request(library());

    assert_eq!(request.query, typed_query());
    assert_eq!(request.asked, form.edit_book());
}

#[test]
fn a_cover_reply_for_another_book_changes_nothing() {
    let mut form = form();
    let other = other_book(&form);
    assert!(!form.apply_cover(fetched_cover(), Some("Google".into()), &other));
    let elsewhere = other_library(&form);
    assert!(!form.apply_cover(fetched_cover(), Some("Google".into()), &elsewhere));
    assert_eq!(form.cover, None);
    assert_eq!(form.cover_from, None);
    let asked = form.edit_book();
    assert!(form.apply_cover(fetched_cover(), Some("Google".into()), &asked));
    assert_eq!(form.cover, Some(Some(fetched_cover())));
    assert_eq!(form.cover_from.as_deref(), Some("Google"));
}

#[test]
fn a_spine_reply_for_another_book_changes_nothing() {
    let mut form = form();
    let source = SpineSource::File("/images/spine.png".into());
    let preview = spine_preview(SpineOrigin::Chosen);
    let other = other_book(&form);
    assert!(!form.apply_spine(source.clone(), preview.clone(), &other));
    let elsewhere = other_library(&form);
    assert!(!form.apply_spine(source.clone(), preview.clone(), &elsewhere));
    assert_eq!(form.spine, None);
    let asked = form.edit_book();
    assert!(form.apply_spine(source.clone(), preview.clone(), &asked));
    assert_eq!(form.spine, Some(Some(NewSpine { source, preview })));
}

#[test]
fn a_metadata_reply_fills_the_form_with_the_description_as_plain_text() {
    let mut form = form();
    let lookup = open_library_lookup();
    assert!(!form.apply_metadata(&lookup, &other_book(&form)));
    assert!(!form.apply_metadata(&lookup, &other_library(&form)));
    assert_eq!(form.values.description, "A provincial town.");
    assert_eq!(form.fetched, None);
    assert!(form.apply_metadata(&lookup, &form.edit_book()));
    assert_eq!(form.values.description, "A Midlands town.");
    assert_eq!(form.source(&Field::Description), Some("Open Library"));
    assert_eq!(form.cover, None);
}

#[test]
fn a_metadata_reply_with_a_cover_names_the_source_of_the_cover() {
    let mut form = form();
    let mut lookup = open_library_lookup();
    lookup.cover = Some(fetched_cover());
    lookup
        .field_sources
        .insert("cover".into(), "Open Library".into());
    assert!(form.apply_metadata(&lookup, &form.edit_book()));
    assert_eq!(form.cover, Some(Some(fetched_cover())));
    assert_eq!(form.cover_from.as_deref(), Some("Open Library"));
}

#[test]
fn a_cover_of_fetch_metadata_shows_no_sizes() {
    let mut form = form();
    let fetched = CoverImage {
        origin: ryn_api::CoverOrigin::Fetched("openlibrary".into()),
        replaces: Some(ryn_api::CoverSize {
            width: 320,
            height: 500,
        }),
        ..fetched_cover()
    };
    let mut lookup = open_library_lookup();
    lookup.cover = Some(fetched.clone());
    lookup
        .field_sources
        .insert("cover".into(), "Open Library".into());
    assert!(form.apply_metadata(&lookup, &form.edit_book()));
    assert!(form.cover_line().is_some());
    assert_eq!(form.cover_sizes(), None);
    form.set_cover(Some(fetched.clone()), Some("Open Library".into()));
    assert_eq!(form.cover_sizes(), None);
    let asked = form.edit_book();
    assert!(form.apply_cover(fetched, Some("Google".into()), &asked));
    assert!(form.cover_sizes().is_some());
}

#[test]
fn a_saved_edit_shows_how_many_fields_changed() {
    fn saved(fields: &[(&str, Field)]) -> Option<String> {
        let mut state = ViewState::default();
        state.notices.is_error = true;
        state.apply_saved_edit(
            &EditReport {
                changed_fields: fields.iter().map(|(key, _)| (*key).to_owned()).collect(),
            },
            &fields
                .iter()
                .map(|(_, field)| field.clone())
                .collect::<Vec<_>>(),
            None,
        );
        assert!(!state.notices.is_error);
        state.notices.message
    }
    assert_eq!(saved(&[]).as_deref(), Some("Nothing changed."));
    assert_eq!(
        saved(&[("title", Field::Title)]).as_deref(),
        Some("Saved 1 change.")
    );
    assert_eq!(
        saved(&[("title", Field::Title), ("tags", Field::Tags)]).as_deref(),
        Some("Saved 2 changes.")
    );
    let goodreads = Field::Identifier(" GoodReads ".into());
    assert_eq!(
        saved(&[("goodreads identifier", goodreads)]).as_deref(),
        Some("Saved 1 change.")
    );
}

#[test]
fn the_message_after_a_save_says_the_count_of_save() {
    let mut form = form();
    form.values.series = "Dickens Novels".into();
    form.values.number = "2".into();
    assert_eq!(form.save_label(), "Save 2 changes");
    let request = form.save_request().unwrap();
    assert_eq!(request.fields, [Field::Series, Field::Number]);
    let mut state = ViewState::default();
    state.apply_saved_edit(
        &EditReport {
            changed_fields: vec!["series".into()],
        },
        &request.fields,
        request.default_number.as_deref(),
    );
    assert_eq!(state.notices.message.as_deref(), Some("Saved 2 changes."));
}

#[test]
fn an_undo_says_its_field_and_what_it_takes_back() {
    let names =
        |names: &[&str]| -> Vec<String> { names.iter().map(|&name| name.to_owned()).collect() };
    let isbn = || Field::Identifier("isbn".into());
    let goodreads = || Field::Identifier("goodreads".into());
    type Change = Box<dyn Fn(&mut EditForm)>;
    let cases: [(Field, Change, &str, &str); 8] = [
        (
            Field::Title,
            Box::new(|form| form.values.title = "Middlemarch".into()),
            "the title",
            "Was Middlemarch (Penguin Classics)",
        ),
        (
            isbn(),
            Box::new(move |form| assert!(form.set_text(&isbn(), "1".into()))),
            "the ISBN",
            "Was 9780141439549",
        ),
        (
            goodreads(),
            Box::new(move |form| assert!(form.set_text(&goodreads(), "1".into()))),
            "the Goodreads ID",
            "Was 19089",
        ),
        (
            Field::Tags,
            Box::new(move |form| form.values.tags = names(&["poetry"])),
            "the tags",
            "Added poetry",
        ),
        (
            Field::Authors,
            Box::new(move |form| form.values.authors = names(&["George Eliot", "Ann"])),
            "the authors",
            "Added Ann",
        ),
        (
            Field::Authors,
            Box::new(move |form| form.values.authors = names(&["Mary Ann Evans", "Ann"])),
            "the authors",
            "Was George Eliot",
        ),
        (
            Field::Genres,
            Box::new(move |form| form.values.genres = names(&["Classics", "Fiction", "Satire"])),
            "the genres",
            "Added Satire",
        ),
        (
            Field::Genres,
            Box::new(move |form| form.values.genres = names(&["Fiction", "Classics"])),
            "the genres",
            "Was Classics, Fiction",
        ),
    ];
    for (field, change, name, takes_back) in cases {
        let mut form = form();
        assert_eq!(form.undo_description(&field), None, "{field:?}");
        change(&mut form);
        assert_eq!(
            form.undo_spoken(&field),
            format!("Undo the change of {name}")
        );
        let said = form.undo_description(&field);
        assert_eq!(said.as_deref(), Some(takes_back), "{field:?}");
    }
}

#[test]
fn a_name_that_goes_in_or_out_of_a_list_is_spoken() {
    assert_eq!(
        name_added_spoken(&Field::Authors, "Mira Sato"),
        "Added Mira Sato to the authors"
    );
    assert_eq!(
        name_removed_spoken(&Field::Authors, "Unknown"),
        "Removed Unknown from the authors"
    );
}

#[test]
fn the_field_of_an_identifier_says_that_it_is_an_identifier() {
    assert_eq!(identifier_spoken("uri"), "Identifier, Web address");
    assert_eq!(identifier_spoken("lccn"), "Identifier, lccn");
    assert_eq!(identifier_spoken("isbn"), "Identifier, ISBN");
}

#[test]
fn the_end_of_a_fetch_is_one_text_for_a_screen_reader() {
    let mut form = form();
    assert_eq!(form.fetch_spoken(), None);
    let lookup = MetadataLookup {
        sources_used: vec!["openlibrary".into()],
        page_count: Some(904),
        field_sources: BTreeMap::from([("pages".into(), "Open Library".into())]),
        ..MetadataLookup::default()
    };
    form.apply_lookup(&lookup, None);
    assert_eq!(
        form.fetch_spoken().as_deref(),
        Some(
            "Fetched from Open Library. 1 field changed. Check them, undo what you don’t want, then save. Tags are never changed by a fetch."
        )
    );
}

#[test]
fn voices_have_the_names_of_their_language_and_region() {
    assert_eq!(voice_name("en-AU"), "English (Australia)");
    assert_eq!(voice_name("en-GB"), "English (UK)");
    assert_eq!(voice_name("en-US"), "English (US)");
    assert_eq!(voice_name("en-CA"), "English (Canada)");
    assert_eq!(voice_name("en-IN"), "English (India)");
    assert_eq!(voice_name("fr-CA"), "French (Canada)");
    assert_eq!(voice_name("ta-IN"), "Tamil (India)");
    assert_eq!(voice_name("en"), "English");
    assert_eq!(voice_name("en-XY"), "English (XY)");
}

#[test]
fn a_text_field_reads_and_takes_its_text() {
    let mut form = form();
    for (field, stored) in [
        (Field::Title, "Middlemarch (Penguin Classics)"),
        (Field::Series, ""),
        (Field::Number, ""),
        (Field::Publisher, "Penguin Classics"),
        (Field::Published, "29 Apr 2003"),
        (Field::Pages, "~880"),
        (Field::Description, "A provincial town."),
        (Field::Identifier("isbn".into()), "9780141439549"),
    ] {
        assert_eq!(form.text(&field), Some(stored), "{field:?}");
        assert!(form.set_text(&field, "typed".into()), "{field:?}");
        assert_eq!(form.text(&field), Some("typed"), "{field:?}");
        assert!(form.changed(&field), "{field:?}");
    }
    for field in [
        Field::Authors,
        Field::Cover,
        Field::Identifier("asin".into()),
    ] {
        assert_eq!(form.text(&field), None, "{field:?}");
        assert!(!form.set_text(&field, "typed".into()), "{field:?}");
    }
    assert_eq!(form.changes(), 8);
}

#[test]
fn a_list_of_names_adds_and_removes_a_name() {
    let mut form = form();
    assert_eq!(
        form.names(&Field::Genres),
        Some(&["Classics".to_owned(), "Fiction".to_owned()][..])
    );
    assert_eq!(form.names(&Field::Title), None);
    assert!(form.add_name(&Field::Tags, "  Victorian "));
    assert!(!form.add_name(&Field::Tags, "Victorian"));
    assert!(!form.add_name(&Field::Tags, " "));
    assert!(!form.add_name(&Field::Title, "Victorian"));
    assert_eq!(
        form.names(&Field::Tags),
        Some(&["Victorian".to_owned()][..])
    );
    form.remove_name(&Field::Genres, 0);
    form.remove_name(&Field::Genres, 1);
    assert_eq!(form.values.genres, ["Fiction"]);
}

#[test]
fn the_placeholders_follow_the_stored_pages_and_the_genres() {
    let mut form = form();
    for (field, placeholder) in [
        (Field::Title, "Title"),
        (Field::Series, "Not set"),
        (Field::Number, "–"),
        (Field::Pages, "–"),
        (Field::Description, "No description"),
        (Field::Authors, "Add author"),
        (Field::Tags, "Add tag"),
        (Field::Identifier("isbn".into()), "–"),
        (Field::Genres, ""),
    ] {
        assert_eq!(form.placeholder(&field), placeholder, "{field:?}");
    }
    form.stored.pages.clear();
    assert_eq!(form.placeholder(&Field::Pages), "Count words first");
    form.values.genres.clear();
    assert_eq!(form.placeholder(&Field::Genres), "Add genre");
}

#[test]
fn cancel_asks_first_only_with_changes() {
    let mut form = form();
    assert!(!form.needs_discard_confirm());
    form.values.title = "Middlemarch".into();
    assert!(form.needs_discard_confirm());
}

#[test]
fn the_language_menu_lists_the_languages_by_name_and_the_current_code() {
    let codes = language_choices(None);
    assert_eq!(codes.len(), LANGUAGES.len());
    for code in &codes {
        assert_ne!(language_name(code), code, "{code} has a name");
    }
    assert!(
        codes
            .windows(2)
            .all(|w| language_name(&w[0]) <= language_name(&w[1]))
    );
    assert_eq!(language_choices(Some("eng")).len(), LANGUAGES.len());
    let codes = language_choices(Some("xyz"));
    assert_eq!(codes.len(), LANGUAGES.len() + 1);
    assert!(codes.contains(&"xyz".to_owned()));
}

#[test]
fn the_language_menu_offers_modern_greek_and_names_ancient_greek_apart() {
    let codes = language_choices(None);
    assert!(codes.contains(&"ell".to_owned()), "{codes:?}");
    assert!(codes.contains(&"grc".to_owned()), "{codes:?}");
    let codes = language_choices(Some("ell"));
    let names: std::collections::BTreeSet<&str> = codes.iter().map(|c| language_name(c)).collect();
    assert_eq!(names.len(), codes.len(), "{names:?}");
    assert_eq!(language_name("ell"), "Greek");
    assert_ne!(
        crate::format::own_language_name("grc"),
        crate::format::own_language_name("ell")
    );
}

#[test]
fn the_voice_menu_marks_the_choice() {
    let mut form = form();
    form.set_listening(Some(english(None)));
    let menu = form.voice_menu();
    assert!(menu.automatic_chosen);
    assert!(
        menu.groups
            .iter()
            .flat_map(|g| &g.voices)
            .all(|v| !v.chosen)
    );
    assert_eq!(menu.system, "en-GB");
    assert!(!menu.system_chosen);
    form.set_voice(Some("natural-fable".into()));
    let menu = form.voice_menu();
    assert!(!menu.automatic_chosen);
    assert!(menu.groups[0].voices[1].chosen && menu.groups[0].voices[1].id == "natural-fable");
    form.set_voice(Some(menu.system.clone()));
    assert!(form.voice_menu().system_chosen);
    form.values.language = None;
    assert_eq!(
        form.voice_menu().system,
        ryn_api::voice::DEFAULT_LANGUAGE_TAG
    );
}

#[test]
fn cmd_e_edits_the_selection_or_the_book_of_the_book_screen() {
    use crate::state::Screen;
    let mut state = ViewState {
        screen: Screen::Book,
        ..Default::default()
    };
    assert_eq!(state.edit_target(), None);
    let detail = middlemarch();
    state.book.detail = Some(detail.clone());
    assert_eq!(state.edit_target(), None);
    state.book.selected = Some(detail.row.id);
    assert_eq!(state.edit_target(), Some(EditTarget::One(Box::new(detail))));
    state.screen = Screen::Library;
    assert_eq!(state.edit_target(), None);
    state.library.rows = [1, 2]
        .map(|id| BookRow {
            id: BookId(id),
            ..middlemarch().row
        })
        .to_vec();
    state.selection.toggle(BookId(1));
    state.selection.toggle(BookId(2));
    assert_eq!(state.edit_target(), Some(EditTarget::Many));
}

#[test]
fn a_save_without_changes_closes_without_a_call() {
    let mut form = form();
    assert!(matches!(form.save(), Ok(EditSave::Close)));
    form.values.title = "Middlemarch".into();
    let Ok(EditSave::Save(request)) = form.save() else {
        panic!("a changed title is saved");
    };
    assert_eq!(request.book, form.book);
    assert!(!request.changes.is_empty());
    form.values.published = "yesterday".into();
    assert_eq!(
        form.save().err().as_deref(),
        Some("Write the year, or the day, the month and the year: 1871, 29 Apr 2003.")
    );
}

#[test]
fn a_saved_edit_shows_the_library_again_and_the_findings_over_library_health() {
    use crate::state::Screen;
    let report = EditReport {
        changed_fields: vec!["title".into()],
    };
    let mut state = ViewState {
        screen: Screen::Book,
        ..Default::default()
    };
    assert!(!state.edit_closed_reloads_health());
    assert_eq!(
        state.apply_saved_edit(&report, &[Field::Title], None),
        EditSaved {
            refresh: true,
            load_health: false,
        }
    );
    state.screen = Screen::Health;
    assert!(state.edit_closed_reloads_health());
    assert_eq!(
        state.apply_saved_edit(&report, &[Field::Title], None),
        EditSaved {
            refresh: true,
            load_health: true,
        }
    );
}

#[test]
fn the_form_opens_for_an_admin_and_names_the_device_that_holds_the_book() {
    let mut state = ViewState::default();
    state.library.current = Some(library());
    let form = state.edit_form(&middlemarch()).unwrap();
    assert_eq!(form.values.description, "A provincial town.");
    assert_eq!(form.device, None);

    state.sync.device_contents = Some(ryn_api::DeviceContents {
        in_library: vec![BookId(1)],
        not_in_library: vec![],
        registered: None,
        not_yet_added: 0,
    });
    let form = state.edit_form(&middlemarch()).unwrap();
    assert_eq!(form.device.as_deref(), Some("Device"));

    state.server.connection = ryn_api::Connection {
        target: ryn_api::Target::AnotherMac {
            address: "192.168.1.20:7313".into(),
        },
        state: ryn_api::LinkState::Connected,
        level: Some(ryn_api::Level::Guest),
        ..ryn_api::Connection::this_mac("Sid's iMac")
    };
    assert_eq!(state.edit_form(&middlemarch()), None);
}

fn word(runs: &[(&str, bool)]) -> Vec<(String, bool)> {
    runs.iter()
        .map(|(text, bold)| ((*text).to_owned(), *bold))
        .collect()
}

#[test]
fn the_added_names_are_joined_with_commas_and_a_last_and() {
    let mut form = form();
    assert_eq!(form.added_words(&Field::Genres), None);
    form.values.genres.push("Victorian".into());
    assert_eq!(
        form.added_words(&Field::Genres),
        Some(vec![
            word(&[("Added", false)]),
            word(&[("Victorian", true)])
        ])
    );
    form.values.genres.push("Historical fiction".into());
    form.values.genres.push("Satire".into());
    assert_eq!(
        form.added_words(&Field::Genres),
        Some(vec![
            word(&[("Added", false)]),
            word(&[("Victorian", true), (",", false)]),
            word(&[("Historical fiction", true), (" and", false)]),
            word(&[("Satire", true)]),
        ])
    );
}

#[test]
fn the_language_choice_names_the_language_or_says_not_set() {
    let mut form = EditForm::new(library(), &middlemarch(), "", None);
    form.set_language(Some("tam".into()));
    assert_eq!(form.language_text(), ("Tamil".to_owned(), true));
    form.set_language(None);
    assert_eq!(form.language_text(), ("Not set".to_owned(), false));
}

#[test]
fn the_voices_of_a_language_that_the_sheet_no_longer_shows_change_nothing() {
    let mut form = form();
    let lang = |code: &str| {
        let mut row = english(None);
        row.language = code.into();
        Some(row)
    };
    let french = form.set_language(Some("fra".into()));
    let german = form.set_language(Some("deu".into()));
    assert_eq!(french.language, "fra");
    assert_eq!(german.book, form.book);
    form.apply_language_voices(&german, lang("de"));
    form.apply_language_voices(&french, lang("fr"));
    assert_eq!(form.listen, lang("de"));

    let none = form.set_language(None);
    assert_eq!(none.language, ryn_api::voice::DEFAULT_LANGUAGE);
    let mut other = none.clone();
    other.book = OTHER_BOOK;
    form.apply_language_voices(&other, lang("ta"));
    assert_eq!(form.listen, None);
    form.apply_language_voices(&none, lang("en"));
    assert_eq!(form.listen, lang("en"));
}

#[test]
fn undo_of_the_language_takes_back_the_voices_and_the_voice_of_the_other_language() {
    let mut detail = middlemarch();
    for stored in [None, Some("natural-heart")] {
        detail.voice.chosen = stored.map(str::to_owned);
        let mut form = EditForm::new(library(), &detail, "", None);
        form.set_listening(Some(english(None)));
        let chosen = form.set_language(Some("fra".into()));
        let mut french = english(None);
        french.language = "fr".into();
        french.voice = None;
        for voice in &mut french.voices {
            voice.ready = false;
        }
        form.apply_language_voices(&chosen, Some(french));
        form.set_voice(Some("natural-siwis".into()));

        let asked = form.undo(&Field::Language);
        assert_eq!(asked.map(|asked| asked.language).as_deref(), Some("eng"));
        assert_eq!(form.values.voice.as_deref(), stored);
        assert_eq!(form.changes(), 0);
        assert_eq!(form.listen, None, "the voices of French are gone");
        let no_voice = ryn_text::text!("edit-voice-line-none", language = "English");
        assert_ne!(form.voice_menu().automatic_line, no_voice);
    }
}

#[test]
fn the_voices_of_the_first_load_wait_for_no_later_language() {
    let mut form = form();
    let asked = form.voice_request(library());
    let reply = VoiceReply {
        voice: BookVoice {
            automatic: Some("en-AU".into()),
            source: Some(VoiceSource::Isbn),
            chosen: None,
        },
        listen: Some(english(None)),
        audiobook: None,
    };
    let chosen = form.set_language(Some("fra".into()));
    let mut french = english(None);
    french.language = "fr".into();
    form.apply_language_voices(&chosen, Some(french.clone()));
    form.apply_voice(reply, &asked);
    assert_eq!(form.voice_source, Some(VoiceSource::Isbn));
    assert_eq!(form.listen, Some(french));
}

#[test]
fn a_name_of_a_list_says_its_list_and_its_place() {
    assert_eq!(name_place_spoken(&Field::Authors, 1, 2), "Author 1 of 2");
    assert_eq!(name_place_spoken(&Field::Genres, 2, 2), "Genre 2 of 2");
    assert_eq!(name_place_spoken(&Field::Tags, 1, 1), "Tag 1 of 1");
}

#[test]
fn an_empty_number_in_the_series_says_that_it_becomes_1() {
    let mut form = form();
    assert_eq!(
        form.spoken_note(&Field::Number),
        Some("1 if you leave it empty")
    );
    form.values.number = "2".into();
    assert_eq!(
        form.spoken_note(&Field::Number),
        Some("1 if you leave it empty")
    );
    assert_eq!(form.spoken_note(&Field::Pages), form.note(&Field::Pages));
    assert!(form.note(&Field::Pages).is_some());
    form.values.number.clear();
    assert_eq!(form.note(&Field::Number), None);
}

#[test]
fn a_placeholder_of_no_value_is_not_spoken() {
    let mut form = form();
    for field in [
        Field::Series,
        Field::Publisher,
        Field::Number,
        Field::Published,
        Field::Description,
        Field::Identifier("isbn".into()),
        Field::Pages,
    ] {
        assert_eq!(form.spoken_placeholder(&field), None, "{field:?}");
    }
    assert_eq!(form.spoken_placeholder(&Field::Title), Some("Title"));
    assert_eq!(form.spoken_placeholder(&Field::Tags), Some("Add tag"));
    assert_eq!(form.spoken_placeholder(&Field::Authors), Some("Add author"));
    assert_eq!(form.spoken_placeholder(&Field::Genres), None);
    form.stored.pages.clear();
    assert_eq!(
        form.spoken_placeholder(&Field::Pages),
        Some("Count words first")
    );
}

#[test]
fn the_message_after_a_save_says_the_number_that_a_series_gets() {
    let mut form = form();
    form.values.series = "Dickens Novels".into();
    let request = form.save_request().unwrap();
    assert_eq!(request.default_number.as_deref(), Some("1"));
    let mut state = ViewState::default();
    state.apply_saved_edit(
        &EditReport {
            changed_fields: vec!["series".into()],
        },
        &request.fields,
        request.default_number.as_deref(),
    );
    assert_eq!(
        state.notices.message.as_deref(),
        Some("Saved 1 change. The number in the series is 1.")
    );
    let nothing = EditReport {
        changed_fields: vec![],
    };
    state.apply_saved_edit(&nothing, &request.fields, request.default_number.as_deref());
    assert_eq!(state.notices.message.as_deref(), Some("Nothing changed."));
    form.values.number = "2".into();
    assert_eq!(form.save_request().unwrap().default_number, None);
    let mut form = self::form();
    form.values.title = "Middlemarch".into();
    assert_eq!(form.save_request().unwrap().default_number, None);
}

#[test]
fn a_save_of_a_number_without_a_series_says_that_nothing_changed() {
    let mut form = form();
    form.values.number = "2".into();
    let Ok(EditSave::Save(request)) = form.save() else {
        panic!("a typed number is a change of the sheet");
    };
    assert_eq!(request.changes, BookEdit::default());
    let mut state = ViewState::default();
    state.apply_saved_edit(&EditReport::default(), &request.fields, None);
    assert_eq!(state.notices.message.as_deref(), Some("Nothing changed."));
}

fn saved_message(form: &EditForm, changed_fields: &[&str]) -> Option<String> {
    let request = form.save_request().unwrap();
    let report = EditReport {
        changed_fields: changed_fields.iter().map(|f| (*f).to_owned()).collect(),
    };
    let mut state = ViewState::default();
    state.apply_saved_edit(&report, &request.fields, request.default_number.as_deref());
    state.notices.message
}

#[test]
fn the_message_after_a_save_counts_only_what_the_library_changed() {
    let mut form = form();
    form.values.title = "Adam Bede".into();
    form.values.number = "2".into();
    let title = saved_message(&form, &["title"]);
    assert_eq!(title.as_deref(), Some("Saved 1 change."), "no series");

    let mut form = self::form();
    form.values.title = "Adam Bede".into();
    form.values.publisher = "Blackwood".into();
    for (scheme, value) in &mut form.values.identifiers {
        if scheme == "goodreads" {
            *value = "18114322".into();
        }
    }
    let some = saved_message(&form, &["publisher", "goodreads identifier"]);
    assert_eq!(some.as_deref(), Some("Saved 2 changes."), "the same title");

    let mut form = self::form();
    form.stored.series = "Dickens Novels".into();
    form.stored.number = "1".into();
    form.values.series.clear();
    form.values.number = "2".into();
    let series = saved_message(&form, &["series"]);
    assert_eq!(series.as_deref(), Some("Saved 1 change."), "no series left");
}

#[test]
fn the_name_of_the_sheet_says_its_book() {
    let mut form = form();
    assert_eq!(
        form.dialog_spoken(),
        "Edit details of Middlemarch (Penguin Classics), by George Eliot"
    );
    form.stored.authors.clear();
    assert_eq!(
        form.dialog_spoken(),
        "Edit details of Middlemarch (Penguin Classics)"
    );
}

#[test]
fn the_automatic_section_follows_the_tags_and_the_genres_of_the_form() {
    let mut detail = middlemarch();
    detail.genres = vec![];
    detail.tags = vec![];
    detail.section = BookSection {
        automatic: Genre::Other,
        chosen: None,
    };
    let mut form = EditForm::new(library(), &detail, "", None);
    assert_eq!(form.section_text(), "Automatic (Other)");
    assert!(form.add_name(&Field::Tags, "poetry"));
    assert_eq!(form.section_text(), "Automatic (Poetry)");
    assert!(matches!(
        form.section_menu().first(),
        Some(SectionItem::Automatic { label, chosen: true }) if label == "Automatic (Poetry)"
    ));
    form.remove_name(&Field::Tags, 0);
    assert_eq!(form.section_text(), "Automatic (Other)");
    assert!(form.add_name(&Field::Genres, "poetry"));
    assert_eq!(form.section_text(), "Automatic (Poetry)");
}

#[test]
fn the_voice_field_says_that_the_audiobook_plays_only_in_its_voice() {
    let mut form = form();
    assert_eq!(
        form.voice_field_note(),
        "Reads the book aloud and speaks looked-up words."
    );
    let asked = form.voice_request(library());
    let reply = VoiceReply {
        voice: BookVoice::default(),
        listen: None,
        audiobook: Some("Heart".into()),
    };
    form.apply_voice(reply, &asked);
    assert_eq!(
        form.voice_field_note(),
        "The audiobook plays only in Heart. Another voice reads without it."
    );
}
