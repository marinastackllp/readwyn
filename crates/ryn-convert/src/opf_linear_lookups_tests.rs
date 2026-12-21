use super::*;

/// What `item_id` must give, by a search of the used IDs from 1.
fn item_id_by_search(id: &str, used: &mut HashSet<String>) -> String {
    let mut out: String = id
        .trim()
        .chars()
        .map(|c| if is_name_char(c) { c } else { '_' })
        .collect();
    if !out.starts_with(|c: char| c.is_alphabetic() || c == '_') {
        out.insert_str(0, "id-");
    }
    let base = out.clone();
    let mut n = 0;
    while used.contains(&out) {
        n += 1;
        out = format!("{base}-{n}");
    }
    used.insert(out.clone());
    out
}

#[test]
fn hardening_item_ids_match_the_search() {
    let ids = [
        "a", "a", "a-2", "a", "a", "a-1", "a-1", "b", "1", "1", "id-1", "a", "a b", "a_b", "a_b",
        "a-3-1", "a-3", "a",
    ];
    let mut fast = UsedIds::default();
    let mut slow = HashSet::new();
    for id in ids {
        assert_eq!(
            item_id(id, &mut fast),
            item_id_by_search(id, &mut slow),
            "the ID of {id:?}"
        );
    }
}

#[test]
fn hardening_many_equal_ids_stay_unique() {
    let mut ids = UsedIds::default();
    let mut seen = HashSet::new();
    for _ in 0..20_000 {
        assert!(seen.insert(item_id("a", &mut ids)));
    }
    assert!(seen.contains("a-19999"));
}

#[test]
fn hardening_paths_find_what_lookup_finds() {
    let mut files = BTreeMap::new();
    for name in [
        "OEBPS/Text/One.xhtml",
        "oebps/text/one.XHTML",
        "b.css",
        "C.png",
    ] {
        files.insert(name.to_owned(), name.as_bytes().to_vec());
    }
    let paths = Paths::new(&files);
    for path in [
        "OEBPS/Text/One.xhtml",
        "oebps/text/one.xhtml",
        "oebps/text/one.XHTML",
        "B.CSS",
        "c.png",
        "missing",
    ] {
        assert_eq!(
            paths.get(&files, path),
            lookup(&files, path),
            "the lookup of {path}"
        );
    }
}

#[test]
fn hardening_metadata_after_an_unclosed_meta_counts() {
    let opf = xml::parse(
        "<package version=\"2.0\"><metadata><meta name=\"cover\" content=\"c\">\
         <dc:title>The Title</dc:title><dc:creator>An Author</dc:creator></metadata></package>",
    );
    let (metadata, _) = metadata(&opf, b"x");
    let values: Vec<(&str, &str)> = metadata
        .dc
        .iter()
        .map(|d| (d.name.as_str(), d.value.as_str()))
        .collect();
    assert!(values.contains(&("title", "The Title")), "{values:?}");
    assert!(values.contains(&("creator", "An Author")), "{values:?}");
    assert_eq!(metadata.legacy, [("cover".to_owned(), "c".to_owned())]);
}

#[test]
fn hardening_nested_page_targets_give_the_outer_one() {
    let ncx = xml::parse(
        "<ncx><pageList><pageTarget><navLabel><text>1</text></navLabel>\
         <content src=\"a.xhtml#p1\"/></pageTarget>\
         <pageTarget><navLabel><text>2</text></navLabel><content src=\"a.xhtml#p2\"/>\
         <pageTarget><navLabel><text>9</text></navLabel><content src=\"a.xhtml#p9\"/>\
         </pageTarget></pageTarget></pageList></ncx>",
    );
    assert_eq!(
        ncx_pages(&ncx, "OEBPS/toc.ncx"),
        [
            ("1".to_owned(), "OEBPS/a.xhtml#p1".to_owned()),
            ("2".to_owned(), "OEBPS/a.xhtml#p2".to_owned()),
        ]
    );
}

#[test]
fn hardening_a_deep_tree_keeps_every_element() {
    let doc = xml::parse(&format!("{}<rootfile/>", "<a>".repeat(10_000)));
    assert_eq!(doc.descendants().len(), 10_001);
    assert!(doc.find("rootfile").is_some());
}

#[test]
fn hardening_end_tags_close_in_any_case_and_prefix() {
    let doc = xml::parse("<x:A><b>t</B><c/></a><d/>");
    let names: Vec<(String, usize)> = doc
        .descendants()
        .into_iter()
        .map(|e| (e.name.clone(), e.descendants().len()))
        .collect();
    assert_eq!(
        names,
        [
            ("x:A".to_owned(), 2),
            ("b".to_owned(), 0),
            ("c".to_owned(), 0),
            ("d".to_owned(), 0),
        ]
    );
    assert!(doc.find("a").is_some_and(|e| e.name == "x:A"));
    assert!(doc.find("A").is_none());
}

/// An EPUB with the package version `version` and one more stored file whose bytes do
/// not match its checksum: reading that file fails.
fn epub_with_a_bad_extra_file(version: &str) -> Vec<u8> {
    use std::io::Write;
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let files: [(&str, String); 5] = [
        ("mimetype", "application/epub+zip".to_owned()),
        (
            "META-INF/container.xml",
            r#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#.to_owned(),
        ),
        (
            "OEBPS/content.opf",
            format!(
                r#"<?xml version="1.0" encoding="utf-8"?><package xmlns="http://www.idpf.org/2007/opf" version="{version}" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">urn:uuid:7d1c1f0e-5b0a-4c55-9d0e-3c1d8f1b2a77</dc:identifier><dc:title>Bad file</dc:title><dc:language>en</dc:language></metadata><manifest><item id="c1" href="c1.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#
            ),
        ),
        (
            "OEBPS/c1.xhtml",
            r#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>One</title></head><body><p>The only chapter.</p></body></html>"#.to_owned(),
        ),
        ("OEBPS/extra.bin", "UNREAD-EXTRA-FILE-UNREAD".to_owned()),
    ];
    for (name, data) in &files {
        zip.start_file(*name, stored).expect("a ZIP entry");
        zip.write_all(data.as_bytes()).expect("ZIP data");
    }
    let mut out = zip.finish().expect("a ZIP archive").into_inner();
    let marker = b"UNREAD-EXTRA-FILE-UNREAD";
    let at = out
        .windows(marker.len())
        .position(|w| w == marker)
        .expect("the bytes of the extra file");
    out[at] = b'X';
    out
}

/// `classify` reads only the container and the package document. A file of the package
/// that does not read does not make the book "not an EPUB". `convert` does not read a
/// file that the manifest does not list (`read_listed`), so the book converts, and an
/// EPUB 3 book needs no conversion.
#[test]
fn hardening_classify_reads_only_the_container_and_the_package_document() {
    let bad = epub_with_a_bad_extra_file("2.0");
    assert!(read_zip(&bad).is_err(), "the extra file must fail to read");
    assert_eq!(classify(&bad), Some((Kind::Epub2, "2.0".to_owned())));
    let converted = crate::convert(&bad).expect("the book converts without the extra file");
    assert_eq!(converted.kind, crate::SourceKind::Epub2("2.0".to_owned()));

    let bad3 = epub_with_a_bad_extra_file("3.0");
    assert_eq!(classify(&bad3), Some((Kind::Epub2, "3.0".to_owned())));
    assert_eq!(crate::classify(&bad3).ok(), Some(crate::SourceKind::Epub3));
}
