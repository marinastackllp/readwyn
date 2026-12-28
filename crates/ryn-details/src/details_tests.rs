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

#[test]
fn an_edit_without_the_seen_names_replaces_the_stored_names() {
    let list = |names: &[&str]| -> Vec<String> { names.iter().map(|n| (*n).into()).collect() };
    let merged = merged_names(None, list(&["gulls"]), &list(&["sea", "tea"]));
    assert_eq!(merged, ["gulls"]);
}

#[test]
fn an_edit_with_the_seen_names_keeps_the_changes_of_both() {
    let list = |names: &[&str]| -> Vec<String> { names.iter().map(|n| (*n).into()).collect() };
    for (seen, wanted, current, merged) in [
        (
            &["a", "b"][..],
            &["b", "a"][..],
            &["a", "b"][..],
            &["b", "a"][..],
        ),
        (&["a", "b"], &["b", "a"], &["a", "b", "c"], &["b", "a", "c"]),
        (
            &["a", "b"],
            &["a", "b", "d"],
            &["b", "a", "c"],
            &["b", "a", "c", "d"],
        ),
        (&["a"], &["a", "c"], &["a", "c"], &["a", "c"]),
        (&["a"], &[], &["a", "b"], &["b"]),
        (&["a", "b"], &["b"], &["b"], &["b"]),
        (
            &["Sea", "sea"],
            &["sea"],
            &["Sea", "sea", "tea"],
            &["sea", "tea"],
        ),
        (&[], &["a"], &["b"], &["b", "a"]),
        (&["a"], &["d", "a"], &["a", "c"], &["d", "a", "c"]),
        (&["a", "b"], &["d", "a", "b"], &["a"], &["d", "a"]),
        (&["a"], &["d"], &["a", "c"], &["d", "c"]),
        (
            &["a", "b", "c"],
            &["c", "a", "b"],
            &["b", "a", "c", "d"],
            &["c", "a", "b", "d"],
        ),
    ] {
        let seen = list(seen);
        let result = merged_names(Some(&seen), list(wanted), &list(current));
        assert_eq!(result, merged, "{seen:?} to {wanted:?} over {current:?}");
    }
}

#[test]
fn an_edit_with_the_seen_series_keeps_the_part_that_the_user_did_not_change() {
    let series = |name: &str, index| {
        let name = name.to_owned();
        Some(SeriesRef { name, index })
    };
    let seen = series("Harbor", 1.0);
    for (wanted, current, merged) in [
        (
            series("Harbor", 2.0),
            series("Harbour", 1.0),
            series("Harbour", 2.0),
        ),
        (
            series("Harbour", 1.0),
            series("Harbor", 3.0),
            series("Harbour", 3.0),
        ),
        (
            series("Harbour", 1.0),
            series("Boats", 7.0),
            series("Harbour", 1.0),
        ),
        (series("Harbor", 2.0), None, series("Harbor", 2.0)),
        (None, series("Harbour", 1.0), None),
    ] {
        let result = merged_series(seen.as_ref(), wanted.clone(), current.as_ref());
        assert_eq!(result, merged, "{wanted:?} over {current:?}");
    }
    let other = series("Boats", 7.0);
    let wanted = series("Harbour", 1.0);
    assert_eq!(merged_series(None, wanted.clone(), other.as_ref()), wanted);
}
