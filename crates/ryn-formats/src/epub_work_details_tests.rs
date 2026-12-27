use super::*;
use crate::test_zip::stored_zip;

pub(super) fn details(package_attributes: &str, metadata: &str) -> WorkDetails {
    let opf = format!(
        "<?xml version=\"1.0\"?><package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" {package_attributes}><metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:opf=\"http://www.idpf.org/2007/opf\">{metadata}</metadata><manifest/><spine/></package>"
    );
    let zip = stored_zip(&[("OPS/content.opf".to_owned(), opf.into_bytes())]);
    Book::from_bytes(zip).unwrap().work_details()
}

#[test]
fn the_refinements_of_epub_3_give_the_subtitle_and_the_translators() {
    let details = details(
        "unique-identifier=\"uid\"",
        "<dc:identifier id=\"isbn\">9780000000002</dc:identifier>\
         <dc:identifier id=\"uid\">urn:uuid:0A-1</dc:identifier>\
         <dc:title id=\"t\">The Tin Harbour</dc:title>\
         <meta refines=\"#t\" property=\"title-type\">main</meta>\
         <dc:title id=\"s\">A Tale of the Coast</dc:title>\
         <meta refines=\"#s\" property=\"title-type\">subtitle</meta>\
         <dc:creator id=\"a\">Ada Sample</dc:creator>\
         <meta refines=\"#a\" property=\"role\" scheme=\"marc:relators\">aut</meta>\
         <dc:contributor id=\"x\">Tom Sample</dc:contributor>\
         <meta refines=\"#x\" property=\"role\" scheme=\"marc:relators\">edt</meta>\
         <meta refines=\"#x\" property=\"role\" scheme=\"marc:relators\">trl</meta>\
         <dc:contributor id=\"y\">Ida Sample</dc:contributor>\
         <meta refines=\"#y\" property=\"role\" scheme=\"marc:relators\">ill</meta>",
    );
    assert_eq!(details.identifier.as_deref(), Some("urn:uuid:0A-1"));
    assert_eq!(details.subtitle.as_deref(), Some("A Tale of the Coast"));
    assert_eq!(details.translators, ["Tom Sample"]);
}

#[test]
fn the_role_attribute_of_epub_2_names_a_translator_once() {
    let translator = "<dc:contributor opf:role=\"trl\">Sample, Tom</dc:contributor>";
    let details = details("", &format!("{translator}{translator}"));
    assert_eq!(details.translators, ["Tom Sample"]);
}

#[test]
fn a_package_without_these_fields_gives_none() {
    let plain = "<dc:identifier>x</dc:identifier><dc:title>The Tin Harbour</dc:title>\
                 <dc:contributor>Tom Sample</dc:contributor>";
    assert_eq!(details("", plain), WorkDetails::default());
}
