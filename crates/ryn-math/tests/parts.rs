use ryn_math::{Part, Role, parse};

fn parts(inner: &str) -> Part {
    parse(&format!("<math>{inner}</math>"))
        .unwrap_or_else(|error| panic!("{inner}: {error:?}"))
        .parts()
}

fn outline(part: &Part) -> Vec<String> {
    fn walk(part: &Part, depth: usize, out: &mut Vec<String>) {
        out.push(format!(
            "{}{:?}: {}",
            "  ".repeat(depth),
            part.role,
            part.words
        ));
        for child in &part.children {
            walk(child, depth + 1, out);
        }
    }
    let mut out = Vec::new();
    walk(part, 0, &mut out);
    out
}

#[test]
fn a_fraction_has_a_numerator_and_a_denominator() {
    let part = parts("<mfrac><mrow><mi>x</mi><mo>+</mo><mn>1</mn></mrow><mn>2</mn></mfrac>");
    assert_eq!(
        outline(&part),
        [
            "Math: the fraction x plus 1, over 2, end fraction",
            "  Fraction: the fraction x plus 1, over 2, end fraction",
            "    Numerator: x plus 1",
            "      Identifier: x",
            "      Operator: plus",
            "      Number: 1",
            "    Denominator: 2",
        ]
    );
}

#[test]
fn a_row_has_its_items_and_a_fenced_group_is_one_part() {
    let part = parts(
        "<mn>2</mn><mo>&InvisibleTimes;</mo><mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo>",
    );
    assert_eq!(
        outline(&part),
        [
            "Math: 2 open paren x plus 1 close paren",
            "  Number: 2",
            "  Fenced: open paren x plus 1 close paren",
            "    Identifier: x",
            "    Operator: plus",
            "    Number: 1",
        ]
    );
}

#[test]
fn scripts_and_roots_have_a_base_and_their_scripts() {
    let part = parts("<msubsup><mi>x</mi><mi>i</mi><mn>2</mn></msubsup>");
    assert_eq!(
        outline(&part),
        [
            "Math: x sub i squared",
            "  Scripted: x sub i squared",
            "    Base: x",
            "    Subscript: i",
            "    Superscript: 2",
        ]
    );
    let part = parts("<mroot><mi>x</mi><mn>3</mn></mroot>");
    assert_eq!(
        outline(&part),
        [
            "Math: cube root of x",
            "  Root: cube root of x",
            "    Radicand: x",
            "    Index: 3",
        ]
    );
    let part = parts("<msqrt><mi>x</mi><mo>+</mo><mn>1</mn></msqrt>");
    assert_eq!(
        outline(&part),
        [
            "Math: the square root of x plus 1, end root",
            "  SquareRoot: the square root of x plus 1, end root",
            "    Radicand: x plus 1",
            "      Identifier: x",
            "      Operator: plus",
            "      Number: 1",
        ]
    );
}

#[test]
fn a_mark_in_a_script_has_its_name_as_a_part() {
    let part = parts("<msubsup><mi>z</mi><mo>&#x22A5;</mo><mo>*</mo></msubsup>");
    assert_eq!(
        outline(&part),
        [
            "Math: z sub perp star",
            "  Scripted: z sub perp star",
            "    Base: z",
            "    Subscript: perp",
            "    Superscript: star",
        ]
    );
}

#[test]
fn a_matrix_has_rows_and_cells() {
    let part = parts(
        "<mo>(</mo><mtable><mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr><mtr><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd></mtr></mtable><mo>)</mo>",
    );
    assert_eq!(
        outline(&part),
        [
            "Math: the 2 by 2 matrix; row 1: a, b; row 2: c, d; end matrix",
            "  Table: the 2 by 2 matrix; row 1: a, b; row 2: c, d; end matrix",
            "    TableRow: a, b",
            "      TableCell: a",
            "      TableCell: b",
            "    TableRow: c, d",
            "      TableCell: c",
            "      TableCell: d",
        ]
    );
}

#[test]
fn the_formula_part_says_the_description_and_keeps_the_structure() {
    let part = parse("<math alttext=\"one half\"><mfrac><mn>1</mn><mn>2</mn></mfrac></math>")
        .expect("a formula")
        .parts();
    assert_eq!(part.role, Role::Math);
    assert_eq!(part.words, "one half");
    assert_eq!(part.children[0].role, Role::Fraction);
}

#[test]
fn each_role_has_a_name_from_the_table_of_words() {
    for role in Role::ALL {
        assert!(!role.word().text().is_empty(), "{role:?}");
    }
    assert_eq!(Role::Numerator.word().text(), "numerator");
}

#[test]
fn a_binomial_coefficient_has_its_two_items_and_no_fraction() {
    let stack =
        "<mfrac linethickness=\"0\"><mi>n</mi><mrow><mi>k</mi><mo>+</mo><mn>1</mn></mrow></mfrac>";
    let part = parts(&format!("<mo>(</mo>{stack}<mo>)</mo>"));
    assert_eq!(
        outline(&part),
        [
            "Math: n choose the quantity k plus 1, end quantity",
            "  Fenced: n choose the quantity k plus 1, end quantity",
            "    Row: n",
            "    Row: k plus 1",
            "      Identifier: k",
            "      Operator: plus",
            "      Number: 1",
        ]
    );
    let part = parts(stack);
    assert_eq!(
        outline(&part)[..4],
        [
            "Math: n on top of the quantity k plus 1, end quantity",
            "  Row: n on top of the quantity k plus 1, end quantity",
            "    Row: n",
            "    Row: k plus 1",
        ]
    );
}
