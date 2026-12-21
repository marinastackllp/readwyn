//! "Fetch details" in the edit sheet keeps the cover that the user chose.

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

    // "Change cover › Choose an image…": the backend reads the file, and the sheet takes
    // it (`LibraryWindow::load_cover` → `EditForm::apply_cover`).
    assert!(form.apply_cover(chosen_cover(), None, &book));
    assert_eq!(form.cover, Some(Some(chosen_cover())));

    // Then "Fetch details" in the sheet, to fill the description. The backend proposes a
    // cover because the stored cover of the book is smaller (`lookup_metadata` of
    // `ryn_details::found_details` compares only the stored cover: it does not know the
    // image of the sheet).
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
         the fetched cover (docs/features.md row 5: a fetch proposes its cover only if the \
         user did not choose the current cover)"
    );
    let edit = form.edit().expect("every field parses");
    assert_eq!(
        edit.cover,
        Some(Some(chosen_cover())),
        "bug: \"Save\" would store the fetched cover, not the image that the user chose"
    );
}
