//! The nesting of an SVG document before the XML parser of usvg sees it: the parser
//! recurses into each element, so a document of 100,000 nested groups overflows the stack
//! of a thread before any check of the parsed tree runs.

use super::*;

#[test]
fn nested_start_tags_count_and_end_tags_return() {
    assert_eq!(xml_nesting(b"<svg><g><g/></g><g></g></svg>"), 3);
    assert_eq!(xml_nesting(b"<svg/>"), 1);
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
    assert_eq!(xml_nesting(text), 1 + XML_ENTITY_LEVELS * 2);
}

#[test]
fn sec_svg_entities_that_nest_groups_are_refused_before_the_parser() {
    let groups = 30;
    let text = format!(
        "<!DOCTYPE svg [ <!ENTITY e \"{}&e;{}\"> ]>\
         <svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\">&e;</svg>",
        "<g>".repeat(groups),
        "</g>".repeat(groups)
    );
    assert_eq!(
        check_svg(text.as_bytes(), crate::MAX_COVER_PIXELS),
        Err(SvgRefusal::TooComplex)
    );
}

#[test]
fn sec_svg_100000_nested_groups_in_a_data_url_are_refused_before_the_parser() {
    let depth = 100_000;
    let inner = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\">{}{}</svg>",
        "<g>".repeat(depth),
        "</g>".repeat(depth)
    );
    let encoded: String = inner.bytes().map(|b| format!("%{b:02X}")).collect();
    let text = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\">\
         <image width=\"10\" height=\"10\" href=\"data:image/svg+xml,{encoded}\"/></svg>"
    );
    assert_eq!(
        check_svg(text.as_bytes(), crate::MAX_COVER_PIXELS),
        Err(SvgRefusal::TooComplex)
    );
}
