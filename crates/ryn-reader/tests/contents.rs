//! The table of contents of a book as the reader reads it from its navigation document.

use std::io::Write;

use ryn_reader::ReaderDoc;

const NAV: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops">
<head><title>Contents</title></head>
<body>
<nav epub:type="toc" id="toc">
<h1>Contents</h1>
<ol>
<li><a href="intro.xhtml">Introduction</a></li>
<li><span>Part One</span>
<ol>
<li><a href="ch1.xhtml">Chapter 1</a></li>
<li><a href="ch2.xhtml">Chapter 2</a></li>
</ol>
</li>
</ol>
</nav>
</body>
</html>"#;

fn chapter(title: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<html xmlns=\"http://www.w3.org/1999/xhtml\">\
         <head><title>{title}</title></head><body><h1>{title}</h1><p>The text of {title}.</p></body></html>"
    )
}

fn write_epub(path: &std::path::Path) {
    let container = r#"<?xml version="1.0"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
<rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles>
</container>"#;
    let opf = r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="uid">
<metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
<dc:identifier id="uid">urn:uuid:9b0c6a62-6f0b-4b47-9d8e-6b1d3c1c2a11</dc:identifier>
<dc:title>A Book in Parts</dc:title>
<dc:language>en</dc:language>
<meta property="dcterms:modified">2026-01-01T00:00:00Z</meta>
</metadata>
<manifest>
<item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>
<item id="intro" href="intro.xhtml" media-type="application/xhtml+xml"/>
<item id="ch1" href="ch1.xhtml" media-type="application/xhtml+xml"/>
<item id="ch2" href="ch2.xhtml" media-type="application/xhtml+xml"/>
</manifest>
<spine><itemref idref="intro"/><itemref idref="ch1"/><itemref idref="ch2"/></spine>
</package>"#;
    let entries: Vec<(&str, String)> = vec![
        ("mimetype", "application/epub+zip".to_owned()),
        ("META-INF/container.xml", container.to_owned()),
        ("OEBPS/content.opf", opf.to_owned()),
        ("OEBPS/nav.xhtml", NAV.to_owned()),
        ("OEBPS/intro.xhtml", chapter("Introduction")),
        ("OEBPS/ch1.xhtml", chapter("Chapter 1")),
        ("OEBPS/ch2.xhtml", chapter("Chapter 2")),
    ];
    let mut zip = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, content) in entries {
        zip.start_file(name, stored).unwrap();
        zip.write_all(content.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
}

#[test]
fn a_part_heading_without_a_link_is_the_parent_of_its_chapters() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("parts.epub");
    write_epub(&path);
    let doc = ReaderDoc::open(&path, &dir.path().join("images")).unwrap();
    assert_eq!(doc.chapters().len(), 3);
    let titles: Vec<&str> = doc.toc().iter().map(|e| e.title.as_str()).collect();
    assert!(titles.contains(&"Chapter 1"), "{titles:?}");

    // The path of the start of chapter 1, as a bookmark and the running head show it.
    let path_of_chapter_1 = ryn_api::toc::chapter_path(doc.toc(), 1, 0).unwrap();
    assert_eq!(path_of_chapter_1, "Part One · Chapter 1");
    let entries: Vec<(&str, u32, u32)> = doc
        .toc()
        .iter()
        .map(|e| (e.title.as_str(), e.depth, e.chapter))
        .collect();
    // The part goes to its first chapter.
    assert_eq!(
        entries,
        [
            ("Introduction", 0, 0),
            ("Part One", 0, 1),
            ("Chapter 1", 1, 1),
            ("Chapter 2", 1, 2)
        ]
    );
}
