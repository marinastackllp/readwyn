use super::tests::form;
use super::*;
use ryn_api::CoverOrigin;
use std::collections::BTreeMap;

fn chosen_cover() -> CoverImage {
    CoverImage {
        bytes: vec![9, 9, 9],
        extension: "jpg".into(),
        width: 600,
        height: 900,
        origin: CoverOrigin::Chosen,
        replaces: None,
    }
}

fn fetched_cover() -> CoverImage {
    CoverImage {
        bytes: vec![1, 2, 3],
        extension: "png".into(),
        width: 800,
        height: 1200,
        origin: CoverOrigin::Fetched("openlibrary".into()),
        replaces: None,
    }
}

#[test]
fn fetch_metadata_keeps_the_cover_that_the_user_chose() {
    let lookup = MetadataLookup {
        sources_used: vec!["openlibrary".into()],
        description: Some("<p>A Midlands town.</p>".into()),
        cover: Some(fetched_cover()),
        field_sources: BTreeMap::from([
            ("description".into(), "Open Library".into()),
            ("cover".into(), "Open Library".into()),
        ]),
        ..MetadataLookup::default()
    };
    for chosen in ["before the fetch", "during the fetch"] {
        let mut form = form();
        let before = form.edit_book();
        assert!(form.apply_cover(chosen_cover(), None, &before));
        let asked = if chosen == "during the fetch" {
            before
        } else {
            form.edit_book()
        };
        assert!(form.apply_metadata(&lookup, &asked));
        assert_eq!(form.values.description, "A Midlands town.", "{chosen}");
        assert_eq!(form.cover, Some(Some(chosen_cover())), "{chosen}");
        assert_eq!(form.source(&Field::Cover), None, "{chosen}");
        let edit = form.edit().expect("every field parses");
        assert_eq!(edit.cover, Some(Some(chosen_cover())), "{chosen}");
    }
}

fn cover_lookup() -> MetadataLookup {
    MetadataLookup {
        sources_used: vec!["openlibrary".into()],
        cover: Some(fetched_cover()),
        field_sources: BTreeMap::from([("cover".into(), "Open Library".into())]),
        ..MetadataLookup::default()
    }
}

fn fetch_from(source: &str) -> CoverSource {
    CoverSource::FetchFrom {
        source: source.into(),
        query: None,
    }
}

#[test]
fn the_reply_of_an_older_cover_request_changes_nothing() {
    let mut form = form();
    let library = form.library.clone();
    let _ = form.cover_request(library.clone(), fetch_from("openlibrary"));
    let first = form.edit_book();
    let _ = form.cover_request(library, fetch_from("google"));
    let second = form.edit_book();
    let google = CoverImage {
        origin: CoverOrigin::Fetched("google".into()),
        ..chosen_cover()
    };

    let late = |form: &mut EditForm| {
        assert!(!form.apply_cover(fetched_cover(), Some("Open Library".into()), &first));
    };
    late(&mut form);
    assert_eq!(form.cover, None, "the newer request still waits");
    assert!(form.apply_cover(google.clone(), Some("Google Books".into()), &second));
    late(&mut form);

    assert_eq!(form.cover, Some(Some(google)));
    assert_eq!(form.cover_from.as_deref(), Some("Google Books"));
}

#[test]
fn a_late_cover_does_not_come_back_after_remove_cover_or_undo() {
    let mut form = form();
    let library = form.library.clone();
    let _ = form.cover_request(library.clone(), fetch_from("openlibrary"));
    let asked = form.edit_book();
    form.set_cover(None, None);
    assert!(!form.apply_cover(fetched_cover(), Some("Open Library".into()), &asked));
    assert_eq!(form.cover, Some(None));

    let _ = form.cover_request(library, fetch_from("openlibrary"));
    let asked = form.edit_book();
    form.undo(&Field::Cover);
    assert!(!form.apply_cover(fetched_cover(), Some("Open Library".into()), &asked));
    assert_eq!(form.cover, None);
}

#[test]
fn a_late_fetch_details_keeps_the_cover_that_the_user_chose_after_it() {
    let mut removed = form();
    let asked = removed.edit_book();
    removed.set_cover(None, None);
    assert!(removed.apply_metadata(&cover_lookup(), &asked));
    assert_eq!(removed.cover, Some(None));

    let mut fetched = form();
    let asked = fetched.edit_book();
    let google = CoverImage {
        origin: CoverOrigin::Fetched("google".into()),
        ..chosen_cover()
    };
    fetched.set_cover(Some(google.clone()), Some("Google Books".into()));
    assert!(fetched.apply_metadata(&cover_lookup(), &asked));
    assert_eq!(fetched.cover, Some(Some(google)));
    assert_eq!(fetched.cover_from.as_deref(), Some("Google Books"));
}

