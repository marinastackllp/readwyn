use super::*;
use crate::markup::parse_document;

fn read(metadata: &str) -> BookAccessibility {
    read_with(metadata, "")
}

fn read_with(metadata: &str, package_attrs: &str) -> BookAccessibility {
    let opf = format!(
        "<?xml version=\"1.0\"?>\n<package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\"{package_attrs}>\n\
         <metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\n{metadata}\n</metadata>\n\
         <manifest/><spine/></package>"
    );
    from_package(&parse_document(&opf))
}

const FULL_EPUB3: &str = r##"
<dc:title>Sample</dc:title>
<dc:language>en</dc:language>
<meta property="schema:accessMode">textual</meta>
<meta property="schema:accessMode">visual</meta>
<meta property="schema:accessModeSufficient">textual</meta>
<meta property="schema:accessModeSufficient">textual,visual</meta>
<meta property="schema:accessibilityFeature">displayTransformability</meta>
<meta property="schema:accessibilityFeature">alternativeText</meta>
<meta property="schema:accessibilityFeature">tableOfContents</meta>
<meta property="schema:accessibilityFeature">MathML</meta>
<meta property="schema:accessibilityHazard">none</meta>
<meta property="schema:accessibilitySummary">This publication meets   the
   requirements of WCAG 2.1 AA.</meta>
<meta property="dcterms:conformsTo" id="conf">EPUB Accessibility 1.1 - WCAG 2.1 Level AA</meta>
<meta property="a11y:certifiedBy" refines="#conf" id="certifier">Lighthouse Testing</meta>
<meta property="a11y:certifierCredential" refines="#certifier">Trusted Publisher</meta>
<meta property="dcterms:date" refines="#certifier">2026-03-15</meta>
<link rel="a11y:certifierReport" refines="#certifier" href="https://example.com/report"/>
<meta property="a11y:exemption">eaa-microenterprise</meta>
<meta property="rendition:layout">reflowable</meta>
"##;

#[test]
fn an_epub_3_package_gives_each_property_of_its_metadata() {
    let a = read(FULL_EPUB3);
    assert_eq!(a.access_modes, ["textual", "visual"]);
    assert_eq!(a.access_modes_sufficient, ["textual", "textual,visual"]);
    assert_eq!(
        a.features,
        [
            "displayTransformability",
            "alternativeText",
            "tableOfContents",
            "MathML"
        ]
    );
    assert_eq!(a.hazards, ["none"]);
    assert_eq!(
        a.summary.as_deref(),
        Some("This publication meets the requirements of WCAG 2.1 AA.")
    );
    assert_eq!(a.summary_language.as_deref(), Some("en"));
    assert_eq!(
        a.conforms_to,
        ["EPUB Accessibility 1.1 - WCAG 2.1 Level AA"]
    );
    assert_eq!(a.certifier.as_deref(), Some("Lighthouse Testing"));
    assert_eq!(a.certifier_credential.as_deref(), Some("Trusted Publisher"));
    assert_eq!(a.certification_date.as_deref(), Some("2026-03-15"));
    assert_eq!(
        a.certifier_report.as_deref(),
        Some("https://example.com/report")
    );
    assert_eq!(a.exemptions, ["eaa-microenterprise"]);
    assert!(!a.fixed_layout);
    assert!(!a.is_empty());
}

#[test]
fn an_epub_2_package_gives_the_same_metadata_from_name_and_content() {
    let a = read(
        r#"
<meta name="schema:accessMode" content="textual"/>
<meta name="schema:accessModeSufficient" content="textual"/>
<meta name="schema:accessibilityFeature" content="structuralNavigation"/>
<meta name="schema:accessibilityHazard" content="noFlashingHazard"/>
<meta name="schema:accessibilitySummary" content="Short summary."/>
<meta name="dcterms:conformsTo" content="EPUB Accessibility 1.1 - WCAG 2.2 Level A"/>
<meta name="a11y:certifiedBy" content="Harbour Checks"/>
<meta name="a11y:certifierCredential" content="Member"/>
<meta name="a11y:certifierReport" content="https://example.org/r"/>
"#,
    );
    assert_eq!(a.access_modes, ["textual"]);
    assert_eq!(a.access_modes_sufficient, ["textual"]);
    assert_eq!(a.features, ["structuralNavigation"]);
    assert_eq!(a.hazards, ["noFlashingHazard"]);
    assert_eq!(a.summary.as_deref(), Some("Short summary."));
    assert_eq!(a.conforms_to, ["EPUB Accessibility 1.1 - WCAG 2.2 Level A"]);
    assert_eq!(a.certifier.as_deref(), Some("Harbour Checks"));
    assert_eq!(a.certifier_credential.as_deref(), Some("Member"));
    assert_eq!(a.certifier_report.as_deref(), Some("https://example.org/r"));
}

