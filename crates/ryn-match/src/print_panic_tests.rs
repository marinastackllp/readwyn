//! A text print of a damaged cache is any text. A print whose bytes do not cut into
//! samples of 16 bytes gives no key, and a print of the rules keeps its keys.

use super::tests::prose;
use super::*;

#[test]
fn a_damaged_print_with_letters_of_two_bytes_gives_no_key() {
    let print = format!("a{}", "é".repeat(32));
    assert_eq!(print.len(), 65);
    assert!(keys(&print).is_empty());
}

#[test]
fn a_print_of_the_rules_gives_a_key_for_each_sample() {
    let print = fingerprint(&prose(7, 2_000)).unwrap();
    let found = keys(&print);
    assert_eq!(found.len(), SAMPLES);
    assert!(found.iter().all(|k| k.len() == MATCH * 16));
}
