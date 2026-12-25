use super::super::layout::tests::FakeMeasure;
use super::*;

const SQUARED: &str = "<math><msup><mi>x</mi><mn>2</mn></msup></math>";

fn formula(note: &str, words: &str, mathml: &str, block: bool) -> Formula {
    let start = note.find(words).expect("the words") as u32;
    Formula {
        start,
        end: start + words.len() as u32,
        mathml: mathml.into(),
        description: None,
        block,
    }
}

fn shown(page: &Page) -> Vec<String> {
    page.lines
        .iter()
        .map(|line| {
            let part = |f: &super::super::layout::Fragment| match f.math {
                Some(_) => "[formula]".to_owned(),
                None => f.text.clone(),
            };
            line.fragments.iter().map(part).collect::<Vec<_>>().join("")
        })
        .collect()
}

#[test]
fn a_formula_of_a_note_is_drawn_at_the_place_of_its_words() {
    let note = "Since x squared holds:\nso one half is it.";
    let half = "<math display=\"block\"><mfrac><mn>1</mn><mn>2</mn></mfrac></math>";
    let formulas = [
        formula(note, "x squared", SQUARED, false),
        formula(note, "one half", half, true),
    ];
    let page = page(note, &formulas, 400.0, &FakeMeasure);
    let lines: Vec<String> = shown(&page).iter().map(|l| l.replace(' ', "")).collect();
    assert_eq!(lines, ["Since[formula]holds:", "so", "[formula]", "isit."]);
    let last = page.lines.last().expect("lines");
    assert_eq!(page.height, last.top + last.height);
    let drawn = &page.lines[2].fragments[0];
    let middle = drawn.x + drawn.width / 2.0;
    assert!((middle - 200.0).abs() < 1.0, "{middle}");
}

#[test]
fn a_formula_wider_than_the_card_becomes_smaller() {
    let sum = "<mi>x</mi><mo>+</mo>".repeat(60);
    let mathml = format!("<math>{sum}<mn>1</mn></math>");
    let note = "So a long sum.";
    let page = page(
        note,
        &[formula(note, "a long sum", &mathml, false)],
        200.0,
        &FakeMeasure,
    );
    let drawn = page
        .lines
        .iter()
        .flat_map(|l| &l.fragments)
        .find(|f| f.math.is_some())
        .expect("the formula");
    assert!(
        drawn.x >= 0.0 && drawn.x + drawn.width <= 200.1,
        "{drawn:?}"
    );
}

#[test]
fn a_formula_with_a_place_outside_the_note_shows_in_words() {
    let note = "So x squared.";
    let good = formula(note, "x squared", SQUARED, false);
    let place = |start, end| Formula {
        start,
        end,
        ..good.clone()
    };
    for bad in [place(3, 99), place(9, 3), place(u32::MAX - 1, u32::MAX)] {
        let page = page(note, &[bad], 400.0, &FakeMeasure);
        assert_eq!(shown(&page).join("").replace(' ', ""), "Soxsquared.");
    }
    let page = page(note, &[good.clone(), good], 400.0, &FakeMeasure);
    assert_eq!(shown(&page).join("").matches("[formula]").count(), 1);
}
