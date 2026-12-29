use super::*;

const PATH: &str = "OEBPS/content.opf";

fn package(manifest: &str, spine: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?><package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\"><metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:title>Rooted</dc:title></metadata><manifest><item id=\"c1\" href=\"text/ch1.xhtml\" media-type=\"application/xhtml+xml\"/>{manifest}</manifest><spine><itemref idref=\"c1\"/>{spine}</spine></package>"
    )
}

#[test]
fn a_safe_package_keeps_every_byte() {
    let nav = "<item id=\"n\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/>";
    let ampersand =
        "<item id=\"c3\" href=\"Chairs&amp;Tables.xhtml\" media-type=\"application/xhtml+xml\"/>";
    for (case, src) in [
        ("a contents document", package(nav, "")),
        (
            "a chapter with an ampersand in its name",
            package(ampersand, "<itemref idref=\"c3\"/>"),
        ),
    ] {
        assert_eq!(clean_package(&src, PATH), src, "{case}");
    }
}

#[test]
fn items_that_name_files_outside_the_book_go_with_their_itemrefs() {
    let src = package(
        r#"<item id="abs" href="/tmp/zoo-absolute.xhtml" media-type="application/xhtml+xml"/><item id="drive" href="C:\zoo\drive.xhtml" media-type="application/xhtml+xml"/><item id="back" href="OEBPS\..\..\zoo-back.xhtml" media-type="application/xhtml+xml"/><item id="unc" href="\\zoo-server\share\unc.xhtml" media-type="application/xhtml+xml"/><item id="far" href="https://zoo.invalid/book/chapter.xhtml" media-type="application/xhtml+xml"/>"#,
        r#"<itemref idref="abs"/><itemref idref="drive"/><itemref idref="back"/><itemref idref="unc"/><itemref idref="far"/>"#,
    );
    let out = clean_package(&src, PATH);
    for gone in [
        "C:\\zoo",
        "\\..\\",
        "\\\\zoo-server",
        "/tmp/",
        "zoo.invalid",
        "idref=\"abs\"",
        "idref=\"far\"",
    ] {
        assert!(!out.contains(gone), "{gone} in {out}");
    }
    assert!(
        out.contains("<item id=\"back\" href=\"OEBPS/../../zoo-back.xhtml\""),
        "{out}"
    );
    assert!(out.contains("<itemref idref=\"back\"/>"), "{out}");
    assert!(out.contains("<itemref idref=\"c1\"/>"), "{out}");
}
