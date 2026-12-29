use super::*;

fn of(f: impl FnOnce(&mut BookAccessibility)) -> BookAccessibility {
    let mut a = BookAccessibility::default();
    f(&mut a);
    a
}

fn strings(values: &[&str]) -> Vec<String> {
    values.iter().map(|v| (*v).to_owned()).collect()
}

fn statements(a: &BookAccessibility, kind: GroupKind) -> Option<Vec<String>> {
    groups(a)
        .into_iter()
        .find(|g| g.kind == kind)
        .map(|g| g.lines.iter().map(Line::text).collect())
}

fn details(a: &BookAccessibility) -> Vec<String> {
    groups(a)
        .into_iter()
        .find(|g| g.kind == GroupKind::Conformance)
        .map(|g| g.details.iter().map(Line::text).collect())
        .unwrap_or_default()
}

#[test]
fn a_book_without_metadata_shows_ways_of_reading_and_conformance_with_no_information() {
    let groups = groups(&BookAccessibility::default());
    let kinds: Vec<GroupKind> = groups.iter().map(|g| g.kind).collect();
    assert_eq!(kinds, [GroupKind::WaysOfReading, GroupKind::Conformance]);
    let empty = BookAccessibility::default();
    assert_eq!(
        statements(&empty, GroupKind::WaysOfReading).unwrap(),
        [
            "No information about appearance modifiability is available",
            "No information about nonvisual reading is available",
        ]
    );
    assert_eq!(
        statements(&empty, GroupKind::Conformance).unwrap(),
        ["No information is available"]
    );
    assert!(details(&empty).is_empty());
}

#[test]
fn the_groups_have_the_order_and_the_titles_of_the_guide() {
    let a = of(|a| {
        a.features = strings(&[
            "displayTransformability",
            "tableOfContents",
            "MathML",
            "aria",
        ]);
        a.hazards = strings(&["none"]);
        a.summary = Some("Summary.".into());
        a.exemptions = strings(&["eaa-microenterprise"]);
    });
    let titles: Vec<&str> = groups(&a).iter().map(|g| g.kind.title()).collect();
    assert_eq!(
        titles,
        [
            "Ways of reading",
            "Conformance",
            "Navigation",
            "Rich content",
            "Hazards",
            "Accessibility summary",
            "Legal considerations",
            "Additional accessibility information",
        ]
    );
}

#[test]
fn visual_adjustments_follow_display_transformability_then_the_fixed_layout() {
    let first = |a: &BookAccessibility| statements(a, GroupKind::WaysOfReading).unwrap()[0].clone();
    assert_eq!(
        first(&of(|a| a.features = strings(&["displayTransformability"]))),
        "Appearance can be modified"
    );
    assert_eq!(
        first(&of(|a| a.fixed_layout = true)),
        "Appearance cannot be modified"
    );
    assert_eq!(
        first(&of(|a| {
            a.fixed_layout = true;
            a.features = strings(&["DisplayTransformability"]);
        })),
        "Appearance can be modified"
    );
}

#[test]
fn nonvisual_reading_follows_the_access_modes_and_the_text_alternatives() {
    let nonvisual =
        |a: BookAccessibility| statements(&a, GroupKind::WaysOfReading).unwrap()[1..].to_vec();
    assert_eq!(
        nonvisual(of(|a| a.access_modes = strings(&["textual"]))),
        ["Readable in read aloud or dynamic braille"]
    );
    assert_eq!(
        nonvisual(of(|a| {
            a.access_modes = strings(&["textual", "visual"]);
            a.access_modes_sufficient = strings(&["textual"]);
            a.features = strings(&["alternativeText"]);
        })),
        [
            "Readable in read aloud or dynamic braille",
            "Has alternative text"
        ]
    );
    assert_eq!(
        nonvisual(of(|a| {
            a.access_modes = strings(&["textual", "visual"]);
            a.access_modes_sufficient = strings(&["textual, visual"]);
        })),
        ["Not fully readable in read aloud or dynamic braille"]
    );
    assert_eq!(
        nonvisual(of(
            |a| a.access_modes_sufficient = strings(&["textual,visual"])
        )),
        ["Not fully readable in read aloud or dynamic braille"]
    );
    assert_eq!(
        nonvisual(of(|a| a.features = strings(&["longDescription"]))),
        [
            "Not fully readable in read aloud or dynamic braille",
            "Has alternative text"
        ]
    );
    assert_eq!(
        nonvisual(of(|a| a.access_modes = strings(&["visual"]))),
        ["Not readable in read aloud or dynamic braille"]
    );
    assert_eq!(
        nonvisual(of(|a| a.access_modes = strings(&["auditory"]))),
        [
            "Not readable in read aloud or dynamic braille",
            "Prerecorded audio clips"
        ]
    );
}

