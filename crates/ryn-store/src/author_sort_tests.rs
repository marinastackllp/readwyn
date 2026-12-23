use super::*;

fn last(name: &str) -> String {
    let key = author_sort_key(name).unwrap();
    key.split(SEPARATOR).next().unwrap().to_owned()
}

#[test]
fn the_last_word_of_a_name_is_the_last_name() {
    assert_eq!(last("Jane Austen"), "austen");
    assert_eq!(last("Emily St. John Mandel"), "mandel");
    assert_eq!(last("Arthur Conan Doyle"), "doyle");
    assert_eq!(last("J. R. R. Tolkien"), "tolkien");
}

#[test]
fn a_letter_with_an_accent_sorts_as_the_plain_letter() {
    assert_eq!(last("Charlotte Brontë"), "bronte");
    assert_eq!(last("Gabriel García Márquez"), "marquez");
    assert_eq!(last("Anne Brontë"), last("Anne Bronte"));
}

#[test]
fn the_other_names_decide_between_two_of_the_same_last_name() {
    assert!(author_sort_key("Anne Brontë") < author_sort_key("Charlotte Brontë"));
    assert!(author_sort_key("Charlotte Brontë") < author_sort_key("Emily Brontë"));
}

#[test]
fn a_suffix_is_not_the_last_name() {
    assert_eq!(last("Martin Luther King Jr."), "king");
    assert_eq!(last("Martin Luther King, Jr."), "king");
    assert_eq!(last("Kurt Vonnegut Jr"), "vonnegut");
    assert_eq!(last("Henry Ford III"), "ford");
    assert_eq!(last("Sammy Davis, Jr."), "davis");
    assert_eq!(last("Ben Carson, M.D."), "carson");
}

#[test]
fn a_name_with_a_comma_says_its_last_name() {
    assert_eq!(
        author_sort_key("Austen, Jane"),
        author_sort_key("Jane Austen")
    );
    assert_eq!(last("Le Guin, Ursula K."), "le guin");
    assert_eq!(last("King, Martin Luther, Jr."), "king");
    assert_eq!(last("King Jr., Martin Luther"), "king");
    assert_eq!(last("García Márquez, Gabriel"), "garcia marquez");
}

#[test]
fn a_name_of_one_word_sorts_as_it_is() {
    assert_eq!(author_sort_key("Plato").unwrap(), "plato");
    assert_eq!(author_sort_key("  Homer ").unwrap(), "homer");
    assert_eq!(author_sort_key("Anonymous").unwrap(), "anonymous");
}

#[test]
fn a_capital_particle_belongs_to_the_last_name_and_a_lower_case_one_does_not() {
    assert_eq!(last("Ursula K. Le Guin"), "le guin");
    assert_eq!(last("Charles De Gaulle"), "de gaulle");
    assert_eq!(last("Vincent Van Gogh"), "van gogh");
    assert_eq!(last("Honoré de Balzac"), "balzac");
    assert_eq!(last("Ludwig van Beethoven"), "beethoven");
    assert_eq!(last("Oscar de la Renta"), "renta");
    assert_eq!(last("Jean de La Fontaine"), "la fontaine");
}

#[test]
fn a_first_name_that_looks_like_a_particle_stays_a_first_name() {
    assert_eq!(last("Van Morrison"), "morrison");
    assert_eq!(last("Del Shannon"), "shannon");
}

#[test]
fn an_organization_sorts_by_its_whole_name_without_the_article() {
    assert_eq!(
        author_sort_key("The New York Times Company").unwrap(),
        "new york times company"
    );
    assert_eq!(
        author_sort_key("Time-Life Books").unwrap(),
        "timelife books"
    );
    assert_eq!(
        author_sort_key("Little, Brown and Company").unwrap(),
        "little brown and company"
    );
    assert_eq!(
        author_sort_key("Oxford University Press").unwrap(),
        "oxford university press"
    );
    for form in ["Inc", "Incorporated", "Limited", "PLC"] {
        assert_eq!(
            author_sort_key(&format!("Random House, {form}")).unwrap(),
            format!("random house {}", form.to_lowercase())
        );
    }
    assert_eq!(author_sort_key("Barnes & Noble").unwrap(), "barnes noble");
    assert_eq!(author_sort_key("The Beatles").unwrap(), "beatles");
}

#[test]
fn a_name_in_another_alphabet_sorts_by_its_last_word() {
    assert_eq!(last("Лев Толстой"), "толстой");
    assert_eq!(last("Νίκος Καζαντζάκης"), "καζαντζακης");
    assert_eq!(last("கல்கி கிருஷ்ணமூர்த்தி"), "கிருஷ்ணமூர்த்தி");
}

#[test]
fn a_name_in_chinese_japanese_or_korean_sorts_as_it_is_written() {
    assert_eq!(author_sort_key("村上春樹").unwrap(), "村上春樹");
    assert_eq!(author_sort_key("村上 春樹").unwrap(), "村上 春樹");
    // NFKD writes a Hangul syllable as its letters, in the same order.
    assert!(author_sort_key("한강") < author_sort_key("한나"));
}

#[test]
fn a_name_without_letters_has_no_key() {
    assert_eq!(author_sort_key(""), None);
    assert_eq!(author_sort_key("   "), None);
    assert_eq!(author_sort_key("..."), None);
}

#[test]
fn the_name_of_a_book_without_an_author_has_no_key() {
    assert_eq!(author_sort_key("Unknown"), None);
    assert_eq!(author_sort_key("unknown"), None);
}

#[test]
fn a_key_sorts_a_short_last_name_before_a_longer_one_that_starts_alike() {
    assert!(author_sort_key("Ann Le") < author_sort_key("Ursula K. Le Guin"));
}

#[test]
fn two_full_names_with_a_comma_between_them_sort_by_the_first_name_of_the_two() {
    assert_eq!(last("Terry Pratchett, Neil Gaiman"), "pratchett");
}

#[test]
fn a_degree_after_the_comma_is_not_the_first_name() {
    assert_eq!(last("Jane Doe, MBA"), "doe");
    assert_eq!(last("Jane Doe, J.D."), "doe");
    assert_eq!(last("Jane Doe, PhD, RN"), "doe");
    assert_eq!(last("Jane Doe, RN, MA"), "doe");
    assert_eq!(last("Salinger, J.D."), "salinger");
    assert_eq!(last("Yo-Yo Ma"), "ma");
}
