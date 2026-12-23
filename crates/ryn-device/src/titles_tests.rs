use super::*;

fn clip(title: &str) -> String {
    title.to_owned()
}

fn by_book<'a>(
    titles: &'a [String],
    books: &[(String, Vec<String>)],
) -> HashMap<String, Vec<&'a String>> {
    by_title(titles, String::as_str, books).found
}

#[test]
fn many_titles_and_many_books_take_a_look_up_each() {
    // 5,000 books and 100,000 titles: a comparison of each title with each book takes
    // 5 x 10^8 prefix checks.
    let books: Vec<(String, Vec<String>)> = (1..=5_000)
        .map(|i| (format!("documents/Book {i}.txt"), vec![format!("Book {i}")]))
        .collect();
    let clips: Vec<String> = (1..=100_000)
        .map(|i| clip(&format!("Book {i} Extra")))
        .collect();
    // The CPU time (`ryn_test_rules::cpu`): the work took 1.0 s under nextest on
    // 2026-12-18, so the budget is about ten times that.
    let (books, seven) = ryn_test_rules::cpu::within(
        std::time::Duration::from_secs(10),
        "a match of 100,000 titles with 5,000 books",
        move || {
            let found = by_book(&clips, &books);
            let seven: Vec<String> = found["documents/Book 7.txt"]
                .iter()
                .map(|t| (*t).clone())
                .collect();
            (found.len(), seven)
        },
    );
    assert_eq!(books, 5_000);
    assert_eq!(seven, ["Book 7 Extra"]);
}

#[test]
fn two_books_of_one_name_get_no_clipping() {
    let books = vec![
        ("documents/a/Dune.kfx".to_owned(), vec!["Dune".to_owned()]),
        ("documents/b/Dune.kfx".to_owned(), vec!["Dune".to_owned()]),
        (
            "documents/c/Dune Messiah.kfx".to_owned(),
            vec!["Dune Messiah".to_owned(), "Dune Messiah".to_owned()],
        ),
    ];
    let clips = [clip("Dune"), clip("Dune Messiah")];
    let found = by_book(&clips, &books);
    assert_eq!(found.len(), 1);
    assert_eq!(found["documents/c/Dune Messiah.kfx"].len(), 1);
}

/// A book whose title no entry names is not one of them, and a book with entries of its own
/// can be one too.
#[test]
fn the_books_of_a_shared_name_are_told() {
    let book = |path: &str, names: &[&str]| {
        let names = names.iter().map(|n| (*n).to_owned()).collect();
        (path.to_owned(), names)
    };
    let books = [
        book("a.kfx", &["Dune", "Arrakis"]),
        book("b.kfx", &["Dune"]),
        book("c.kfx", &["Emma"]),
        book("d.kfx", &["Emma"]),
    ];
    let titles = [clip("Dune"), clip("Arrakis"), clip("Dune: Deluxe")];
    let by_title = by_title(&titles, String::as_str, &books);
    let mut shared: Vec<&str> = by_title.shared.iter().map(String::as_str).collect();
    shared.sort_unstable();
    assert_eq!(shared, ["a.kfx", "b.kfx"]);
    assert_eq!(by_title.found.len(), 1);
    assert_eq!(by_title.found["a.kfx"], [&titles[1]]);
}

#[test]
fn many_titles_of_one_name_of_many_books_take_a_look_up_each() {
    let books: Vec<(String, Vec<String>)> = (1..=5_000)
        .map(|i| (format!("documents/{i}/Dune.kfx"), vec!["Dune".to_owned()]))
        .collect();
    let titles: Vec<String> = (1..=100_000).map(|i| clip(&format!("Dune {i}"))).collect();
    // The budget of `many_titles_and_many_books_take_a_look_up_each`: a walk of the books
    // for each title takes 5 x 10^8 steps.
    let shared = ryn_test_rules::cpu::within(
        std::time::Duration::from_secs(10),
        "a match of 100,000 titles with one name of 5,000 books",
        move || by_title(&titles, String::as_str, &books).shared.len(),
    );
    assert_eq!(shared, 5_000);
}

#[test]
fn a_long_name_names_a_title_that_goes_on_inside_a_word() {
    let long = "w".repeat(CUT_NAME);
    let books = vec![("documents/Long.kfx".to_owned(), vec![long.clone()])];
    let clips = [
        clip(&format!("{long}ord and more")),
        clip(&format!("x{long}")),
    ];
    let found = by_book(&clips, &books);
    let titles: Vec<&str> = found["documents/Long.kfx"]
        .iter()
        .map(|c| c.as_str())
        .collect();
    assert_eq!(titles, [format!("{long}ord and more")]);
}

#[test]
fn a_title_can_have_brackets_of_its_own() {
    assert_eq!(
        title_and_author("Dune (Dune Chronicles (1)) (Frank Herbert)"),
        (
            "Dune (Dune Chronicles (1))".into(),
            Some("Frank Herbert".into())
        )
    );
    assert_eq!(title_and_author("No author"), ("No author".into(), None));
}

#[test]
fn mut_an_author_with_brackets_of_its_own_is_the_whole_last_group() {
    assert_eq!(
        title_and_author("Meditations (Marcus Aurelius (Emperor))"),
        (
            "Meditations".to_owned(),
            Some("Marcus Aurelius (Emperor)".to_owned())
        )
    );
}

#[test]
fn mut_an_empty_title_or_an_empty_author_gives_no_author() {
    assert_eq!(
        title_and_author("(Anonymous)"),
        ("(Anonymous)".to_owned(), None)
    );
    assert_eq!(title_and_author("Title ()"), ("Title ()".to_owned(), None));
}
