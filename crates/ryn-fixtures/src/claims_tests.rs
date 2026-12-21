use super::*;

fn package(files: Vec<(String, Vec<u8>)>) -> String {
    let (_, bytes) = files
        .into_iter()
        .find(|(path, _)| path == "OEBPS/content.opf")
        .expect("a package file");
    String::from_utf8(bytes).expect("UTF-8")
}

#[test]
fn the_copy_with_claims_has_its_title_and_each_claim_in_its_package() {
    let package = package(files_with_claims());
    assert!(package.contains(&format!("<dc:title>{TITLE_WITH_CLAIMS}</dc:title>")));
    assert!(package.contains("urn:uuid:5a1e0b0c-7d2f-4c1e-9a3b-0000000a11c1"));
    for line in CLAIMS.lines() {
        assert!(package.contains(line), "{line}");
    }
    assert!(package.find(CLAIMS) < package.find("</metadata>"));
}

#[test]
fn the_copy_without_claims_has_its_title_and_no_accessibility_metadata() {
    let package = package(files_without_claims());
    assert!(package.contains(&format!("<dc:title>{TITLE_WITHOUT_CLAIMS}</dc:title>")));
    assert!(!package.contains("schema:"));
    assert!(!package.contains("a11y:"));
    assert!(!package.contains("conformsTo"));
}

#[test]
fn both_copies_are_epub_files_that_start_with_the_mimetype() {
    for bytes in [epub_with_claims(), epub_without_claims()] {
        assert_eq!(&bytes[30..38], b"mimetype");
        assert_eq!(&bytes[38..58], b"application/epub+zip");
    }
}
