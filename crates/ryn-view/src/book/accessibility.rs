//! The groups and the statements of the W3C "Accessibility Metadata Display Guide for Digital
//! Publications 2.1" (22 December 2025) and its EPUB techniques.
//! The guide asks to change the wording of its statements only with caution (section 2.2).

use ryn_api::{BookAccessibility, Timestamp};
use ryn_text::text;

use crate::state::day_month_year;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupKind {
    WaysOfReading,
    Conformance,
    Navigation,
    RichContent,
    Hazards,
    Summary,
    Legal,
    Additional,
}

impl GroupKind {
    pub fn title(self) -> &'static str {
        match self {
            GroupKind::WaysOfReading => text!("book-accessibility-ways-of-reading"),
            GroupKind::Conformance => text!("book-accessibility-conformance"),
            GroupKind::Navigation => text!("book-accessibility-navigation"),
            GroupKind::RichContent => text!("book-accessibility-rich-content"),
            GroupKind::Hazards => text!("book-accessibility-hazards"),
            GroupKind::Summary => text!("book-accessibility-summary"),
            GroupKind::Legal => text!("book-accessibility-legal"),
            GroupKind::Additional => text!("book-accessibility-additional"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    Statement(String),
    Summary {
        text: String,
        language: Option<String>,
    },
    Report(String),
}

impl Line {
    pub fn text(&self) -> String {
        match self {
            Line::Statement(text) | Line::Summary { text, .. } => text.clone(),
            Line::Report(_) => text!("book-accessibility-report").to_owned(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub kind: GroupKind,
    pub lines: Vec<Line>,
    pub details: Vec<Line>,
}

pub fn details_title() -> &'static str {
    text!("book-accessibility-conformance-details")
}

pub fn lead() -> &'static str {
    text!("book-accessibility-lead")
}

/// The guide allows to leave out the groups after Conformance if the metadata says nothing.
pub fn groups(a: &BookAccessibility) -> Vec<Group> {
    let meta = Meta::of(a);
    let mut out = vec![
        group(GroupKind::WaysOfReading, ways_of_reading(&meta)),
        conformance(a),
    ];
    let optional = [
        (GroupKind::Navigation, navigation(&meta)),
        (GroupKind::RichContent, rich_content(&meta)),
        (GroupKind::Hazards, hazards(&meta)),
        (GroupKind::Summary, summary(a)),
        (GroupKind::Legal, legal(&meta)),
        (GroupKind::Additional, additional(&meta)),
    ];
    for (kind, lines) in optional {
        if !lines.is_empty() {
            out.push(group(kind, lines));
        }
    }
    out
}

fn group(kind: GroupKind, lines: Vec<Line>) -> Group {
    Group {
        kind,
        lines,
        details: Vec::new(),
    }
}

fn says(text: &str) -> Line {
    Line::Statement(text.to_owned())
}

/// The values are in ASCII lowercase.
struct Meta {
    modes: Vec<String>,
    sufficient: Vec<Vec<String>>,
    features: Vec<String>,
    hazards: Vec<String>,
    exemptions: Vec<String>,
    fixed_layout: bool,
}

impl Meta {
    fn of(a: &BookAccessibility) -> Meta {
        let lower = |values: &[String]| -> Vec<String> {
            values
                .iter()
                .map(|v| v.trim().to_ascii_lowercase())
                .collect()
        };
        Meta {
            modes: lower(&a.access_modes),
            sufficient: a
                .access_modes_sufficient
                .iter()
                .map(|set| {
                    set.split(',')
                        .map(|m| m.trim().to_ascii_lowercase())
                        .filter(|m| !m.is_empty())
                        .collect()
                })
                .collect(),
            features: lower(&a.features),
            hazards: lower(&a.hazards),
            exemptions: lower(&a.exemptions)
                .into_iter()
                .map(|e| e.replace('_', "-"))
                .collect(),
            fixed_layout: a.fixed_layout,
        }
    }

    fn feature(&self, name: &str) -> bool {
        self.features.iter().any(|f| f == name)
    }

    fn hazard(&self, name: &str) -> bool {
        self.hazards.iter().any(|h| h == name)
    }

    fn only_mode(&self, mode: &str) -> bool {
        self.modes.len() == 1 && self.modes[0] == mode
    }

    fn sufficient_alone(&self, mode: &str) -> bool {
        self.sufficient
            .iter()
            .any(|set| set.len() == 1 && set[0] == mode)
    }

    fn sufficient_with(&self, mode: &str) -> bool {
        self.sufficient
            .iter()
            .any(|set| set.iter().any(|m| m == mode))
    }
}

fn ways_of_reading(m: &Meta) -> Vec<Line> {
    let mut lines = vec![says(if m.feature("displaytransformability") {
        text!("book-accessibility-visual-modifiable")
    } else if m.fixed_layout {
        text!("book-accessibility-visual-unmodifiable")
    } else {
        text!("book-accessibility-visual-unknown")
    })];

    let all_textual = m.only_mode("textual") || m.sufficient_alone("textual");
    let some_textual = m.modes.iter().any(|mode| mode == "textual") || m.sufficient_with("textual");
    let alternatives = [
        "longdescription",
        "alternativetext",
        "describedmath",
        "transcript",
    ]
    .iter()
    .any(|f| m.feature(f));
    let visual_only = m.only_mode("visual") && !m.sufficient_with("textual");
    lines.push(says(if all_textual {
        text!("book-accessibility-nonvisual-readable")
    } else if some_textual || alternatives {
        text!("book-accessibility-nonvisual-not-fully")
    } else if m.only_mode("auditory") || visual_only {
        text!("book-accessibility-nonvisual-none")
    } else {
        text!("book-accessibility-nonvisual-unknown")
    }));
    if alternatives {
        lines.push(says(text!("book-accessibility-alt-text")));
    }

    let audio = if m.feature("synchronizedaudiotext") {
        Some(text!("book-accessibility-audio-synchronized"))
    } else if m.sufficient_alone("auditory") {
        Some(text!("book-accessibility-audio-only"))
    } else if m.modes.iter().any(|mode| mode == "auditory") {
        Some(text!("book-accessibility-audio-clips"))
    } else {
        None
    };
    lines.extend(audio.map(says));
    lines
}

struct Claim {
    epub: &'static str,
    wcag: String,
    level: String,
}

const EPUB_A11Y_10: &str = "http://www.idpf.org/epub/a11y/accessibility-20170105.html#wcag-";

fn claim(conforms_to: &[String]) -> Option<Claim> {
    let eleven = conforms_to.iter().find_map(|value| {
        // Not UI text: the form of a claim of EPUB Accessibility 1.1 in the file.
        let rest = value.split("EPUB Accessibility 1.1 - WCAG ").nth(1)?;
        // Not UI text: the form of a claim of EPUB Accessibility 1.1 in the file.
        let (wcag, level) = rest.split_once(" Level ")?;
        let version = wcag.strip_prefix("2.")?;
        (version.len() == 1 && version.chars().all(|c| c.is_ascii_digit())).then(|| Claim {
            epub: "1.1",
            wcag: wcag.to_owned(),
            level: level.trim().to_owned(),
        })
    });
    eleven.or_else(|| {
        ["aaa", "aa", "a"]
            .into_iter()
            .find(|level| {
                conforms_to
                    .iter()
                    .any(|value| value.strip_prefix(EPUB_A11Y_10) == Some(level))
            })
            .map(|level| Claim {
                epub: "1.0",
                wcag: "2.0".to_owned(),
                level: level.to_ascii_uppercase(),
            })
    })
}

fn conformance(a: &BookAccessibility) -> Group {
    let Some(claim) = claim(&a.conforms_to) else {
        return group(
            GroupKind::Conformance,
            vec![says(text!("book-accessibility-no-information"))],
        );
    };
    let mut lines = vec![says(match claim.level.as_str() {
        "AAA" => text!("book-accessibility-conformance-aaa"),
        "AA" => text!("book-accessibility-conformance-aa"),
        "A" => text!("book-accessibility-conformance-a"),
        _ => text!("book-accessibility-conformance-unknown"),
    })];
    if let Some(certifier) = &a.certifier {
        lines.push(Line::Statement(text!(
            "book-accessibility-certifier",
            certifier = certifier.as_str()
        )));
    }
    if let Some(credential) = &a.certifier_credential {
        lines.push(Line::Statement(text!(
            "book-accessibility-credential",
            credential = credential.as_str()
        )));
    }
    let mut details = Vec::new();
    if matches!(claim.level.as_str(), "A" | "AA" | "AAA") {
        details.push(Line::Statement(text!(
            "book-accessibility-claim",
            epub = claim.epub,
            wcag = claim.wcag.as_str(),
            level = claim.level.as_str()
        )));
    }
    if let Some(date) = &a.certification_date {
        details.push(Line::Statement(text!(
            "book-accessibility-certified-on",
            date = date_words(date)
        )));
    }
    // The book file chooses the address, so only a web address opens.
    if let Some(report) = a.certifier_report.as_ref().filter(|r| is_web_address(r)) {
        details.push(Line::Report(ryn_api::encoded_web_address(report)));
    }
    Group {
        kind: GroupKind::Conformance,
        lines,
        details,
    }
}

pub fn is_web_address(address: &str) -> bool {
    let lower = address.trim().to_ascii_lowercase();
    lower.starts_with("https://") || lower.starts_with("http://")
}

fn date_words(date: &str) -> String {
    let date = date.trim();
    let dashed = match date.len() {
        8 if date.chars().all(|c| c.is_ascii_digit()) => {
            format!("{}-{}-{}", &date[..4], &date[4..6], &date[6..])
        }
        _ => date.to_owned(),
    };
    Timestamp::parse_rfc3339(&dashed)
        .or_else(|| Timestamp::parse_rfc3339(&format!("{dashed}T00:00:00Z")))
        .map(day_month_year)
        .unwrap_or_else(|| date.to_owned())
}

fn features(m: &Meta, rules: &[(&[&str], &'static str)]) -> Vec<Line> {
    rules
        .iter()
        .filter(|(names, _)| names.iter().any(|name| m.feature(name)))
        .map(|(_, statement)| says(statement))
        .collect()
}

fn navigation(m: &Meta) -> Vec<Line> {
    features(
        m,
        &[
            (&["tableofcontents"], text!("book-accessibility-toc")),
            (&["index"], text!("book-accessibility-index")),
            (
                &["structuralnavigation"],
                text!("book-accessibility-headings"),
            ),
            (
                &["pagenavigation"],
                text!("book-accessibility-page-navigation"),
            ),
        ],
    )
}

fn rich_content(m: &Meta) -> Vec<Line> {
    features(
        m,
        &[
            (&["mathml"], text!("book-accessibility-math-mathml")),
            (&["latex"], text!("book-accessibility-math-latex")),
            (
                &["describedmath"],
                text!("book-accessibility-math-described"),
            ),
            (
                &["mathml-chemistry"],
                text!("book-accessibility-chemistry-mathml"),
            ),
            (
                &["latex-chemistry"],
                text!("book-accessibility-chemistry-latex"),
            ),
            (
                &["longdescription"],
                text!("book-accessibility-extended-descriptions"),
            ),
            (
                &["closedcaptions"],
                text!("book-accessibility-closed-captions"),
            ),
            (&["opencaptions"], text!("book-accessibility-open-captions")),
            (&["transcript"], text!("book-accessibility-transcript")),
        ],
    )
}

fn hazards(m: &Meta) -> Vec<Line> {
    let (no_flashing, no_motion, no_sound) = (
        m.hazard("noflashinghazard"),
        m.hazard("nomotionsimulationhazard"),
        m.hazard("nosoundhazard"),
    );
    let (unknown_flashing, unknown_motion, unknown_sound) = (
        m.hazard("unknownflashinghazard"),
        m.hazard("unknownmotionsimulationhazard"),
        m.hazard("unknownsoundhazard"),
    );
    if m.hazard("none") || (no_flashing && no_motion && no_sound) {
        return vec![says(text!("book-accessibility-hazards-none"))];
    }
    if m.hazard("unknown") || (unknown_flashing && unknown_motion && unknown_sound) {
        return vec![says(text!("book-accessibility-hazards-unknown"))];
    }
    [
        (m.hazard("flashing"), text!("book-accessibility-flashing")),
        (
            m.hazard("motionsimulation"),
            text!("book-accessibility-motion"),
        ),
        (m.hazard("sound"), text!("book-accessibility-sound")),
        (
            unknown_flashing,
            text!("book-accessibility-flashing-unknown"),
        ),
        (unknown_motion, text!("book-accessibility-motion-unknown")),
        (unknown_sound, text!("book-accessibility-sound-unknown")),
        (no_flashing, text!("book-accessibility-flashing-none")),
        (no_motion, text!("book-accessibility-motion-none")),
        (no_sound, text!("book-accessibility-sound-none")),
    ]
    .into_iter()
    .filter(|(stated, _)| *stated)
    .map(|(_, statement)| says(statement))
    .collect()
}

fn summary(a: &BookAccessibility) -> Vec<Line> {
    a.summary
        .iter()
        .filter(|s| !s.trim().is_empty())
        .map(|s| Line::Summary {
            text: s.clone(),
            language: a.summary_language.clone(),
        })
        .collect()
}

fn legal(m: &Meta) -> Vec<Line> {
    const EXEMPTIONS: [&str; 4] = [
        "eaa-microenterprise",
        "eaa-disproportionate-burden",
        "eaa-fundamental-alteration",
        "eaa-fundamental-modification",
    ];
    if m.exemptions
        .iter()
        .any(|e| EXEMPTIONS.contains(&e.as_str()))
    {
        vec![says(text!("book-accessibility-exemption"))]
    } else {
        Vec::new()
    }
}

fn additional(m: &Meta) -> Vec<Line> {
    features(
        m,
        &[
            (
                &["pagebreakmarkers", "printpagenumbers"],
                text!("book-accessibility-page-breaks"),
            ),
            (&["aria"], text!("book-accessibility-aria")),
            (
                &["audiodescription", "audiodescriptions"],
                text!("book-accessibility-audio-descriptions"),
            ),
            (&["braille"], text!("book-accessibility-braille")),
            (
                &["fullrubyannotations"],
                text!("book-accessibility-full-ruby"),
            ),
            (
                &["highcontrastaudio"],
                text!("book-accessibility-high-contrast-audio"),
            ),
            (
                &["highcontrastdisplay"],
                text!("book-accessibility-high-contrast-display"),
            ),
            (&["largeprint"], text!("book-accessibility-large-print")),
            (&["rubyannotations"], text!("book-accessibility-some-ruby")),
            (&["signlanguage"], text!("book-accessibility-sign-language")),
            (
                &["tactilegraphic"],
                text!("book-accessibility-tactile-graphics"),
            ),
            (
                &["tactileobject"],
                text!("book-accessibility-tactile-objects"),
            ),
            (&["ttsmarkup"], text!("book-accessibility-tts-hinting")),
        ],
    )
}

#[cfg(test)]
#[path = "accessibility_tests.rs"]
mod tests;
