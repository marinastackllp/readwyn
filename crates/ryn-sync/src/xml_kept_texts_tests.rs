//! The memory of an XML answer (`docs/security.md`, "Outbound connections"): the text of an
//! answer in UTF-8 is borrowed, not copied, and the tree keeps the text of only the
//! elements that the caller reads.

use std::borrow::Cow;

use super::{decode, parse, parse_reading};

#[test]
fn sec_an_answer_in_utf_8_is_borrowed_not_copied() {
    let body = b"<?xml version=\"1.0\" encoding=\"UTF-8\"?><a>text</a>";
    assert!(matches!(decode(body).unwrap(), Cow::Borrowed(_)));
    let with_mark = b"\xEF\xBB\xBF<a>text</a>";
    assert!(matches!(
        decode(with_mark).unwrap(),
        Cow::Borrowed("<a>text</a>")
    ));
}

#[test]
fn sec_the_tree_keeps_the_text_of_only_the_elements_that_the_caller_reads() {
    let text = "<review><id>9001</id><book><title>T &amp; U</title>\
                <description><![CDATA[a long field]]> and &lt;more&gt;</description></book>\
                <body>Good.</body></review>";
    let root = parse_reading(text, &|name| matches!(name, "id" | "title" | "body")).unwrap();
    assert_eq!(root.text_at("id").as_deref(), Some("9001"));
    assert_eq!(root.text_at("book/title").as_deref(), Some("T & U"));
    assert_eq!(root.text_at("body").as_deref(), Some("Good."));
    let description = root.at("book/description").unwrap();
    assert!(description.text.is_empty(), "{:?}", description.text);
    // `parse` keeps each text.
    let whole = parse(text).unwrap();
    assert_eq!(
        whole.text_at("book/description").as_deref(),
        Some("a long field and <more>")
    );
}

#[test]
fn sec_a_text_that_is_not_kept_is_still_checked() {
    // An unknown entity fails the answer, also in an element whose text is not kept.
    let text = "<review><description>&bogus;</description></review>";
    assert!(parse_reading(text, &|_| false).is_err());
    assert!(parse(text).is_err());
}

#[test]
fn the_tree_of_an_answer_keeps_its_attributes_and_elements_without_their_texts() {
    let text =
        r#"<GoodreadsResponse><user id="42"><name>Zoo Reader</name></user></GoodreadsResponse>"#;
    let root = parse_reading(text, &|_| false).unwrap();
    let user = root.find("user").unwrap();
    assert_eq!(user.attr("id"), Some("42"));
    assert_eq!(user.children("name").count(), 1);
    assert_eq!(root.text_at("user/name"), None);
}
