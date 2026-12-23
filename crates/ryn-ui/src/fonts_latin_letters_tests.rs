use skrifa::MetadataProvider;

use super::*;

/// The faces have no narrow no-break space (U+202F), so French groups its digits with a no-break
/// space.
const LETTERS: [(&str, &str); 8] = [
    ("de", "ÄÖÜäöüßẞ„“‚‘"),
    ("fr", "ÀÂÆÇÉÈÊËÎÏÔŒÙÛÜŸàâæçéèêëîïôœùûüÿ«»"),
    ("es", "ÁÉÍÓÚÑÜáéíóúñü¿¡"),
    ("nl", "ÁÉÍÓÚÀÈËÏÖÜáéíóúàèëïöü"),
    ("it", "ÀÈÉÌÍÎÒÓÙÚàèéìíîòóùú"),
    ("pt-BR", "ÁÂÃÀÇÉÊÍÓÔÕÚÜáâãàçéêíóôõúü"),
    ("pl", "ĄĆĘŁŃÓŚŹŻąćęłńóśźż"),
    ("all", "–—…·’”\u{00A0}"),
];

fn faces() -> Vec<&'static str> {
    NAMES
        .iter()
        .copied()
        .filter(|name| !name.contains("Display"))
        .collect()
}

#[test]
fn each_face_of_the_ui_has_every_letter_of_the_latin_languages() {
    let mut missing = Vec::new();
    for name in faces() {
        let font = skrifa::FontRef::new(data(name).unwrap()).unwrap();
        let charmap = font.charmap();
        for (language, letters) in LETTERS {
            for letter in letters.chars() {
                if charmap.map(letter).is_none() {
                    missing.push(format!(
                        "{name}: {language} {letter} U+{:04X}",
                        letter as u32
                    ));
                }
            }
        }
    }
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}
