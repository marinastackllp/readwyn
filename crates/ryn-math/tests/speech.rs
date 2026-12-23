use ryn_math::parse;

fn say(inner: &str) -> String {
    let source = format!("<math xmlns=\"http://www.w3.org/1998/Math/MathML\">{inner}</math>");
    parse(&source)
        .unwrap_or_else(|error| panic!("{inner}: {error:?}"))
        .words()
}

#[track_caller]
fn check(inner: &str, words: &str) {
    assert_eq!(say(inner), words, "{inner}");
}

#[test]
fn tokens_and_operators_give_their_words() {
    check("<mi>x</mi><mo>+</mo><mn>1</mn>", "x plus 1");
    check("<mi>a</mi><mo>-</mo><mi>b</mi>", "a minus b");
    check("<mi>a</mi><mo>&#x2212;</mo><mi>b</mi>", "a minus b");
    check("<mi>a</mi><mo>&#xD7;</mo><mi>b</mi>", "a times b");
    check("<mi>a</mi><mo>&#xF7;</mo><mi>b</mi>", "a divided by b");
    check("<mi>a</mi><mo>=</mo><mi>b</mi>", "a equals b");
    check("<mi>a</mi><mo>&ne;</mo><mi>b</mi>", "a is not equal to b");
    check("<mi>x</mi><mo>&lt;</mo><mn>3</mn>", "x is less than 3");
    check(
        "<mi>x</mi><mo>&le;</mo><mi>y</mi>",
        "x is less than or equal to y",
    );
    check(
        "<mi>x</mi><mo>&#x2265;</mo><mn>0</mn>",
        "x is greater than or equal to 0",
    );
    check("<mi>a</mi><mo>&pm;</mo><mi>b</mi>", "a plus or minus b");
    check("<mi>n</mi><mo>!</mo>", "n factorial");
    check("<mn>3.14</mn>", "3.14");
    check(
        "<mi>x</mi><mo>&isin;</mo><mi>A</mi>",
        "x is an element of capital A",
    );
    check("<mi>x</mi><mo>&#x2192;</mo><mn>0</mn>", "x goes to 0");
    check(
        "<mn>1</mn><mo>,</mo><mn>2</mn><mo>,</mo><mo>&#x2026;</mo>",
        "1, 2, dot dot dot",
    );
}

#[test]
fn invisible_operators_say_nothing_or_their_meaning() {
    check("<mn>2</mn><mo>&InvisibleTimes;</mo><mi>x</mi>", "2 x");
    check(
        "<mn>2</mn><mo>&#x2064;</mo><mfrac><mn>1</mn><mn>4</mn></mfrac>",
        "2 and one quarter",
    );
    check(
        "<msub><mi>a</mi><mrow><mi>i</mi><mo>&#x2063;</mo><mi>j</mi></mrow></msub>",
        "a with subscript i, j, end subscript",
    );
}

#[test]
fn letters_say_their_case_and_greek_letters_their_names() {
    check(
        "<mi>&alpha;</mi><mo>+</mo><mi>&beta;</mi>",
        "alpha plus beta",
    );
    check("<mi>&Omega;</mi>", "capital omega");
    check(
        "<mi>A</mi><mo>=</mo><mi>&pi;</mi><msup><mi>r</mi><mn>2</mn></msup>",
        "capital A equals pi r squared",
    );
    check("<mi>&#x211D;</mi>", "double-struck capital R");
    check(
        "<mi mathvariant=\"double-struck\">N</mi>",
        "double-struck capital N",
    );
    check("<mi>speed</mi>", "speed");
}

#[test]
fn a_simple_fraction_is_one_group_of_words() {
    check("<mfrac><mi>x</mi><mi>y</mi></mfrac>", "x over y");
    check("<mfrac><mn>12</mn><mn>7</mn></mfrac>", "12 over 7");
    check(
        "<mfrac><mi>a</mi><mi>b</mi></mfrac><mo>+</mo><mn>1</mn>",
        "a over b plus 1",
    );
}

#[test]
fn a_common_fraction_of_small_numbers_says_its_name() {
    check("<mfrac><mn>1</mn><mn>2</mn></mfrac>", "one half");
    check("<mfrac><mn>2</mn><mn>3</mn></mfrac>", "two thirds");
    check("<mfrac><mn>1</mn><mn>4</mn></mfrac>", "one quarter");
    check("<mfrac><mn>3</mn><mn>4</mn></mfrac>", "three quarters");
    check("<mfrac><mn>5</mn><mn>8</mn></mfrac>", "five eighths");
    check("<mfrac><mn>9</mn><mn>10</mn></mfrac>", "nine tenths");
    check("<mfrac><mn>1</mn><mn>11</mn></mfrac>", "1 over 11");
}

#[test]
fn a_fraction_with_more_than_one_item_tells_where_it_starts_and_ends() {
    check(
        "<mfrac><mrow><mi>x</mi><mo>+</mo><mn>1</mn></mrow><mn>2</mn></mfrac>",
        "the fraction x plus 1, over 2, end fraction",
    );
    check(
        "<mfrac><mrow><mi>x</mi><mo>+</mo><mn>1</mn></mrow><mn>2</mn></mfrac><mo>+</mo><mn>3</mn>",
        "the fraction x plus 1, over 2, end fraction, plus 3",
    );
    check(
        "<mfrac><mn>1</mn><mrow><mi>x</mi><mo>+</mo><mi>y</mi></mrow></mfrac>",
        "the fraction 1, over x plus y, end fraction",
    );
}