#[test]
fn a_late_spine_does_not_come_back_after_a_newer_choice() {
    let spine = |name: &str| SpineSource::File(format!("/images/{name}.png").into());
    let preview = |width| SpinePreview {
        bytes: vec![1],
        extension: "png".into(),
        width,
        height: 900,
        origin: SpineOrigin::Chosen,
    };
    let mut form = form();
    let library = form.library.clone();
    let _ = form.spine_request(library.clone(), spine("first"));
    let first = form.edit_book();
    let _ = form.spine_request(library, spine("second"));
    let second = form.edit_book();

    assert!(!form.apply_spine(spine("first"), preview(60), &first));
    assert_eq!(form.spine, None, "the newer request still waits");
    assert!(form.apply_spine(spine("second"), preview(80), &second));
    assert!(!form.apply_spine(spine("first"), preview(60), &first));
    assert_eq!(form.spine_size(), Some((80, 900)));

    let takes_back: [fn(&mut EditForm); 2] = [
        |form| {
            form.undo(&Field::Spine);
        },
        |form| form.set_spine(None),
    ];
    for take_back in takes_back {
        let asked = form.edit_book();
        take_back(&mut form);
        assert!(!form.apply_spine(spine("first"), preview(60), &asked));
        assert_eq!(form.spine, None);
    }
}

#[test]
fn an_image_of_the_user_in_place_of_a_fetched_cover_has_no_source() {
    let mut form = form();
    assert!(form.apply_metadata(&cover_lookup(), &form.edit_book()));
    assert_eq!(form.edit().unwrap().fetched_from, ["openlibrary"]);

    let asked = form.edit_book();
    assert!(form.apply_cover(chosen_cover(), None, &asked));

    assert_eq!(form.cover_line().as_deref(), Some("New cover"));
    assert!(form.edit().unwrap().fetched_from.is_empty());
}

#[test]
fn a_value_that_the_user_types_over_a_fetched_value_has_no_source() {
    let mut form = form();
    let lookup = MetadataLookup {
        sources_used: vec!["openlibrary".into()],
        description: Some("<p>A Midlands town.</p>".into()),
        page_count: Some(904),
        genres: vec!["Victorian".into(), "Romance".into()],
        ..MetadataLookup::default()
    };
    assert!(form.apply_metadata(&lookup, &form.edit_book()));
    assert_eq!(form.source(&Field::Pages), Some("Open Library"));

    form.values.pages = "910".into();
    form.values.description = "My own words.".into();
    assert_eq!(form.source(&Field::Pages), None);
    assert_eq!(form.source(&Field::Description), None);

    form.values.genres = vec!["Victorian".into(), "My genre".into()];
    assert_eq!(form.source(&Field::Genres), Some("Open Library"));
    assert_eq!(form.edit().unwrap().fetched_from, ["openlibrary"]);
    form.values.genres = vec!["My genre".into()];
    assert_eq!(form.source(&Field::Genres), None);
    assert!(form.edit().unwrap().fetched_from.is_empty());
}

#[test]
fn a_fetch_without_a_cover_keeps_the_source_and_the_sizes_of_the_cover_in_the_sheet() {
    let mut form = form();
    let google = CoverImage {
        width: 200,
        height: 300,
        origin: CoverOrigin::Fetched("google".into()),
        replaces: Some(ryn_api::CoverSize {
            width: 320,
            height: 500,
        }),
        ..fetched_cover()
    };
    let shows_google = |form: &EditForm| {
        assert_eq!(form.cover, Some(Some(google.clone())));
        assert_eq!(
            form.cover_line().as_deref(),
            Some("New cover · Google\u{a0}Books")
        );
        assert_eq!(
            form.cover_sizes().and_then(|sizes| sizes.2),
            Some("Smaller than the current cover.")
        );
    };
    let asked = form.edit_book();
    assert!(form.apply_cover(google.clone(), Some("Google Books".into()), &asked));
    shows_google(&form);
    let no_cover = MetadataLookup {
        cover: None,
        ..cover_lookup()
    };

    assert!(form.apply_metadata(&no_cover, &form.edit_book()));
    shows_google(&form);

    assert!(form.apply_metadata(&cover_lookup(), &form.edit_book()));
    assert_eq!(
        form.cover_line().as_deref(),
        Some("New cover · Open\u{a0}Library")
    );
    assert!(form.apply_metadata(&no_cover, &form.edit_book()));
    shows_google(&form);
}
