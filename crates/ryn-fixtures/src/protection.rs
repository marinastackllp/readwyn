use std::io::{Cursor, Write};

fn with_entry(epub: Vec<u8>, name: &str, content: &str) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new_append(Cursor::new(epub)).unwrap();
    zip.start_file(name, crate::zip_options()).unwrap();
    zip.write_all(content.as_bytes()).unwrap();
    zip.finish().unwrap().into_inner()
}

pub fn epub_with_encryption(epub: Vec<u8>, algorithm: &str) -> Vec<u8> {
    let content = format!(
        "<encryption xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\"><EncryptedData>\
         <EncryptionMethod Algorithm=\"{algorithm}\"/><CipherData>\
         <CipherReference URI=\"OEBPS/chapter1.xhtml\"/></CipherData></EncryptedData></encryption>"
    );
    with_entry(epub, "META-INF/encryption.xml", &content)
}

pub fn epub(epub: Vec<u8>) -> Vec<u8> {
    epub_with_encryption(epub, "http://www.w3.org/2001/04/xmlenc#aes128-cbc")
}

pub fn kepub(kepub: Vec<u8>) -> Vec<u8> {
    with_entry(kepub, "rights.xml", "<rights/>")
}

pub fn mobi(mut mobi: Vec<u8>) -> Vec<u8> {
    let start = u32::from_be_bytes(mobi[78..82].try_into().unwrap()) as usize;
    mobi[start + 12..start + 14].copy_from_slice(&2u16.to_be_bytes());
    mobi
}
