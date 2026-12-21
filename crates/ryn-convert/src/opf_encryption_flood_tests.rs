//! `META-INF/encryption.xml` of millions of elements (`docs/security.md`): the check of DRM
//! streams its tokens, builds no tree, and stops after `MAX_ENCRYPTION_TOKENS` tokens.

use super::*;

const AES: &str = r#"<enc:EncryptedData><enc:EncryptionMethod Algorithm="http://www.w3.org/2001/04/xmlenc#aes128-cbc"/><enc:CipherData><enc:CipherReference URI="OEBPS/ch1.xhtml"/></enc:CipherData></enc:EncryptedData>"#;
const FONT: &str = r#"<enc:EncryptedData><enc:EncryptionMethod Algorithm="http://www.idpf.org/2008/embedding"/><enc:CipherData><enc:CipherReference URI="OEBPS/f.ttf"/></enc:CipherData></enc:EncryptedData>"#;

fn files(encryption: String) -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::new();
    files.insert(
        "META-INF/encryption.xml".to_owned(),
        encryption.into_bytes(),
    );
    files
}

fn document(body: &str) -> String {
    format!(
        r#"<?xml version="1.0"?><encryption xmlns="urn:oasis:names:tc:opendocument:xmlns:container" xmlns:enc="http://www.w3.org/2001/04/xmlenc#">{body}</encryption>"#
    )
}

#[test]
fn an_encryption_method_of_drm_is_drm_and_font_obfuscation_is_not() {
    assert!(matches!(
        check_drm(&files(document(AES))),
        Err(ConvertError::Drm)
    ));
    assert!(check_drm(&files(document(FONT))).is_ok());
    assert_eq!(
        encryption_algorithms(document(&format!("{FONT}{AES}")).as_bytes()),
        vec![
            "http://www.idpf.org/2008/embedding".to_owned(),
            "http://www.w3.org/2001/04/xmlenc#aes128-cbc".to_owned(),
        ]
    );
}

#[test]
fn the_read_of_a_flood_of_elements_stops_at_its_limit() {
    let flood = "<a/>".repeat(MAX_ENCRYPTION_TOKENS);
    assert!(
        check_drm(&files(document(&format!("{flood}{AES}")))).is_ok(),
        "a method after the limit is not read"
    );
    assert!(matches!(
        check_drm(&files(document(&format!("{AES}{flood}")))),
        Err(ConvertError::Drm)
    ));
}