#[test]
fn a_fraction_inside_a_fraction_always_tells_where_it_ends() {
    check(
        "<mfrac><mfrac><mi>a</mi><mi>b</mi></mfrac><mi>c</mi></mfrac>",
        "the fraction the fraction a, over b, end fraction, over c, end fraction",
    );
    check(
        "<mfrac><mrow><mi>x</mi><mo>+</mo><mfrac><mi>a</mi><mi>b</mi></mfrac></mrow><mn>2</mn></mfrac>",
        "the fraction x plus the fraction a, over b, end fraction, over 2, end fraction",
    );
    check(
        "<mfrac><mfrac><mn>1</mn><mn>2</mn></mfrac><mi>x</mi></mfrac>",
        "one half over x",
    );
}

#[test]
fn scripts_say_squared_cubed_powers_and_subscripts() {
    check("<msup><mi>x</mi><mn>2</mn></msup>", "x squared");
    check("<msup><mi>x</mi><mn>3</mn></msup>", "x cubed");
    check("<msup><mi>x</mi><mn>4</mn></msup>", "x to the fourth power");
    check("<msup><mi>x</mi><mn>12</mn></msup>", "x to the 12");
    check("<msup><mi>x</mi><mi>n</mi></msup>", "x to the n");
    check(
        "<msup><mi>x</mi><mrow><mo>&#x2212;</mo><mn>1</mn></mrow></msup>",
        "x to the minus 1",
    );
    check(
        "<msup><mi>x</mi><mrow><mi>n</mi><mo>+</mo><mn>1</mn></mrow></msup>",
        "x to the power n plus 1, end power",
    );
    check("<msub><mi>x</mi><mi>i</mi></msub>", "x sub i");
    check("<msub><mi>a</mi><mn>1</mn></msub>", "a sub 1");
    check(
        "<msub><mi>x</mi><mrow><mi>i</mi><mo>+</mo><mn>1</mn></mrow></msub>",
        "x with subscript i plus 1, end subscript",
    );
    check(
        "<msubsup><mi>x</mi><mi>i</mi><mn>2</mn></msubsup>",
        "x sub i squared",
    );
    check(
        "<msup><msub><mi>x</mi><mi>i</mi></msub><mn>2</mn></msup>",
        "x sub i squared",
    );
}

#[test]
fn primes_and_degrees_in_a_superscript_say_their_names() {
    check("<msup><mi>f</mi><mo>&#x2032;</mo></msup>", "f prime");
    check("<msup><mi>f</mi><mo>&#x2033;</mo></msup>", "f double prime");
    check("<mi>f</mi><mo>&#x2032;</mo>", "f prime");
    check("<msup><mn>90</mn><mo>&#x2218;</mo></msup>", "90 degrees");
}

#[test]
fn a_star_a_perp_and_a_dagger_in_a_script_say_their_names() {
    check("<msup><mi>z</mi><mo>*</mo></msup>", "z star");
    check("<msup><mi>z</mi><mo>&#x2217;</mo></msup>", "z star");
    check("<msup><mi>z</mi><mo>&#x22C6;</mo></msup>", "z star");
    check("<msup><mi>V</mi><mo>&#x22A5;</mo></msup>", "capital V perp");
    check(
        "<msup><mi>A</mi><mo>&#x2020;</mo></msup>",
        "capital A dagger",
    );
    check(
        "<msup><mi>V</mi><mrow><mo>*</mo><mo>*</mo></mrow></msup>",
        "capital V star star",
    );
    check("<msub><mi>x</mi><mo>*</mo></msub>", "x sub star");
    check(
        "<msubsup><mi>x</mi><mi>i</mi><mo>*</mo></msubsup>",
        "x sub i star",
    );
    check(
        "<mover><mi>x</mi><mo>&#x2217;</mo></mover>",
        "x with star above",
    );
    check(
        "<mmultiscripts><mi>x</mi><mprescripts/><none/><mo>*</mo></mmultiscripts>",
        "x left super star",
    );
    check(
        "<msup><mi>z</mi><mo intent=\"conjugate\">*</mo></msup>",
        "z to the power conjugate, end power",
    );
    check("<mi>a</mi><mo>*</mo><mi>b</mi>", "a times b");
    check(
        "<mi>a</mi><mo>&#x22A5;</mo><mi>b</mi>",
        "a is perpendicular to b",
    );
}

#[test]
fn scripts_on_a_fenced_group_keep_the_fences() {
    check(
        "<msup><mrow><mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo></mrow><mn>2</mn></msup>",
        "open paren x plus 1 close paren squared",
    );
    check(
        "<msup><mfenced><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow></mfenced><mi>n</mi></msup>",
        "open paren a plus b close paren to the n",
    );
    check(
        "<msup><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><mn>2</mn></msup>",
        "the quantity a plus b, end quantity, squared",
    );
}

