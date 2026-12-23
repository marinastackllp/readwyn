use super::*;

#[test]
fn an_isbn_keeps_its_digits_and_a_final_x() {
    assert_eq!(identifier("isbn", "978-0-14-143954-9"), "9780141439549");
    assert_eq!(identifier("isbn", "0-8044-2957-x"), "080442957X");
    assert_eq!(identifier("goodreads", "19089-x"), "19089-x");
}

#[test]
fn an_isbn_loses_the_label_of_a_shop_page() {
    for (typed, stored) in [
        ("ISBN-13: 978-0-14-143954-9", "9780141439549"),
        ("ISBN-10: 0-14-143954-X", "014143954X"),
        ("ISBN-13 : 978-0141439549", "9780141439549"),
        ("ISBN-13:\u{a0}978-0-14-143954-9", "9780141439549"),
        ("isbn 13 978-0-14-143954-9", "9780141439549"),
        ("ISBN13: 9780141439549", "9780141439549"),
        ("ISBN 978-0-14-143954-9", "9780141439549"),
    ] {
        assert_eq!(identifier("isbn", typed), stored, "{typed}");
    }
}

#[test]
fn names_lose_blanks_and_repeats() {
    let list = ["Classics", " ", "Fiction ", "Classics"].map(String::from);
    assert_eq!(names(&list), ["Classics", "Fiction"]);
}
