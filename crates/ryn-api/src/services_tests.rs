use super::*;
use crate::ReadingStatus;

fn reading() -> ServiceBookState {
    ServiceBookState {
        status: Some(ReadingStatus::CurrentlyReading),
        shelves: vec!["fiction".into()],
        ..ServiceBookState::default()
    }
}

fn owned() -> ServiceBookState {
    ServiceBookState {
        shelves: vec!["fiction".into(), "owned".into()],
        rating: Some(8),
        ..reading()
    }
}

#[test]
fn each_shelf_is_a_field_of_its_own() {
    let mut after = reading();
    after.shelves = vec!["owned".into()];
    assert_eq!(
        reading().fields_that_differ(&after),
        [
            ServiceField::Shelf("fiction".into()),
            ServiceField::Shelf("owned".into()),
        ]
    );
}

#[test]
fn the_fields_come_in_the_order_of_the_review() {
    let after = ServiceBookState {
        edition: None,
        status: Some(ReadingStatus::Read),
        shelves: vec!["owned".into()],
        rating: Some(6),
        review: Some("Good.".into()),
        review_spoilers: true,
        read_at: Some(Timestamp(86_400_000)),
    };
    assert_eq!(
        ServiceBookState::default().fields_that_differ(&after),
        [
            ServiceField::Status,
            ServiceField::Shelf("owned".into()),
            ServiceField::Rating,
            ServiceField::Review,
            ServiceField::Spoilers,
            ServiceField::DateRead,
        ]
    );
}

#[test]
fn take_adds_and_removes_one_shelf_and_keeps_the_order() {
    let mut state = ServiceBookState {
        shelves: vec!["b".into(), "d".into()],
        ..ServiceBookState::default()
    };
    let from = ServiceBookState {
        shelves: vec!["a".into(), "c".into()],
        ..ServiceBookState::default()
    };
    state.take(&ServiceField::Shelf("c".into()), &from);
    state.take(&ServiceField::Shelf("d".into()), &from);
    assert_eq!(state.shelves, ["b", "c"]);
}

#[test]
fn only_keeps_the_chosen_fields_of_a_change() {
    let change = ServiceStateChange {
        before: Some(reading()),
        after: owned(),
    };
    let shelf = change
        .only(&[ServiceField::Shelf("owned".into())])
        .expect("a change");
    assert_eq!(shelf.fields(), [ServiceField::Shelf("owned".into())]);
    assert_eq!(shelf.after.rating, None);
    assert_eq!(change.only(&[ServiceField::Review]), None);
}

#[test]
fn a_field_is_the_same_only_with_the_same_values_on_both_sides() {
    let change = ServiceStateChange {
        before: Some(reading()),
        after: owned(),
    };
    let mut later = change.clone();
    later.after.rating = Some(10);
    assert!(change.same_field(&later, &ServiceField::Shelf("owned".into())));
    assert!(!change.same_field(&later, &ServiceField::Rating));
    let mut new_book = change.clone();
    new_book.before = None;
    assert!(!change.same_field(&new_book, &ServiceField::Shelf("owned".into())));
}

#[test]
fn linked_gives_the_fields_of_the_link_or_the_field_alone() {
    let change = ServiceChange {
        book: BookId(1),
        title: "Middlemarch".into(),
        remote_id: "9".into(),
        to_service: Some(ServiceStateChange {
            before: Some(reading()),
            after: ServiceBookState {
                status: Some(ReadingStatus::Read),
                read_at: Some(Timestamp(86_400_000)),
                ..owned()
            },
        }),
        from_service: None,
        remote_updated: None,
        links: vec![ServiceLink {
            direction: ServiceDirection::ToService,
            fields: vec![ServiceField::Status, ServiceField::DateRead],
        }],
        unpicked: Vec::new(),
        removed: false,
        cuts_review: false,
        leaves_reads: false,
    };
    assert_eq!(
        change.linked(ServiceDirection::ToService, &ServiceField::DateRead),
        [ServiceField::Status, ServiceField::DateRead]
    );
    assert_eq!(
        change.linked(ServiceDirection::ToService, &ServiceField::Rating),
        [ServiceField::Rating]
    );
    let part = change
        .only(&[ServiceField::Shelf("owned".into())], &[])
        .expect("a change");
    assert!(part.links.is_empty());
    let whole = change
        .only(&change.fields(ServiceDirection::ToService), &[])
        .expect("a change");
    assert_eq!(whole, change);
}