#[test]
fn fences_are_spoken_only_where_they_carry_meaning() {
    check("<mo>(</mo><mi>x</mi><mo>)</mo>", "x");
    check(
        "<mn>2</mn><mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo>",
        "2 open paren x plus 1 close paren",
    );
    check(
        "<mo>[</mo><mn>0</mn><mo>,</mo><mn>1</mn><mo>)</mo>",
        "open bracket 0, 1 close paren",
    );
    check(
        "<mo>{</mo><mi>a</mi><mo>,</mo><mi>b</mi><mo>}</mo>",
        "open brace a, b close brace",
    );
    check("<mo>|</mo><mi>x</mi><mo>|</mo>", "absolute value of x");
    check(
        "<mo>|</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>|</mo><mo>+</mo><mn>2</mn>",
        "the absolute value of x plus 1, end absolute value, plus 2",
    );
    check("<mo>(</mo><mi>x</mi>", "open paren x");
    check("<mi>x</mi><mo>)</mo>", "x close paren");
    check(
        "<mfenced open=\"[\" close=\"]\"><mi>a</mi><mi>b</mi></mfenced>",
        "open bracket a, b close bracket",
    );
}

#[test]
fn roots_say_their_kind_and_tell_where_a_long_one_ends() {
    check("<msqrt><mi>x</mi></msqrt>", "square root of x");
    check(
        "<msqrt><mi>x</mi><mo>+</mo><mn>1</mn></msqrt>",
        "the square root of x plus 1, end root",
    );
    check("<mroot><mi>x</mi><mn>3</mn></mroot>", "cube root of x");
    check("<mroot><mi>x</mi><mn>4</mn></mroot>", "fourth root of x");
    check("<mroot><mi>x</mi><mi>n</mi></mroot>", "n-th root of x");
    check(
        "<mroot><mrow><mi>x</mi><mo>+</mo><mn>1</mn></mrow><mn>3</mn></mroot>",
        "the cube root of x plus 1, end root",
    );
    check(
        "<msqrt><mi>a</mi></msqrt><mo>+</mo><mn>1</mn>",
        "square root of a plus 1",
    );
}

#[test]
fn functions_say_of_their_argument() {
    check(
        "<mi>sin</mi><mo>&ApplyFunction;</mo><mi>x</mi>",
        "sine of x",
    );
    check("<mi>cos</mi><mi>&theta;</mi>", "cosine of theta");
    check("<mi>sin</mi><mo>(</mo><mi>x</mi><mo>)</mo>", "sine of x");
    check(
        "<mi>sin</mi><mo>(</mo><mi>x</mi><mo>+</mo><mn>1</mn><mo>)</mo>",
        "sine of open paren x plus 1 close paren",
    );
    check(
        "<mi>sin</mi><mo>(</mo><mn>2</mn><mi>x</mi><mo>)</mo>",
        "sine of open paren 2 x close paren",
    );
    check(
        "<mi>a</mi><mo>(</mo><mi>b</mi><mi>c</mi><mo>)</mo>",
        "a open paren b c close paren",
    );
    check(
        "<mi>f</mi><mo>&af;</mo><mo>(</mo><mi>x</mi><mo>)</mo>",
        "f of x",
    );
    check(
        "<mi>f</mi><mo>(</mo><mi>x</mi><mo>,</mo><mi>y</mi><mo>)</mo>",
        "f of x, y",
    );
    check(
        "<msup><mi>sin</mi><mn>2</mn></msup><mi>x</mi>",
        "sine squared of x",
    );
    check(
        "<msub><mi>log</mi><mn>2</mn></msub><mi>x</mi>",
        "log base 2 of x",
    );
    check("<mi>ln</mi><mi>x</mi>", "natural log of x");
    check("<mi>sin</mi><mo>=</mo><mi>y</mi>", "sine equals y");
}

#[test]
fn large_operators_say_their_limits_and_of() {
    check(
        "<munderover><mo>&sum;</mo><mrow><mi>i</mi><mo>=</mo><mn>1</mn></mrow><mi>n</mi></munderover><msup><mi>i</mi><mn>2</mn></msup>",
        "sum from i equals 1 to n of i squared",
    );
    check(
        "<msubsup><mo>&int;</mo><mn>0</mn><mn>1</mn></msubsup><mi>x</mi><mi>d</mi><mi>x</mi>",
        "integral from 0 to 1 of x d x",
    );
    check(
        "<mo>&int;</mo><mi>f</mi><mi>d</mi><mi>x</mi>",
        "integral of f d x",
    );
    check(
        "<munder><mo>&sum;</mo><mi>i</mi></munder><msub><mi>x</mi><mi>i</mi></msub>",
        "sum over i of x sub i",
    );
    check(
        "<munder><mi>lim</mi><mrow><mi>x</mi><mo>&#x2192;</mo><mn>0</mn></mrow></munder><mfrac><mrow><mi>sin</mi><mi>x</mi></mrow><mi>x</mi></mfrac>",
        "limit as x goes to 0 of the fraction sine of x, over x, end fraction",
    );
    check(
        "<munderover><mo>&prod;</mo><mrow><mi>k</mi><mo>=</mo><mn>1</mn></mrow><mi>n</mi></munderover><mi>k</mi>",
        "product from k equals 1 to n of k",
    );
    check("<mo>&sum;</mo>", "sum");
}

