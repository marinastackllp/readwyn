//! A written document loses the whole internal subset of its `DOCTYPE`, also a subset
//! whose quotes and comments hold `]>`.

use super::*;

#[test]
fn a_subset_with_quoted_brackets_goes_whole() {
    let html = "<?xml version=\"1.0\" encoding=\"utf-8\"?><!DOCTYPE html [<!ENTITY trap \"]>ZOO-SUBSET-LEAK one\"><!ENTITY other 'a ] b > ZOO-SUBSET-LEAK two'><!-- ]> ZOO-SUBSET-LEAK three -->]><html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>Quoted</title></head><body><p>ZOO-AFTER-DOCTYPE</p></body></html>";
    let out = clean_document(html, "OEBPS/text/ch1.xhtml");
    assert!(!out.contains("ZOO-SUBSET-LEAK"), "{out}");
    assert_eq!(
        out,
        "<?xml version=\"1.0\" encoding=\"utf-8\"?><!DOCTYPE html><html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>Quoted</title></head><body><p>ZOO-AFTER-DOCTYPE</p></body></html>"
    );
}