#[test]
fn a_review_that_differs_only_in_line_breaks_is_the_same_review() {
    let mut library = reading();
    library.review = Some("4.5/5\n\nLoved the lore.".into());
    let mut goodreads = reading();
    goodreads.review = Some("4.5/5\nLoved the lore. ".into());
    assert!(library.fields_that_differ(&goodreads).is_empty());

    goodreads.review = Some("4.5/5\nLoved the myths.".into());
    assert_eq!(
        library.fields_that_differ(&goodreads),
        [ServiceField::Review]
    );
}

#[test]
fn a_difference_of_white_space_without_a_line_break_is_no_change() {
    for other in [
        "a  b",
        "a\tb",
        "a\u{a0}b",
        "a\u{a0}\u{a0}b",
        "a\u{2003}b",
        "a\u{3000} b",
    ] {
        assert!(same_review(Some(other), Some("a b")), "{other:?}");
    }
    assert!(!same_review(Some("a b"), Some("ab")));
}

#[test]
fn a_line_break_counts_but_not_the_number_of_line_breaks() {
    for other in ["a\nb", "a\n\nb", "a \n b", "a\r\n\r\nb", "a\u{2028}b"] {
        assert!(same_review(Some(other), Some("a\nb")), "{other:?}");
        assert!(!same_review(Some(other), Some("a b")), "{other:?}");
    }
    assert!(!same_review(Some("a\nb"), Some("ab")));
}

#[test]
fn white_space_at_the_ends_of_a_review_does_not_count() {
    assert!(same_review(Some("  Good.\n"), Some("Good.")));
}

#[test]
fn a_review_without_a_word_is_no_review() {
    assert!(same_review(Some(" \n"), None));
    assert!(!same_review(Some("Good."), None));
}

#[test]
fn a_review_on_the_service_that_is_the_start_of_the_review_is_the_review() {
    let full = "Another solid read.\n\nThat being said, I prefer the other one.";
    assert!(same_review_on_service(Some(full), Some(full)));
    assert!(same_review_on_service(
        Some(full),
        Some("Another solid read.\nThat being said, I pre")
    ));
    assert!(same_review_on_service(
        Some(full),
        Some("Another solid read.")
    ));
}

#[test]
fn a_review_on_the_service_that_is_longer_or_starts_otherwise_is_another_review() {
    let full = "Another solid read.";
    assert!(!same_review_on_service(
        Some(full),
        Some("Another solid read. And more.")
    ));
    assert!(!same_review_on_service(
        Some(full),
        Some("Another good read.")
    ));
    assert!(!same_review_on_service(Some(full), Some("Another\nsolid")));
    assert!(!same_review_on_service(Some(full), None));
    assert!(!same_review_on_service(None, Some(full)));
    assert!(same_review_on_service(None, None));
}

#[test]
fn the_start_of_a_review_on_the_service_is_no_change_if_the_service_can_have_cut_it() {
    let mut library = reading();
    library.review = Some("A long review that Goodreads cuts.".into());
    let mut goodreads = reading();
    goodreads.review = Some("A long review that Good".into());
    assert_eq!(
        library.fields_that_differ(&goodreads),
        [ServiceField::Review]
    );
    assert!(
        library
            .fields_that_differ_on_service(&goodreads, true)
            .is_empty()
    );
    assert_eq!(
        library.fields_that_differ_on_service(&goodreads, false),
        [ServiceField::Review]
    );
}

#[test]
fn a_shelf_name_in_two_unicode_forms_is_one_shelf() {
    let on = |shelves: &[&str]| ServiceBookState {
        shelves: shelves.iter().map(|&s| s.to_owned()).collect(),
        ..ServiceBookState::default()
    };
    let (composed, decomposed) = ("caf\u{e9}", "cafe\u{301}");
    assert_eq!(on(&[composed]).fields_that_differ(&on(&[decomposed])), []);
    let both = on(&[decomposed, composed]);
    assert_eq!(both.fields_that_differ(&on(&[composed])), []);
    let fields = both.fields_that_differ(&on(&[]));
    assert_eq!(fields.len(), 1, "{fields:?}");
    let mut left = both.clone();
    left.take(&fields[0], &on(&[]));
    assert_eq!(left, on(&[]));
}
