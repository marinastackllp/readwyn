use super::*;

fn sheet_of(limits: Limits) -> Stylesheet {
    Stylesheet {
        limits,
        ..Stylesheet::default()
    }
}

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

#[test]
fn lengths_convert_to_ems() {
    let d = parse_declarations(
        "margin-left: 32px; padding-left: 1em; margin-top: 12pt; text-indent: 5%",
    );
    assert_eq!((d.margin_left, d.padding_left), (Some(2.0), Some(1.0)));
    assert_eq!(d.margin_top, Some(1.0));
    assert!((d.text_indent.unwrap() - 1.475).abs() < 1e-4);
    let d = parse_declarations("padding-left: 14em; margin-left: 40em");
    assert_eq!((d.padding_left, d.margin_left), (Some(14.0), Some(16.0)));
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
    assert_eq!(sheet.declarations("div", &[]).text_indent, Some(3.0));
    assert_eq!(sheet.declarations("p", &["a"]).text_indent, Some(1.0));
    assert_eq!(sheet.declarations("span", &["b", "a"]).bold, Some(false));
    assert_eq!(sheet.declarations("span", &["b"]).bold, Some(true));
    assert_eq!(sheet.declarations("span", &["a", "a"]).bold, Some(true));
}

#[test]
fn a_sheet_keeps_at_most_its_limit_of_rules() {
    let limited = || {
        sheet_of(Limits {
            rules: 3,
            ..Limits::default()
        })
    };
    let bold = |sheet: &Stylesheet, class: &str| sheet.declarations("p", &[class]).bold;
    let mut sheet = limited();
    sheet.add(".a, .b { font-weight: bold }");
    assert!(!sheet.is_full());
    sheet.add(".c { font-weight: bold } .d { font-weight: bold }");
    assert!(sheet.is_full());
    sheet.add(".e { font-weight: bold } p { font-weight: bold }");
    assert_eq!(
        ["a", "b", "c", "d", "e"].map(|class| bold(&sheet, class)),
        [Some(true), Some(true), Some(true), None, None]
    );

    let mut important = limited();
    important.add(".a, .b { font-weight: bold !important; font-style: italic }");
    let kept = |class: &str| {
        let d = important.declarations("p", &[class]);
        (d.bold, d.italic)
    };
    assert_eq!(kept("a"), (Some(true), Some(true)));
    assert_eq!(kept("b"), (Some(true), None), "each part is a rule");

    let mut empty = limited();
    empty.add("a, b, c, d {}");
    assert!(!empty.is_full(), "a rule without a declaration is no rule");
}

#[test]
fn the_rules_of_before_and_after_stop_at_the_work_limit() {
    let mut sheet = sheet_of(Limits {
        work: 100,
        ..Limits::default()
    });
    sheet.add("p { text-indent: 2em }");
    for i in 0..10 {
        sheet.add(&format!(".a::before {{ content: \"{i}\" }}"));
    }
    let mut ancestry = Ancestry::default();
    ancestry.open("p", &[("class", "a".to_owned())]);
    let first = sheet.styles_in(&ancestry);
    assert_eq!(first.before.and_then(|b| b.content).as_deref(), Some("9"));
    for _ in 0..9 {
        sheet.styles_in(&ancestry);
    }
    let late = sheet.styles_in(&ancestry);
    assert_eq!(late.before, None, "each of the 10 rules is a step");
    assert_eq!(late.element.text_indent, Some(2.0));
}

#[test]
fn the_rules_that_may_match_are_work_and_none_is_listed_after_the_limit() {
    let mut sheet = sheet_of(Limits {
        work: 30,
        ..Limits::default()
    });
    sheet.add(&"[a] { margin: 0 }\n".repeat(10));
    let mut p = Ancestry::default();
    p.open("p", &[("a", String::new())]);
    assert_eq!(sheet.declarations_in(&p).margin_top, Some(0.0));
    sheet.candidates.borrow_mut().clear();
    assert_eq!(
        sheet.declarations_in(&p).margin_top,
        None,
        "a rule takes a step to list it and two to match it"
    );
    assert_eq!(sheet.candidates.borrow().len(), 0);
}

#[test]
fn the_ancestor_keys_of_a_rule_are_work() {
    let mut sheet = sheet_of(Limits {
        work: 1000,
        ..Limits::default()
    });
    let ancestor: String = (0..1000).map(|i| format!(".c{i}")).collect();
    sheet.add(&format!(
        "p.a {{ font-style: italic }} {ancestor} p.a {{ margin: 0 }}"
    ));
    assert_eq!(sheet.declarations("p", &["a"]).italic, Some(true));
    assert_eq!(
        sheet.declarations("p", &["a"]).italic,
        None,
        "the look at 1,000 classes of an ancestor used up the work"
    );
}

