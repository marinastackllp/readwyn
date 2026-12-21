//! The files that `META-INF/encryption.xml` names, for the merge and the split: the read
//! streams the tokens, stops after `MAX_ENCRYPTION_TOKENS` tokens, and reads each element
//! once, also in nested `EncryptedData` elements.

use super::*;

const AES: &str = r#"<enc:EncryptedData><enc:EncryptionMethod Algorithm="http://www.w3.org/2001/04/xmlenc#aes128-cbc"/><enc:CipherData><enc:CipherReference URI="OEBPS/ch1.xhtml"/></enc:CipherData></enc:EncryptedData>"#;
const FONT: &str = r#"<enc:EncryptedData><enc:EncryptionMethod Algorithm="http://www.idpf.org/2008/embedding"/><enc:CipherData><enc:CipherReference URI="OEBPS/f.ttf"/></enc:CipherData></enc:EncryptedData>"#;

fn document(body: &str) -> Vec<u8> {
    format!(
        r#"<?xml version="1.0"?><encryption xmlns="urn:oasis:names:tc:opendocument:xmlns:container" xmlns:enc="http://www.w3.org/2001/04/xmlenc#">{body}</encryption>"#
    )
    .into_bytes()
}

fn file(algorithm: &str, uri: &str) -> EncryptedFile {
    EncryptedFile {
        algorithm: algorithm.to_owned(),
        uri: uri.to_owned(),
    }
}

#[test]
fn each_encrypted_data_gives_its_algorithm_and_its_uri() {
    assert_eq!(
        encrypted_files(&document(&format!("{FONT}{AES}"))),
        vec![
            file("http://www.idpf.org/2008/embedding", "OEBPS/f.ttf"),
            file(
                "http://www.w3.org/2001/04/xmlenc#aes128-cbc",
                "OEBPS/ch1.xhtml"
            ),
        ]
    );
    // An `EncryptedData` without a reference names no file.
    let no_reference =
        r#"<enc:EncryptedData><enc:EncryptionMethod Algorithm="x"/></enc:EncryptedData>"#;
    assert!(encrypted_files(&document(no_reference)).is_empty());
}

#[test]
fn a_nested_encrypted_data_has_its_own_method_and_reference() {
    let nested = r#"<enc:EncryptedData><enc:EncryptionMethod Algorithm="outer"/><enc:EncryptedData><enc:EncryptionMethod Algorithm="inner"/><enc:CipherData><enc:CipherReference URI="in.ttf"/></enc:CipherData></enc:EncryptedData><enc:CipherData><enc:CipherReference URI="out.ttf"/></enc:CipherData></enc:EncryptedData>"#;
    assert_eq!(
        encrypted_files(&document(nested)),
        vec![file("inner", "in.ttf"), file("outer", "out.ttf")]
    );
}

#[test]
fn the_read_of_the_files_stops_at_the_token_limit() {
    let flood = "<a/>".repeat(MAX_ENCRYPTION_TOKENS);
    assert!(
        encrypted_files(&document(&format!("{flood}{FONT}"))).is_empty(),
        "a file after the limit is not read"
    );
    assert_eq!(
        encrypted_files(&document(&format!("{FONT}{flood}"))),
        vec![file("http://www.idpf.org/2008/embedding", "OEBPS/f.ttf")]
    );
}

#[test]
fn an_encryption_file_with_a_byte_order_mark_is_read_without_it() {
    let plain = document(FONT);
    let mut marked = b"\xEF\xBB\xBF".to_vec();
    marked.extend_from_slice(&plain);
    assert!(matches!(
        encryption_text(&plain),
        std::borrow::Cow::Borrowed(_)
    ));
    assert!(!encryption_text(&marked).starts_with('\u{FEFF}'));
    assert_eq!(
        encryption_algorithms(&marked),
        encryption_algorithms(&plain)
    );
    assert_eq!(
        encryption_algorithms(&marked),
        vec!["http://www.idpf.org/2008/embedding".to_owned()]
    );
}
