//! A front end draws the thumbnail of a cover, never the cover file: a cover that the core
//! cannot make a thumbnail of draws as a book without a cover.

use ryn_api::{BookRow, Timestamp};

use super::*;

fn row(cover: Option<&str>, thumb: Option<&str>) -> BookRow {
    BookRow {
        id: BookId(7),
        title: "The Dispossessed".into(),
        authors: vec!["Ursula K. Le Guin".into()],
        series: None,
        status: None,
        shelves: Vec::new(),
        rating: None,
        percent_read: None,
        last_read: None,
        date_added: Timestamp(0),
        languages: Vec::new(),
        formats: Vec::new(),
        readable: true,
        cover_path: cover.map(Into::into),
        thumb_path: thumb.map(Into::into),
        highlights: 0,
        notes: 0,
        reviewed: false,
        series_group: None,
    }
}

#[test]
fn a_book_with_a_thumbnail_draws_the_thumbnail() {
    let book = row(Some("/blobs/c.jpg"), Some("/thumbs/c.jpg"));
    assert_eq!(
        picture(&book),
        Some(&std::path::PathBuf::from("/thumbs/c.jpg"))
    );
}

#[test]
fn a_cover_without_a_thumbnail_is_never_drawn() {
    let book = row(Some("/blobs/c.gif"), None);
    assert_eq!(picture(&book), None);
    assert_eq!(picture(&row(None, None)), None);
}

#[test]
fn a_merge_does_not_draw_a_cover_without_a_thumbnail() {
    let book = row(Some("/blobs/c.gif"), None);
    assert_eq!(crate::omnibus::MergeBook::of(&book, None).cover, None);
    let book = row(Some("/blobs/c.jpg"), Some("/thumbs/c.jpg"));
    assert_eq!(
        crate::omnibus::MergeBook::of(&book, None).cover,
        Some("/thumbs/c.jpg".into())
    );
}
