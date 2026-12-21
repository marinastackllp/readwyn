//! The accessibility metadata of a book file, as the publisher wrote it in the EPUB
//! package (`docs/ui/accessibility.md`, "The accessibility of a book"). The values are the
//! values of the file, with their white space made single. `ryn_view::book::accessibility`
//! turns them into the statements of the W3C display guide.

use serde::{Deserialize, Serialize};

/// The accessibility metadata of the publisher's EPUB file of a book. Each list keeps the
/// values in the order of the file, without duplicates. A book without a publisher's EPUB
/// file, or a file without the metadata, gives the default value.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BookAccessibility {
    /// The values of `schema:accessMode`, for example `textual` and `visual`.
    pub access_modes: Vec<String>,
    /// The values of `schema:accessModeSufficient`. One value is a set of access modes
    /// with commas between them, for example `textual` or `textual,visual`.
    pub access_modes_sufficient: Vec<String>,
    /// The values of `schema:accessibilityFeature`, for example `alternativeText`.
    pub features: Vec<String>,
    /// The values of `schema:accessibilityHazard`, for example `none` or `noFlashingHazard`.
    pub hazards: Vec<String>,
    /// The text of `schema:accessibilitySummary`.
    pub summary: Option<String>,
    /// The language of the summary: its `xml:lang`, else the `xml:lang` of the package,
    /// else the first `dc:language`.
    pub summary_language: Option<String>,
    /// The conformance claims: the values of `dcterms:conformsTo`, as a text (for example
    /// `EPUB Accessibility 1.1 - WCAG 2.1 Level AA`) or as the address of a link.
    pub conforms_to: Vec<String>,
    /// The organization that certified the conformance (`a11y:certifiedBy`).
    pub certifier: Option<String>,
    /// The credential of the certifier (`a11y:certifierCredential`).
    pub certifier_credential: Option<String>,
    /// The date of the certification (`dcterms:date` that refines the certifier), as the
    /// file writes it.
    pub certification_date: Option<String>,
    /// The address of the report of the certifier (`a11y:certifierReport`).
    pub certifier_report: Option<String>,
    /// The values of `a11y:exemption`, for example `eaa-microenterprise`.
    pub exemptions: Vec<String>,
    /// The book has a fixed layout (`rendition:layout` is `pre-paginated`).
    pub fixed_layout: bool,
}

impl BookAccessibility {
    /// True if the file states no accessibility metadata. A fixed layout alone is not
    /// accessibility metadata.
    pub fn is_empty(&self) -> bool {
        BookAccessibility {
            fixed_layout: self.fixed_layout,
            ..BookAccessibility::default()
        } == *self
    }
}
