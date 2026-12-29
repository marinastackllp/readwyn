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
    let input = |count: usize| {
        let books: Vec<NamedBook> = (0..count)
            .map(|i| named(i.to_string(), i.to_string()))
            .collect();
        let titles: Vec<String> = (0..count).map(|i| clip(&format!("{i}: x"))).collect();
        (titles, books)
    };
    ryn_test_rules::cpu::assert_linear(
        "a match of titles with books",
        500,
        input,
        |(titles, books)| assert_eq!(by_book(&titles, &books).len(), titles.len()),
    );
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
        book("e.kfx", &["Dune Messiah", "Dune Messiah"]),
    ];
    let titles = ["Dune", "Arrakis", "Dune: Deluxe", "Dune Messiah"].map(clip);
    let by_title = of_titles(&titles, &books);
    let mut shared: Vec<&str> = by_title.shared.iter().map(String::as_str).collect();
    shared.sort_unstable();
    assert_eq!(shared, ["a.kfx", "b.kfx"]);
    assert_eq!(by_title.found.len(), 2);
    assert_eq!(by_title.found["a.kfx"], [&titles[1]]);
    assert_eq!(by_title.found["e.kfx"], [&titles[3]]);
}

#[test]
fn many_titles_of_one_name_of_many_books_take_a_look_up_each() {
    let input = |count: usize| {
        let books: Vec<NamedBook> = (0..count)
            .map(|i| NamedBook {
                authors: vec!["Frank Herbert".to_owned()],
                ..named(format!("documents/{i}/Dune.kfx"), "Dune".to_owned())
            })
            .collect();
        let titles: Vec<String> = (0..count).map(|i| clip(&format!("Dune: {i}"))).collect();
        (titles, books)
    };
    ryn_test_rules::cpu::assert_linear(
        "a match of titles with one name of many books",
        400,
        input,
        |(titles, books)| {
            let matched = by_title(
                &titles,
                |t| (t.as_str(), Some(t.as_str())),
                &books,
                TitleRule::Start,
            );
            assert_eq!(matched.shared.len(), books.len());
        },
    );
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
    for (line, title, author) in [
        (
            "Dune (Dune Chronicles (1)) (Frank Herbert)",
            "Dune (Dune Chronicles (1))",
            Some("Frank Herbert"),
        ),
        (
            "Meditations (Marcus Aurelius (Emperor))",
            "Meditations",
            Some("Marcus Aurelius (Emperor)"),
        ),
        ("No author", "No author", None),
        ("(Anonymous)", "(Anonymous)", None),
        ("Title ()", "Title ()", None),
    ] {
        let found = title_and_author(line);
        assert_eq!(
            found,
            (title.to_owned(), author.map(str::to_owned)),
            "{line}"
        );
    }
}

#[test]
fn many_authors_of_many_books_of_one_name_take_a_bounded_time() {
    let input = |count: usize| {
        let books: Vec<NamedBook> = (0..MAX_COMPARED)
            .map(|book| NamedBook {
                path: format!("Books/{book}.epub"),
                names: vec!["Dune".to_owned()],
                authors: (0..count)
                    .map(|i| format!("Writer{book} Number{i}"))
                    .collect(),
            })
            .collect();
        let entries: Vec<String> = (0..count)
            .map(|i| format!("Else{i}, Some; Other{i}, One"))
            .collect();
        (entries, books)
    };
    ryn_test_rules::cpu::assert_linear(
        "a match of authors with the authors of the books of one name",
        60,
        input,
        |(entries, books)| {
            let matched = by_title(
                &entries,
                |author| ("Dune", Some(author.as_str())),
                &books,
                TitleRule::Whole,
            );
            assert_eq!(matched.without_book.len(), entries.len());
        },
    );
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