#[test]
fn accents_say_their_names_after_the_base() {
    check(
        "<mover accent=\"true\"><mi>x</mi><mo>^</mo></mover>",
        "x hat",
    );
    check("<mover><mi>x</mi><mo>&#xAF;</mo></mover>", "x bar");
    check("<mover><mi>v</mi><mo>&#x2192;</mo></mover>", "v vector");
    check("<mover><mi>x</mi><mo>&#x2D9;</mo></mover>", "x dot");
    check("<munder><mi>x</mi><mi>a</mi></munder>", "x with a below");
    check("<mover><mi>x</mi><mi>a</mi></mover>", "x with a above");
}

#[test]
fn a_matrix_says_its_size_and_each_row() {
    let cells = "<mtable><mtr><mtd><mi>a</mi></mtd><mtd><mi>b</mi></mtd></mtr><mtr><mtd><mi>c</mi></mtd><mtd><mi>d</mi></mtd></mtr></mtable>";
    check(
        &format!("<mrow><mo>(</mo>{cells}<mo>)</mo></mrow>"),
        "the 2 by 2 matrix; row 1: a, b; row 2: c, d; end matrix",
    );
    check(
        &format!("<mfenced open=\"[\" close=\"]\">{cells}</mfenced>"),
        "the 2 by 2 matrix; row 1: a, b; row 2: c, d; end matrix",
    );
    check(
        &format!("<mo>|</mo>{cells}<mo>|</mo>"),
        "the 2 by 2 determinant; row 1: a, b; row 2: c, d; end determinant",
    );
    check(
        &format!("<mi>A</mi><mo>=</mo><mo>(</mo>{cells}<mo>)</mo>"),
        "capital A equals the 2 by 2 matrix; row 1: a, b; row 2: c, d; end matrix",
    );
    check(
        "<mtable><mtr><mtd><mi>x</mi><mo>=</mo><mn>1</mn></mtd></mtr><mtr><mtd><mi>y</mi><mo>=</mo><mn>2</mn></mtd></mtr></mtable>",
        "the 2 by 1 table; row 1: x equals 1; row 2: y equals 2; end table",
    );
    check(
        "<mo>(</mo><mtable><mtr><mtd><mn>1</mn></mtd></mtr><mtr><mtd><mn>2</mn></mtd><mtd><mn>3</mn></mtd></mtr></mtable><mo>)</mo>",
        "the 2 by 2 matrix; row 1: 1; row 2: 2, 3; end matrix",
    );
}

#[test]
fn the_quadratic_formula_reads_as_one_sentence() {
    check(
        "<mi>x</mi><mo>=</mo><mfrac><mrow><mo>&#x2212;</mo><mi>b</mi><mo>&#xB1;</mo><msqrt><msup><mi>b</mi><mn>2</mn></msup><mo>&#x2212;</mo><mn>4</mn><mi>a</mi><mi>c</mi></msqrt></mrow><mrow><mn>2</mn><mi>a</mi></mrow></mfrac>",
        "x equals the fraction minus b plus or minus the square root of b squared minus 4 a c, end root, over 2 a, end fraction",
    );
}

#[test]
fn text_space_and_phantom_elements() {
    check(
        "<mi>x</mi><mtext>  if  </mtext><mi>x</mi><mo>&gt;</mo><mn>0</mn>",
        "x if x is greater than 0",
    );
    check("<mi>a</mi><mspace width=\"1em\"/><mi>b</mi>", "a b");
    check("<mi>a</mi><mphantom><mi>b</mi></mphantom>", "a");
    check("<mstyle displaystyle=\"true\"><mi>a</mi></mstyle>", "a");
    check("<mpadded><mi>a</mi></mpadded>", "a");
    check("<ms>abc</ms>", "abc");
    check(
        "<menclose notation=\"updiagonalstrike\"><mi>x</mi></menclose>",
        "crossed out x, end crossed out",
    );
    check(
        "<menclose notation=\"radical\"><mi>x</mi></menclose>",
        "square root of x",
    );
    check("<menclose notation=\"box\"><mi>x</mi></menclose>", "x");
}

#[test]
fn multiscripts_say_the_left_scripts_and_the_right_scripts() {
    check(
        "<mmultiscripts><mi>X</mi><mi>i</mi><mi>j</mi><mprescripts/><mi>a</mi><mi>b</mi></mmultiscripts>",
        "capital X left sub a left super b sub i to the j",
    );
    let long = "<mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow>";
    check(
        &format!("<mmultiscripts><mi>X</mi><mprescripts/>{long}<none/></mmultiscripts>"),
        "capital X left sub a plus b, end subscript",
    );
    check(
        &format!("<mmultiscripts><mi>X</mi><mprescripts/><none/>{long}</mmultiscripts>"),
        "capital X left super a plus b, end superscript",
    );
    check(
        "<mmultiscripts><mi>R</mi><mi>i</mi><none/><none/><mi>j</mi></mmultiscripts>",
        "capital R sub i to the j",
    );
}

#[test]
fn a_semantics_element_speaks_its_presentation_only() {
    check(
        "<semantics><mrow><mi>a</mi><mo>+</mo><mi>b</mi></mrow><annotation encoding=\"application/x-tex\">a+b</annotation></semantics>",
        "a plus b",
    );
}

