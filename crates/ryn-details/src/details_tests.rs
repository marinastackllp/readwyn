use super::*;

#[test]
fn an_isbn_keeps_its_digits_and_a_final_x() {
    assert_eq!(identifier("isbn", "978-0-14-143954-9"), "9780141439549");
    assert_eq!(identifier("isbn", "0-8044-2957-x"), "080442957X");
    assert_eq!(identifier("goodreads", "19089-x"), "19089-x");
}

#[test]
fn names_lose_blanks_and_repeats() {
    let list = ["Classics", " ", "Fiction ", "Classics"].map(String::from);
    assert_eq!(names(&list), ["Classics", "Fiction"]);
}
