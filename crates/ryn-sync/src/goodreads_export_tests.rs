use ryn_api::ReadingStatus;

use super::*;

const EXPORT: &str = include_str!("../tests/data/goodreads_library_export.csv");

fn books() -> Vec<RemoteBook> {
    let rows = read_export(EXPORT).unwrap();
    rows.into_iter().map(|row| row.book).collect()
}

fn book(id: &str) -> RemoteBook {
    books().into_iter().find(|b| b.remote_id == id).unwrap()
}

#[test]
fn the_export_of_the_account_for_tests_reads_each_book() {
    let books = books();
    assert_eq!(books.len(), 13);
    let dunes: Vec<&str> = books
        .iter()
        .filter(|b| b.title == "Dune (Dune, #1)")
        .map(|b| b.remote_id.as_str())
        .collect();
    assert_eq!(dunes, ["261043057", "234225"]);
}

#[test]
fn ratings_keep_their_quarter_stars_and_zero_is_no_rating() {
    assert_eq!(
        book("48787156").state.rating,
        Some(13),
        "The Little Prince, 3.25"
    );
    assert_eq!(
        book("54493401").state.rating,
        Some(15),
        "Project Hail Mary, 3.75"
    );
    assert_eq!(book("6752187").state.rating, Some(16));
    assert_eq!(book("261043057").state.rating, None, "0.0");
}

#[test]
fn the_exclusive_shelf_is_the_status_and_the_other_shelves_stay() {
    let emma = book("6969");
    assert_eq!(emma.state.status, Some(ReadingStatus::ToRead));
    assert!(emma.state.shelves.is_empty(), "{:?}", emma.state.shelves);
    let left_hand = book("18423");
    assert_eq!(left_hand.state.status, Some(ReadingStatus::DidNotFinish));
    assert!(left_hand.state.shelves.is_empty());
    let messiah = book("44492285");
    assert_eq!(messiah.state.status, Some(ReadingStatus::CurrentlyReading));
    assert_eq!(messiah.state.shelves, ["owned"]);
    let piranesi = book("50202953");
    assert_eq!(piranesi.state.status, Some(ReadingStatus::Read));
    assert_eq!(piranesi.state.shelves, ["favorites"]);
    assert_eq!(book("234225").state.shelves, ["favorites", "owned"]);
}

#[test]
fn a_review_keeps_every_character_and_its_blank_lines() {
    let potter = book("42844155").state.review.unwrap();
    assert!(potter.starts_with("Re-read this with my niece & it was"));
    assert!(
        potter.contains("bathroom. <3\n\nI had forgotten"),
        "{potter}"
    );
    assert!(potter.ends_with("Took me >20 years to come back to it, glad I did."));
    let messiah = book("44492285").state.review.unwrap();
    assert_eq!(messiah.chars().count(), 2189);
    assert_eq!(messiah.matches("\n\n").count(), 7);
    assert!(messiah.ends_with("Herbert wanted to tell. 4 stars."));
    let audio = book("261043057").state.review.unwrap();
    assert_eq!(audio.matches('\n').count(), 3);
    assert!(!audio.contains("\n\n"));
    let dune = book("234225").state.review.unwrap();
    assert!(dune.contains("— lots of characters"));
    assert!(dune.contains("அருமையான புத்தகம்."));
    assert_eq!(book("54493401").state.review, None);
}

#[test]
fn the_spoiler_flag_comes_with_a_review() {
    assert!(book("6969").state.review_spoilers);
    assert!(!book("50202953").state.review_spoilers);
}

#[test]
fn the_isbn_loses_its_formula_and_the_date_read_is_a_date() {
    assert_eq!(book("261043057").isbn13.as_deref(), Some("9780441172719"));
    assert_eq!(book("42844155").isbn13, None, "=\"\"");
    let read = book("48787156").state.read_at.unwrap();
    assert_eq!(read.date_string(), "2025-02-01");
    assert_eq!(read.millis() % 86_400_000, 0);
    assert_eq!(book("6752187").state.read_at, None);
}

#[test]
fn the_authors_are_the_author_and_the_additional_authors() {
    assert_eq!(
        book("6752187").authors,
        [
            "Thomas H. Cormen",
            "Charles E. Leiserson",
            "Ronald L. Rivest",
            "Clifford Stein"
        ]
    );
}

#[test]
fn a_file_without_a_needed_column_is_no_export() {
    for (heading, missing) in [
        ("", "Book Id"),
        ("Title,Exclusive Shelf,My Review\n", "Book Id"),
        ("Book Id,Exclusive Shelf,My Review\n", "Title"),
        ("Book Id,Title,My Review\n", "Exclusive Shelf"),
        ("Book Id,Title,Exclusive Shelf\n", "My Review"),
    ] {
        assert_eq!(read_export(heading), Err(ExportError::NoColumn(missing)));
    }
    assert!(matches!(
        read_export("Book Id,\"open\n"),
        Err(ExportError::NotCsv(_))
    ));
}

#[test]
fn a_row_without_a_book_id_is_no_book() {
    let text =
        "Book Id,Title,Exclusive Shelf,My Review\n,No id,read,\nabc,Letters,read,\n7,Seven,read,\n";
    let books = read_export(text).unwrap();
    assert_eq!(books.len(), 1);
    assert_eq!(books[0].book.title, "Seven");
}

#[test]
fn a_review_with_markup_reads_as_html() {
    assert_eq!(
        review_text("<b>Bold</b> &amp; plain<br/><br/>Next").as_deref(),
        Some("Bold & plain\nNext")
    );
    assert_eq!(review_text("a<BR />b").as_deref(), Some("a\nb"));
    assert_eq!(review_text("  <br/>  ").as_deref(), None);
}

fn start_of(review: &str) -> Option<usize> {
    let cell = review.replace('"', "\"\"");
    let text = format!("Book Id,Title,Exclusive Shelf,My Review\n7,Seven,read,\"{cell}\"\n");
    read_export(&text).unwrap().remove(0).review_start
}

/// The API gives the first 300 characters of a review and counts its markup, but no line break. A
/// start with more characters than the API gives would take a cut review for a whole one. A start
/// with far fewer would take a short review for a cut one.
#[test]
fn the_start_of_a_review_has_no_more_characters_than_the_api_gives() {
    assert_eq!(start_of(&"x".repeat(200)), None, "the API gives it whole");
    assert_eq!(start_of(&"x<br/>".repeat(200)), None);
    let link = format!(
        "Read <a href=\"{}\">it</a> {}",
        "u".repeat(50),
        "x".repeat(400)
    );
    let cut_link = format!("{}<a href=\"{}\">it</a>", "x".repeat(240), "u".repeat(90));
    let heart = format!("I <3 it.{}", "x".repeat(400));
    for (review, given) in [
        ("x".repeat(301), 300),
        ("x<br/>".repeat(301), 300),
        ("x ".repeat(200), 150),
        // The link has 65 characters of markup, and two spaces are beside it.
        (link, 300 - 65 - 2),
        (cut_link, 240),
        (heart, 300 - 2),
    ] {
        let start = start_of(&review).unwrap();
        assert!(
            (given - 60..=given).contains(&start),
            "{start} of {given}: {review}"
        );
    }
}
