//! The sheet of a shelf by hand (`LibraryShelfEdit.dc.html`, `LibraryShelfNameTaken.dc.html`,
//! `LibraryShelfDelete.dc.html`): the name, the rename, and the delete.

use super::*;
use ryn_api::FacetValue;

fn facets() -> Facets {
    let shelf = |value: &str, count| FacetValue {
        value: value.into(),
        count,
    };
    Facets {
        shelves: vec![shelf("Victorian", 3), shelf("Book club", 1)],
        smart_shelves: vec![SmartShelf {
            id: "a".into(),
            name: "Short reads".into(),
            ..SmartShelf::default()
        }],
        ..Facets::default()
    }
}

fn main() -> LibraryId {
    LibraryId("main".into())
}

#[test]
fn the_sheet_of_a_shelf_by_hand_has_only_its_name() {
    let sheet = SmartForm::of_hand_shelf("Victorian");
    assert!(sheet.is_by_hand());
    assert!(!SmartForm::default().is_by_hand());
    assert_eq!(sheet.name, "Victorian");
    assert_eq!(sheet.title(), "Edit shelf");
    assert_eq!(
        sheet.sheet_line(),
        "You put the books on this shelf by hand."
    );
    assert_eq!(SmartForm::default().sheet_line(), text!("smart-sheet-line"));
    assert_eq!(sheet.save_label(), "Save");
    // No rule: the sheet of a shelf by hand saves its name alone.
    assert!(sheet.rules.rules.is_empty());
    assert!(sheet.can_save(&facets()));
}

#[test]
fn a_shelf_by_hand_keeps_its_own_name_and_refuses_a_taken_one() {
    let facets = facets();
    let mut sheet = SmartForm::of_hand_shelf("Victorian");
    for own in ["Victorian", "victorian", " VICTORIAN novels"] {
        sheet.name = own.into();
        assert!(!sheet.name_taken(&facets), "{own:?}");
        assert!(sheet.can_save(&facets), "{own:?}");
    }
    // Another shelf, a smart shelf, and a status: a status is a shelf of its own on a
    // reading service.
    for taken in ["book club ", "SHORT READS", "read", "to-read"] {
        sheet.name = taken.into();
        assert!(sheet.name_taken(&facets), "{taken:?}");
        assert!(!sheet.can_save(&facets), "{taken:?}");
    }
    sheet.name = "  ".into();
    assert!(!sheet.name_taken(&facets));
    assert!(!sheet.can_save(&facets));
}

#[test]
fn the_rename_names_the_stored_shelf_and_the_typed_name() {
    let facets = facets();
    let mut sheet = SmartForm::of_hand_shelf("Victorian");
    sheet.name = "  Victorian novels ".into();
    let request = sheet
        .rename_request(main(), &facets)
        .expect("the name is free");
    assert_eq!(request.shelf, "Victorian");
    assert_eq!(request.name, "Victorian novels");
    assert_eq!(request.library, main());
    // The sheet of a shelf by hand makes no smart shelf, and the sheet of a smart shelf
    // renames no shelf by hand.
    assert!(sheet.save_request(main(), &facets).is_none());
    let smart = SmartForm::of_shelf(&facets.smart_shelves[0]);
    assert!(smart.rename_request(main(), &facets).is_none());
    sheet.name = "Book club".into();
    assert!(sheet.rename_request(main(), &facets).is_none());
}

#[test]
fn the_delete_takes_the_stored_shelf_and_its_alert_counts_its_books() {
    let mut facets = facets();
    let mut sheet = SmartForm::of_hand_shelf("Victorian");
    sheet.name = "Typed".into();
    let request = sheet.shelf_delete_request(main()).expect("a shelf by hand");
    assert_eq!(request.shelf, "Victorian");
    assert!(sheet.delete_request(main()).is_none());
    let smart = SmartForm::of_shelf(&facets.smart_shelves[0]);
    assert!(smart.shelf_delete_request(main()).is_none());

    let place = if ryn_text::SYSTEM == "mac" {
        "Mac"
    } else {
        "computer"
    };
    let alert = sheet.delete_alert(&facets);
    assert_eq!(alert.title, "Delete “Victorian”?");
    assert_eq!(
        alert.message,
        format!(
            "The 3 books stay in your library and leave this shelf, on every {place}. This can’t be undone."
        )
    );
    facets.shelves[0].count = 1;
    assert_eq!(
        sheet.delete_alert(&facets).message,
        format!(
            "The book stays in your library and leaves this shelf, on every {place}. This can’t be undone."
        )
    );
}

#[test]
fn a_renamed_shelf_stays_chosen_and_a_deleted_shelf_leaves_the_filter() {
    let mut library = LibraryState::default();
    library.toggle_facet(FacetKind::Shelf, "Victorian");
    library.toggle_facet(FacetKind::Shelf, "Book club");
    library.apply_rename_shelf("Victorian", "Victorian novels");
    assert!(!library.facet_active(FacetKind::Shelf, "Victorian"));
    assert!(library.facet_active(FacetKind::Shelf, "Victorian novels"));
    assert!(library.facet_active(FacetKind::Shelf, "Book club"));

    library.apply_delete_shelf("Book club");
    assert!(!library.facet_active(FacetKind::Shelf, "Book club"));
    assert!(library.facet_active(FacetKind::Shelf, "Victorian novels"));

    // A shelf that the filter does not choose stays out of it.
    library.apply_rename_shelf("Poetry", "Poems");
    assert!(!library.facet_active(FacetKind::Shelf, "Poems"));
    library.apply_delete_shelf("Poems");
    assert!(!library.facet_active(FacetKind::Shelf, "Poems"));
}
