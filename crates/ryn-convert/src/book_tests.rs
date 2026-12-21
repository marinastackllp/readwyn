use super::*;

#[test]
fn the_same_bytes_give_the_same_uuid() {
    let a = uuid_for(b"book");
    assert_eq!(a, uuid_for(b"book"));
    assert_ne!(a, uuid_for(b"other"));
    assert!(a.starts_with("urn:uuid:"));
    assert_eq!(a.len(), "urn:uuid:".len() + 36);
}
