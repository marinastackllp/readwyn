use super::tests::form;
use super::*;
use std::collections::BTreeMap;

const TYPED: &str = "My own words.";

fn lookup(description: &str) -> MetadataLookup {
    MetadataLookup {
        sources_used: vec!["openlibrary".into()],
        description: Some(format!("<p>{description}</p>")),
        genres: vec!["Victorian".into()],
        field_sources: BTreeMap::from([
            ("description".into(), "Open Library".into()),
            ("genres".into(), "Open Library".into()),
        ]),
        ..MetadataLookup::default()
    }
}

fn fetch(form: &mut EditForm, description: &str) {
    let book = form.edit_book();
    assert!(form.apply_metadata(&lookup(description), &book));
}

fn assert_typed_text_stays(form: &EditForm) {
    assert_eq!(form.values.description, TYPED);
    assert_eq!(form.source(&Field::Description), None);
    assert_eq!(form.source(&Field::Genres), Some("Open Library"));
    let edit = form.edit().expect("every field parses");
    assert_eq!(edit.description, Some(Some(TYPED.to_owned())));
}

#[test]
fn a_fetch_keeps_the_description_that_the_user_typed_before_it() {
    let mut form = form();
    assert!(form.set_text(&Field::Description, TYPED.into()));
    fetch(&mut form, "A Midlands town.");
    assert_typed_text_stays(&form);
    fetch(&mut form, "A town in the Midlands.");
    assert_typed_text_stays(&form);
}

#[test]
fn a_second_fetch_keeps_the_description_that_the_user_typed_over_the_first() {
    let mut form = form();
    fetch(&mut form, "A Midlands town.");
    assert_eq!(form.values.description, "A Midlands town.");
    assert!(form.set_text(&Field::Description, TYPED.into()));
    fetch(&mut form, "A town in the Midlands.");
    assert_typed_text_stays(&form);
}

#[test]
fn a_fetch_replaces_a_description_that_the_user_did_not_type() {
    let mut form = form();
    for fetched in ["A Midlands town.", "A town in the Midlands."] {
        fetch(&mut form, fetched);
        assert_eq!(form.values.description, fetched);
        assert_eq!(form.source(&Field::Description), Some("Open Library"));
    }
    assert!(form.set_text(&Field::Description, " ".into()));
    fetch(&mut form, "A Midlands town.");
    assert_eq!(form.values.description, "A Midlands town.");
}
