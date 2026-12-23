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
    let mut form = form();
    let book = form.edit_book();

    assert!(form.apply_cover(chosen_cover(), None, &book));
    assert_eq!(form.cover, Some(Some(chosen_cover())));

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
    assert!(form.apply_metadata(&lookup, &book));
    assert_eq!(form.values.description, "A Midlands town.");

    assert_eq!(
        form.cover,
        Some(Some(chosen_cover())),
        "bug: \"Fetch details\" replaced the cover that the user chose in the sheet with \
         the fetched cover (a fetch proposes its cover only if the \
         user did not choose the current cover)"
    );
    let edit = form.edit().expect("every field parses");
    assert_eq!(
        edit.cover,
        Some(Some(chosen_cover())),
        "bug: \"Save\" would store the fetched cover, not the image that the user chose"
    );
}
