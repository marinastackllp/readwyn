use super::*;

#[test]
fn a_last_first_name_turns_to_first_last() {
    assert_eq!(
        first_name_first("Thoreau, Henry David"),
        "Henry David Thoreau"
    );
    assert_eq!(first_name_first("Austen, Jane"), "Jane Austen");
    assert_eq!(first_name_first("Le Guin, Ursula K."), "Ursula K. Le Guin");
    assert_eq!(
        first_name_first("  Tolkien ,  J. R. R. "),
        "J. R. R. Tolkien"
    );
}

#[test]
fn a_name_without_a_comma_stays() {
    assert_eq!(first_name_first("L. Frank Baum"), "L. Frank Baum");
    assert_eq!(
        first_name_first("Emperor of Rome Marcus Aurelius"),
        "Emperor of Rome Marcus Aurelius"
    );
    assert_eq!(first_name_first("Unknown"), "Unknown");
    assert_eq!(first_name_first("村上春樹"), "村上春樹");
}

#[test]
fn a_suffix_after_the_comma_stays_at_the_end() {
    assert_eq!(
        first_name_first("Martin Luther King, Jr."),
        "Martin Luther King, Jr."
    );
    assert_eq!(
        first_name_first("Vonnegut, Kurt, Jr."),
        "Kurt Vonnegut, Jr."
    );
    assert_eq!(
        first_name_first("Henry Louis Gates, JR"),
        "Henry Louis Gates, JR"
    );
    assert_eq!(first_name_first("Smith, John, III"), "John Smith, III");
}

#[test]
fn a_name_with_more_commas_or_an_empty_part_stays() {
    // Two names in one: the file joined them.
    assert_eq!(
        first_name_first("Grimm, Jacob, Grimm, Wilhelm"),
        "Grimm, Jacob, Grimm, Wilhelm"
    );
    assert_eq!(first_name_first("Plato,"), "Plato,");
    assert_eq!(first_name_first(", Homer"), ", Homer");
}

#[test]
fn the_suffixes_are_known_without_case_and_full_stop() {
    for word in ["Jr.", "jr", "SR", "II", "iii", "IV", "Esq.", "PhD", "M.D."] {
        assert!(is_suffix(word), "{word}");
    }
    for word in ["Jane", "J.", "Ive"] {
        assert!(!is_suffix(word), "{word}");
    }
}

#[test]
fn two_full_names_with_a_comma_between_them_stay() {
    for name in [
        "Terry Pratchett, Neil Gaiman",
        "Terry Pratchett, Neil Gaiman, PhD",
    ] {
        assert_eq!(first_name_first(name), name);
    }
}

#[test]
fn a_company_or_a_degree_after_the_comma_stays() {
    for name in [
        "Merriam-Webster, Inc.",
        "Jane Doe, MBA",
        "Jane Doe, MBA, PhD",
    ] {
        assert_eq!(first_name_first(name), name);
    }
}
