use std::collections::HashSet;
use std::path::Path;

use ryn_api::BookAccessibility;
use ryn_parse::clean::clean_value;

use crate::FormatError;
use crate::markup::Element;

/// The most values of one list. The vocabularies have fewer than 50 values together.
pub(crate) const MAX_VALUES: usize = 100;

/// The most bytes of a name, a date, or an address. A longer value is cut.
pub(crate) const MAX_VALUE_SIZE: usize = 1024;

/// The most bytes of the summary. A longer summary is cut.
pub(crate) const MAX_SUMMARY_SIZE: usize = 16 * 1024;

const PROPERTIES: [&str; 12] = [
    "schema:accessmode",
    "schema:accessmodesufficient",
    "schema:accessibilityfeature",
    "schema:accessibilityhazard",
    "schema:accessibilitysummary",
    "dcterms:conformsto",
    "dcterms:date",
    "a11y:exemption",
    "a11y:certifiedby",
    "a11y:certifiercredential",
    "a11y:certifierreport",
    "rendition:layout",
];

pub fn read_accessibility(path: &Path) -> Result<BookAccessibility, FormatError> {
    Ok(from_package(crate::epub::Book::open(path)?.package()))
}

struct Entry<'e> {
    property: &'static str,
    value: String,
    id: Option<&'e str>,
    refines: Option<&'e str>,
    element: &'e Element,
}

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
        a.summary = Some(summary.value.clone());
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

    // A `dcterms:date` that refines nothing is the date of the publication, not of the
    // certification.
    let claims: HashSet<&str> = of("dcterms:conformsto").filter_map(|e| e.id).collect();
    let certifier = of("a11y:certifiedby").find(|e| e.refines.is_none_or(|r| claims.contains(r)));
    if let Some(certifier) = certifier {
        a.certifier = shown_name(&certifier.value);
        let of_certifier = |property: &'static str, may_stand_alone: bool| {
            of(property)
                .find(|e| match e.refines {
                    None => may_stand_alone,
                    Some(r) => certifier.id == Some(r),
                })
                .map(|e| e.value.as_str())
        };
        a.certifier_credential =
            of_certifier("a11y:certifiercredential", true).and_then(shown_name);
        a.certification_date = of_certifier("dcterms:date", false).and_then(shown_name);
        a.certifier_report =
            of_certifier("a11y:certifierreport", true).map(|report| cut(report, MAX_VALUE_SIZE));
    }
    a
}

fn entries_of(e: &Element) -> Vec<Entry<'_>> {
    let id = e.attr("id").map(str::trim);
    let refines = e
        .attr("refines")
        .map(|r| r.trim().trim_start_matches('#'))
        .filter(|r| !r.is_empty());
    let entry = |property: &'static str, value: &str| Entry {
        property,
        value: cut(value, MAX_SUMMARY_SIZE),
        id,
        refines,
        element: e,
    };
    let mut out = Vec::new();
    match e.name.as_str() {
        "meta" => {
            let found = match (e.attr("property"), e.attr("name")) {
                (Some(property), _) => Some((property, e.text())),
                (None, Some(name)) => Some((name, e.attr("content").unwrap_or("").to_owned())),
                (None, None) => None,
            };
            if let Some((name, value)) = found
                && let Some(property) = known(name.trim())
            {
                out.push(entry(property, &single_spaced(&value)));
            }
        }
        "link" => {
            let href = single_spaced(e.attr("href").unwrap_or(""));
            let rels: HashSet<&str> = e
                .attr("rel")
                .unwrap_or("")
                .split_whitespace()
                .filter_map(known)
                .collect();
            out.extend(rels.into_iter().map(|rel| entry(rel, &href)));
        }
        _ => {}
    }
    out.retain(|entry| !entry.value.is_empty());
    out
}

fn known(name: &str) -> Option<&'static str> {
    PROPERTIES
        .into_iter()
        .find(|property| property.eq_ignore_ascii_case(name))
}

fn distinct<'v>(values: impl Iterator<Item = &'v str>) -> Vec<String> {
    let mut seen: HashSet<&str> = HashSet::new();
    values
        .filter(|v| seen.insert(v))
        .take(MAX_VALUES)
        .map(|v| cut(v, MAX_VALUE_SIZE))
        .collect()
}

fn shown_name(value: &str) -> Option<String> {
    clean_value(value).map(|name| cut(&name, MAX_VALUE_SIZE))
}

fn single_spaced(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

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
