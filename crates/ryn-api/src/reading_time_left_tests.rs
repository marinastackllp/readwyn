use super::*;

fn book(words: u64, percent: f32) -> BookDetail {
    serde_json::from_value(serde_json::json!({
        "row": {
            "id": 1, "title": "Emma", "authors": ["Jane Austen"], "series": null,
            "status": "currently_reading", "shelves": [], "rating": null, "percent_read": percent,
            "last_read": null, "date_added": 0, "languages": [], "formats": [], "cover_path": null,
        },
        "description": null, "publisher": null, "pubdate": null, "identifiers": {}, "genres": [],
        "tags": [], "page_count": 10, "word_count": words, "time_spent_seconds": null,
        "rest_of_book_estimate_seconds": null, "review": null, "reads": [], "annotations": [],
        "files": [], "extra": {},
    }))
    .unwrap()
}

#[test]
fn a_book_with_a_fifth_to_read_has_a_fifth_of_its_time_left() {
    let detail = book(1000, 80.0);
    assert_eq!(book_time_left(&detail, 250.0), Some(48));
    assert_eq!(comic_time_left(&detail, 2.0), Some(60));
}

#[test]
fn a_book_marked_read_or_at_its_end_has_no_time_left() {
    let mut marked = book(1000, 50.0);
    marked.row.status = Some(ReadingStatus::Read);
    for (what, detail) in [("marked read", marked), ("at 100 %", book(1000, 100.0))] {
        assert_eq!(book_time_left(&detail, 250.0), None, "a book {what}");
        assert_eq!(comic_time_left(&detail, 2.0), None, "a comic {what}");
    }
}

#[test]
fn a_book_with_a_count_of_0_words_has_the_time_left_of_the_device_or_none() {
    let mut detail = book(0, 10.0);
    assert_eq!(book_time_left(&detail, 250.0), None);
    detail.rest_of_book_estimate_seconds = Some(3600);
    assert_eq!(book_time_left(&detail, 250.0), Some(3600));
}