#[test]
fn an_intent_gives_the_words_of_its_concept_and_arguments() {
    check(
        "<mrow intent=\"binomial($n,$k)\"><mo>(</mo><mfrac linethickness=\"0\"><mi arg=\"n\">n</mi><mi arg=\"k\">k</mi></mfrac><mo>)</mo></mrow>",
        "binomial of n, k",
    );
    check(
        "<msup intent=\"transpose($m)\"><mi arg=\"m\">A</mi><mi>T</mi></msup>",
        "transpose of capital A",
    );
    check("<mi intent=\"x-coordinate\">x</mi>", "x coordinate");
    check("<mi intent=\"$missing\">x</mi>", "x");
    check("<mi intent=\"((((\">x</mi>", "x");
}

#[test]
fn a_negative_number_of_an_intent_keeps_its_minus_and_its_decimal_point() {
    let power = |exponent: &str| {
        format!(
            "<msup intent=\"power($x,{exponent})\"><mi arg=\"x\">x</mi><mn>{exponent}</mn></msup>"
        )
    };
    check(&power("-1"), "power of x, minus 1");
    check(&power("-3.14"), "power of x, minus 3.14");
    check(&power("2.5"), "power of x, 2.5");
    check("<mrow intent=\"-5\"><mo>-</mo><mn>5</mn></mrow>", "minus 5");
    let whole = parse("<math intent=\"-5\"><mo>-</mo><mn>5</mn></math>").expect("a formula");
    assert_eq!(whole.words(), "minus 5");
}

#[test]
fn entities_and_prefixed_names_read_as_their_characters() {
    let source = "<m:math xmlns:m=\"http://www.w3.org/1998/Math/MathML\"><m:mi>&alpha;</m:mi><m:mo>&#x2264;</m:mo><m:mn>1</m:mn></m:math>";
    assert_eq!(
        parse(source).map(|formula| formula.words()),
        Ok("alpha is less than or equal to 1".to_owned())
    );
    check("<mi><![CDATA[a&b]]></mi>", "a&b");
}

#[test]
fn an_action_says_only_the_child_that_shows() {
    let sum = "<mrow><mi>b</mi><mo>+</mo><mi>c</mi></mrow>";
    check(
        "<maction actiontype=\"tooltip\"><mi>E</mi><mtext>energy</mtext></maction><mo>=</mo><mn>1</mn>",
        "capital E equals 1",
    );
    check(
        &format!("<maction actiontype=\"toggle\"><mi>a</mi>{sum}</maction>"),
        "a",
    );
    let toggle = |selection: &str| {
        say(&format!(
            "<maction actiontype=\"toggle\" selection=\"{selection}\"><mi>a</mi>{sum}</maction>"
        ))
    };
    assert_eq!(toggle("2"), "b plus c");
    for outside in ["0", "3", "-1", "two"] {
        assert_eq!(toggle(outside), "a", "{outside}");
    }
}

#[test]
fn a_binomial_coefficient_says_choose_and_no_fraction() {
    let stack =
        |upper: &str, lower: &str| format!("<mfrac linethickness=\"0\">{upper}{lower}</mfrac>");
    let binomial = |upper: &str, lower: &str| {
        format!("<mrow><mo>(</mo>{}<mo>)</mo></mrow>", stack(upper, lower))
    };
    let (n, k) = ("<mi>n</mi>", "<mi>k</mi>");
    let more = |item: &str| format!("<mrow>{item}<mo>+</mo><mn>1</mn></mrow>");
    let minus = format!("<mrow><mo>-</mo>{n}</mrow>");

    check(&binomial("<mn>5</mn>", "<mn>2</mn>"), "5 choose 2");
    check(&binomial(n, k), "n choose k");
    check(
        "<mfenced><mfrac linethickness=\"0.0pt\"><mi>n</mi><mi>k</mi></mfrac></mfenced>",
        "n choose k",
    );
    check(
        &binomial(&more(n), k),
        "the quantity n plus 1, end quantity, choose k",
    );
    check(
        &binomial(n, &more(k)),
        "n choose the quantity k plus 1, end quantity",
    );
    check(&format!("<mo>-</mo>{}", binomial(n, k)), "minus n choose k");
    check(
        &binomial(&minus, k),
        "the quantity minus n, end quantity, choose k",
    );
    check(
        &format!("<msup>{}<mn>2</mn></msup>", binomial(n, k)),
        "the quantity n choose k, end quantity, squared",
    );
    check(
        &binomial(n, &format!("<msup>{k}<mn>2</mn></msup>")),
        "n choose k squared",
    );
    check(
        &binomial(&binomial(n, k), "<mn>2</mn>"),
        "the quantity n choose k, end quantity, choose 2",
    );

    check(&stack("<mn>5</mn>", "<mn>2</mn>"), "5 on top of 2");
    check(
        &format!("<mo>{{</mo>{}<mo>}}</mo>", stack(n, k)),
        "open brace n on top of k close brace",
    );
    check(
        &format!("<munder><mo>&sum;</mo>{}</munder>{n}", stack(&more(n), k)),
        "sum over the quantity n plus 1, end quantity, on top of k of n",
    );

    check(
        "<mo>(</mo><mfrac linethickness=\"1px\"><mn>5</mn><mn>2</mn></mfrac><mo>)</mo>",
        "five halves",
    );
}

