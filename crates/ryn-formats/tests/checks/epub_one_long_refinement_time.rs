use std::time::Duration;

use ryn_api::Format;

use crate::common;
use crate::common::builders::{CONTAINER, zip_file};

#[test]
fn sec_a_long_refinement_of_many_elements_reads_in_time() {
    const ELEMENTS: usize = 2_000;
    let long = "x".repeat(1_000_000);
    let elements = [
        ("title-type", "<dc:title id=\"a\">Zoo</dc:title>"),
        (
            "identifier-type",
            "<dc:identifier id=\"a\">urn:isbn:9780306406157</dc:identifier>",
        ),
        (
            "collection-type",
            "<meta id=\"a\" property=\"belongs-to-collection\">Zoo</meta>",
        ),
    ];
    for (property, element) in elements {
        let opf = format!(
            "<package version=\"3.0\"><metadata><meta refines=\"#a\" property=\"{property}\">{long}\
             </meta>{}</metadata></package>",
            element.repeat(ELEMENTS)
        );
        let epub = zip_file(&[
            ("mimetype", b"application/epub+zip"),
            ("META-INF/container.xml", CONTAINER),
            ("OPS/package.opf", opf.as_bytes()),
        ]);
        let (_dir, path) = common::write_temp("long.epub", &epub);
        let meta = ryn_test_rules::cpu::within(Duration::from_millis(250), property, move || {
            ryn_formats::read_metadata(&path, Format::Epub).unwrap()
        });
        match property {
            "title-type" => assert_eq!(meta.title.as_deref(), Some("Zoo")),
            "identifier-type" => assert_eq!(meta.identifiers["isbn"], "9780306406157"),
            _ => assert_eq!(meta.series, None),
        }
    }
}
