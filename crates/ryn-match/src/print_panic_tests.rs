use super::*;

#[test]
fn a_damaged_print_with_letters_of_two_bytes_gives_no_key() {
    let print = format!("a{}", "é".repeat(32));
    assert!(keys(&print).is_empty());
}
