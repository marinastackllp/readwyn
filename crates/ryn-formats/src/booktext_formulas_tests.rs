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
    let plain = ChapterText::parse("<p>No sums here.</p>");
    assert!(plain.formulas().is_empty());
}

#[test]
fn a_formula_with_named_references_has_their_characters() {
    let html = format!(
        "<p><math xmlns=\"{MATHML}\"><mn>2</mn><mo>&InvisibleTimes;</mo><mi>&alpha;</mi></math></p>"
    );
    let text = ChapterText::parse_for_reading(&html);
    assert_eq!(text.text(), "2\u{2062}α");
    let parsed = ryn_api::math::parse(&text.formulas()[0].mathml).unwrap();
    assert_eq!(parsed.words(), "2 alpha");
}

fn note_of(note: &str, steps: usize) -> Option<String> {
    let html = format!("<aside epub:type=\"footnote\" id=\"n\"><p>{note}</p></aside>");
    let note = ChapterText::parse_for_reading(&html).note_within("n", None, &mut { steps })?;
    Some(note.text)
}

#[test]
fn a_note_names_the_place_of_each_formula_in_its_words() {
    let squared = "<math><msup><mi>x</mi><mn>2</mn></msup></math>";
    let half = "<math display=\"block\"><mfrac><mn>1</mn><mn>2</mn></mfrac></math>";
    let shown = |inside: &str| {
        let html = format!("<aside id=\"n\"><p> {inside}</p></aside>");
        let note = ChapterText::parse_for_reading(&html)
            .note_within("n", None, &mut { NOTE_STEPS })
            .unwrap();
        let words: Vec<char> = note.text.chars().collect();
        let formulas: Vec<(String, bool)> = note
            .formulas
            .iter()
            .map(|f| {
                assert!(ryn_api::math::parse(&f.mathml).is_ok());
                let place = f.start as usize..f.end as usize;
                (words[place].iter().collect(), f.block)
            })
            .collect();
        (note.text, formulas)
    };
    let (text, formulas) = shown(&format!("É{squared}is {half}."));
    assert_eq!(text, "É x squared is one half.");
    let expected = [("x squared", false), ("one half", true)];
    assert_eq!(formulas, expected.map(|(w, b)| (w.to_owned(), b)));

    let long = "word ".repeat(MAX_NOTE / 5 - 1);
    let (text, formulas) = shown(&format!("{squared} {long}{half}"));
    assert!(text.ends_with('…'));
    assert_eq!(formulas, [("x squared".to_owned(), false)]);
}

#[test]
fn a_note_keeps_the_words_of_a_formula_apart_from_the_text_beside_it() {
    let squared = "<math><msup><mi>x</mi><mn>2</mn></msup></math>";
    let note = format!("Since{squared}we know ({squared}), the <math><mi>n</mi></math>th.");
    assert_eq!(
        note_of(&note, NOTE_STEPS).as_deref(),
        Some("Since x squared we know (x squared), the nth.")
    );
    let signs = "90<math><mo>°</mo></math>, 2<math><mo>×</mo></math>3, <math><mo>−</mo></math>5";
    assert_eq!(
        note_of(signs, NOTE_STEPS).as_deref(),
        Some("90 degrees, 2 times 3, minus 5")
    );
}

#[test]
fn a_formula_after_an_empty_one_shows_in_words() {
    let note = "So <math><mspace/></math><math><msup><mi>x</mi><mn>2</mn></msup></math>.";
    assert_eq!(note_of(note, NOTE_STEPS).as_deref(), Some("So x squared."));
}

#[test]
fn a_formula_of_a_note_without_words_keeps_its_characters() {
    let deep = "<mrow>".repeat(200) + "x" + &"</mrow>".repeat(200);
    let note = format!("So <math>{deep}</math> holds.");
    assert_eq!(note_of(&note, NOTE_STEPS).as_deref(), Some("So x holds."));
}

#[test]
fn the_source_of_a_formula_counts_as_steps_of_its_note() {
    let note = |length: usize| {
        let class = "a".repeat(length);
        format!("So <math alttext=\"x\"><mi class=\"{class}\">x</mi></math> holds.")
    };
    assert_eq!(note_of(&note(2_000), 3_000).as_deref(), Some("So x holds."));
    assert_eq!(note_of(&note(2_000), 1_000).as_deref(), Some("So…"));
    assert_eq!(
        note_of(&note(NOTE_STEPS), 4 * NOTE_STEPS).as_deref(),
        Some("So…"),
        "one note takes at most NOTE_STEPS"
    );
}
