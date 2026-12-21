//! The end of a declaration whose internal subset holds `]` and `>` in quotes and in a
//! comment.

use super::*;

const CHAPTER: &str = "<?xml version=\"1.0\" encoding=\"utf-8\"?><!DOCTYPE html [<!ENTITY trap \"]>ZOO-SUBSET-LEAK one\"><!ENTITY other 'a ] b > ZOO-SUBSET-LEAK two'><!-- ]> ZOO-SUBSET-LEAK three -->]><html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>Quoted</title></head><body><p>ZOO-AFTER-DOCTYPE</p></body></html>";

#[test]
fn the_subset_ends_at_its_real_end() {
    let texts: Vec<String> = Tokenizer::new(CHAPTER)
        .filter_map(|token| match token {
            Token::Text(text) => Some(text),
            _ => None,
        })
        .collect();
    assert_eq!(texts, ["Quoted", "ZOO-AFTER-DOCTYPE"]);
    let tree = parse_document(CHAPTER);
    assert!(!tree.text().contains("ZOO-SUBSET-LEAK"), "{}", tree.text());
}

#[test]
fn the_parts_of_a_declaration() {
    let doctype = "<!DOCTYPE html [<!ENTITY a \"]>\">]>";
    assert_eq!(declaration_parts(doctype), (doctype.len(), Some(15)));
    let public = "<!DOCTYPE html PUBLIC \"-//W3C//DTD XHTML 1.1//EN\" \"x>y\"><p>";
    assert_eq!(declaration_parts(public), (public.len() - 3, None));
    // A quote without its end is an ordinary character.
    assert_eq!(declaration_parts("<!DOCTYPE it's>rest"), (15, None));
    // A declaration without its end runs to the end.
    assert_eq!(declaration_parts("<!DOCTYPE x [ <!-- ]>"), (21, Some(12)));
}
