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
fn the_suffixes_are_known_without_case_and_full_stop() {
    for word in ["Jr.", "jr", "SR", "II", "iii", "IV", "Esq.", "PhD", "M.D."] {
        assert!(is_suffix(word), "{word}");
    }
    for word in ["Jane", "J.", "Ive"] {
        assert!(!is_suffix(word), "{word}");
    }
}

#[test]
fn a_name_that_is_not_last_first_stays() {
    for name in [
        "L. Frank Baum",
        "Emperor of Rome Marcus Aurelius",
        "Unknown",
        "村上春樹",
        "Grimm, Jacob, Grimm, Wilhelm",
        "Plato,",
        ", Homer",
        "Merriam-Webster, Inc.",
        "Jane Doe, MBA",
        "Jane Doe, MBA, PhD",
        "Terry Pratchett, Neil Gaiman",
        "Terry Pratchett, Neil Gaiman, PhD",
    ] {
        assert_eq!(first_name_first(name), name);
    }
}
