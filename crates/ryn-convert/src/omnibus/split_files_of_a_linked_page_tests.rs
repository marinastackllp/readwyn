use super::super::pages_of_the_reading_order_tests::{XHTML, book, files_of, page, png, split_at};

const CHART: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 9 9"><a href="ch1.xhtml"><text>One</text></a><a href="ch2.xhtml"><text>Two</text></a></svg>"#;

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
        "OEBPS/images/sea.png",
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
    let chart = String::from_utf8(files["OEBPS/chart.svg"].clone()).unwrap();
    assert_eq!(chart, CHART.replace(r#" href="ch2.xhtml""#, ""));
}

#[test]
fn a_split_keeps_an_image_that_a_style_sheet_names_with_an_escape() {
    let manifest = format!(
        r#"<item id="c1" href="ch1.xhtml" media-type="{XHTML}"/><item id="c2" href="ch2.xhtml" media-type="{XHTML}"/><item id="css" href="a.css" media-type="text/css"/><item id="map" href="images/Old%20Map.png" media-type="image/png"/>"#
    );
    let sheet = r#"<link rel="stylesheet" href="a.css"/><p>A tale.</p>"#;
    let source = book(
        "Voyage",
        &manifest,
        &["c1", "c2"],
        &[("ch1.xhtml", "One"), ("ch2.xhtml", "Two")],
        &[
            ("ch1.xhtml", page("One", sheet)),
            ("ch2.xhtml", page("Two", sheet)),
            (
                "a.css",
                br"p { background-image: url(images/Old\ Map.png) }".to_vec(),
            ),
            ("images/Old Map.png", png(10)),
        ],
    );
    for part in split_at(&source, &[0, 1]) {
        let files = files_of(&part);
        assert!(
            files.contains_key("OEBPS/images/Old Map.png"),
            "{:?}",
            files.keys()
        );
    }
}
