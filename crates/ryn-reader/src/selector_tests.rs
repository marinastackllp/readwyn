use super::*;

fn attrs(pairs: &[(&'static str, &str)]) -> Vec<(&'static str, String)> {
    pairs.iter().map(|(k, v)| (*k, v.to_string())).collect()
}

fn hits(selector: &str, ancestry: &Ancestry) -> bool {
    let selector = parse(selector).unwrap_or_else(|| panic!("{selector} reads"));
    selector.matches(ancestry, &mut 0, usize::MAX)
}

fn poem() -> Ancestry {
    let mut a = Ancestry::default();
    a.open("html", &[]);
    a.open("body", &[]);
    a.open(
        "section",
        &attrs(&[("epub:type", "chapter z3998:poem"), ("id", "s1")]),
    );
    a.open("h2", &[]);
    a.close();
    a.open("p", &attrs(&[("class", "b a")]));
    a
}

#[test]
fn a_combinator_matches_the_ancestors_and_the_siblings_of_an_element() {
    let a = poem();
    assert!(hits("section p", &a));
    assert!(hits("body p", &a));
    assert!(hits("section > p", &a));
    assert!(!hits("body > p", &a));
    assert!(hits("h2 + p", &a));
    assert!(hits("h2 ~ p", &a));
    assert!(!hits("p + h2", &a));
    assert!(hits("html body section > h2 + p.a.b", &a));
    assert!(!hits("hgroup > p", &a));
}

#[test]
fn attributes_ids_and_pseudo_classes_test_the_element() {
    let a = poem();
    assert!(hits("[epub|type~=\"z3998:poem\"] p", &a));
    assert!(hits("section[epub|type~='chapter'] > p", &a));
    assert!(!hits("[epub|type~=\"z3998:verse\"] p", &a));
    assert!(hits("#s1 p", &a));
    assert!(hits("[class]", &a));
    assert!(hits("[class^=b]", &a));
    assert!(hits("p:nth-child(2)", &a));
    assert!(hits("p:nth-child(2n)", &a));
    assert!(!hits("p:first-child", &a));
    assert!(hits("p:first-of-type", &a));
    assert!(hits("section > :not(h2)", &a));
    assert!(hits("html:root p", &a));
    assert!(!hits("body:root p", &a));
}

#[test]
fn a_selector_that_looks_ahead_or_at_a_pseudo_element_is_skipped() {
    for text in [
        "p:last-child",
        "p::first-letter",
        "p:before",
        "p:hover",
        "a > > b",
        "p,",
        "",
    ] {
        assert_eq!(parse(text), None, "{text}");
    }
}

#[test]
fn the_specificity_counts_ids_classes_and_tags() {
    let s = |text: &str| parse(text).expect("reads").specificity();
    assert_eq!(s("p"), 1);
    assert_eq!(s("h2 + p"), 2);
    assert_eq!(s(".a"), 100);
    assert_eq!(s("[epub|type~=\"x\"] p > span.i1"), 202);
    assert_eq!(s("#x"), 10_000);
    assert_eq!(s("p:not(.a)"), 101);
}

#[test]
fn a_later_sibling_is_one_of_the_last_siblings() {
    let mut a = Ancestry::default();
    a.open("body", &[]);
    a.open("h1", &[]);
    a.close();
    for _ in 0..MAX_SIBLINGS {
        a.open("p", &[]);
        a.close();
    }
    a.open("p", &[]);
    assert!(!hits("h1 ~ p", &a), "the h1 is too far back");
    assert!(hits("p ~ p", &a));
    assert_eq!(a.current().map(|e| e.index), Some(MAX_SIBLINGS as u32 + 2));
}

#[test]
fn the_work_of_a_match_stops_at_its_limit() {
    let mut a = Ancestry::default();
    for _ in 0..200 {
        a.open("div", &[]);
    }
    a.open("p", &[]);
    let selector = parse(&format!("{}x p", "div ".repeat(20))).expect("reads");
    let mut work = 0;
    assert!(!selector.matches(&a, &mut work, 10_000));
    assert!(work <= 10_001, "{work}");
}

#[test]
fn a_selector_of_before_or_after_reads_with_its_pseudo_element() {
    let read = parse_with_pseudo;
    let (selector, pseudo) = read("section.colophon p + p::before").expect("reads");
    assert_eq!(pseudo, Some(PseudoElement::Before));
    assert_eq!(Some(selector), parse("section.colophon p + p"));
    assert_eq!(
        read("[epub|type~=\"z3998:stage-direction\"]:AFTER").map(|(_, p)| p),
        Some(Some(PseudoElement::After))
    );
    assert_eq!(read("::before").map(|(s, _)| s), parse("*"));
    assert_eq!(read("p > ::after").map(|(s, _)| s), parse("p > *"));
    assert_eq!(read("p").map(|(_, p)| p), Some(None));
    assert_eq!(read("p::first-letter"), None);
    assert_eq!(read("p::before::after"), None);
}

#[test]
fn the_key_of_the_ancestor_filter_is_the_fnv1a_of_the_kind_and_the_text() {
    assert_eq!(filter_key(b't', "div"), 0x1854_2db6);
}

#[test]
fn an_element_keeps_the_first_of_the_attributes_of_one_name() {
    let mut a = Ancestry::default();
    a.open(
        "i",
        &attrs(&[("b", "1"), ("a", "1"), ("A", "2"), ("a", "3")]),
    );
    let element = a.current().expect("open");
    assert_eq!(element.attribute_names().collect::<Vec<_>>(), ["a", "b"]);
    assert!(hits("[a='1']", &a));
    assert!(!hits("[a='3']", &a));
}

#[test]
fn the_work_of_a_match_counts_the_size_of_a_compound_and_of_its_texts() {
    let long = "x".repeat(100_000);
    for (name, selector, pairs) in [
        (
            "classes",
            format!("p{}", ".a".repeat(100_000)),
            &[("class", "a")][..],
        ),
        (
            "classes in :not()",
            format!("p:not({})", ".a".repeat(100_000)),
            &[],
        ),
        (
            "the text of a test",
            format!("p[title=\"{long}\" i]"),
            &[("title", "x")],
        ),
        (
            "the value of an attribute",
            "p[title*=\"y\"]".to_owned(),
            &[("title", &long)],
        ),
        (
            "attribute tests",
            format!("p{}", "[z]".repeat(100_000)),
            &[("z", "")],
        ),
        (
            "the class of an ancestor",
            format!(".{} p", "X".repeat(100_000)),
            &[],
        ),
    ] {
        let mut a = Ancestry::default();
        a.open("div", &attrs(&[("class", "X")]));
        a.open("p", &attrs(pairs));
        let mut work = 0;
        let hit = parse(&selector)
            .expect("reads")
            .matches(&a, &mut work, 1_000);
        assert!(!hit && work >= 1_000, "{name}: {hit}, {work}");
    }
}
