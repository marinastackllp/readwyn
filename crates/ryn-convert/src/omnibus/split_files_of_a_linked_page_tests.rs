//! A page that the reading order does not list goes into the new book of the chapter that
//! links to it, with the files that the page uses, and its links follow the rule of the
//! chapters (`resolve_in`).

use super::super::pages_of_the_reading_order_tests::{XHTML, book, files_of, page, png, split_at};

/// A drawing with a link to each chapter.
const CHART: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 9 9"><a href="ch1.xhtml"><text>One</text></a><a href="ch2.xhtml"><text>Two</text></a></svg>"#;

/// The files of the first book of a split at two chapters. The first chapter links to a map
/// outside the reading order, and `map` is the body of the map.
fn book_with_the_map(map: &str) -> std::collections::BTreeMap<String, Vec<u8>> {
    let manifest = format!(
        r#"<item id="c1" href="ch1.xhtml" media-type="{XHTML}"/><item id="c2" href="ch2.xhtml" media-type="{XHTML}"/><item id="map" href="map.xhtml" media-type="{XHTML}"/><item id="key" href="key.xhtml" media-type="{XHTML}"/><item id="island" href="images/island.png" media-type="image/png"/><item id="sea" href="images/sea.png" media-type="image/png"/><item id="ship" href="images/ship.png" media-type="image/png"/><item id="chart" href="chart.svg" media-type="image/svg+xml"/><item id="css" href="map.css" media-type="text/css"/>"#
    );
    let source = book(
        "Voyage",
        &manifest,
        &["c1", "c2"],
        &[("ch1.xhtml", "One"), ("ch2.xhtml", "Two")],
        &[
            (
                "ch1.xhtml",
                page(
                    "One",
                    r#"<p id="here">See the <a href="map.xhtml">map</a>.</p>"#,
                ),
            ),
            ("ch2.xhtml", page("Two", "<p>The second tale.</p>")),
            ("map.xhtml", page("Map", map)),
            (
                "key.xhtml",
                page(
                    "Key",
                    r#"<p><img src="images/ship.png" alt="A ship"/> <a href="map.xhtml">Map</a></p>"#,
                ),
            ),
            ("chart.svg", CHART.into()),
            ("images/island.png", png(10)),
            ("images/sea.png", png(20)),
            ("images/ship.png", png(30)),
            (
                "map.css",
                b"body { background-image: url(images/sea.png) }".to_vec(),
            ),
        ],
    );
    files_of(&split_at(&source, &[0, 1])[0])
}

#[test]
fn a_split_keeps_the_files_that_a_linked_page_uses() {
    let map = r#"<link rel="stylesheet" href="map.css"/><p><img src="images/island.png" alt="The island"/> <a href="key.xhtml">Key</a></p>"#;
    let files = book_with_the_map(map);
    assert_eq!(files["OEBPS/map.xhtml"], page("Map", map));
    let missing: Vec<&str> = [
        "OEBPS/images/island.png",
        "OEBPS/map.css",
        // The style sheet of the map uses this image.
        "OEBPS/images/sea.png",
        // The map links to this page, and the page shows the ship.
        "OEBPS/key.xhtml",
        "OEBPS/images/ship.png",
    ]
    .into_iter()
    .filter(|name| !files.contains_key(*name))
    .collect();
    assert!(missing.is_empty(), "not in the new book: {missing:?}");
    assert_eq!(files["OEBPS/images/island.png"], png(10));
}

#[test]
fn a_linked_page_loses_only_its_links_to_a_chapter_of_another_book() {
    let files = book_with_the_map(
        r#"<p><a href="ch1.xhtml#here">Back</a> <a href="ch2.xhtml">Next</a> <img src="chart.svg" alt="A chart"/></p>"#,
    );
    let map = String::from_utf8(files["OEBPS/map.xhtml"].clone()).unwrap();
    assert!(!files.contains_key("OEBPS/ch2.xhtml"));
    assert!(
        map.contains(r#"<a href="ch1.xhtml#here">Back</a> <a>Next</a>"#),
        "{map}"
    );
    // A drawing of the page follows the same rule.
    let chart = String::from_utf8(files["OEBPS/chart.svg"].clone()).unwrap();
    assert_eq!(chart, CHART.replace(r#" href="ch2.xhtml""#, ""));
}
