use super::*;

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
