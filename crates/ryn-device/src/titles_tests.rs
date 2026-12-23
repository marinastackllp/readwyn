use super::*;

fn clip(title: &str) -> String {
    title.to_owned()
}

fn named(path: String, name: String) -> NamedBook {
    NamedBook {
        path,
        names: vec![name],
        authors: Vec::new(),
    }
}

fn of_titles<'a>(titles: &'a [String], books: &[NamedBook]) -> ByTitle<'a, String> {
    by_title(titles, |t| (t.as_str(), None), books, TitleRule::Start)
}

fn by_book<'a>(titles: &'a [String], books: &[NamedBook]) -> HashMap<String, Vec<&'a String>> {
    of_titles(titles, books).found
}

#[test]
fn many_titles_and_many_books_take_a_look_up_each() {
    let books: Vec<NamedBook> = (1..=5_000)
        .map(|i| named(format!("documents/Book {i}.txt"), format!("Book {i}")))
        .collect();
    let clips: Vec<String> = (1..=100_000)
        .map(|i| clip(&format!("Book {i}: Extra")))
        .collect();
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
    assert_eq!(seven, ["Book 7: Extra"]);
}

#[test]
fn two_books_of_one_name_get_no_clipping() {
    let books = vec![
        NamedBook {
            path: "documents/a/Dune.kfx".to_owned(),
            names: vec!["Dune".to_owned()],
            authors: Vec::new(),
        },
        NamedBook {
            path: "documents/b/Dune.kfx".to_owned(),
            names: vec!["Dune".to_owned()],
            authors: Vec::new(),
        },
        NamedBook {
            path: "documents/c/Dune Messiah.kfx".to_owned(),
            names: vec!["Dune Messiah".to_owned(), "Dune Messiah".to_owned()],
            authors: Vec::new(),
        },
    ];
    let clips = [clip("Dune"), clip("Dune Messiah")];
    let found = by_book(&clips, &books);
    assert_eq!(found.len(), 1);
    assert_eq!(found["documents/c/Dune Messiah.kfx"].len(), 1);
}

#[test]
fn the_books_of_a_shared_name_are_told() {
    let book = |path: &str, names: &[&str]| {
        let names = names.iter().map(|n| (*n).to_owned()).collect();
        NamedBook {
            path: path.to_owned(),
            names,
            authors: Vec::new(),
        }
    };
    let books = [
        book("a.kfx", &["Dune", "Arrakis"]),
        book("b.kfx", &["Dune"]),
        book("c.kfx", &["Emma"]),
        book("d.kfx", &["Emma"]),
    ];
    let titles = [clip("Dune"), clip("Arrakis"), clip("Dune: Deluxe")];
    let by_title = of_titles(&titles, &books);
    let mut shared: Vec<&str> = by_title.shared.iter().map(String::as_str).collect();
    shared.sort_unstable();
    assert_eq!(shared, ["a.kfx", "b.kfx"]);
    assert_eq!(by_title.found.len(), 1);
    assert_eq!(by_title.found["a.kfx"], [&titles[1]]);
}

#[test]
fn many_titles_of_one_name_of_many_books_take_a_look_up_each() {
    let books: Vec<NamedBook> = (1..=5_000)
        .map(|i| named(format!("documents/{i}/Dune.kfx"), "Dune".to_owned()))
        .collect();
    let titles: Vec<String> = (1..=100_000).map(|i| clip(&format!("Dune: {i}"))).collect();
    let shared = ryn_test_rules::cpu::within(
        std::time::Duration::from_secs(10),
        "a match of 100,000 titles with one name of 5,000 books",
        move || {
            by_title(
                &titles,
                |t| (t.as_str(), Some(t.as_str())),
                &books,
                TitleRule::Start,
            )
            .shared
            .len()
        },
    );
    assert_eq!(shared, 5_000);
}

#[test]
fn a_long_name_names_a_title_that_goes_on_inside_a_word() {
    let long = "w".repeat(CUT_NAME);
    let books = vec![NamedBook {
        path: "documents/Long.kfx".to_owned(),
        names: vec![long.clone()],
        authors: Vec::new(),
    }];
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

#[test]
fn many_authors_of_many_books_of_one_name_take_a_bounded_time() {
    let books: Vec<NamedBook> = (0..MAX_COMPARED)
        .map(|book| NamedBook {
            path: format!("Books/{book}.epub"),
            names: vec!["Dune".to_owned()],
            authors: (0..1_000)
                .map(|i| format!("Writer{book} Number{i}"))
                .collect(),
        })
        .collect();
    let entries: Vec<String> = (0..20_000)
        .map(|i| format!("Else{i}, Some; Other{i}, One; Third{i}, Two; Fourth{i}, Three"))
        .collect();
    let without = ryn_test_rules::cpu::within(
        std::time::Duration::from_secs(20),
        "a match of 20,000 authors with one name of 8 books",
        move || {
            by_title(
                &entries,
                |author| ("Dune", Some(author.as_str())),
                &books,
                TitleRule::Whole,
            )
            .without_book
            .len()
        },
    );
    assert_eq!(without, 20_000);
}

#[test]
fn a_highlight_of_a_book_about_another_programming_language_stays_out() {
    let books = [
        named("c.kfx".to_owned(), "C How to Program".to_owned()),
        named("cpp.kfx".to_owned(), "Programming: C++".to_owned()),
    ];
    let titles = [
        clip("C How to Program"),
        clip("C++ How to Program"),
        clip("C# How to Program"),
        clip("Programming: C++: Second Edition"),
        clip("Programming: C"),
    ];
    let by_title = of_titles(&titles, &books);
    assert_eq!(by_title.found["c.kfx"], [&titles[0]]);
    assert_eq!(by_title.found["cpp.kfx"], [&titles[3]]);
    assert_eq!(by_title.without_book, [&titles[1], &titles[2], &titles[4]]);
}
