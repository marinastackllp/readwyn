use super::search_blocks_tests::{context_of, open};

const RULE: &str = "A simpler rule, <math xmlns=\"http://www.w3.org/1998/Math/MathML\"><mi>x</mi>\
     <mo>+</mo><mn>1</mn></math>, counts the extra hour.";

const HORIZON: &str = "A light at a height of <i>h</i> metres shows to a distance of about \
     <math xmlns=\"http://www.w3.org/1998/Math/MathML\" \
     alttext=\"d equals 3.57 times the square root of h\"><mi>d</mi><mo>=</mo><mn>3.57</mn>\
     <msqrt><mi>h</mi></msqrt></math> kilometres.";

#[test]
fn a_formula_beside_a_match_is_its_spoken_words() {
    let (_dir, doc) = open(&[&["Another paragraph.", RULE, "The next paragraph."]]);
    for (query, before, after) in [
        ("extra hour", "A simpler rule, x plus 1, counts the ", "."),
        ("simpler rule", "A ", ", x plus 1, counts the extra hour."),
    ] {
        let context = context_of(&doc, query);
        assert_eq!(context.text, query);
        assert_eq!(context.before, before, "before {query}");
        assert_eq!(context.after, after, "after {query}");
    }
}

#[test]
fn a_long_block_is_cut_with_an_ellipsis() {
    let long = format!("{} the end of it.", "word ".repeat(40).trim_end());
    let (_dir, doc) = open(&[&[&long]]);
    let context = context_of(&doc, "the end");
    let words = context.before.strip_prefix('…').unwrap();
    assert!((30..=40).contains(&words.len()), "{words:?}");
    assert_eq!(context.after, " of it.");
}

#[test]
fn a_formula_with_a_description_is_its_description() {
    let (_dir, doc) = open(&[&[HORIZON]]);
    let context = context_of(&doc, "kilometres");
    assert_eq!(context.before, "…equals 3.57 times the square root of h ");
    assert_eq!(context.after, ".");
}

#[test]
fn the_place_of_a_match_does_not_move_with_the_words_of_a_formula() {
    // In the reader, the chapters have 9 and 43 characters, and each chapter counts one more. The
    // match starts at the character 10 + 32 of 54.
    let (_dir, doc) = open(&[&["one word."], &[RULE]]);
    let context = context_of(&doc, "extra hour");
    assert_eq!(context.percent, 42.0 * 100.0 / 54.0);
}
