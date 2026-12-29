use super::*;

#[test]
fn nested_start_tags_count_and_end_tags_return() {
    assert_eq!(xml_nesting(b"<svg><g><g/></g><g></g></svg>"), 3);
    assert_eq!(xml_nesting(b"<svg/>"), 1);
    assert_eq!(xml_nesting(b"<svg><g></g><g></g><g></g></svg>"), 2);
}

#[test]
fn tags_in_comments_cdata_and_instructions_do_not_count() {
    let text = b"<?xml version=\"1.0\"?><!-- <g><g><g> --><svg><![CDATA[<g><g>]]>\
        <?pi <g><g> ?><g/></svg>";
    assert_eq!(xml_nesting(text), 2);
}

#[test]
fn a_quoted_value_with_a_closing_bracket_does_not_end_its_tag() {
    assert_eq!(xml_nesting(b"<svg a=\"/>\"><g a='>'><g/></g></svg>"), 3);
}

#[test]
fn a_quote_in_a_comment_of_the_document_type_does_not_hide_the_document() {
    let text = b"<!DOCTYPE svg [ <!-- it's ] --> <!ELEMENT svg ANY> ]><svg><g><g/></g></svg>";
    assert_eq!(xml_nesting(text), 3);
}

#[test]
fn an_entity_with_elements_counts_for_each_level_of_entities() {
    let text = b"<!DOCTYPE svg [ <!ENTITY e \"<g><g></g></g>\"> ]><svg>&e;</svg>";
    assert_eq!(xml_nesting(text), 21);
}
