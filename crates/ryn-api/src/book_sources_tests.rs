use super::*;

const HASH: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

#[test]
fn sec_only_64_lowercase_hexadecimal_digits_are_a_file_hash() {
    assert_eq!(FileHash::new(HASH).unwrap().as_str(), HASH);
    let path = format!("../{}", &HASH[3..]);
    let nul = format!("{}\0", &HASH[1..]);
    // 64 bytes, but 32 characters.
    let wide = "é".repeat(32);
    for wrong in [
        "",
        &HASH[1..],
        &format!("{HASH}0"),
        &HASH.to_uppercase(),
        &format!("{}g", &HASH[1..]),
        &format!("{} ", &HASH[1..]),
        &format!("{}\n", &HASH[1..]),
        &path,
        &nul,
        &wide,
    ] {
        assert_eq!(FileHash::new(wrong), None, "{wrong:?}");
        let json = serde_json::to_string(wrong).unwrap();
        assert!(serde_json::from_str::<FileHash>(&json).is_err(), "{json}");
    }
}

#[test]
fn a_file_hash_is_a_text_on_the_wire_and_the_key_of_a_map() {
    let hash = FileHash::new(HASH).unwrap();
    let map = std::collections::BTreeMap::from([(hash, 7)]);
    let json = serde_json::to_string(&map).unwrap();
    assert_eq!(json, format!("{{\"{HASH}\":7}}"));
    assert_eq!(
        serde_json::from_str::<std::collections::BTreeMap<FileHash, i32>>(&json).unwrap(),
        map
    );
}
