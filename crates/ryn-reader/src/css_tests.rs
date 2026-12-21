use super::*;

#[test]
fn simple_selectors_apply_in_order_of_specificity() {
    let mut sheet = Stylesheet::default();
    sheet.add(
        "/* a comment */ @charset \"utf-8\";\n\
             p { text-indent: 1.5em; margin: 0 }\n\
             .first { text-indent: 0 }\n\
             p.center, h1 { text-align: center }\n\
             div p { font-style: italic }\n\
             p:first-child { font-weight: bold }\n\
             @media amzn-kf8 { p { text-indent: 9em } }\n\
             .sc { font-variant: small-caps; font-size: 80% }\n\
             .hide { display: none }",
    );
    let p = sheet.declarations("p", &[]);
    assert_eq!(p.text_indent, Some(1.5));
    assert_eq!(p.margin_top, Some(0.0));
    assert_eq!(p.italic, None, "a `p` alone is in no `div`");
    assert_eq!(p.bold, Some(true), "a `p` alone is a first child");
    // A class wins over a tag, whatever the order.
    assert_eq!(sheet.declarations("p", &["first"]).text_indent, Some(0.0));
    assert_eq!(
        sheet.declarations("p", &["center"]).align,
        Some(TextAlignment::Center)
    );
    assert_eq!(
        sheet.declarations("h1", &[]).align,
        Some(TextAlignment::Center)
    );
    let sc = sheet.declarations("span", &["sc"]);
    assert_eq!((sc.small_caps, sc.font_scale), (Some(true), Some(0.8)));
    assert_eq!(sheet.declarations("div", &["hide"]).hidden, Some(true));
}

/// A percentage of a margin or an indent is a part of the column of the default settings,
/// 35 em. A padding is apart from the margin of its side: a later rule of one does not
/// replace the other.
#[test]
fn lengths_convert_to_ems() {
    let d = parse_declarations(
        "margin-left: 32px; padding-left: 1em; margin-top: 12pt; text-indent: 5%",
    );
    assert_eq!((d.margin_left, d.padding_left), (Some(2.0), Some(1.0)));
    assert_eq!(d.margin_top, Some(1.0));
    assert!((d.text_indent.unwrap() - 1.475).abs() < 1e-4);
    let d = parse_declarations("margin-left: 0.5in; text-indent: -0.25in; margin-right: 99em");
    assert_eq!(
        (d.margin_left, d.text_indent, d.margin_right),
        (Some(3.0), Some(-1.5), Some(16.0))
    );
    let d = parse_declarations("vertical-align: super; font-weight: 700; font-style: oblique");
    assert_eq!(
        (d.superscript, d.subscript, d.bold, d.italic),
        (Some(true), Some(false), Some(true), Some(true))
    );
}

/// `font-weight: 500` is the medium weight (the chapter title of `.prose h2`). A weight
/// of 600 or more is bold, and a weight under 500 is regular. Each value of
/// `font-weight` sets both, so a later rule replaces the weight of an earlier one.
#[test]
fn a_weight_of_500_is_medium() {
    let weight = |value: &str| {
        let d = parse_declarations(&format!("font-weight: {value}"));
        (d.bold, d.medium)
    };
    assert_eq!(weight("500"), (Some(false), Some(true)));
    assert_eq!(weight("550"), (Some(false), Some(true)));
    assert_eq!(weight("600"), (Some(true), Some(false)));
    assert_eq!(weight("bold"), (Some(true), Some(false)));
    assert_eq!(weight("400"), (Some(false), Some(false)));
    assert_eq!(weight("normal"), (Some(false), Some(false)));
    let mut sheet = Stylesheet::default();
    sheet.add("h2 { font-weight: 500 } h2.b { font-weight: bold }");
    let h2 = sheet.declarations("h2", &[]);
    assert_eq!((h2.bold, h2.medium), (Some(false), Some(true)));
    let b = sheet.declarations("h2", &["b"]);
    assert_eq!((b.bold, b.medium), (Some(true), Some(false)));
}

#[test]
fn the_cascade_keeps_specificity_and_order_across_sheets() {
    let mut sheet = Stylesheet::default();
    sheet.add(".a { font-weight: bold } p { font-style: italic } * { text-indent: 2em }");
    sheet.add("p { font-style: normal } .a.b { font-weight: normal } p.a { text-indent: 1em }");
    sheet.add(".b { font-weight: bold } * { text-indent: 3em }");
    assert_eq!(sheet.declarations("p", &[]).italic, Some(false));
    // A rule for every element loses to a tag rule and a class rule, whatever the order.
    assert_eq!(sheet.declarations("div", &[]).text_indent, Some(3.0));
    assert_eq!(sheet.declarations("p", &["a"]).text_indent, Some(1.0));
    // `.a.b` is more specific than `.b`, which comes later.
    assert_eq!(sheet.declarations("span", &["b", "a"]).bold, Some(false));
    assert_eq!(sheet.declarations("span", &["b"]).bold, Some(true));
    assert_eq!(sheet.declarations("span", &["a", "a"]).bold, Some(true));
}