#[test]
fn prerecorded_audio_shows_only_with_metadata() {
    let audio = |a: BookAccessibility| statements(&a, GroupKind::WaysOfReading).unwrap();
    assert!(
        audio(of(|a| a.features = strings(&["synchronizedAudioText"])))
            .contains(&"Prerecorded audio synchronized with text".to_owned())
    );
    assert!(
        audio(of(|a| {
            a.access_modes = strings(&["auditory"]);
            a.access_modes_sufficient = strings(&["auditory"]);
        }))
        .contains(&"Prerecorded audio only".to_owned())
    );
    assert_eq!(audio(BookAccessibility::default()).len(), 2);
}

#[test]
fn a_conformance_of_epub_accessibility_1_1_names_its_level_and_its_details() {
    let a = of(|a| {
        a.conforms_to = strings(&["EPUB Accessibility 1.1 - WCAG 2.1 Level AA"]);
        a.certifier = Some("Lighthouse Testing".into());
        a.certifier_credential = Some("Trusted".into());
        a.certification_date = Some("2026-03-15".into());
        a.certifier_report = Some("https://example.com/report".into());
    });
    assert_eq!(
        statements(&a, GroupKind::Conformance).unwrap(),
        [
            "This publication meets accepted accessibility standards",
            "The publication was certified by Lighthouse Testing",
            "The certifier's credential is Trusted",
        ]
    );
    assert_eq!(
        details(&a),
        [
            "This publication claims to meet EPUB Accessibility 1.1 WCAG 2.1 Level AA",
            "The publication was certified on 15\u{a0}Mar\u{a0}2026",
            "For more information refer to the certifier's report",
        ]
    );
    let group = groups(&a)
        .into_iter()
        .find(|g| g.kind == GroupKind::Conformance)
        .unwrap();
    assert_eq!(
        group.details.last(),
        Some(&Line::Report("https://example.com/report".into()))
    );
}

#[test]
fn the_report_of_the_certifier_opens_an_encoded_address() {
    let a = of(|a| {
        a.conforms_to = vec!["EPUB Accessibility 1.1 - WCAG 2.1 Level AA".to_owned()];
        a.certifier = Some("Prüfstelle".into());
        a.certifier_report = Some("https://example.com/Prüfung".into());
    });
    let report = groups(&a)
        .into_iter()
        .flat_map(|group| group.details)
        .find_map(|line| match line {
            Line::Report(address) => Some(address),
            _ => None,
        });
    assert_eq!(report.as_deref(), Some("https://example.com/Pr%C3%BCfung"));
}

#[test]
fn each_level_of_wcag_has_its_statement() {
    let general = |claim: &str| {
        statements(
            &of(|a| a.conforms_to = vec![claim.to_owned()]),
            GroupKind::Conformance,
        )
        .unwrap()[0]
            .clone()
    };
    assert_eq!(
        general("EPUB Accessibility 1.1 - WCAG 2.2 Level A"),
        "This publication meets minimum accessibility standards"
    );
    assert_eq!(
        general("EPUB Accessibility 1.1 - WCAG 2.0 Level AAA"),
        "This publication exceeds accepted accessibility standards"
    );
    assert_eq!(
        general("http://www.idpf.org/epub/a11y/accessibility-20170105.html#wcag-aa"),
        "This publication meets accepted accessibility standards"
    );
    assert_eq!(
        general("EPUB Accessibility 1.1 - WCAG 2.1 Level B"),
        "Conformance to accepted standards for accessibility of this publication cannot be determined"
    );
    assert_eq!(
        general("https://example.com/some-other-standard"),
        "No information is available"
    );
}

#[test]
fn a_claim_of_epub_accessibility_1_0_gives_its_details() {
    let a = of(|a| {
        a.conforms_to = strings(&[
            "http://www.idpf.org/epub/a11y/accessibility-20170105.html#wcag-a",
            "http://www.idpf.org/epub/a11y/accessibility-20170105.html#wcag-aaa",
        ])
    });
    assert_eq!(
        details(&a),
        ["This publication claims to meet EPUB Accessibility 1.0 WCAG 2.0 Level AAA"]
    );
}

#[test]
fn a_report_that_is_not_a_web_address_is_left_out() {
    let a = of(|a| {
        a.conforms_to = strings(&["EPUB Accessibility 1.1 - WCAG 2.1 Level AA"]);
        a.certifier_report = Some("file:///etc/passwd".into());
    });
    assert_eq!(
        details(&a),
        ["This publication claims to meet EPUB Accessibility 1.1 WCAG 2.1 Level AA"]
    );
}

#[test]
fn a_date_of_the_certification_reads_in_words_and_a_date_that_does_not_parse_stays() {
    for (date, words) in [
        ("Spring 2026", "Spring 2026"),
        ("20240315", "15\u{a0}Mar\u{a0}2024"),
    ] {
        let a = of(|a| {
            a.conforms_to = strings(&["EPUB Accessibility 1.1 - WCAG 2.1 Level AA"]);
            a.certification_date = Some(date.into());
        });
        assert_eq!(
            details(&a)[1],
            format!("The publication was certified on {words}")
        );
    }
}

