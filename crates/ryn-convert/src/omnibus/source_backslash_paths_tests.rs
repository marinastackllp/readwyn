use std::io::{Cursor, Read, Write};

use crate::omnibus::{MergeBook, MergeOptions, merge};

const CONTAINER: &str = r#"<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#;

const OPF: &str = r#"<?xml version="1.0" encoding="utf-8"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">zoo</dc:identifier><dc:title>Zoo</dc:title><dc:language>en</dc:language></metadata><manifest><item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/><item id="c1" href="text\c1.xhtml" media-type="application/xhtml+xml"/><item id="pic" href="images\pic.png" media-type="image/png"/><item id="css" href="styles\a.css" media-type="text/css"/></manifest><spine><itemref idref="c1"/></spine></package>"#;

const NAV: &str = r#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><head><title>Contents</title></head><body><nav epub:type="toc"><ol><li><a href="text\c1.xhtml">The zoo</a></li></ol></nav></body></html>"#;

const CHAPTER: &str = r#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>One</title><style>p{background:url(..\images\pic.png)}</style></head><body><p>Zoo text.</p><p><img src="..\images\pic.png" alt=""/></p></body></html>"#;

const SHEET: &str =
    r"p { background: url(..\images\pic.png) } q { background: url('..\images\pic.png') }";

fn book(separator: &str) -> MergeBook {
    let opf = OPF.replace('\\', separator);
    let chapter = CHAPTER.replace('\\', separator);
    let sheet = SHEET.replace('\\', separator);
    let mut picture = Cursor::new(Vec::new());
    image::RgbImage::from_pixel(2, 2, image::Rgb([9, 9, 9]))
        .write_to(&mut picture, image::ImageFormat::Png)
        .unwrap();
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, data) in [
        ("mimetype", "application/epub+zip".as_bytes()),
        ("META-INF/container.xml", CONTAINER.as_bytes()),
        ("content.opf", opf.as_bytes()),
        ("nav.xhtml", NAV.as_bytes()),
        (r"text\c1.xhtml", chapter.as_bytes()),
        (r"images\pic.png", picture.get_ref()),
        (r"styles\a.css", sheet.as_bytes()),
    ] {
        zip.start_file(name, stored).unwrap();
        zip.write_all(data).unwrap();
    }
    MergeBook {
        epub: zip.finish().unwrap().into_inner(),
        title: "Zoo".into(),
        cover: None,
    }
}

#[test]
fn a_merge_keeps_the_chapters_the_contents_and_the_pictures() {
    merge_keeps_the_book(r"\");
}

#[test]
fn a_merge_keeps_the_pictures_of_a_book_that_escapes_its_backslashes() {
    merge_keeps_the_book("%5C");
}

fn merge_keeps_the_book(separator: &str) {
    let books = [book(separator), book(separator)];
    let merged = merge(&books, &MergeOptions::default()).unwrap();

    let mut zip = zip::ZipArchive::new(Cursor::new(merged)).unwrap();
    let names: Vec<String> = zip.file_names().map(str::to_owned).collect();
    let mut read = |name: &str| {
        let mut text = String::new();
        zip.by_name(name)
            .unwrap_or_else(|e| panic!("{name}: {e}: {names:?}"))
            .read_to_string(&mut text)
            .unwrap();
        text
    };
    let chapter = read("book-1/text/c1.xhtml");
    assert!(chapter.contains("Zoo text."), "{chapter}");
    assert!(chapter.contains(r#"src="../images/pic.png""#), "{chapter}");
    assert!(chapter.contains("url(../images/pic.png)"), "{chapter}");
    let sheet = read("book-1/styles/a.css");
    assert_eq!(
        sheet,
        "p { background: url(../images/pic.png) } q { background: url('../images/pic.png') }"
    );
    let nav = read("nav.xhtml");
    assert!(nav.contains(r#"href="book-1/text/c1.xhtml""#), "{nav}");
    assert!(
        names.iter().any(|n| n == "book-1/images/pic.png"),
        "{names:?}"
    );
}
