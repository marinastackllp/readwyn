use std::time::Duration;

use ryn_math::{Display, Kind, MAX_DEPTH, MAX_NODES, MAX_SOURCE, MathError, parse};

#[test]
fn the_tree_keeps_the_elements_their_text_and_their_attributes() {
    let formula = parse(
        "<math display=\"block\"><mfrac linethickness=\"0\"><mi> x </mi><mn>2</mn></mfrac></math>",
    )
    .expect("a formula");
    assert_eq!(formula.display(), Display::Block);
    let root = formula.root();
    assert_eq!(root.kind, Kind::Math);
    let fraction = &root.children[0];
    assert_eq!(fraction.kind, Kind::Fraction);
    assert_eq!(fraction.attr("linethickness"), Some("0"));
    assert_eq!(fraction.children[0].kind, Kind::Identifier);
    assert_eq!(fraction.children[0].text, "x");
    assert_eq!(fraction.children[1].kind, Kind::Number);
}

#[test]
fn a_formula_is_inline_without_a_block_display() {
    let formula = parse("<math><mi>x</mi></math>").expect("a formula");
    assert_eq!(formula.display(), Display::Inline);
    let formula = parse("<math mode=\"display\"><mi>x</mi></math>").expect("a formula");
    assert_eq!(formula.display(), Display::Block);
}

#[test]
fn mfenced_becomes_a_row_with_its_fences_and_separators() {
    let formula =
        parse("<math><mfenced open=\"[\" separators=\";,\"><mi>a</mi><mi>b</mi><mi>c</mi></mfenced></math>")
            .expect("a formula");
    let row = &formula.root().children[0];
    assert_eq!(row.kind, Kind::Row);
    let texts: Vec<&str> = row.children.iter().map(|n| n.text.as_str()).collect();
    assert_eq!(texts, ["[", "a", ";", "b", ",", "c", ")"]);
}

#[test]
fn the_publisher_description_wins_when_present() {
    let structure = "<mi>E</mi><mo>=</mo><mi>m</mi><msup><mi>c</mi><mn>2</mn></msup>";
    let formula = parse(&format!(
        "<math alttext=\"E equals m c squared, the energy\">{structure}</math>"
    ))
    .expect("a formula");
    assert_eq!(
        formula.description(),
        Some("E equals m c squared, the energy")
    );
    assert_eq!(formula.words(), "E equals m c squared, the energy");
    assert_eq!(formula.structure_words(), "capital E equals m c squared");

    let formula = parse(&format!(
        "<math alttext=\"alt\" aria-label=\"  the  label \">{structure}</math>"
    ))
    .expect("a formula");
    assert_eq!(formula.words(), "the label");

    let formula = parse(&format!(
        "<math><semantics><mrow>{structure}</mrow><annotation encoding=\"application/x-tex\">E=mc^2</annotation><annotation encoding=\"text/plain\">energy equals mass times c squared</annotation></semantics></math>"
    ))
    .expect("a formula");
    assert_eq!(formula.words(), "energy equals mass times c squared");

    let formula = parse(&format!(
        "<math intent=\"mass-energy-equivalence\">{structure}</math>"
    ))
    .expect("a formula");
    assert_eq!(formula.words(), "mass energy equivalence");

    let formula = parse(&format!("<math alttext=\"  \">{structure}</math>")).expect("a formula");
    assert_eq!(formula.description(), None);
    assert_eq!(formula.words(), "capital E equals m c squared");
}

#[test]
fn malformed_input_gives_an_error_or_the_part_that_reads() {
    assert_eq!(
        parse("<mi>x</mi>").map(|f| f.words()),
        Err(MathError::NotMath)
    );
    assert_eq!(parse("").map(|f| f.words()), Err(MathError::NotMath));
    assert_eq!(
        parse("just text").map(|f| f.words()),
        Err(MathError::NotMath)
    );
    assert_eq!(
        parse("<math><mi>x</mi").map(|f| f.words()),
        Err(MathError::Malformed)
    );
    assert_eq!(
        parse("<math><mi>x</mi>").map(|f| f.words()),
        Ok("x".to_owned())
    );
    assert_eq!(
        parse("<math><mi>x</mi></mo><mo>+</mo><mn>1</mn></math>").map(|f| f.words()),
        Ok("x plus 1".to_owned())
    );
    assert_eq!(
        parse("<math><mi>a &amp b</mi></math>").map(|f| f.words()),
        Ok("a &amp b".to_owned())
    );
    assert_eq!(
        parse("<math><mi>&bogus;</mi></math>").map(|f| f.words()),
        Ok("&bogus;".to_owned())
    );
    for source in [
        "<math><mfrac><mi>x</mi></mfrac></math>",
        "<math><mfrac></mfrac></math>",
        "<math><msup><mi>x</mi></msup></math>",
        "<math><mroot></mroot></math>",
        "<math><msubsup><mi>x</mi></msubsup></math>",
        "<math><munderover><mo>&sum;</mo></munderover><mi>x</mi></math>",
        "<math><mmultiscripts><mprescripts/></mmultiscripts></math>",
        "<math><mtable><mtr></mtr></mtable></math>",
        "<math><mo>(</mo><mtable></mtable><mo>)</mo></math>",
        "<math><unknown><mi>x</mi></unknown></math>",
        "<math>stray text<mi>x</mi></math>",
    ] {
        let formula = parse(source).unwrap_or_else(|e| panic!("{source}: {e:?}"));
        let _ = formula.words();
        let _ = formula.parts();
    }
    assert!(
        parse("<math><mfrac><mi>x</mi></mfrac></math>")
            .map(|f| f.words())
            .is_ok_and(|words| words.contains('x'))
    );
}

