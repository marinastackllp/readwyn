use ryn_api::BookDetail;
use ryn_fixtures::calibre::{self, CalibreBook, CustomColumn, CustomValue};

use crate::support::{Imported, import_written};

fn import_custom(columns: &[CustomColumn], values: &[(i64, &str, CustomValue)]) -> Imported {
    import_written(|source| {
        let mut books = calibre::standard_books();
        books.truncate(4);
        for book in &mut books {
            book.custom.clear();
        }
        for (id, label, value) in values {
            set(&mut books, *id, label, value.clone());
        }
        calibre::write_library(source, columns, &books);
    })
}

fn set(books: &mut [CalibreBook], id: i64, label: &str, value: CustomValue) {
    let book = books.iter_mut().find(|b| b.id == id).unwrap();
    book.custom.push((label.to_owned(), value));
}

fn text(value: &str) -> CustomValue {
    CustomValue::Text(value.to_owned())
}

fn texts(values: &[&str]) -> CustomValue {
    CustomValue::Texts(values.iter().map(|v| (*v).to_owned()).collect())
}

fn extra<'a>(detail: &'a BookDetail, key: &str) -> Option<&'a str> {
    detail.extra.get(key).map(String::as_str)
}

#[test]
fn the_type_of_a_custom_column_gives_the_form_of_its_value() {
    let imported = import_custom(
        &[
            CustomColumn::new("paper", "Paper copy", "bool", false),
            CustomColumn::new("genre", "Genre", "text", false),
            CustomColumn::new("mood", "Mood", "enumeration", false),
            CustomColumn::new("page_count", "Pages", "text", false),
            CustomColumn::new("word_count", "Words", "enumeration", true),
        ],
        &[
            (1, "paper", CustomValue::Bool(true)),
            (2, "paper", CustomValue::Bool(false)),
            (1, "genre", texts(&["Fantasy", "Horror"])),
            (1, "mood", texts(&["calm", "dark"])),
            (1, "page_count", text("412")),
            (1, "word_count", text("5000")),
        ],
    );
    let first = imported.book(1);
    assert_eq!(extra(&first, "#paper"), Some("true"));
    assert_eq!(extra(&imported.book(2), "#paper"), Some("false"));
    assert_eq!(extra(&first, "#genre"), Some("Fantasy, Horror"));
    assert_eq!(extra(&first, "#mood"), Some("calm, dark"));
    assert_eq!(first.page_count, Some(412));
    assert_eq!(first.word_count, Some(5000));
}

#[test]
fn a_value_that_its_native_field_cannot_take_is_an_extra_field() {
    let labels = [
        "kobo_percent_read",
        "kobo_time_spent_reading",
        "kobo_rest_of_book_estimate",
        "page_count",
        "word_count",
    ];
    let columns = labels.map(|label| CustomColumn::new(label, label, "text", false));
    let written = ["45%", "3 hours", "20 min", "1,024", "90 000 words"];
    let numbers = [("page_count", "4294967297"), ("word_count", "-1")];
    let mut values: Vec<(i64, &str, CustomValue)> = Vec::new();
    values.extend(labels.iter().zip(written).map(|(l, v)| (1, *l, text(v))));
    values.extend(numbers.map(|(label, number)| (2, label, text(number))));
    let imported = import_custom(&columns, &values);
    let first = imported.book(1);
    assert_eq!(first.row.percent_read, None);
    assert_eq!((first.page_count, first.word_count), (None, None));
    let kept = labels.map(|label| extra(&first, &format!("#{label}")));
    assert_eq!(kept, written.map(Some));
    let second = imported.book(2);
    assert_eq!((second.page_count, second.word_count), (None, None));
    for (label, number) in numbers {
        assert_eq!(extra(&second, &format!("#{label}")), Some(number));
    }
}

#[test]
fn a_list_in_a_column_with_a_native_field_is_an_extra_field() {
    let imported = import_custom(
        &[CustomColumn::new("page_count", "Pages", "text", true)],
        &[
            (1, "page_count", texts(&["412", "530"])),
            (2, "page_count", texts(&["412"])),
        ],
    );
    for (id, pages) in [(1, "412, 530"), (2, "412")] {
        let book = imported.book(id);
        assert_eq!(book.page_count, None, "book {id}");
        assert_eq!(extra(&book, "#page_count"), Some(pages), "book {id}");
    }
}

#[test]
fn a_kobo_last_read_that_dates_no_progress_is_an_extra_field() {
    let columns = ["kobo_percent_read", "kobo_last_read"]
        .map(|label| CustomColumn::new(label, label, "text", false));
    let date = "2024-02-03 04:05:06+00:00";
    let cases = [
        (1, None, date, None, Some(date)),
        (2, Some("45%"), date, None, Some(date)),
        (
            3,
            Some("45"),
            "last summer",
            Some(45.0),
            Some("last summer"),
        ),
        (4, Some("45"), date, Some(45.0), None),
    ];
    let mut values = Vec::new();
    for (id, percent, last_read, ..) in cases {
        values.push((id, "kobo_last_read", text(last_read)));
        values.extend(percent.map(|percent| (id, "kobo_percent_read", text(percent))));
    }
    let imported = import_custom(&columns, &values);
    for (id, percent, last_read, percent_read, kept) in cases {
        let book = imported.book(id as u64);
        let case = format!("{percent:?} at {last_read:?}");
        assert_eq!(book.row.percent_read, percent_read, "{case}");
        assert_eq!(extra(&book, "#kobo_last_read"), kept, "{case}");
    }
}