#[test]
fn a_content_reads_its_strings_and_escapes() {
    let content = |value: &str| parse_declarations(&format!("content: {value}")).content;
    assert_eq!(content("\"(\""), Some("(".to_owned()));
    assert_eq!(content("'\\201C ' \"x\""), Some("\u{201c}x".to_owned()));
    assert_eq!(
        content("\"\\00201CA\""),
        Some("\u{201c}A".to_owned()),
        "an escape has at most 6 digits"
    );
    assert_eq!(content("none"), Some(String::new()));
    assert_eq!(content("counter(item) \". \""), Some(". ".to_owned()));
    assert_eq!(
        content("url(\"../Images/ornament(1).png\")"),
        Some(String::new())
    );
    assert_eq!(content("counters(item, \".\") \" \""), Some(" ".to_owned()));
    let long = format!("\"{}\"", "x".repeat(100));
    assert_eq!(content(&long).map(|t| t.len()), Some(64));
}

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
    assert_eq!(
        sides("border: 1px solid; border-left-width: 2px; border-top-width: thin"),
        [on, on, on, on]
    );
    assert_eq!(sides("border-width: 1px"), [None, None, None, None]);
}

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

#[test]
fn an_important_declaration_wins_over_a_more_specific_rule() {
    let mut sheet = Stylesheet::default();
    sheet.add(
        ".bridgehead { text-align: justify !important; font-weight: bold !important; \
         font-style: italic; text-indent: 1em }\n\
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
    assert_eq!((p.bold, p.text_indent), (Some(true), Some(1.0)));
    sheet.add(".bridgehead { text-align: center !important }");
    assert_eq!(
        sheet.declarations("p", &["bridgehead"]).align,
        Some(TextAlignment::Center)
    );
}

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

#[test]
fn visibility_hides_an_element() {
    let invisible = |css: &str| parse_declarations(css).invisible;
    assert_eq!(invisible("visibility: hidden"), Some(true));
    assert_eq!(invisible("visibility: collapse"), Some(true));
    assert_eq!(invisible("visibility: visible"), Some(false));
    assert_eq!(invisible("visibility: inherit"), Some(false));
    let d = parse_declarations("display: none; visibility: visible");
    assert_eq!((d.hidden, d.invisible), (Some(true), Some(false)));
}

#[test]
fn a_mark_of_css_inside_a_string_or_a_url_ends_nothing() {
    for important in ["", " !important"] {
        let mut sheet = Stylesheet::default();
        sheet.add(&format!(
            "p {{ content: \"; \"{important}; font-style: italic }}"
        ));
        let p = sheet.declarations("p", &[]);
        assert_eq!(p.content.as_deref(), Some("; "), "{important}");
        assert_eq!(p.italic, Some(true), "{important}");
    }
    let inline = parse_declarations("content: 'a\\'; b'; font-style: italic");
    assert_eq!(inline.content.as_deref(), Some("a'; b"));
    assert_eq!(inline.italic, Some(true));
    let open = parse_declarations("content: \"; \n font-style: normal; font-style: italic");
    assert_eq!(open.italic, Some(true));
    for text in ["}", "{", "/*", "*/", ";"] {
        let mut sheet = Stylesheet::default();
        sheet.add(&format!(
            "@media screen {{ p {{ content: \"{text}\" }} h1 {{ font-style: italic }} }}\n\
             [title=\"{text}\"] {{ font-weight: bold }}\n\
             h2 {{ background: url(a{text}b); font-style: italic }}\n\
             h3 {{ font-style: italic }}"
        ));
        let content = sheet.declarations("p", &[]).content;
        assert_eq!(content.as_deref(), Some(text), "{text}");
        for tag in ["h1", "h2", "h3"] {
            assert_eq!(
                sheet.declarations(tag, &[]).italic,
                Some(true),
                "{tag} {text}"
            );
        }
        let mut ancestry = Ancestry::default();
        ancestry.open("p", &[("title", text.to_owned())]);
        assert_eq!(sheet.declarations_in(&ancestry).bold, Some(true), "{text}");
    }
}

#[test]
fn a_comma_inside_a_selector_makes_no_rule_of_its_own() {
    let mut sheet = Stylesheet::default();
    sheet.add(
        ".web-only :is(h2, p, div) { display: none }\n\
         p:not(.first, .noindent, .center) { text-indent: 1.5em }\n\
         [title=\"a, p, b\"] { font-weight: bold }\n\
         [title=a, p, b] { font-weight: bold }\n\
         h1, h2 { font-style: italic }",
    );
    assert_eq!(sheet.declarations("p", &[]), Declarations::default());
    assert_eq!(
        sheet.declarations("p", &["noindent"]),
        Declarations::default()
    );
    for tag in ["h1", "h2"] {
        assert_eq!(sheet.declarations(tag, &[]).italic, Some(true), "{tag}");
    }
    let mut ancestry = Ancestry::default();
    ancestry.open("q", &[("title", "a, p, b".to_owned())]);
    assert_eq!(sheet.declarations_in(&ancestry).bold, Some(true));
}

#[test]
fn a_rule_in_nested_media_applies_up_to_a_limit_of_levels() {
    let italic = |levels: usize| {
        let mut sheet = Stylesheet::default();
        sheet.add(&format!(
            "{}p {{ font-style: italic }}{}",
            "@media all {".repeat(levels),
            "}".repeat(levels)
        ));
        sheet.declarations("p", &[]).italic
    };
    assert_eq!(italic(MAX_NESTING), Some(true));
    assert_eq!(italic(MAX_NESTING + 1), None);
    assert_eq!(italic(2_000), None);
}
