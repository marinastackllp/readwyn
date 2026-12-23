use super::tests::form;
use super::*;
use std::collections::BTreeMap;

#[test]
fn the_sheet_opens_with_more_details_closed() {
    let form = form();
    assert!(!form.more_open);
    assert_eq!(form.more_label(), "More details");
    assert_eq!(form.more_spoken(), "More details");
}

#[test]
fn the_rare_fields_are_behind_more_details_and_the_common_fields_are_not() {
    for field in [
        Field::Publisher,
        Field::Published,
        Field::Language,
        Field::Pages,
        Field::Voice,
        Field::Section,
        Field::Spine,
        Field::Identifier("isbn".into()),
        Field::Identifier("goodreads".into()),
    ] {
        assert!(in_more(&field), "{field:?} is behind More details");
    }
    for field in [
        Field::Title,
        Field::Authors,
        Field::Series,
        Field::Number,
        Field::Genres,
        Field::Tags,
        Field::Description,
        Field::Cover,
    ] {
        assert!(!in_more(&field), "{field:?} always shows");
    }
}

#[test]
fn more_details_opens_and_closes() {
    let mut form = form();
    form.toggle_more();
    assert!(form.more_open);
    form.toggle_more();
    assert!(!form.more_open);
    form.show_more();
    form.show_more();
    assert!(form.more_open);
}

#[test]
fn closed_more_details_counts_the_changes_of_its_fields() {
    let mut form = form();
    form.values.title = "Middlemarch".into();
    assert_eq!(form.more_changes(), 0);
    assert_eq!(form.more_label(), "More details");
    form.values.published = "1871".into();
    assert_eq!(form.more_changes(), 1);
    assert_eq!(form.more_label(), "More details · 1 change");
    assert_eq!(form.more_spoken(), "More details, 1 change");
    form.set_text(&Field::Identifier("isbn".into()), "9780393974591".into());
    assert_eq!(form.more_changes(), 2);
    assert_eq!(form.more_label(), "More details · 2 changes");
    form.toggle_more();
    assert_eq!(form.more_changes(), 2);
    assert_eq!(form.more_label(), "More details");
    assert_eq!(form.more_spoken(), "More details");
}

#[test]
fn a_fetch_that_changes_a_hidden_field_opens_more_details() {
    let mut form = form();
    let lookup = MetadataLookup {
        sources_used: vec!["openlibrary".into()],
        page_count: Some(904),
        field_sources: BTreeMap::from([("pages".into(), "Open Library".into())]),
        ..MetadataLookup::default()
    };
    form.apply_lookup(&lookup, None);
    assert!(form.changed(&Field::Pages));
    assert!(form.more_open);
}

#[test]
fn a_fetch_that_changes_only_common_fields_keeps_more_details_as_it_was() {
    let lookup = MetadataLookup {
        sources_used: vec!["openlibrary".into()],
        description: Some("<p>A Midlands town.</p>".into()),
        genres: vec!["Victorian".into()],
        field_sources: BTreeMap::from([
            ("description".into(), "Open Library".into()),
            ("genres".into(), "Open Library".into()),
        ]),
        ..MetadataLookup::default()
    };
    let mut closed = form();
    closed.apply_lookup(&lookup, Some("A Midlands town.".into()));
    assert!(closed.changed(&Field::Genres));
    assert!(!closed.more_open, "the fetch changed no hidden field");
    let mut open = form();
    open.toggle_more();
    open.apply_lookup(&lookup, Some("A Midlands town.".into()));
    assert!(open.more_open, "a fetch never closes the section");
}

#[test]
fn the_reply_of_fetch_details_opens_more_details_for_a_new_identifier() {
    let mut form = form();
    let lookup = MetadataLookup {
        sources_used: vec!["google".into()],
        identifiers: BTreeMap::from([("google".into(), "g1".into())]),
        field_sources: BTreeMap::from([("identifiers".into(), "Google Books".into())]),
        ..MetadataLookup::default()
    };
    let asked = form.edit_book();
    assert!(form.apply_metadata(&lookup, &asked));
    assert!(form.changed(&Field::Identifier("google".into())));
    assert!(form.more_open);
}
