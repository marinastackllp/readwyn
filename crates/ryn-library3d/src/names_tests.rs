use super::*;

#[test]
fn the_surname_is_the_last_word_with_its_particles() {
    assert_eq!(surname("Frank Herbert"), "Herbert");
    assert_eq!(surname("J. R. R. Tolkien"), "Tolkien");
    assert_eq!(surname("Ursula K. Le Guin"), "Le Guin");
    assert_eq!(surname("Daphne du Maurier"), "du Maurier");
    assert_eq!(surname("Ludwig van Beethoven"), "van Beethoven");
    assert_eq!(surname("Martin Luther King Jr."), "King");
    assert_eq!(surname("Haruki Murakami"), "Murakami");
}

#[test]
fn other_forms_of_a_name() {
    assert_eq!(surname("Herbert, Frank"), "Herbert");
    assert_eq!(surname("King, Martin Luther, Jr."), "King");
    assert_eq!(surname("Kurt Vonnegut, Jr."), "Vonnegut");
    assert_eq!(surname("Homer"), "Homer");
    assert_eq!(surname("村上春樹"), "村上春樹");
    assert_eq!(surname("ஜெயமோகன்"), "ஜெயமோகன்");
    assert_eq!(surname("Douglas Preston & Lincoln Child"), "Preston");
    assert_eq!(surname("  "), "");
    // A first word that looks like a particle is the given name.
    assert_eq!(surname("Le Corbusier"), "Corbusier");
}

#[test]
fn two_full_names_with_a_comma_between_them_give_the_surname_of_the_first() {
    assert_eq!(surname("Terry Pratchett, Neil Gaiman"), "Pratchett");
}

#[test]
fn a_degree_after_the_comma_is_not_the_first_name() {
    assert_eq!(surname("Jane Doe, MBA"), "Doe");
    assert_eq!(surname("Jane Doe, PhD, RN"), "Doe");
}