#[test]
fn a_sheet_keeps_at_most_max_rules() {
    let mut sheet = Stylesheet::default();
    let mut css = String::new();
    for i in 0..MAX_RULES {
        css.push_str(&format!(".c{i}{{font-style:italic}}"));
    }
    sheet.add(&css);
    assert!(sheet.is_full());
    assert_eq!(sheet.declarations("p", &["c0"]).italic, Some(true));
    sheet.add(".late { font-weight: bold } p { font-weight: bold }");
    assert_eq!(sheet.declarations("p", &["late"]).bold, None);
    let mut empty = Stylesheet::default();
    empty.add(&"a,".repeat(MAX_RULES * 2));
    empty.add("a{}");
    assert!(!empty.is_full());
}

/// The rules of a `::before` and an `::after` count in the work of matching: after
/// [`MAX_MATCH_WORK`], they no longer apply, and the rules of a tag still do.
#[test]
fn the_rules_of_before_and_after_stop_at_the_work_limit() {
    let mut sheet = Stylesheet::default();
    let mut css = String::from("p { text-indent: 2em }\n");
    for i in 0..1000 {
        css.push_str(&format!(".a::before {{ content: \"{i}\" }}\n"));
    }
    sheet.add(&css);
    let mut ancestry = Ancestry::default();
    ancestry.open("p", &[("class", "a".to_owned())]);
    let first = sheet.styles_in(&ancestry);
    assert_eq!(first.before.and_then(|b| b.content).as_deref(), Some("999"));
    assert!(sheet.work.get() >= 1000, "each rule is a step");
    // The work of the elements before used the limit up.
    sheet.work.set(MAX_MATCH_WORK);
    let late = sheet.styles_in(&ancestry);
    assert_eq!(late.before, None);
    assert_eq!(late.element.text_indent, Some(2.0));
}

#[test]
fn a_content_reads_its_strings_and_escapes() {
    let content = |value: &str| parse_declarations(&format!("content: {value}")).content;
    assert_eq!(content("\"(\""), Some("(".to_owned()));
    assert_eq!(content("'\\201C ' \"x\""), Some("\u{201c}x".to_owned()));
    assert_eq!(content("none"), Some(String::new()));
    assert_eq!(content("counter(item) \". \""), Some(". ".to_owned()));
    let long = format!("\"{}\"", "x".repeat(1_000_000));
    assert_eq!(content(&long).map(|t| t.len()), Some(64));
}

/// The deep indents of a poem (`span.i13`, 14 em) reach the reader; a longer length is cut
/// to 16 em.
#[test]
fn a_deep_indent_of_a_poem_stays_and_a_huge_one_is_cut() {
    let d = parse_declarations("padding-left: 14em; margin-left: 40em");
    assert_eq!((d.padding_left, d.margin_left), (Some(14.0), Some(16.0)));
}

/// A box with a `width` and a `max-width` takes the smaller (an `hr` of 25 % in a box of
/// at most 80 %); lengths of two units compare in the column of the default settings.
#[test]
fn the_used_width_is_the_smaller_of_width_and_max_width() {
    use ryn_api::Length;
    assert_eq!(
        used_width(Some(Length::Percent(25.0)), Some(Length::Percent(80.0))),
        Some(Length::Percent(25.0))
    );
    assert_eq!(
        used_width(Some(Length::Em(40.0)), Some(Length::Em(30.0))),
        Some(Length::Em(30.0))
    );
    assert_eq!(
        used_width(Some(Length::Percent(100.0)), Some(Length::Em(30.0))),
        Some(Length::Em(30.0))
    );
    assert_eq!(
        used_width(Some(Length::Em(3.0)), None),
        Some(Length::Em(3.0))
    );
    // Two units, in the column of the default settings: the smaller wins. A picture of
    // `width: 10%` and `max-width: 29.75em` (its own size) is 10 % of the column; a box of
    // `width: 20em` and `max-width: 80%` is 20 em.
    assert_eq!(
        used_width(Some(Length::Percent(10.0)), Some(Length::Em(29.75))),
        Some(Length::Percent(10.0))
    );
    assert_eq!(
        used_width(Some(Length::Em(20.0)), Some(Length::Percent(80.0))),
        Some(Length::Em(20.0))
    );
    assert_eq!(
        used_width(Some(Length::Em(28.0)), Some(Length::Percent(80.0))),
        Some(Length::Percent(80.0))
    );
}

