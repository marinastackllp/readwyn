//! The spine, the cover, and the table of contents of a package whose manifest names a
//! file twice, gives one ID to two items, or lists two NCX files, or whose guide writes a
//! path in another way than the archive.

use super::*;

use std::io::{Cursor, Write};

const CONTAINER: &str = r#"<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#;

const CHAPTER_ITEMS: &str = r#"<item id="c1" href="ch1.html" media-type="application/xhtml+xml"/><item id="c2" href="ch2.html" media-type="application/xhtml+xml"/>"#;

fn page(body: &str) -> String {
    format!("<html><head><title>Zoo</title></head><body>{body}</body></html>")
}

fn ncx(points: &[(&str, &str)]) -> String {
    let points: String = points
        .iter()
        .map(|(label, src)| {
            format!(
                "<navPoint><navLabel><text>{label}</text></navLabel><content src=\"{src}\"/></navPoint>"
            )
        })
        .collect();
    format!("<ncx><navMap>{points}</navMap></ncx>")
}

/// An EPUB 2 package document with the markup `meta` in its metadata, and `rest` after its
/// manifest.
fn epub2_opf(meta: &str, manifest: &str, rest: &str) -> String {
    format!(
        r#"<package version="2.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">zoo-0001</dc:identifier><dc:title>Zoo Book</dc:title>{meta}</metadata><manifest>{manifest}</manifest>{rest}</package>"#
    )
}

/// The converted package of an archive with the chapters `ch1.html` and `ch2.html`, the
/// image `cover.jpg`, and `extra`. The package document is `OEBPS/content.opf`.
fn converted(kind: Kind, opf: &str, extra: &[(&str, &str)]) -> Package {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let (one, two) = (page("<p>Chapter one.</p>"), page("<p>Chapter two.</p>"));
    let mut entries: Vec<(&str, &[u8])> = vec![
        ("META-INF/container.xml", CONTAINER.as_bytes()),
        ("OEBPS/content.opf", opf.as_bytes()),
        ("OEBPS/ch1.html", one.as_bytes()),
        ("OEBPS/ch2.html", two.as_bytes()),
        ("OEBPS/cover.jpg", b"\xFF\xD8\xFF\xE0"),
    ];
    entries.extend(extra.iter().map(|(name, text)| (*name, text.as_bytes())));
    for (name, data) in entries {
        zip.start_file(name, stored).unwrap();
        zip.write_all(data).unwrap();
    }
    convert(&zip.finish().unwrap().into_inner(), kind).unwrap()
}

/// The path of the item `id`.
fn href<'a>(package: &'a Package, id: &str) -> &'a str {
    &package.items.iter().find(|i| i.id == id).unwrap().href
}

/// The paths of the spine.
fn spine(package: &Package) -> Vec<&str> {
    package
        .spine
        .iter()
        .map(|s| href(package, &s.idref))
        .collect()
}

fn toc(package: &Package) -> Vec<(&str, &str)> {
    package
        .toc
        .iter()
        .map(|e| (e.label.as_str(), e.href.as_str()))
        .collect()
}

#[test]
fn a_chapter_with_two_ids_stays_in_the_spine_and_the_table_of_contents() {
    let manifest = format!(
        r#"{CHAPTER_ITEMS}<item id="chap2" href="ch2.html" media-type="application/xhtml+xml"/><item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>"#
    );
    let package = converted(
        Kind::Epub2,
        &epub2_opf(
            "",
            &manifest,
            r#"<spine toc="ncx"><itemref idref="c1"/><itemref idref="chap2"/></spine>"#,
        ),
        &[(
            "OEBPS/toc.ncx",
            &ncx(&[("One", "ch1.html"), ("Two", "ch2.html")]),
        )],
    );
    assert_eq!(spine(&package), ["ch1.html", "ch2.html"]);
    assert_eq!(toc(&package), [("One", "ch1.html"), ("Two", "ch2.html")]);
}

#[test]
fn a_cover_with_two_ids_is_the_cover_under_each_id() {
    let manifest = format!(
        r#"{CHAPTER_ITEMS}<item id="img1" href="cover.jpg" media-type="image/jpeg"/><item id="cover-image" href="cover.jpg" media-type="image/jpeg"/>"#
    );
    let package = converted(
        Kind::Epub2,
        &epub2_opf(
            r#"<meta name="cover" content="cover-image"/>"#,
            &manifest,
            r#"<spine><itemref idref="c1"/></spine>"#,
        ),
        &[],
    );
    let cover = package.cover.as_deref().expect("the book keeps its cover");
    assert_eq!(href(&package, cover), "cover.jpg");
}