#[test]
fn sec_a_formula_deeper_than_the_limit_is_an_error() {
    let deep = |levels: usize| {
        format!(
            "<math>{}<mi>x</mi>{}</math>",
            "<mrow>".repeat(levels),
            "</mrow>".repeat(levels)
        )
    };
    assert!(parse(&deep(MAX_DEPTH - 2)).is_ok());
    assert_eq!(parse(&deep(20_000)).map(|_| ()), Err(MathError::TooDeep));
}

#[test]
fn sec_a_formula_with_more_nodes_than_the_limit_is_an_error() {
    let source = format!("<math>{}</math>", "<mi>x</mi>".repeat(MAX_NODES + 1));
    assert_eq!(parse(&source).map(|_| ()), Err(MathError::TooLarge));
    let source = format!("<math><mi>{}</mi></math>", "x".repeat(MAX_SOURCE));
    assert_eq!(parse(&source).map(|_| ()), Err(MathError::TooLarge));
}

#[test]
fn sec_many_open_fences_in_one_row_speak_in_time_without_overflow() {
    // The work took 0.13 s of CPU time: the budget is about ten times that.
    ryn_test_rules::cpu::within(
        Duration::from_millis(1500),
        "the words of many open fences",
        || {
            let source = format!(
                "<math>{}<mi>x</mi>{}</math>",
                "<mo>(</mo>".repeat(MAX_NODES / 5),
                "<mo>)</mo>".repeat(MAX_NODES / 5)
            );
            let formula = parse(&source).expect("a formula");
            let words = formula.words();
            assert!(words.contains('x'));
            let _ = formula.parts();
        },
    );
}

#[test]
fn sec_the_widest_and_deepest_formula_speaks_in_time() {
    // The work took 0.31 s of CPU time: the budget is about ten times that.
    ryn_test_rules::cpu::within(
        Duration::from_secs(3),
        "the words of the widest and deepest formula",
        || {
            let levels = MAX_DEPTH / 2 - 2;
            let row = "<mi>a</mi><mo>+</mo>".repeat(MAX_NODES / levels / 5);
            let mut source = String::from("<math>");
            for _ in 0..levels {
                source.push_str(&format!("<mfrac><mrow>{row}"));
            }
            source.push_str("<mi>x</mi>");
            for _ in 0..levels {
                source.push_str("</mrow><mn>2</mn></mfrac>");
            }
            source.push_str("</math>");
            let formula = parse(&source).expect("a formula");
            let _ = formula.words();
            let _ = formula.parts();
        },
    );
}

#[test]
fn sec_nested_intents_that_repeat_a_reference_speak_in_time() {
    ryn_test_rules::cpu::within(
        Duration::from_millis(1500),
        "the words of nested intents",
        || {
            let nested = |levels: usize, intent: &str, inner: &str| {
                format!(
                    "<math>{}{inner}{}</math>",
                    format!("<mrow arg=\"a\" intent=\"{intent}\">").repeat(levels),
                    "</mrow>".repeat(levels)
                )
            };
            let sixteen = format!("f({})", ["$a"; 16].join(","));
            let x = "<mi arg=\"a\">x</mi>";
            let hidden = format!("<mrow intent=\"x\">{}</mrow>", "<mi/>".repeat(9_800));
            let missing = format!("<mrow arg=\"a\" intent=\"f($missing)\">{hidden}</mrow>");
            let base = format!("<msup arg=\"a\">{hidden}<mn>2</mn></msup><mi>x</mi>");
            for (levels, intent, inner) in [
                (5, sixteen.as_str(), x),
                (60, &sixteen, x),
                (60, "f($a,$a)", x),
                (60, "f($a,$missing)", x),
                (3, &sixteen, &missing),
                (3, &sixteen, &base),
            ] {
                let formula = parse(&nested(levels, intent, inner)).expect("a formula");
                let length = formula.words().len();
                assert!(length < 100_000, "{levels} {intent}: {length} bytes");
                assert!(formula.parts().words.len() < 100_000, "{levels} {intent}");
            }
        },
    );
}
