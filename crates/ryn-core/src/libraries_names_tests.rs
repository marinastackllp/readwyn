//! Two library names that look the same (`docs/storage.md`, "Faults of the computer",
//! "Names of files"): the case, or the two forms of an accented letter, never give two
//! libraries.

use super::*;
use crate::config::Registry;
use ryn_api::{LibraryId, LibraryInfo};

fn registry(name: &str) -> Registry {
    Registry {
        libraries: vec![LibraryInfo {
            id: LibraryId("a".into()),
            name: name.into(),
            data_folder: "/x/a".into(),
        }],
        compacted: Default::default(),
        unread: Vec::new(),
    }
}

#[test]
fn a_name_in_another_case_is_taken() {
    assert!(check_name_free(&registry("Hostile"), "HOSTILE", None).is_err());
}

#[test]
fn a_name_in_the_other_form_of_an_accented_letter_is_taken() {
    // "Café" with é as one character, and with e and a combining accent.
    assert!(check_name_free(&registry("Caf\u{e9}"), "Cafe\u{301}", None).is_err());
    assert!(check_name_free(&registry("Cafe\u{301}"), "caf\u{e9}", None).is_err());
}

#[test]
fn another_name_is_free() {
    assert!(check_name_free(&registry("Cafe"), "Caf\u{e9}", None).is_ok());
}
