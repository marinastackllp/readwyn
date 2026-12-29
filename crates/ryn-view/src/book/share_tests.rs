use ryn_api::{ReadOutcome, ReadRecord, Timestamp};

use super::super::tests::middlemarch;
use super::*;

const MAY_30: Timestamp = Timestamp(1_780_142_400_000);

fn read(number: u32, outcome: ReadOutcome, finished: Option<Timestamp>) -> ReadRecord {
    ReadRecord {
        number,
        started: None,
        finished,
        outcome,
        rating: None,
    }
}

#[test]
fn the_card_shows_the_book_the_rating_and_the_review() {
    let mut detail = middlemarch();
    detail.review = Some("  Eliot writes about ordinary people.\n".into());
    detail.reads = vec![read(1, ReadOutcome::Finished, Some(MAY_30))];
    assert_eq!(
        review_card(&detail),
        Some(ReviewCardText {
            kicker: "Review".into(),
            title: "Middlemarch".into(),
            author: Some("George Eliot".into()),
            rating: Some(8),
            review: "Eliot writes about ordinary people.".into(),
            finished: Some("Finished 30\u{a0}May\u{a0}2026".into()),
            spoilers: false,
        })
    );
}

#[test]
fn only_a_finished_last_read_gives_the_date() {
    let mut detail = middlemarch();
    detail.reads = vec![
        read(1, ReadOutcome::Finished, Some(MAY_30)),
        read(2, ReadOutcome::InProgress, None),
    ];
    assert_eq!(review_card(&detail).unwrap().finished, None);
    detail.reads = vec![];
    assert_eq!(review_card(&detail).unwrap().finished, None);
}

#[test]
fn the_card_joins_the_authors_and_leaves_out_a_missing_author() {
    for (authors, shown) in [
        (
            vec!["Terry Pratchett", " ", "Neil Gaiman"],
            Some("Terry Pratchett, Neil Gaiman"),
        ),
        (vec![], None),
        (vec!["Unknown"], None),
    ] {
        let mut detail = middlemarch();
        detail.row.authors = authors.iter().map(|&name| name.into()).collect();
        let card = review_card(&detail).unwrap();
        assert_eq!(card.author.as_deref(), shown, "{authors:?}");
    }
}

#[test]
fn the_card_leaves_out_a_missing_rating() {
    for rating in [None, Some(0)] {
        let mut detail = middlemarch();
        detail.row.rating = rating;
        assert_eq!(review_card(&detail).unwrap().rating, None, "{rating:?}");
    }
}

#[test]
fn a_book_without_review_text_has_nothing_to_share() {
    let mut detail = middlemarch();
    assert!(can_share_review(&detail));
    for review in [None, Some(String::new()), Some(" \n ".into())] {
        detail.review = review;
        assert!(!can_share_review(&detail));
        assert_eq!(review_card(&detail), None);
    }
}

#[test]
fn the_file_name_holds_only_characters_that_every_system_allows() {
    assert_eq!(review_image_name("Middlemarch"), "Middlemarch – review.png");
    assert_eq!(
        review_image_name("Kafka: The Trial / Der Process?"),
        "Kafka The Trial Der Process – review.png"
    );
    assert_eq!(review_image_name(" ... "), "Book review.png");
    assert_eq!(review_image_name(""), "Book review.png");
}

#[test]
fn the_card_carries_the_spoiler_flag_of_the_review() {
    let mut detail = middlemarch();
    assert!(!review_card(&detail).unwrap().spoilers);
    detail.review_spoilers = true;
    assert!(review_card(&detail).unwrap().spoilers);
}

#[test]
fn the_file_name_of_a_long_title_fits_the_file_system() {
    let name = review_image_name(&"あ".repeat(300));
    assert!(name.starts_with("あああ"), "{name}");
    assert!(name.ends_with(" – review.png"), "{name}");
    assert!(name.len() <= 255, "{} bytes", name.len());
}