#[test]
fn navigation_lists_the_features_in_the_order_of_the_guide() {
    let a = of(|a| {
        a.features = strings(&[
            "pageNavigation",
            "index",
            "structuralNavigation",
            "tableOfContents",
        ])
    });
    assert_eq!(
        statements(&a, GroupKind::Navigation).unwrap(),
        ["Table of contents", "Index", "Headings", "Go to page"]
    );
    assert_eq!(
        statements(&BookAccessibility::default(), GroupKind::Navigation),
        None
    );
}

#[test]
fn rich_content_lists_maths_chemistry_descriptions_and_media() {
    let a = of(|a| {
        a.features = strings(&[
            "transcript",
            "closedCaptions",
            "openCaptions",
            "longDescription",
            "latex-chemistry",
            "MathML-chemistry",
            "describedMath",
            "latex",
            "MathML",
        ])
    });
    assert_eq!(
        statements(&a, GroupKind::RichContent).unwrap(),
        [
            "Math as MathML",
            "Math as LaTeX",
            "Text descriptions of math are provided",
            "Chemical formulas in MathML",
            "Chemical formulas in LaTeX",
            "Information-rich images are described by extended descriptions",
            "Videos have closed captions",
            "Videos have open captions",
            "Transcript(s) provided",
        ]
    );
    assert_eq!(
        statements(
            &of(|a| a.features = strings(&["alternativeText"])),
            GroupKind::RichContent
        ),
        None
    );
}

#[test]
fn hazards_say_none_unknown_or_each_hazard() {
    let hazards =
        |values: &[&str]| statements(&of(|a| a.hazards = strings(values)), GroupKind::Hazards);
    assert_eq!(hazards(&["none"]).unwrap(), ["No hazards"]);
    assert_eq!(
        hazards(&[
            "noFlashingHazard",
            "noMotionSimulationHazard",
            "noSoundHazard"
        ])
        .unwrap(),
        ["No hazards"]
    );
    assert_eq!(
        hazards(&["unknown"]).unwrap(),
        ["The presence of hazards is unknown"]
    );
    assert_eq!(
        hazards(&[
            "unknownFlashingHazard",
            "unknownMotionSimulationHazard",
            "unknownSoundHazard"
        ])
        .unwrap(),
        ["The presence of hazards is unknown"]
    );
    assert_eq!(
        hazards(&["flashing", "noSoundHazard", "unknownMotionSimulationHazard"]).unwrap(),
        [
            "Flashing content",
            "Motion simulation hazards not known",
            "No sound hazards"
        ]
    );
    assert_eq!(
        hazards(&[
            "sound",
            "motionSimulation",
            "noFlashingHazard",
            "unknownSoundHazard"
        ])
        .unwrap(),
        [
            "Motion simulation",
            "Sounds",
            "Sound hazards not known",
            "No flashing hazards"
        ]
    );
    assert_eq!(hazards(&[]), None);
    assert_eq!(hazards(&["somethingElse"]), None);
}

#[test]
fn the_summary_keeps_its_text_and_its_language() {
    let a = of(|a| {
        a.summary = Some("Les images ont une description.".into());
        a.summary_language = Some("fr".into());
    });
    let group = groups(&a)
        .into_iter()
        .find(|g| g.kind == GroupKind::Summary)
        .unwrap();
    assert_eq!(
        group.lines,
        [Line::Summary {
            text: "Les images ont une description.".into(),
            language: Some("fr".into()),
        }]
    );
}

#[test]
fn legal_considerations_show_only_for_an_exemption() {
    for value in [
        "eaa-microenterprise",
        "eaa-disproportionate-burden",
        "eaa-fundamental-alteration",
        "eaa_fundamental_modification",
    ] {
        assert_eq!(
            statements(
                &of(|a| a.exemptions = vec![value.to_owned()]),
                GroupKind::Legal
            )
            .unwrap(),
            ["Claims an accessibility exemption in some jurisdictions"],
            "{value}"
        );
    }
    assert_eq!(
        statements(
            &of(|a| a.exemptions = strings(&["other"])),
            GroupKind::Legal
        ),
        None
    );
}

#[test]
fn additional_information_lists_each_feature_once() {
    let a = of(|a| {
        a.features = strings(&[
            "ttsMarkup",
            "tactileObject",
            "tactileGraphic",
            "signLanguage",
            "rubyAnnotations",
            "largePrint",
            "highContrastDisplay",
            "highContrastAudio",
            "fullRubyAnnotations",
            "braille",
            "audioDescription",
            "aria",
            "printPageNumbers",
            "pageBreakMarkers",
        ])
    });
    assert_eq!(
        statements(&a, GroupKind::Additional).unwrap(),
        [
            "Page breaks included",
            "ARIA roles included",
            "Audio descriptions",
            "Braille",
            "Full ruby annotations",
            "High contrast between foreground and background audio",
            "High contrast between foreground text and background",
            "Large print",
            "Some ruby annotations",
            "Sign language",
            "Tactile graphics included",
            "Tactile 3D objects",
            "Text-to-speech hinting provided",
        ]
    );
}
