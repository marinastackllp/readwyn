//! The known values of each hash. A change of a value here changes the stored values and
//! the values on the wire that depend on it.

use super::*;

#[test]
fn the_sha256_of_known_bytes_is_the_published_digest() {
    // FIPS 180-2, appendix B.1, and the digest of no bytes.
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
}

#[test]
fn the_sha256_of_a_reader_is_the_sha256_of_its_bytes() {
    let bytes: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
    assert_eq!(
        sha256_hex_of(&bytes[..]).expect("a slice reads"),
        sha256_hex(&bytes)
    );
    assert_eq!(
        sha256_hex_of(&b"abc"[..]).expect("a slice reads"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn the_fnv1a_64_of_known_bytes_is_the_published_hash() {
    // The test vectors of the FNV hash (draft-eastlake-fnv).
    assert_eq!(fnv1a_64(b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(fnv1a_64(b"a"), 0xaf63_dc4c_8601_ec8c);
    assert_eq!(fnv1a_64(b"foobar"), 0x8594_4171_f739_67e8);
}

#[test]
fn the_fnv1a_32_of_known_bytes_is_the_published_hash() {
    assert_eq!(fnv1a_32(b""), 0x811c_9dc5);
    assert_eq!(fnv1a_32(b"a"), 0xe40c_292c);
    assert_eq!(fnv1a_32(b"foobar"), 0xbf9c_f968);
}

#[test]
fn the_hash_of_parts_is_the_hash_of_their_concatenation() {
    let mut long = Fnv1a64::new();
    long.write(b"foo");
    long.write(b"");
    long.write(b"bar");
    assert_eq!(long.finish(), fnv1a_64(b"foobar"));
    let mut short = Fnv1a32::new();
    short.write(b"foo");
    short.write(b"bar");
    assert_eq!(short.finish(), fnv1a_32(b"foobar"));
}