fn bars(formula: &str) -> String {
    formula
        .chars()
        .filter(|c| *c != ' ')
        .map(|c| match c {
            c if c.is_alphabetic() => format!("<mi>{c}</mi>"),
            c if c.is_ascii_digit() => format!("<mn>{c}</mn>"),
            '<' => "<mo>&lt;</mo>".to_owned(),
            c => format!("<mo>{c}</mo>"),
        })
        .collect()
}

#[test]
fn a_bar_with_nothing_before_it_to_enclose_opens_a_group() {
    for (formula, words) in [
        (
            "|x + |y||",
            "the absolute value of x plus absolute value of y, end absolute value",
        ),
        (
            "||x||",
            "the absolute value of absolute value of x, end absolute value",
        ),
        (
            "||x| - |y||",
            "the absolute value of absolute value of x minus absolute value of y, end absolute value",
        ),
        (
            "|x / |y||",
            "the absolute value of x divided by absolute value of y, end absolute value",
        ),
        (
            "\u{2016}x + \u{2016}y\u{2016}\u{2016}",
            "the norm of x plus norm of y, end norm",
        ),
        ("|x||y|", "absolute value of x absolute value of y"),
        (
            "|x - \u{B7}|",
            "the absolute value of x minus times, end absolute value",
        ),
        (
            "|\u{B7}|",
            "the absolute value of times, end absolute value",
        ),
        (
            "|n!|",
            "the absolute value of n factorial, end absolute value",
        ),
        (
            "|z*| = 1",
            "the absolute value of z times, end absolute value, equals 1",
        ),
    ] {
        check(&bars(formula), words);
    }
    check(
        "<mo>|</mo><mi>ln</mi><mo>|</mo><mi>x</mi><mo>|</mo><mo>|</mo>",
        "the absolute value of natural log of absolute value of x, end absolute value",
    );
}

#[test]
fn a_bar_without_a_partner_says_its_name() {
    for (formula, words) in [
        ("P||Q", "capital P vertical bar vertical bar capital Q"),
        (
            "D(P||Q)",
            "capital D open paren capital P vertical bar vertical bar capital Q close paren",
        ),
        (
            "{x | |x| < 1}",
            "open brace x vertical bar absolute value of x is less than 1 close brace",
        ),
        (
            "{x \u{2223} \u{2223}x\u{2223} < 1}",
            "open brace x vertical bar absolute value of x is less than 1 close brace",
        ),
        (
            "(|0\u{27E9} + |1\u{27E9})",
            "open paren vertical bar 0 close angle bracket plus vertical bar 1 close angle bracket close paren",
        ),
        ("{x \u{2223} y}", "open brace x vertical bar y close brace"),
    ] {
        check(&bars(formula), words);
    }
}

#[test]
fn a_bar_in_a_closed_bracket_has_no_partner_after_the_bracket() {
    for (formula, words) in [
        (
            "D(P||Q) \u{2265} 2|P - Q|",
            "capital D open paren capital P vertical bar vertical bar capital Q close paren is greater than or equal to 2 the absolute value of capital P minus capital Q, end absolute value",
        ),
        (
            "(a||b)c|d|",
            "open paren a vertical bar vertical bar b close paren c absolute value of d",
        ),
        (
            "[a||b)c|d|",
            "open bracket a vertical bar vertical bar b close paren c absolute value of d",
        ),
        (
            "(|0\u{27E9}\u{27E8}0|)c|d|",
            "open paren vertical bar 0 close angle bracket open angle bracket 0 vertical bar close paren c absolute value of d",
        ),
        (
            "\u{27E8}0| + |1\u{27E9} = c|d|",
            "open angle bracket 0 vertical bar plus vertical bar 1 close angle bracket equals c absolute value of d",
        ),
        (
            "|\u{27E8}a|b\u{27E9}|",
            "the absolute value of open angle bracket a vertical bar b close angle bracket, end absolute value",
        ),
        (
            "|\u{27E8}a, |0\u{27E9}\u{27E9}|",
            "the absolute value of open angle bracket a, vertical bar 0 close angle bracket close angle bracket, end absolute value",
        ),
    ] {
        check(&bars(formula), words);
    }
}

#[test]
fn two_parallel_or_divides_signs_in_one_row_are_relations_and_no_fences() {
    for (formula, words) in [
        (
            "l \u{2225} m, m \u{2225} n",
            "l is parallel to m, m is parallel to n",
        ),
        ("a \u{2223} b, b \u{2223} c", "a divides b, b divides c"),
        (
            "a \u{2223} b, b \u{2223} c, c \u{2223} d",
            "a divides b, b divides c, c divides d",
        ),
        (
            "l \u{2225} m \u{2225} n",
            "l is parallel to m is parallel to n",
        ),
        (
            "a \u{2223} b \u{21D2} b \u{2223} \u{2212}c",
            "a divides b implies b divides minus c",
        ),
        (
            "n! \u{2223} b, b \u{2223} (c + d)",
            "n factorial divides b, b divides open paren c plus d close paren",
        ),
        (
            "a \u{2223} b, b \u{2223} |c|",
            "a divides b, b divides absolute value of c",
        ),
        (
            "l \u{2225} m, c \u{2225}x\u{2225}",
            "l is parallel to m, c norm of x",
        ),
        (
            "(l \u{2225} m, m \u{2225} n)",
            "open paren l double vertical bar m, m double vertical bar n close paren",
        ),
    ] {
        check(&bars(formula), words);
    }
    check(
        &format!(
            "<mo>(</mo><mi>n</mi><mo>+</mo><mn>1</mn><msup><mo>)</mo><mn>2</mn></msup>{}",
            bars("\u{2223} a, a \u{2223} b")
        ),
        "open paren n plus 1 close paren squared divides a, a divides b",
    );
    check(
        "<mi>l</mi><mo>&parallel;</mo><mi>m</mi><mtext>and</mtext><mi>m</mi><mo>&parallel;</mo><mi>n</mi>",
        "l is parallel to m and m is parallel to n",
    );
}

