//! A phrase whose words have capital letters shows the entry of its exact case, also in the
//! plural.

use super::*;

use crate::wordnet::test_files::nouns;

fn definition(entry: Option<Entry>) -> (String, String) {
    let entry = entry.expect("an entry");
    (entry.headword, entry.parts[0].senses[0].text.clone())
}

#[test]
fn a_phrase_shows_the_entry_of_its_exact_case() {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let dictionary = WordNet::new(dir.path());
    let file = nouns(&[
        ("heart", "an organ"),
        ("purple heart", "a drug"),
        ("Purple Heart", "a medal"),
    ]);
    dictionary
        .install(&mut file.as_bytes())
        .expect("the install works");
    let medal = ("Purple Heart".to_owned(), "a medal".to_owned());
    let drug = ("purple heart".to_owned(), "a drug".to_owned());
    for (term, expected) in [
        ("Purple Heart", &medal),
        ("Purple Hearts", &medal),
        ("purple heart", &drug),
        ("purple hearts", &drug),
        ("PURPLE HEART", &drug),
    ] {
        assert_eq!(&definition(dictionary.entry(term)), expected, "{term}");
        let lookup = dictionary
            .look_up(&format!("he won {term} there"), 8)
            .expect("a lookup");
        let reading = lookup.readings.into_iter().next().expect("a reading");
        assert_eq!(reading.text, term);
        assert_eq!(&definition(reading.entry), expected, "{term}");
    }
}
