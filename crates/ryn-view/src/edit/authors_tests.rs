use super::*;
use crate::edit::tests::form;

fn library() -> Vec<FacetValue> {
    let author = |value: &str, count| FacetValue {
        value: value.into(),
        count,
    };
    vec![
        author("George Eliot", 3),
        author("Georgette Heyer", 5),
        author("George Orwell", 2),
    ]
}

#[test]
fn up_and_down_wrap_around_the_author_menu() {
    let mut form = form();
    assert_eq!(form.author_choices(&library(), "geo").len(), 3);
    assert!(!form.move_author_choice(1, 0));
    assert_eq!(form.author_choice, 0);
    assert!(form.move_author_choice(-1, 3));
    assert_eq!(form.author_choice, 2);
    assert_eq!(form.author_hovered(3), 2);
    assert_eq!(form.author_hovered(2), 1);
    assert!(form.move_author_choice(1, 3));
    assert_eq!(form.author_choice, 0);
    form.author_choice = 2;
    form.reset_author_choice();
    assert_eq!(form.author_choice, 0);
}

#[test]
fn return_adds_the_chosen_author_and_a_click_past_the_end_adds_the_last() {
    let mut form = form();
    form.author_choice = 1;
    assert_eq!(
        form.pick_author(&library(), "geo", None),
        AuthorPicked::Added
    );
    assert_eq!(form.values.authors, ["George Eliot", "George Orwell"]);
    assert_eq!(form.author_choice, 0);
    assert_eq!(
        form.pick_author(&library(), "geo", Some(9)),
        AuthorPicked::Added
    );
    assert_eq!(
        form.values.authors,
        ["George Eliot", "George Orwell", "geo"]
    );
}

#[test]
fn return_without_an_item_saves_only_an_empty_field() {
    let mut form = form();
    form.author_choice = 1;
    assert_eq!(
        form.pick_author(&library(), "George Eliot", None),
        AuthorPicked::Nothing
    );
    assert_eq!(form.pick_author(&library(), "  ", None), AuthorPicked::Save);
    assert_eq!(form.values.authors, ["George Eliot"]);
    assert_eq!(form.author_choice, 1);
}
