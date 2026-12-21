//! The faces of the UI draw every letter of the Latin languages of the app themselves
//! (`docs/ui/text.md`, "The language of the app"): German, French, Spanish, Dutch, Italian,
//! Portuguese, and Polish. A letter that a face lacks would draw with a font of the
//! system, in another design. The fix of a missing letter is in the app, not a download.

use skrifa::MetadataProvider;

use super::*;

/// The letters of each Latin language of the app, in both cases, and the punctuation that
/// their texts use: the quotation marks, the dashes, the ellipsis, the middle dot, and the
/// no-break space of the grouping of digits. The faces have no narrow no-break space
/// (U+202F), so French groups its digits with a no-break space (`ryn_text::group_digits_in`).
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

/// The faces of the UI: each bundled face but the display faces, whose letters are the
/// letters of a few headlines.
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
