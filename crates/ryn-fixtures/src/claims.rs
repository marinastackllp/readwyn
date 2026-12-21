//! The sample books of the accessibility claims: two copies of the sample book of the
//! structure of a page ([`crate::structure`]) with their own titles. One copy has the
//! accessibility metadata of EPUB Accessibility 1.1 in each group of the W3C display
//! guide, the other copy has none (`docs/build-and-test.md`, "The sample books").
//! The claims are samples: no organization checked the book. The two copies have the same
//! text as the sample book of the structure, so "Add books" puts a second copy in the review
//! "Same text": add each copy to a library of its own, or choose to add it in the review.

use std::io::{Cursor, Write};

use crate::structure;

/// The title of the copy with the accessibility metadata.
pub const TITLE_WITH_CLAIMS: &str = "The Keeper's Almanac: Accessible Edition";

/// The title of the copy without accessibility metadata.
pub const TITLE_WITHOUT_CLAIMS: &str = "The Keeper's Almanac: Plain Edition";

/// The certifier of the sample claims. The name is invented.
pub const CERTIFIER: &str = "Harbour Accessibility Checks";

/// The accessibility metadata of the copy with claims, one element on each line.
pub const CLAIMS: &str = r##"<meta property="schema:accessMode">textual</meta>
<meta property="schema:accessMode">visual</meta>
<meta property="schema:accessModeSufficient">textual</meta>
<meta property="schema:accessibilityFeature">displayTransformability</meta>
<meta property="schema:accessibilityFeature">alternativeText</meta>
<meta property="schema:accessibilityFeature">structuralNavigation</meta>
<meta property="schema:accessibilityFeature">tableOfContents</meta>
<meta property="schema:accessibilityFeature">MathML</meta>
<meta property="schema:accessibilityFeature">describedMath</meta>
<meta property="schema:accessibilityFeature">ttsMarkup</meta>
<meta property="schema:accessibilityFeature">aria</meta>
<meta property="schema:accessibilityHazard">none</meta>
<meta property="schema:accessibilitySummary">Every image has a description. The formulas are in MathML, and the first formula also has a description in words. The chapters have headings at three levels.</meta>
<meta property="dcterms:conformsTo" id="conformance">EPUB Accessibility 1.1 - WCAG 2.2 Level AA</meta>
<meta property="a11y:certifiedBy" id="certifier" refines="#conformance">Harbour Accessibility Checks</meta>
<meta property="a11y:certifierCredential" refines="#certifier">Sample credential</meta>
<meta property="dcterms:date" refines="#certifier">2026-11-20</meta>
<link rel="a11y:certifierReport" refines="#certifier" href="https://example.com/keepers-almanac/accessibility-report"/>
<meta property="a11y:exemption">eaa-microenterprise</meta>"##;

/// The identifier of the structure book, which each copy changes.
const STRUCTURE_ID: &str = "000000000b0b";

/// The files of a copy with `title`, the identifier ending `id`, and `metadata` added to
/// the package metadata.
fn copy(title: &str, id: &str, metadata: &str) -> Vec<(String, Vec<u8>)> {
    let title_tag = format!("<dc:title>{}</dc:title>", structure::TITLE);
    structure::files()
        .into_iter()
        .map(|(path, bytes)| {
            if path != "OEBPS/content.opf" {
                return (path, bytes);
            }
            let package = String::from_utf8_lossy(&bytes)
                .replace(&title_tag, &format!("<dc:title>{title}</dc:title>"))
                .replace(STRUCTURE_ID, id)
                .replace("</metadata>", &format!("{metadata}\n</metadata>"));
            (path, package.into_bytes())
        })
        .collect()
}

/// The files of the copy with the accessibility metadata.
pub fn files_with_claims() -> Vec<(String, Vec<u8>)> {
    copy(TITLE_WITH_CLAIMS, "0000000a11c1", CLAIMS)
}

/// The files of the copy without accessibility metadata.
pub fn files_without_claims() -> Vec<(String, Vec<u8>)> {
    copy(TITLE_WITHOUT_CLAIMS, "0000000a11c0", "")
}

/// An EPUB file of `files`, with the `mimetype` entry stored first.
fn zipped(files: Vec<(String, Vec<u8>)>) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored = crate::zip_options().compression_method(zip::CompressionMethod::Stored);
    let deflated = crate::zip_options();
    for (path, bytes) in files {
        let options = if path == "mimetype" { stored } else { deflated };
        zip.start_file(path, options).expect("a new entry");
        zip.write_all(&bytes).expect("the entry takes the bytes");
    }
    zip.finish().expect("the archive ends").into_inner()
}

/// The EPUB file of the copy with the accessibility metadata.
pub fn epub_with_claims() -> Vec<u8> {
    zipped(files_with_claims())
}

/// The EPUB file of the copy without accessibility metadata.
pub fn epub_without_claims() -> Vec<u8> {
    zipped(files_without_claims())
}

#[cfg(test)]
#[path = "claims_tests.rs"]
mod tests;
