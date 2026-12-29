use super::*;

#[test]
fn a_name_in_the_order_last_first_shows_as_first_last() {
    assert_eq!(first_last("Twain, Mark").as_deref(), Some("Mark Twain"));
    assert_eq!(first_last("Austen, Jane").as_deref(), Some("Jane Austen"));
    assert_eq!(
        first_last("Thoreau, Henry David").as_deref(),
        Some("Henry David Thoreau")
    );
    assert_eq!(
        first_last("Le Guin, Ursula K.").as_deref(),
        Some("Ursula K. Le Guin")
    );
    assert_eq!(
        first_last("Balzac, Honoré de").as_deref(),
        Some("Honoré de Balzac")
    );
    assert_eq!(
        first_last("  Grimm ,  Jacob ").as_deref(),
        Some("Jacob Grimm")
    );
}

#[test]
fn a_name_in_another_form_stays() {
    for name in [
        "Mark Twain",
        "Twain",
        "Twain,",
        ", Mark",
        "Martin Luther King, Jr.",
        "Sammy Davis, Jr",
        "John Smith, III",
        "Austen, Jane, 1775-1817",
        "Smith, John, Jr.",
        "Martin, Felix; Anne Smith",
        "Martin, Felix; Smith, John",
        "Austen, 1775",
        "Twain, Mark & Warner, Charles Dudley",
        "Twain, Mark and Charles Dudley Warner",
        "Twain; Mark",
        "Beeton, Mrs. (Isabella Mary)",
        "Ursula K. Le Guin, Second Author",
    ] {
        assert_eq!(first_last(name), None, "{name}");
    }
}

#[test]
fn a_suffix_is_known_with_or_without_its_full_stop() {
    for word in ["Jr.", "jr", "Sr.", "II", "iii", "IV", "Esq.", "PhD", "M.D."] {
        assert!(is_name_suffix(word), "{word}");
    }
    for word in ["Jane", "Mark", "J."] {
        assert!(!is_name_suffix(word), "{word}");
    }
}

#[test]
fn the_authors_of_a_book_show_as_first_last_once_each() {
    let names = |list: &[&str]| list.iter().map(|n| (*n).to_owned()).collect::<Vec<_>>();
    assert_eq!(shown_authors(names(&["Twain, Mark"])), ["Mark Twain"]);
    assert_eq!(
        shown_authors(names(&["Grimm, Jacob", "Grimm, Wilhelm"])),
        ["Jacob Grimm", "Wilhelm Grimm"]
    );
    assert_eq!(
        shown_authors(names(&["Twain, Mark", "Mark Twain"])),
        ["Mark Twain"]
    );
    assert_eq!(
        shown_authors(names(&["Martin Luther King, Jr.", "Jane Austen"])),
        ["Martin Luther King, Jr.", "Jane Austen"]
    );
    assert_eq!(shown_authors(Vec::new()), Vec::<String>::new());
}

#[test]
fn two_full_names_with_a_comma_between_them_stay() {
    for name in [
        "Terry Pratchett, Neil Gaiman",
        "Ann Lee, Martin Luther King",
        "Terry Pratchett, Ursula K. Le Guin",
        "Viet Le, Neil Gaiman",
        "Terry Pratchett, Van Morrison",
    ] {
        assert_eq!(first_last(name), None, "{name}");
    }
    for (name, shown) in [
        ("García Márquez, Gabriel", "Gabriel García Márquez"),
        ("Conan Doyle, Arthur I.", "Arthur I. Conan Doyle"),
        ("Saint Exupéry, Antoine de", "Antoine de Saint Exupéry"),
        ("de la Mare, Walter John", "Walter John de la Mare"),
        ("St. John, Emily Ann", "Emily Ann St. John"),
        ("King Jr., Martin Luther", "Martin Luther King Jr."),
    ] {
        assert_eq!(first_last(name).as_deref(), Some(shown));
    }
}

#[test]
fn a_company_or_a_degree_after_the_comma_stays() {
    for name in [
        "Merriam-Webster, Inc.",
        "Wolfram Research, Ltd",
        "Acme, Co. Ltd.",
        "Jane Doe, MBA",
        "Jane Doe, M.Sc.",
        "Jane Doe, PhD, MBA",
        "Jane Doe, PhD MBA",
        "Jane Doe, MA",
        "Jane Doe, RN",
        "Jane Doe, J.D.",
        "Jane Doe, Ed.D.",
    ] {
        assert_eq!(first_last(name), None, "{name}");
    }
    for (name, shown) in [
        ("Salinger, J.D.", "J.D. Salinger"),
        ("Elliott, R.N.", "R.N. Elliott"),
        ("Le Guin, R.N.", "R.N. Le Guin"),
        ("Chen, Ma", "Ma Chen"),
        ("China, Edd", "Edd China"),
        ("Ma, Yo-Yo", "Yo-Yo Ma"),
    ] {
        assert_eq!(first_last(name).as_deref(), Some(shown));
    }
}

#[test]
fn sec_a_long_field_of_suffixes_and_degrees_takes_linear_time() {
    ryn_test_rules::cpu::assert_linear(
        "the order of a long field",
        1_000,
        |words| format!("{}Ann Lee,{}", "II ".repeat(words), " MA".repeat(words)),
        |name| assert_eq!(first_last(&name), None),
    );
}

#[test]
fn a_name_ends_with_initials_only_after_another_word() {
    for name in ["Tolkien JRR", "Weir A.", "King M.L. Jr."] {
        assert!(ends_with_initials(name), "{name}");
    }
    for name in ["Andy Weir", "JRR", "Le Guin UKLG", "Weir Aj", ""] {
        assert!(!ends_with_initials(name), "{name}");
    }
}
