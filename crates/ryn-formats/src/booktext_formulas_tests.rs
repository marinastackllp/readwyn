// Tests of `crates/ryn-formats/src/booktext.rs`: the canonical text of a chapter records
// each formula (a `math` element) with its range and its MathML, so that Find in the book
// can speak a formula in the context of a match (`docs/engine/maths.md`).

use super::*;

const MATHML: &str = "http://www.w3.org/1998/Math/MathML";

#[test]
fn a_formula_has_its_range_in_the_canonical_text_and_its_mathml() {
    let html = format!(
        "<html><body><p>A simpler rule, <m:math xmlns:m=\"{MATHML}\"><m:mi>x</m:mi>\
         <m:mo>+</m:mo><m:mn>1</m:mn></m:math>, counts the extra hour.</p></body></html>"
    );
    let text = ChapterText::parse_for_reading(&html);
    assert_eq!(text.text(), "A simpler rule, x+1, counts the extra hour.");
    let formulas = text.formulas();
    assert_eq!(formulas.len(), 1);
    let formula = &formulas[0];
    assert_eq!(text.slice(formula.range.clone()), "x+1");
    assert_eq!(formula.description, None);
    // The names lose their prefix, as in the render tree of the reader.
    assert!(formula.mathml.starts_with("<math "), "{}", formula.mathml);
    assert!(
        formula
            .mathml
            .ends_with("<mi>x</mi><mo>+</mo><mn>1</mn></math>"),
        "{}",
        formula.mathml
    );
    let parsed = ryn_api::math::parse(&formula.mathml).unwrap();
    assert_eq!(parsed.words(), "x plus 1");
}

#[test]
fn the_text_of_a_formula_is_escaped_in_its_mathml() {
    let html = format!(
        "<p>So <math xmlns=\"{MATHML}\"><mi>a</mi><mo>&lt;</mo><mi>b</mi></math> holds.</p>"
    );
    let text = ChapterText::parse_for_reading(&html);
    let formula = &text.formulas()[0];
    assert_eq!(text.slice(formula.range.clone()), "a<b");
    assert!(
        formula.mathml.contains("<mo>&lt;</mo>"),
        "{}",
        formula.mathml
    );
    assert!(ryn_api::math::parse(&formula.mathml).is_ok());
}

#[test]
fn the_description_of_a_formula_is_its_label_else_its_alttext_else_a_plain_annotation() {
    let html = format!(
        "<p><math xmlns=\"{MATHML}\" aria-label=\" d  equals 3 \" alttext=\"no\"><mi>d</mi></math> \
         <math xmlns=\"{MATHML}\" alttext=\"h over 2\"><mi>h</mi></math> \
         <math xmlns=\"{MATHML}\"><semantics><mi>y</mi>\
         <annotation encoding=\"application/x-tex\">y</annotation>\
         <annotation encoding=\"text/plain\">y  squared</annotation></semantics></math> \
         <math xmlns=\"{MATHML}\"><semantics><mi>z</mi>\
         <annotation encoding=\"application/x-tex\">z</annotation></semantics></math></p>"
    );
    let text = ChapterText::parse_for_reading(&html);
    let descriptions: Vec<Option<&str>> = text
        .formulas()
        .iter()
        .map(|f| f.description.as_deref())
        .collect();
    assert_eq!(
        descriptions,
        [
            Some("d equals 3"),
            Some("h over 2"),
            Some("y squared"),
            None
        ]
    );
    // The annotations are hidden text: the range of a formula still covers them, and the
    // shown text leaves them out.
    let last = &text.formulas()[3];
    assert_eq!(text.shown_slice(last.range.clone()), "z");
}

#[test]
fn a_math_element_inside_a_formula_is_part_of_it_and_formulas_are_in_order() {
    let html = format!(
        "<p><math xmlns=\"{MATHML}\"><mi>p</mi><math><mi>q</mi></math></math> and \
         <math xmlns=\"{MATHML}\"><mi>r</mi></math></p>"
    );
    let text = ChapterText::parse_for_reading(&html);
    let formulas = text.formulas();
    assert_eq!(formulas.len(), 2);
    assert_eq!(text.slice(formulas[0].range.clone()), "pq");
    assert_eq!(text.slice(formulas[1].range.clone()), "r");
    assert!(formulas[0].range.end <= formulas[1].range.start);
}

#[test]
fn a_chapter_without_math_has_no_formula() {
    let text = ChapterText::parse("<p>No sums here.</p>");
    assert!(text.formulas().is_empty());
}