#[test]
fn a_norm_after_a_factor_is_no_relation() {
    for (formula, words) in [
        ("a\u{2225}x\u{2225}", "a norm of x"),
        (
            "a\u{2225}x\u{2225} + b\u{2225}y\u{2225}",
            "a norm of x plus b norm of y",
        ),
        (
            "a\u{2225}x\u{2225} + b\u{2225}y\u{2225}c",
            "a norm of x plus b norm of y c",
        ),
        (
            "a\u{2225}x\u{2225}, b\u{2225}y\u{2225}c",
            "a norm of x, b norm of y c",
        ),
        (
            "a\u{2225}x\u{2225}b\u{2225}y\u{2225}",
            "a norm of x b norm of y",
        ),
        (
            "\u{2225}x\u{2225}\u{2225}y\u{2225}z",
            "norm of x norm of y z",
        ),
        ("a\u{2225}x\u{2225} / y", "a norm of x divided by y"),
        (
            "a\u{2225}x\u{2225}(y + 1)",
            "a norm of x open paren y plus 1 close paren",
        ),
        ("F = k\u{2225}v\u{2225}v", "capital F equals k norm of v v"),
        (
            "\u{222B}c\u{2225}x\u{2225}dx",
            "integral of c norm of x d x",
        ),
        (
            "c\u{2225}x, y\u{2225} < 1",
            "c the norm of x, y, end norm, is less than 1",
        ),
        ("c\u{2225}\u{B7}\u{2225}", "c the norm of times, end norm"),
    ] {
        check(&bars(formula), words);
    }
    for (before, words) in [
        (
            "<munder><mi>max</mi><mi>i</mi></munder>",
            "maximum over i of norm of x y",
        ),
        ("<mi>log</mi>", "log of norm of x y"),
        ("<mtext>if</mtext>", "if norm of x y"),
    ] {
        check(&format!("{before}{}", bars("\u{2225}x\u{2225}y")), words);
    }
    check(
        &format!("{}<mi>cos</mi><mi>&theta;</mi>", bars("c\u{2225}x\u{2225}")),
        "c norm of x cosine of theta",
    );
    check(
        "<mi>c</mi><mo>&parallel;</mo><mtext>loss</mtext><mo>&parallel;</mo><mo>-</mo><mn>1</mn>",
        "c norm of loss minus 1",
    );
}

#[test]
fn a_sign_with_an_attribute_of_a_fence_is_no_relation() {
    for (open, close) in [
        ("stretchy=\"false\"", "stretchy=\"false\""),
        ("fence=\"true\"", "fence=\"true\""),
        ("form=\"prefix\"", "form=\"postfix\""),
    ] {
        for (sign, words) in [
            ("&parallel;", "k norm of v v"),
            ("&mid;", "k absolute value of v v"),
        ] {
            check(
                &format!(
                    "<mi>k</mi><mo {open}>{sign}</mo><mi>v</mi><mo {close}>{sign}</mo><mi>v</mi>"
                ),
                words,
            );
        }
    }
}

#[test]
fn a_bar_with_a_wrong_form_pairs_by_its_place() {
    let bar = |form: &str| format!("<mo form=\"{form}\">|</mo>");
    let (open, close) = (bar("prefix"), bar("postfix"));
    let sum = "<mi>x</mi><mo>+</mo><mi>y</mi>";
    for form in [&open, &close] {
        check(
            &format!("{form}{sum}{form}"),
            "the absolute value of x plus y, end absolute value",
        );
    }
    check(
        &format!("<mrow>{open}{close}</mrow><mi>x</mi><mrow>{open}{close}</mrow>"),
        "vertical bar vertical bar x vertical bar vertical bar",
    );
    let middle = |bar: &str| {
        say(&format!(
            "<mo>(</mo><mi>x</mi><mo form=\"infix\">{bar}</mo><mi>y</mi><mo>)</mo>"
        ))
    };
    assert_eq!(
        middle("\u{2225}"),
        "open paren x double vertical bar y close paren"
    );
    assert_eq!(
        middle("\u{2223}"),
        "open paren x vertical bar y close paren"
    );
}