#[test]
fn a_link_with_several_relations_counts_for_each() {
    let address = "http://www.idpf.org/epub/a11y/accessibility-20170105.html#wcag-aa";
    for relations in [
        "dcterms:conformsTo",
        "dcterms:conformsTo foo",
        "foo dcterms:conformsTo",
    ] {
        let a = read(&format!(r#"<link rel="{relations}" href="{address}"/>"#));
        assert_eq!(a.conforms_to, [address], "{relations}");
    }
}

#[test]
fn the_names_of_the_properties_match_in_any_case_and_values_keep_theirs() {
    let a = read(r#"<meta property="Schema:AccessibilityFeature"> printPageNumbers </meta>"#);
    assert_eq!(a.features, ["printPageNumbers"]);
}

#[test]
fn a_value_that_repeats_shows_once_and_an_empty_value_not_at_all() {
    let a = read(
        r#"
<meta property="schema:accessibilityFeature">index</meta>
<meta property="schema:accessibilityFeature">index</meta>
<meta property="schema:accessibilityFeature">  </meta>
"#,
    );
    assert_eq!(a.features, ["index"]);
}

#[test]
fn the_details_of_another_certifier_or_another_date_are_left_out() {
    let a = read(
        r##"
<meta property="dcterms:conformsTo" id="conf">EPUB Accessibility 1.1 - WCAG 2.1 Level AA</meta>
<meta property="a11y:certifiedBy" refines="#elsewhere">Unrelated</meta>
<meta property="a11y:certifiedBy" refines="#conf" id="c">Right One</meta>
<meta property="a11y:certifierCredential" refines="#other">Wrong</meta>
<meta property="dcterms:date">2001-01-01</meta>
"##,
    );
    assert_eq!(a.certifier.as_deref(), Some("Right One"));
    assert_eq!(a.certifier_credential, None);
    assert_eq!(a.certification_date, None);
}

#[test]
fn a_certifier_without_refines_takes_its_details() {
    let a = read(
        r##"
<meta property="a11y:certifiedBy" id="c">Alone</meta>
<meta property="a11y:certifierCredential">Badge</meta>
<meta property="dcterms:date" refines="#c">2025-12-01</meta>
"##,
    );
    assert_eq!(a.certifier.as_deref(), Some("Alone"));
    assert_eq!(a.certifier_credential.as_deref(), Some("Badge"));
    assert_eq!(a.certification_date.as_deref(), Some("2025-12-01"));
}

#[test]
fn the_summary_takes_its_own_language_then_the_package_then_the_book() {
    let own = read(
        r#"<dc:language>en</dc:language>
<meta property="schema:accessibilitySummary" xml:lang="fr">Résumé.</meta>"#,
    );
    assert_eq!(own.summary_language.as_deref(), Some("fr"));
    let package = read_with(
        r#"<dc:language>en</dc:language>
<meta property="schema:accessibilitySummary">Text.</meta>"#,
        r#" xml:lang="de""#,
    );
    assert_eq!(package.summary_language.as_deref(), Some("de"));
    let book = read(
        r#"<dc:language>it</dc:language>
<meta property="schema:accessibilitySummary">Testo.</meta>"#,
    );
    assert_eq!(book.summary_language.as_deref(), Some("it"));
}

#[test]
fn a_pre_paginated_layout_is_a_fixed_layout_and_not_metadata_of_accessibility() {
    let a = read(r#"<meta property="rendition:layout">pre-paginated</meta>"#);
    assert!(a.fixed_layout);
    assert!(a.is_empty());
}

#[test]
fn a_package_without_the_metadata_gives_nothing() {
    let a = read(
        r#"<dc:title>Plain</dc:title><dc:language>en</dc:language>
<meta property="dcterms:modified">2026-11-20T00:00:00Z</meta>"#,
    );
    assert_eq!(a, BookAccessibility::default());
    assert!(a.is_empty());
    assert_eq!(
        from_package(&parse_document("not a package")),
        BookAccessibility::default()
    );
}

#[test]
fn a_crafted_package_keeps_at_most_the_limit_of_values_and_of_text() {
    let many: String = (0..MAX_VALUES + 10)
        .map(|i| format!("<meta property=\"schema:accessibilityFeature\">f{i}</meta>\n"))
        .collect();
    // The limit falls inside a letter of two bytes.
    let summary = format!("x{}", "é".repeat(MAX_SUMMARY_SIZE));
    let certifier = "y".repeat(MAX_VALUE_SIZE + 10);
    let a = read(&format!(
        "{many}<meta property=\"schema:accessibilitySummary\">{summary}</meta>\
         <meta property=\"a11y:certifiedBy\">{certifier}</meta>"
    ));
    let first: Vec<String> = (0..MAX_VALUES).map(|i| format!("f{i}")).collect();
    assert_eq!(a.features, first);
    let kept = format!("x{}", "é".repeat(MAX_SUMMARY_SIZE / 2 - 1));
    assert_eq!(a.summary, Some(kept));
    assert_eq!(a.certifier, Some("y".repeat(MAX_VALUE_SIZE)));
}

#[test]
fn the_names_of_the_certification_lose_their_hidden_characters_and_the_summary_keeps_its_own() {
    let a = read(
        "<meta property=\"schema:accessibilitySummary\">\u{202b}שלום\u{202c}</meta>
<meta property=\"a11y:certifiedBy\" id=\"certifier\">Zoo\u{202e}exe</meta>
<meta property=\"a11y:certifierCredential\" refines=\"#certifier\">Member\u{200b}\u{2066}</meta>
<meta property=\"dcterms:date\" refines=\"#certifier\">in \u{202e}2026</meta>",
    );
    assert_eq!(a.certifier.as_deref(), Some("Zooexe"));
    assert_eq!(a.certifier_credential.as_deref(), Some("Member"));
    assert_eq!(a.certification_date.as_deref(), Some("in 2026"));
    assert_eq!(a.summary.as_deref(), Some("\u{202b}שלום\u{202c}"));
}

#[test]
fn a_certifier_with_only_hidden_characters_is_no_certifier() {
    let a = read("<meta property=\"a11y:certifiedBy\">\u{202e}\u{200b}</meta>");
    assert_eq!(a.certifier, None);
}

#[test]
fn the_address_of_the_report_keeps_each_character() {
    for address in [
        "https://example.com/\u{1f469}\u{200d}\u{1f4bb}",
        "https://example.com/a\u{ad}b",
    ] {
        let a = read(&format!(
            "<meta property=\"a11y:certifiedBy\">Zoo</meta><link rel=\"a11y:certifierReport\" href=\"{address}\"/>"
        ));
        assert_eq!(a.certifier_report.as_deref(), Some(address));
    }
}
