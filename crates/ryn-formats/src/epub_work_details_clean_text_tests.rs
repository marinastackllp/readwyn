use super::epub_work_details_tests::details;

#[test]
fn a_name_loses_its_hidden_characters() {
    let details = details(
        "",
        "<dc:contributor opf:role=\"trl\">Tom\u{202E} Sample</dc:contributor>\
         <dc:title id=\"s\">A\u{200B} Tale</dc:title>\
         <meta refines=\"#s\" property=\"title-type\">subtitle</meta>",
    );
    assert!(!details.translators[0].contains('\u{202E}'), "{details:?}");
    assert!(!details.subtitle.unwrap().contains('\u{200B}'));
}