/// `border-style` of one to four values and `border-<side>-style` show the lines of their
/// sides, as the shorthand `border` does: a sign in a box of `border-style: solid`, the
/// line under a cell of `border-bottom-style: solid`. `none` hides them.
#[test]
fn the_longhands_of_a_border_style_show_its_sides() {
    let sides = |css: &str| {
        let d = parse_declarations(css);
        [d.border_top, d.border_right, d.border_bottom, d.border_left]
    };
    let all = Some(true);
    assert_eq!(
        sides("border-style: solid; border-width: 1px"),
        [all, all, all, all]
    );
    assert_eq!(
        sides("border-style: solid none"),
        [all, Some(false), all, Some(false)]
    );
    assert_eq!(
        sides("border-bottom-style: solid; border-bottom-width: thin"),
        [None, None, all, None]
    );
    assert_eq!(
        sides("border-left-style: dashed; border-top-style: none"),
        [Some(false), None, None, all]
    );
    assert_eq!(
        sides("border-style: none"),
        [Some(false), Some(false), Some(false), Some(false)]
    );
}

/// A side of a border of width 0 draws no line: the rules of a chapter heading of
/// `border-style: solid; border-width: 2px 0 1px 0` are a line above it and a line below
/// it, without lines at its sides. A width other than 0 keeps the style of its side.
#[test]
fn a_side_of_a_border_of_width_0_draws_no_line() {
    let sides = |css: &str| {
        let d = parse_declarations(css);
        [d.border_top, d.border_right, d.border_bottom, d.border_left]
    };
    let (on, off) = (Some(true), Some(false));
    assert_eq!(
        sides("border-style: solid; border-width: 2px 0 1px 0"),
        [on, off, on, off]
    );
    assert_eq!(
        sides("border: 1px solid; border-left-width: 0.0em; border-top-width: 0"),
        [off, on, on, off]
    );
    assert_eq!(sides("border-width: 1px"), [None, None, None, None]);
}

/// `hyphens: none` and `manual` turn off the hyphenation of the reader, `auto` keeps it;
/// the prefixed names of Standard Ebooks count.
#[test]
fn hyphens_turns_the_hyphenation_off_and_on() {
    let hyphens = |css: &str| parse_declarations(css).hyphens;
    assert_eq!(hyphens("hyphens: none"), Some(false));
    assert_eq!(hyphens("-webkit-hyphens: manual"), Some(false));
    assert_eq!(hyphens("-epub-hyphens: none"), Some(false));
    assert_eq!(hyphens("hyphens: auto"), Some(true));
    assert_eq!(hyphens("hyphens: nonsense"), None);
    assert_eq!(hyphens("color: red"), None);
}

/// A declaration of `!important` wins over the declarations of each rule without it,
/// whatever their specificity and order; between two of `!important`, the cascade is the
/// usual one. The other declarations of the rule keep their place.
#[test]
fn an_important_declaration_wins_over_a_more_specific_rule() {
    let mut sheet = Stylesheet::default();
    sheet.add(
        ".bridgehead { text-align: justify !important; font-style: italic }\n\
         p { margin-top: 2em !important }\n\
         p.bridgehead { text-align: left; font-style: normal; margin-top: 0 }",
    );
    let p = sheet.declarations("p", &["bridgehead"]);
    assert_eq!(p.align, Some(TextAlignment::Justify));
    assert_eq!(
        p.italic,
        Some(false),
        "`p.bridgehead` is more specific than `.bridgehead`"
    );
    assert_eq!(p.margin_top, Some(2.0));
    sheet.add(".bridgehead { text-align: center !important }");
    assert_eq!(
        sheet.declarations("p", &["bridgehead"]).align,
        Some(TextAlignment::Center)
    );
}

/// `text-align-last` gives the alignment of the last line of a block: `auto` gives none, so
/// the last line follows `text-align`.
#[test]
fn text_align_last_gives_the_alignment_of_the_last_line() {
    let last = |css: &str| parse_declarations(css).align_last;
    assert_eq!(
        last("text-align-last: center"),
        Some(Some(TextAlignment::Center))
    );
    assert_eq!(
        last("text-align-last: justify"),
        Some(Some(TextAlignment::Justify))
    );
    assert_eq!(
        last("text-align-last: right"),
        Some(Some(TextAlignment::End))
    );
    assert_eq!(last("text-align-last: auto"), Some(None));
    assert_eq!(last("text-align-last: inherit"), None);
}

/// `visibility: hidden` and `collapse` hide an element; `visible` does not show an element
/// of `display: none`.
#[test]
fn visibility_hides_an_element() {
    let invisible = |css: &str| parse_declarations(css).invisible;
    assert_eq!(invisible("visibility: hidden"), Some(true));
    assert_eq!(invisible("visibility: collapse"), Some(true));
    assert_eq!(invisible("visibility: visible"), Some(false));
    assert_eq!(invisible("visibility: inherit"), None);
    let d = parse_declarations("display: none; visibility: visible");
    assert_eq!((d.hidden, d.invisible), (Some(true), Some(false)));
}