#[test]
fn a_page_and_an_image_with_one_id_are_the_first_page_and_the_cover() {
    let cover_page = r#"<item id="cover" href="cover.html" media-type="application/xhtml+xml"/>"#;
    let image = r#"<item id="cover" href="cover.jpg" media-type="image/jpeg"/>"#;
    for shared in [
        format!("{cover_page}{image}"),
        format!("{image}{cover_page}"),
    ] {
        let package = converted(
            Kind::Epub2,
            &epub2_opf(
                r#"<meta name="cover" content="cover"/>"#,
                &format!("{shared}{CHAPTER_ITEMS}"),
                r#"<spine><itemref idref="cover"/><itemref idref="c1"/></spine>"#,
            ),
            &[("OEBPS/cover.html", &page("<p>The cover.</p>"))],
        );
        assert_eq!(spine(&package), ["cover.html", "ch1.html"], "{shared}");
        let cover = package.cover.as_deref().expect("the book keeps its cover");
        assert_eq!(href(&package, cover), "cover.jpg", "{shared}");
    }
}

#[test]
fn an_itemref_names_the_first_of_two_chapters_with_one_id() {
    let package = converted(
        Kind::Epub2,
        &epub2_opf(
            "",
            &CHAPTER_ITEMS.replace("\"c2\"", "\"c1\""),
            r#"<spine><itemref idref="c1"/></spine>"#,
        ),
        &[],
    );
    assert_eq!(spine(&package), ["ch1.html"]);
}

#[test]
fn an_id_with_a_space_at_its_end_keeps_its_chapter() {
    let package = converted(
        Kind::Epub2,
        &epub2_opf(
            "",
            &CHAPTER_ITEMS.replace("\"c2\"", "\"c2 \""),
            r#"<spine><itemref idref="c1"/><itemref idref="c2 "/></spine>"#,
        ),
        &[],
    );
    assert_eq!(spine(&package), ["ch1.html", "ch2.html"]);
}

#[test]
fn the_table_of_contents_comes_from_the_ncx_that_the_spine_names() {
    let new = r#"<item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>"#;
    let old = r#"<item id="old" href="old.ncx" media-type="application/x-dtbncx+xml"/>"#;
    let current = [("One", "ch1.html"), ("Two", "ch2.html")];
    for (items, toc_attribute) in [
        (format!("{new}{old}"), r#" toc="ncx""#),
        (format!("{old}{new}"), r#" toc=" ncx ""#),
        // Without a right name, the first NCX of the manifest counts.
        (format!("{new}{old}"), ""),
        (format!("{new}{old}"), r#" toc="gone""#),
        (format!("{new}{old}"), r#" toc="c1""#),
    ] {
        let package = converted(
            Kind::Epub2,
            &epub2_opf(
                "",
                &format!("{CHAPTER_ITEMS}{items}"),
                &format!(
                    r#"<spine{toc_attribute}><itemref idref="c1"/><itemref idref="c2"/></spine>"#
                ),
            ),
            &[
                ("OEBPS/toc.ncx", &ncx(&current)),
                ("OEBPS/old.ncx", &ncx(&[("Old", "ch1.html")])),
            ],
        );
        assert_eq!(toc(&package), current, "{items} {toc_attribute}");
    }
}

/// The converted OEB package whose guide names the contents page `guide_href`. The
/// archive holds the page as `file`, and the manifest names it `item_href`.
fn oeb_with_contents_page(file: &str, item_href: &str, guide_href: &str, links: &str) -> Package {
    let opf = format!(
        r#"<!DOCTYPE package PUBLIC "+//ISBN 0-9673008-1-9//DTD OEB 1.2 Package//EN" "oebpkg12.dtd"><package unique-identifier="uid"><metadata><dc-metadata><dc:Identifier id="uid">oeb-0001</dc:Identifier><dc:Title>Zoo Book</dc:Title></dc-metadata></metadata><manifest>{CHAPTER_ITEMS}<item id="toc" href="{item_href}" media-type="text/x-oeb1-document"/></manifest><spine><itemref idref="c1"/><itemref idref="c2"/></spine><guide><reference type="toc" title="Contents" href="{guide_href}"/></guide></package>"#
    );
    converted(Kind::Oeb, &opf, &[(file, &page(links))])
}

#[test]
fn the_guide_of_an_oeb_book_names_its_contents_page_in_any_case_and_folder() {
    let expected = [("One", "ch1.html"), ("Two", "ch2.html")];
    let beside = r#"<p><a href="ch1.html">One</a></p><p><a href="ch2.html">Two</a></p>"#;
    for guide_href in ["contents.htm", "Contents.htm", "Contents.HTM#top"] {
        let package =
            oeb_with_contents_page("OEBPS/contents.htm", "contents.htm", guide_href, beside);
        assert_eq!(toc(&package), expected, "{guide_href}");
    }
    let package = oeb_with_contents_page(
        "Text/toc.html",
        "../Text/toc.html",
        "../Text/toc.html",
        r#"<p><a href="../OEBPS/ch1.html">One</a></p><p><a href="../OEBPS/ch2.html">Two</a></p>"#,
    );
    assert_eq!(toc(&package), expected);
}
