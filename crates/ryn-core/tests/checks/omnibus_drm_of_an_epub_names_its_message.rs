//! An EPUB whose `META-INF/encryption.xml` encrypts a chapter (DRM, not font obfuscation)
//! is added, and a split refuses it with the message of the health check
//! (`core-health-drm`), not with the words of the converter.

#[path = "../support/mod.rs"]
mod support;

use std::io::{Read, Write};

use ryn_api::calls::*;
use ryn_fixtures::books::{self, BookSpec};
use support::Env;

const ENCRYPTION: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<encryption xmlns="urn:oasis:names:tc:opendocument:xmlns:container" xmlns:enc="http://www.w3.org/2001/04/xmlenc#">
<enc:EncryptedData><enc:EncryptionMethod Algorithm="http://www.w3.org/2001/04/xmlenc#aes128-cbc"/><enc:CipherData><enc:CipherReference URI="OEBPS/text/ch1.xhtml"/></enc:CipherData></enc:EncryptedData>
</encryption>
"#;

/// `epub` with `META-INF/encryption.xml`.
fn with_encryption(epub: &[u8]) -> Vec<u8> {
    let mut source = zip::ZipArchive::new(std::io::Cursor::new(epub)).unwrap();
    let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for index in 0..source.len() {
        let mut entry = source.by_index(index).unwrap();
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).unwrap();
        out.start_file(entry.name(), zip::write::SimpleFileOptions::default())
            .unwrap();
        out.write_all(&bytes).unwrap();
    }
    out.start_file(
        "META-INF/encryption.xml",
        zip::write::SimpleFileOptions::default(),
    )
    .unwrap();
    out.write_all(ENCRYPTION.as_bytes()).unwrap();
    out.finish().unwrap().into_inner()
}

#[test]
fn a_split_of_an_epub_with_drm_names_the_message_of_the_health_check() {
    let env = Env::new();
    let lib = env.core.create_library("Main").unwrap().id;
    let mut spec = BookSpec::new("Locked Away", "Zoo Author");
    spec.chapters = vec![
        books::paragraphs(3, 20, "alpha"),
        books::paragraphs(3, 20, "beta"),
    ];
    let file = env.file("locked.epub", &with_encryption(&books::epub(&spec)));
    let book = env.core.add_books(&lib, &[file]).unwrap().added[0];
    let error = env.core.split_outline(&lib, book).unwrap_err();
    assert_eq!(error.message, ryn_text::text!("core-health-drm"));
}
