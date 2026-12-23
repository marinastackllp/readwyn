//! The Greek letters `ς` (at the end of a word) and `σ` have one capital, `Σ`. Windows
//! compares the names on a FAT volume by their capitals, so the names `ΦΩΣ`, `Φως`, and
//! `φωσ` name one file there (`docs/storage.md`, "Names of files").

use super::*;

const CAPITALS: &str = "Books/Eleni - ΦΩΣ.kepub.epub";
const FINAL: &str = "Books/Eleni - Φως.kepub.epub";
const PLAIN: &str = "Books/Eleni - φωσ.kepub.epub";

#[test]
fn a_final_sigma_and_its_capital_have_one_fat_form() {
    assert_eq!(fat_form(FINAL), fat_form(CAPITALS));
    assert_eq!(fat_form(FINAL), fat_form(PLAIN));
    // Letters that FAT keeps apart stay apart: a lookup never finds the file of another book.
    assert_ne!(fat_form("Strauß.epub"), fat_form("Strauss.epub"));
    assert_ne!(fat_form("Ilık.epub"), fat_form("Ilik.epub"));
}

#[test]
fn a_final_sigma_and_its_capital_have_one_path_key() {
    assert_eq!(path_key(FINAL), path_key(CAPITALS));
    assert_eq!(path_key(FINAL), path_key(PLAIN));
}