#[test]
fn a_negative_item_keeps_its_parentheses() {
    let negative = |item: &str| format!("<mrow><mo>&#x2212;</mo>{item}</mrow>");
    let three = negative("<mn>3</mn>");
    let x = negative("<mi>x</mi>");
    check(
        &format!("<mn>2</mn><mfenced>{three}</mfenced>"),
        "2 open paren minus 3 close paren",
    );
    check(
        &format!("<mn>2</mn><mo>(</mo>{three}<mo>)</mo>"),
        "2 open paren minus 3 close paren",
    );
    check(
        "<mn>2</mn><mo>(</mo><mn>-3</mn><mo>)</mo>",
        "2 open paren -3 close paren",
    );
    check(
        &format!("<msup><mfenced>{x}</mfenced><mn>2</mn></msup>"),
        "open paren minus x close paren squared",
    );
    check(
        &format!("<msup><mfenced>{three}</mfenced><mi>n</mi></msup>"),
        "open paren minus 3 close paren to the n",
    );
    check(
        &format!("<mi>a</mi><mfenced>{x}</mfenced>"),
        "a open paren minus x close paren",
    );
    check(
        &format!("<mi>f</mi><mo>(</mo>{x}<mo>)</mo>"),
        "f of minus x",
    );
    check(
        &format!("<mi>sin</mi><mfenced>{x}</mfenced>"),
        "sine of minus x",
    );
}

#[test]
fn a_letter_of_a_mathematical_alphabet_says_its_plain_letter() {
    check(
        "<mi>\u{1D400}</mi><mi>\u{1D431}</mi><mo>=</mo><mi>\u{1D41B}</mi>",
        "capital A x equals b",
    );
    for (letter, words) in [
        ("\u{1D538}", "double-struck capital A"),
        ("\u{1D53C}", "double-struck capital E"),
        ("\u{211D}", "double-struck capital R"),
        ("\u{2145}", "double-struck capital D"),
        ("\u{1D55C}", "k"),
        ("\u{2146}", "d"),
        ("\u{1D44D}", "capital Z"),
        ("\u{210E}", "h"),
        ("\u{2112}", "capital L"),
        ("\u{212F}", "e"),
        ("\u{211C}", "capital R"),
        ("\u{1D6A3}", "z"),
        ("\u{1D6A4}", "i"),
        ("\u{1D6A5}", "j"),
        ("\u{1D6C2}", "alpha"),
        ("\u{1D6B9}", "capital theta"),
        ("\u{1D6C0}", "capital omega"),
        ("\u{1D6C1}", "del"),
        ("\u{1D6DB}", "partial"),
        ("\u{1D7C9}", "pi"),
    ] {
        check(&format!("<mi>{letter}</mi>"), words);
    }
    check("<mo>\u{1D6C1}</mo><mi>f</mi>", "del f");
    check("<mi>\u{1D400}\u{1D401}</mi>", "AB");
    check("<mtext>\u{1D42F}</mtext>", "v");
    check("<mtext>\u{211D}</mtext>", "double-struck capital R");
    check("<mo>\u{1D53C}</mo>", "double-struck capital E");
    check("<mi>\u{1D53C}\u{1D54F}</mi>", "EX");
    check("<mtext>x in \u{211D}</mtext>", "x in R");
    check("<mn>\u{1D7CF}\u{1D7CE}</mn>", "10");
    check("<msup><mi>x</mi><mn>\u{1D7DA}</mn></msup>", "x squared");
    check(
        "<mi>\u{1D41F}</mi><mo>(</mo><mi>\u{1D431}</mi><mo>)</mo>",
        "f of x",
    );
}

#[test]
fn an_empty_cell_of_a_matrix_says_blank() {
    let row = |cells: [&str; 3]| {
        let cells = cells.map(|cell| format!("<mtd>{cell}</mtd>")).concat();
        format!("<mtr>{cells}</mtr>")
    };
    let (a, b) = ("<mi>a</mi>", "<mi>b</mi>");
    let hidden = "<mphantom><mn>0</mn></mphantom>";
    let table = format!(
        "<mtable>{}{}</mtable>",
        row([a, "", b]),
        row(["", hidden, b])
    );
    check(
        &format!("<mo>(</mo>{table}<mo>)</mo>"),
        "the 2 by 3 matrix; row 1: a, blank, b; row 2: blank, blank, b; end matrix",
    );
    check(
        &format!("<mo>|</mo>{table}<mo>|</mo>"),
        "the 2 by 3 determinant; row 1: a, blank, b; row 2: blank, blank, b; end determinant",
    );
    check(&table, "the 2 by 3 table; row 1: a, b; row 2: b; end table");
    check(
        &format!("<mo>(</mo><mtable><mtr><mtd>{table}</mtd></mtr></mtable><mo>)</mo>"),
        "the 1 by 1 matrix; row 1: the 2 by 3 table; row 1: a, b; row 2: b; end table; end matrix",
    );
    for space in [
        "<mtext>&#xA0;</mtext>",
        "<mi>&#x2003;</mi>",
        "<mo>&#x200B;</mo>",
        "&#xA0;",
    ] {
        check(
            &format!(
                "<mo>(</mo><mtable>{}</mtable><mo>)</mo>",
                row([space, a, b])
            ),
            "the 1 by 3 matrix; row 1: blank, a, b; end matrix",
        );
    }
}

#[test]
fn an_intent_can_repeat_an_argument_and_nest() {
    check(
        "<msup intent=\"times($x,$x)\"><mi arg=\"x\">x</mi><mn>2</mn></msup>",
        "times of x, x",
    );
    let levels = 20;
    check(
        &format!(
            "{}<mi arg=\"a\">x</mi>{}",
            "<mrow arg=\"a\" intent=\"f($a)\">".repeat(levels),
            "</mrow>".repeat(levels)
        ),
        &format!("{}x", "f of ".repeat(levels)),
    );
}
