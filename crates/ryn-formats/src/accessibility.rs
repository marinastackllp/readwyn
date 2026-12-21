//! Reads the accessibility metadata of an EPUB package (`docs/ui/accessibility.md`, "The
//! accessibility of a book"): the properties of EPUB Accessibility 1.1 and 1.0, in the
//! EPUB 3 form (`<meta property="...">value</meta>`, `<link rel="..." href="...">`) and
//! in the EPUB 2 form (`<meta name="..." content="...">`).
//!
//! - The EPUB 3 form is, for example, `<meta property="schema:accessMode">textual</meta>`
//!   and `<link rel="a11y:certifierReport" href="…">`; the EPUB 2 form is
//!   `<meta name="schema:accessMode" content="textual"/>`. The name of a property matches in
//!   any case. A value keeps its case, with each run of white space as one space.
//! - The certifier refines a conformance claim or nothing. Its credential and its report
//!   refine the certifier or nothing. A `dcterms:date` counts only if it refines the
//!   certifier. The techniques also take a date that refines nothing, but such a date is the
//!   date of the publication.
//! - A list keeps at most 100 values (`MAX_VALUES`), a value at most 1 KB
//!   (`MAX_VALUE_SIZE`), and the summary at most 16 KB (`MAX_SUMMARY_SIZE`)
//!   (`docs/security.md`). The fuzz target is `epub_read_accessibility` of
//!   `fuzz/ryn-formats`.

use std::collections::HashSet;
use std::path::Path;

use ryn_api::BookAccessibility;

use crate::FormatError;
use crate::markup::Element;

/// The most values that one list of the metadata keeps. The vocabularies of the access
/// modes, the features, and the hazards have fewer than 50 values together; the limit
/// keeps a crafted package from making a long list (`docs/security.md`).
pub(crate) const MAX_VALUES: usize = 100;

/// The longest value, in bytes, that the reader keeps of a name, a date, or an address.
/// A longer value is cut at a character boundary.
pub(crate) const MAX_VALUE_SIZE: usize = 1024;

/// The longest summary, in bytes, that the reader keeps. A real summary has a few
/// sentences. A longer summary is cut at a character boundary.
pub(crate) const MAX_SUMMARY_SIZE: usize = 16 * 1024;

/// Reads the accessibility metadata of the EPUB file at `path`.
pub fn read_accessibility(path: &Path) -> Result<BookAccessibility, FormatError> {
    Ok(from_package(crate::epub::Book::open(path)?.package()))
}

/// One statement of the metadata: a `meta` or a `link` element.
struct Entry<'e> {
    /// The property in ASCII lowercase, for example `schema:accessmode`.
    property: String,
    value: String,
    id: Option<&'e str>,
    /// The ID that the entry refines, without the `#`.
    refines: Option<&'e str>,
    element: &'e Element,
}

/// The accessibility metadata of the parsed package file `opf`.
pub(crate) fn from_package(opf: &Element) -> BookAccessibility {
    let empty = Element::default();
    let metadata = opf.find("metadata").unwrap_or(&empty);
    let elements = metadata.descendants();
    let entries: Vec<Entry> = elements.iter().flat_map(|e| entries_of(e)).collect();
    let of = |property: &'static str| entries.iter().filter(move |e| e.property == property);
    let list = |property: &'static str| distinct(of(property).map(|e| e.value.as_str()));

    let mut a = BookAccessibility {
        access_modes: list("schema:accessmode"),
        access_modes_sufficient: list("schema:accessmodesufficient"),
        features: list("schema:accessibilityfeature"),
        hazards: list("schema:accessibilityhazard"),
        conforms_to: list("dcterms:conformsto"),
        exemptions: list("a11y:exemption"),
        fixed_layout: of("rendition:layout").any(|e| e.value == "pre-paginated"),
        ..BookAccessibility::default()
    };

    if let Some(summary) = of("schema:accessibilitysummary").next() {
        a.summary = Some(cut(&summary.value, MAX_SUMMARY_SIZE));
        let package_language = opf.find("package").and_then(|p| p.attr("lang"));
        let book_language = elements
            .iter()
            .find(|e| e.name == "language")
            .map(|e| e.text());
        a.summary_language = summary
            .element
            .attr("lang")
            .or(package_language)
            .map(str::to_owned)
            .or(book_language)
            .map(|l| l.trim().to_owned())
            .filter(|l| !l.is_empty());
    }

    // The certifier names the organization that checked a conformance claim. It refines
    // the claim, or nothing. Its credential, its date, and its report refine it, or
    // nothing; a date that refines nothing is the date of the publication.
    let claims: HashSet<&str> = of("dcterms:conformsto").filter_map(|e| e.id).collect();
    let certifier = of("a11y:certifiedby").find(|e| e.refines.is_none_or(|r| claims.contains(r)));
    if let Some(certifier) = certifier {
        a.certifier = Some(cut(&certifier.value, MAX_VALUE_SIZE));
        let of_certifier = |property: &'static str, may_stand_alone: bool| {
            of(property)
                .find(|e| match e.refines {
                    None => may_stand_alone,
                    Some(r) => certifier.id == Some(r),
                })
                .map(|e| cut(&e.value, MAX_VALUE_SIZE))
        };
        a.certifier_credential = of_certifier("a11y:certifiercredential", true);
        a.certification_date = of_certifier("dcterms:date", false);
        a.certifier_report = of_certifier("a11y:certifierreport", true);
    }
    a
}

/// The entries of the element `e`: one for each relation of a `link`, one for a `meta`.
/// An entry without a value is left out.
fn entries_of(e: &Element) -> Vec<Entry<'_>> {
    let id = e.attr("id").map(str::trim);
    let refines = e
        .attr("refines")
        .map(|r| r.trim().trim_start_matches('#'))
        .filter(|r| !r.is_empty());
    let entry = |property: &str, value: String| Entry {
        property: property.trim().to_ascii_lowercase(),
        value,
        id,
        refines,
        element: e,
    };
    let mut out = Vec::new();
    match e.name.as_str() {
        "meta" => {
            // EPUB 3 gives the value as the text, EPUB 2 in `content`.
            let found = match (e.attr("property"), e.attr("name")) {
                (Some(property), _) => Some((property, e.text())),
                (None, Some(name)) => Some((name, e.attr("content").unwrap_or("").to_owned())),
                (None, None) => None,
            };
            if let Some((property, value)) = found {
                out.push(entry(property, single_spaced(&value)));
            }
        }
        "link" => {
            let href = single_spaced(e.attr("href").unwrap_or(""));
            for rel in e.attr("rel").unwrap_or("").split_whitespace() {
                out.push(entry(rel, href.clone()));
            }
        }
        _ => {}
    }
    out.retain(|entry| !entry.value.is_empty());
    out
}

/// The distinct values, in order, at most [`MAX_VALUES`], each at most
/// [`MAX_VALUE_SIZE`] bytes.
fn distinct<'v>(values: impl Iterator<Item = &'v str>) -> Vec<String> {
    let mut seen: HashSet<&str> = HashSet::new();
    values
        .filter(|v| seen.insert(v))
        .take(MAX_VALUES)
        .map(|v| cut(v, MAX_VALUE_SIZE))
        .collect()
}

/// `text` with each run of white space as one space, and without white space at the ends.
fn single_spaced(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `text`, cut to at most `max` bytes at a character boundary.
fn cut(text: &str, max: usize) -> String {
    if text.len() <= max {
        return text.to_owned();
    }
    let mut end = max;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_owned()
}

#[cfg(test)]
#[path = "accessibility_tests.rs"]
mod tests;
