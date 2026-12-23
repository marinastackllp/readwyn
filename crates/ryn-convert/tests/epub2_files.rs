//! An EPUB 2 converts to an EPUB 3 with each chapter and each image of its archive,
//! also when a file is outside the folder of the package file, and when the package file
//! forgot to list an image.

use std::collections::BTreeMap;
use std::io::{Cursor, Read, Write};

use ryn_convert::inspect;

/// A PNG of 1 × 1 pixel.
const PNG: &[u8] = &[
    0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0x0D, b'I', b'H', b'D', b'R', 0, 0, 0,
    1, 0, 0, 0, 1, 8, 6, 0, 0, 0, 0x1F, 0x15, 0xC4, 0x89, 0, 0, 0, 0x0D, b'I', b'D', b'A', b'T',
    0x78, 0x9C, 0x63, 0xF8, 0xCF, 0xC0, 0xF0, 0x1F, 0, 0x05, 0x00, 0x01, 0xFF, 0x89, 0x99, 0x3D,
    0x1D, 0, 0, 0, 0, b'I', b'E', b'N', b'D', 0xAE, 0x42, 0x60, 0x82,
];

fn xhtml(title: &str, body: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html PUBLIC \"-//W3C//DTD XHTML 1.1//EN\" \"http://www.w3.org/TR/xhtml11/DTD/xhtml11.dtd\">\n<html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>{title}</title></head><body>{body}</body></html>"
    )
}

/// A valid EPUB 2: the package document in `OEBPS/`, the first chapter next to it, the
/// second chapter in `Text/` and the image in `Images/`, both at the root of the archive.
fn epub2_with_sibling_folders() -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let deflated = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    zip.start_file("mimetype", stored).unwrap();
    zip.write_all(b"application/epub+zip").unwrap();
    zip.start_file("META-INF/container.xml", deflated).unwrap();
    zip.write_all(
        br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
    )
    .unwrap();
    zip.start_file("OEBPS/content.opf", deflated).unwrap();
    zip.write_all(
        br#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="BookId">
<metadata xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:opf="http://www.idpf.org/2007/opf">
<dc:identifier id="BookId">urn:uuid:0b6c6a52-3f0e-4c1e-9d55-0c1d2e3f4a5b</dc:identifier>
<dc:title>Sibling Folders</dc:title>
<dc:creator opf:role="aut">Ann Author</dc:creator>
<dc:language>en</dc:language>
</metadata>
<manifest>
<item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>
<item id="ch1" href="ch1.xhtml" media-type="application/xhtml+xml"/>
<item id="ch2" href="../Text/ch2.xhtml" media-type="application/xhtml+xml"/>
<item id="pic" href="../Images/pic.png" media-type="image/png"/>
</manifest>
<spine toc="ncx">
<itemref idref="ch1"/>
<itemref idref="ch2"/>
</spine>
</package>"#,
    )
    .unwrap();
    zip.start_file("OEBPS/toc.ncx", deflated).unwrap();
    zip.write_all(
        br#"<?xml version="1.0" encoding="utf-8"?>
<ncx xmlns="http://www.daisy.org/z3986/2005/ncx/" version="2005-1">
<head><meta name="dtb:uid" content="urn:uuid:0b6c6a52-3f0e-4c1e-9d55-0c1d2e3f4a5b"/></head>
<docTitle><text>Sibling Folders</text></docTitle>
<navMap>
<navPoint id="n1" playOrder="1"><navLabel><text>One</text></navLabel><content src="ch1.xhtml"/></navPoint>
<navPoint id="n2" playOrder="2"><navLabel><text>Two</text></navLabel><content src="../Text/ch2.xhtml"/></navPoint>
</navMap>
</ncx>"#,
    )
    .unwrap();
    zip.start_file("OEBPS/ch1.xhtml", deflated).unwrap();
    zip.write_all(
        xhtml(
            "One",
            "<h1>Chapter One</h1><p>Alpha words here.</p><p><img src=\"../Images/pic.png\" alt=\"\"/></p>",
        )
        .as_bytes(),
    )
    .unwrap();
    zip.start_file("Text/ch2.xhtml", deflated).unwrap();
    zip.write_all(
        xhtml(
            "Two",
            "<h1>Chapter Two</h1><p>Beta words in the second chapter.</p>",
        )
        .as_bytes(),
    )
    .unwrap();
    zip.start_file("Images/pic.png", stored).unwrap();
    zip.write_all(PNG).unwrap();
    zip.finish().unwrap().into_inner()
}

#[test]
fn chapters_and_images_outside_the_folder_of_the_package_file_stay_in_the_converted_epub() {
    let source = epub2_with_sibling_folders();
    let original = inspect::original(&source).unwrap();
    // The original, as Readwyn reads it, has both chapters and the image.
    assert!(original.text.contains("Alpha"), "{}", original.text);
    assert!(original.text.contains("Beta"), "{}", original.text);
    assert_eq!(original.images, vec![PNG.to_vec()]);

    let conversion = ryn_convert::convert(&source).unwrap();
    let converted = inspect::epub_structure(&conversion.epub)
        .unwrap()
        .inspection;
    // The chapter next to the package document converts.
    assert!(converted.text.contains("Alpha"), "{}", converted.text);

    let mut names: Vec<String> = Vec::new();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(conversion.epub.clone())).unwrap();
    for i in 0..zip.len() {
        names.push(zip.by_index(i).unwrap().name().to_owned());
    }
    assert!(
        converted.text.contains("Beta"),
        "the converted EPUB 3 lost the chapter `Text/ch2.xhtml` of the EPUB 2 \
         (no character is lost). Converted text: {:?}. ZIP entries of the converted EPUB 3: {names:?}",
        converted.text
    );
    assert_eq!(
        converted.images, original.images,
        "the converted EPUB 3 lost the image `Images/pic.png` of the EPUB 2 \
         (each image is in the converted EPUB 3). ZIP entries of the converted EPUB 3: {names:?}"
    );
    assert_eq!(converted.text, original.text);
}

const CONTAINER: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
<rootfiles>
<rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
</rootfiles>
</container>
"#;

// The manifest of the second book lists the chapter and the NCX, not the image of the
// chapter.
const OPF: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="bookid">
<metadata xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:opf="http://www.idpf.org/2007/opf">
<dc:title>The Island</dc:title>
<dc:creator opf:role="aut">Ann Author</dc:creator>
<dc:language>en</dc:language>
<dc:identifier id="bookid">urn:uuid:0b6f3c2e-5d1a-4a8e-9f00-3c2d1e0f9a71</dc:identifier>
</metadata>
<manifest>
<item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>
<item id="ch1" href="Text/ch1.xhtml" media-type="application/xhtml+xml"/>
</manifest>
<spine toc="ncx">
<itemref idref="ch1"/>
</spine>
</package>
"#;

const NCX: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<ncx xmlns="http://www.daisy.org/z3986/2005/ncx/" version="2005-1">
<head><meta name="dtb:uid" content="urn:uuid:0b6f3c2e-5d1a-4a8e-9f00-3c2d1e0f9a71"/></head>
<docTitle><text>The Island</text></docTitle>
<navMap>
<navPoint id="p1" playOrder="1"><navLabel><text>The Map</text></navLabel><content src="Text/ch1.xhtml"/></navPoint>
</navMap>
</ncx>
"#;

const CHAPTER: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE html PUBLIC "-//W3C//DTD XHTML 1.1//EN" "http://www.w3.org/TR/xhtml11/DTD/xhtml11.dtd">
<html xmlns="http://www.w3.org/1999/xhtml">
<head><title>The Map</title></head>
<body>
<h1>The Map</h1>
<p>The captain unrolled the map of the island on the table.</p>
<p><img src="../Images/map.png" alt="The map of the island"/></p>
<p>Nobody spoke for a long time.</p>
</body>
</html>
"#;

fn zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in entries {
        let method = if *name == "mimetype" {
            zip::CompressionMethod::Stored
        } else {
            zip::CompressionMethod::Deflated
        };
        let options = zip::write::SimpleFileOptions::default().compression_method(method);
        zip.start_file(*name, options).unwrap();
        zip.write_all(data).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn files(epub: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let mut zip = zip::ZipArchive::new(Cursor::new(epub)).unwrap();
    let mut out = BTreeMap::new();
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).unwrap();
        let mut data = Vec::new();
        f.read_to_end(&mut data).unwrap();
        out.insert(f.name().to_owned(), data);
    }
    out
}

#[test]
fn an_image_that_the_manifest_does_not_list_stays_in_the_converted_epub() {
    let original = zip(&[
        ("mimetype", &b"application/epub+zip"[..]),
        ("META-INF/container.xml", CONTAINER.as_bytes()),
        ("OEBPS/content.opf", OPF.as_bytes()),
        ("OEBPS/toc.ncx", NCX.as_bytes()),
        ("OEBPS/Text/ch1.xhtml", CHAPTER.as_bytes()),
        ("OEBPS/Images/map.png", PNG),
    ]);
    assert!(
        matches!(
            ryn_convert::classify(&original).unwrap(),
            ryn_convert::SourceKind::Epub2(_)
        ),
        "the test book is an EPUB 2 book"
    );

    let converted = ryn_convert::convert(&original).unwrap();
    let out = files(&converted.epub);
    let chapter = String::from_utf8(
        out.get("OEBPS/Text/ch1.xhtml")
            .expect("the chapter keeps its path")
            .clone(),
    )
    .unwrap();

    assert!(
        chapter.contains("<img"),
        "the converted chapter lost the image of the map (the `img` became a `span`):\n{chapter}"
    );
    assert!(
        out.values().any(|data| data == PNG),
        "the converted EPUB 3 does not hold the image file that the original chapter shows; \
         files: {:?}",
        out.keys().collect::<Vec<_>>()
    );
}

#[test]
fn an_svg_image_that_the_manifest_does_not_list_stays_in_the_converted_epub() {
    let chapter = CHAPTER.replace("map.png", "map.svg");
    let convert = |svg: &str| {
        let original = zip(&[
            ("mimetype", &b"application/epub+zip"[..]),
            ("META-INF/container.xml", CONTAINER.as_bytes()),
            ("OEBPS/content.opf", OPF.as_bytes()),
            ("OEBPS/toc.ncx", NCX.as_bytes()),
            ("OEBPS/Text/ch1.xhtml", chapter.as_bytes()),
            ("OEBPS/Images/map.svg", svg.as_bytes()),
        ]);
        let out = files(&ryn_convert::convert(&original).unwrap().epub);
        let text = |name: &str| {
            out.get(name)
                .map(|data| String::from_utf8(data.clone()).unwrap())
        };
        (
            text("OEBPS/Images/map.svg"),
            text("OEBPS/content.opf").unwrap(),
            text("OEBPS/Text/ch1.xhtml").unwrap(),
        )
    };

    let (map, opf, page) = convert(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="4" height="4"><script>run()</script><rect width="4" height="4"/></svg>"#,
    );
    let map = map.expect("the converted EPUB 3 holds the image that the chapter shows");
    assert!(map.contains("<rect"), "{map}");
    assert!(!map.contains("script"), "{map}");
    assert!(opf.contains("image/svg+xml"), "{opf}");
    assert!(page.contains("src=\"../Images/map.svg\""), "{page}");

    let (map, opf, _) = convert("These words are no picture.");
    assert_eq!(map, None);
    assert!(!opf.contains("map.svg"), "{opf}");
}

/// An EPUB 2 with a front and a rear cover image, with the IDs that Sigil writes (the
/// file names): the converted EPUB 3 marks the image that `<meta name="cover">` names,
/// not another image whose path ends with that ID (`rear-cover.jpg` after `cover.jpg`).
/// The Kobo (KEPUB of the converted EPUB 3) and the Kindle (MOBI 6 of the converted EPUB
/// 3) show that cover.
mod cover_of_two_cover_images {
    use std::io::Write;

    use ryn_api::Format;

    // Two images that decode, as a cover must.
    fn front() -> Vec<u8> {
        ryn_fixtures::books::cover_jpeg([200, 40, 40], [120, 20, 20])
    }

    fn rear() -> Vec<u8> {
        ryn_fixtures::books::cover_jpeg([40, 40, 200], [20, 20, 120])
    }

    fn put(zip: &mut zip::ZipWriter<std::io::Cursor<Vec<u8>>>, name: &str, data: &[u8]) {
        let stored = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        zip.start_file(name, stored).unwrap();
        zip.write_all(data).unwrap();
    }

    /// An EPUB 2 as Sigil writes it: the manifest IDs are the file names, and
    /// `<meta name="cover">` names the ID of the cover image.
    fn epub2() -> Vec<u8> {
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        put(&mut zip, "mimetype", b"application/epub+zip");
        put(
            &mut zip,
            "META-INF/container.xml",
            br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
        );
        put(
            &mut zip,
            "OEBPS/content.opf",
            br#"<?xml version="1.0" encoding="utf-8"?>
    <package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="BookId">
    <metadata xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:opf="http://www.idpf.org/2007/opf">
    <dc:identifier id="BookId" opf:scheme="UUID">urn:uuid:0b6f2c1e-3d4a-4b5c-8d6e-7f8091a2b3c4</dc:identifier>
    <dc:title>Two Covers</dc:title>
    <dc:creator opf:role="aut">An Author</dc:creator>
    <dc:language>en</dc:language>
    <meta name="cover" content="cover.jpg"/>
    </metadata>
    <manifest>
    <item id="chapter1.xhtml" href="Text/chapter1.xhtml" media-type="application/xhtml+xml"/>
    <item id="cover.jpg" href="Images/cover.jpg" media-type="image/jpeg"/>
    <item id="rear-cover.jpg" href="Images/rear-cover.jpg" media-type="image/jpeg"/>
    </manifest>
    <spine><itemref idref="chapter1.xhtml"/></spine>
    </package>"#,
        );
        put(
            &mut zip,
            "OEBPS/Text/chapter1.xhtml",
            br#"<?xml version="1.0" encoding="utf-8"?>
    <html xmlns="http://www.w3.org/1999/xhtml"><head><title>One</title></head>
    <body><h1>Chapter One</h1><p>It was a bright cold day in April.</p></body></html>"#,
        );
        put(&mut zip, "OEBPS/Images/cover.jpg", &front());
        put(&mut zip, "OEBPS/Images/rear-cover.jpg", &rear());
        zip.finish().unwrap().into_inner()
    }

    fn name(bytes: Option<&[u8]>) -> &'static str {
        match bytes {
            Some(b) if b == front() => "the front cover",
            Some(b) if b == rear() => "the rear cover",
            Some(_) => "another image",
            None => "no cover",
        }
    }

    #[test]
    fn the_converted_epub3_marks_the_image_that_the_cover_meta_names() {
        let dir = tempfile::tempdir().unwrap();
        let epub = epub2();
        let original = dir.path().join("two-covers.epub");
        std::fs::write(&original, &epub).unwrap();

        // The library reads the front cover from the original EPUB 2.
        let library = ryn_formats::read_metadata(&original, Format::Epub).unwrap();
        assert_eq!(
            name(library.cover.as_ref().map(|c| c.bytes.as_slice())),
            "the front cover",
            "precondition: the library takes the image that <meta name=\"cover\"> names"
        );

        // "Add books" converts the EPUB 2 to EPUB 3; "Send to device" sends the converted
        // EPUB 3 (as a KEPUB to a Kobo).
        let conversion = ryn_convert::convert(&epub).unwrap();
        assert!(matches!(conversion.kind, ryn_convert::SourceKind::Epub2(_)));
        let converted = dir.path().join("converted.epub");
        std::fs::write(&converted, &conversion.epub).unwrap();
        let epub3 = ryn_formats::read_metadata(&converted, Format::Epub).unwrap();
        assert_eq!(
            name(epub3.cover.as_ref().map(|c| c.bytes.as_slice())),
            "the front cover",
            "the converted EPUB 3 marks the wrong image as the cover: the image whose path \
             ends with the cover's ID wins over the image with that ID"
        );

        // "Send to device" for a Kindle writes MOBI 6 from the converted EPUB 3.
        let meta = ryn_convert::MobiMeta {
            title: "Two Covers".into(),
            authors: vec!["An Author".into()],
            ..ryn_convert::MobiMeta::default()
        };
        let mobi = ryn_convert::epub_to_mobi6(&converted, &meta).unwrap();
        let mobi_path = dir.path().join("two-covers.mobi");
        std::fs::write(&mobi_path, &mobi.bytes).unwrap();
        let kindle = ryn_formats::read_metadata(&mobi_path, Format::Mobi).unwrap();
        assert_eq!(
            name(kindle.cover.as_ref().map(|c| c.bytes.as_slice())),
            "the front cover",
            "the MOBI 6 for the Kindle has the wrong cover (EXTH 201)"
        );
    }
}

/// A chapter whose file name holds `#`: the package document of the EPUB 2 names the
/// file `C%23.xhtml`, and the converted EPUB 3 must name it the same way, not with a bare
/// `#`, which every reader reads as the start of a fragment.
mod hash_in_a_file_name {
    use std::io::Write;

    fn zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, data) in files {
            let options = if *name == "mimetype" {
                zip::write::SimpleFileOptions::default()
                    .compression_method(zip::CompressionMethod::Stored)
            } else {
                zip::write::SimpleFileOptions::default()
                    .compression_method(zip::CompressionMethod::Deflated)
            };
            out.start_file(*name, options).expect("a ZIP entry");
            out.write_all(data).expect("ZIP data");
        }
        out.finish().expect("a ZIP archive").into_inner()
    }

    const CONTAINER: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
    <container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
    <rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles>
    </container>"#;

    const OPF: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
    <package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="BookId">
    <metadata xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:opf="http://www.idpf.org/2007/opf">
    <dc:title>Learning C#</dc:title>
    <dc:creator opf:role="aut">Ann Author</dc:creator>
    <dc:language>en</dc:language>
    <dc:identifier id="BookId">urn:uuid:12345678-1234-4234-8234-123456789abc</dc:identifier>
    </metadata>
    <manifest>
    <item id="intro" href="intro.xhtml" media-type="application/xhtml+xml"/>
    <item id="csharp" href="C%23.xhtml" media-type="application/xhtml+xml"/>
    </manifest>
    <spine>
    <itemref idref="intro"/>
    <itemref idref="csharp"/>
    </spine>
    </package>"#;

    fn chapter(text: &str) -> String {
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE html PUBLIC \"-//W3C//DTD XHTML 1.1//EN\" \"http://www.w3.org/TR/xhtml11/DTD/xhtml11.dtd\">\n<html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>Chapter</title></head><body><p>{text}</p></body></html>"
        )
    }

    #[test]
    fn a_chapter_whose_file_name_has_a_hash_stays_in_the_converted_epub() {
        let intro = chapter("The introduction of the book.");
        let csharp = chapter("Generics in the language with the sharp sign.");
        let epub2 = zip_of(&[
            ("mimetype", b"application/epub+zip"),
            ("META-INF/container.xml", CONTAINER.as_bytes()),
            ("OEBPS/content.opf", OPF.as_bytes()),
            ("OEBPS/intro.xhtml", intro.as_bytes()),
            ("OEBPS/C#.xhtml", csharp.as_bytes()),
        ]);

        // The source EPUB 2 holds both chapters: Readwyn's reader finds both.
        let dir = tempfile::tempdir().expect("a temporary folder");
        let source = dir.path().join("source.epub");
        std::fs::write(&source, &epub2).expect("the source EPUB");
        let source_book = ryn_formats::BookText::open(&source).expect("the source opens");
        let source_text: Vec<String> = source_book
            .spine()
            .iter()
            .map(|p| source_book.chapter(p).map(|c| c.text()).unwrap_or_default())
            .collect();
        assert!(
            source_text.iter().any(|t| t.contains("sharp sign")),
            "the source EPUB 2 must hold the chapter: {source_text:?}"
        );

        // The converted EPUB 3, which the reader opens for an EPUB 2 book.
        let conversion = ryn_convert::convert(&epub2).expect("the EPUB 2 converts");
        let converted = dir.path().join("converted.epub");
        std::fs::write(&converted, &conversion.epub).expect("the converted EPUB");
        let book = ryn_formats::BookText::open(&converted).expect("the converted EPUB opens");
        let texts: Vec<(String, String)> = book
            .spine()
            .iter()
            .map(|p| {
                (
                    p.clone(),
                    book.chapter(p).map(|c| c.text()).unwrap_or_default(),
                )
            })
            .collect();
        assert!(
            texts.iter().any(|(_, t)| t.contains("sharp sign")),
            "the converted EPUB 3 lost the chapter `C#.xhtml`: its manifest names the file with a \
             bare `#`, so the reader reads another path. Spine and texts: {texts:?}"
        );
    }
}

/// The CSS of a `style` element keeps its child selector (`>`) as it is, so the reader
/// reads the rule as the source book has it, and not as a rule for every `p`.
mod child_selector_in_a_style_element {
    use std::io::Write;

    use ryn_api::{Inline, RenderBlock};

    fn put(zip: &mut zip::ZipWriter<std::io::Cursor<Vec<u8>>>, name: &str, data: &[u8]) {
        let stored = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        zip.start_file(name, stored).unwrap();
        zip.write_all(data).unwrap();
    }

    /// An EPUB 2 whose chapter has its CSS in a `style` element, with a child selector.
    fn epub2() -> Vec<u8> {
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        put(&mut zip, "mimetype", b"application/epub+zip");
        put(
            &mut zip,
            "META-INF/container.xml",
            br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
        );
        put(
            &mut zip,
            "OEBPS/content.opf",
            br#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="BookId">
<metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
<dc:identifier id="BookId">urn:uuid:7a1c3e55-2b9d-4f0a-9c3e-5d6f7a8b9c0d</dc:identifier>
<dc:title>Workbook</dc:title>
<dc:language>en</dc:language>
</metadata>
<manifest>
<item id="ch1" href="chapter1.xhtml" media-type="application/xhtml+xml"/>
</manifest>
<spine><itemref idref="ch1"/></spine>
</package>"#,
        );
        put(
            &mut zip,
            "OEBPS/chapter1.xhtml",
            br#"<?xml version="1.0" encoding="utf-8"?>
<html xmlns="http://www.w3.org/1999/xhtml"><head><title>One</title>
<style type="text/css">
div.answers > p { display: none; }
</style>
</head>
<body>
<h1>Chapter One</h1>
<p>It was a bright cold day in April.</p>
<p>The clocks were striking thirteen.</p>
<div class="answers"><p>Answer: thirteen.</p></div>
</body></html>"#,
        );
        zip.finish().unwrap().into_inner()
    }

    fn visible_text(blocks: &[RenderBlock]) -> String {
        let mut out = String::new();
        for block in blocks {
            if let RenderBlock::Text(text) = block {
                for inline in &text.inlines {
                    if let Inline::Text(run) = inline {
                        out.push_str(&run.text);
                    }
                }
                out.push('\n');
            }
        }
        out
    }

    #[test]
    fn a_child_selector_of_a_style_element_hides_no_other_text_in_the_reader() {
        let dir = tempfile::tempdir().unwrap();
        let conversion = ryn_convert::convert(&epub2()).unwrap();
        assert!(matches!(conversion.kind, ryn_convert::SourceKind::Epub2(_)));
        // The reader opens the converted EPUB 3 of the file group.
        let converted = dir.path().join("converted.epub");
        std::fs::write(&converted, &conversion.epub).unwrap();
        let doc = ryn_reader::ReaderDoc::open(&converted, &dir.path().join("images")).unwrap();
        let index = doc
            .chapters()
            .iter()
            .position(|c| c.ends_with("chapter1.xhtml"))
            .expect("the chapter is in the spine");
        let chapter = doc.chapter(index).unwrap();
        let text = visible_text(&chapter.blocks);
        assert!(
            text.contains("It was a bright cold day in April.")
                && text.contains("The clocks were striking thirteen."),
            "the rule `div.answers > p {{ display: none }}` of the chapter's style element \
             hides every paragraph of the converted chapter: the converter writes `>` as \
             `&gt;`, and the reader cuts the selector at its `;`. The reader shows only:\n{text}"
        );
    }
}

/// An EPUB 2 whose picture has a `:` in its file name (`Plate 1: The Island.png`, named
/// `Plate%201%3A%20The%20Island.png` in the package and the chapter) keeps the picture in
/// the reader after the conversion to EPUB 3.
///
/// The converter writes each path with `percent::encode_file_path`, which encodes `:`. A
/// reference `src="Plate%201:%20The%20Island.png"` would read as a URL with a scheme, and
/// Readwyn's reader (`leaves_the_book`) would not look for the file in the book.
mod colon_in_a_file_name {

    use std::io::Write;

    use ryn_api::RenderBlock;

    /// A PNG of 1 × 1 pixel.
    const PNG: &[u8] = &[
        0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0x0D, b'I', b'H', b'D', b'R', 0,
        0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0, 0x1F, 0x15, 0xC4, 0x89, 0, 0, 0, 0x0D, b'I', b'D',
        b'A', b'T', 0x78, 0x9C, 0x63, 0xF8, 0xCF, 0xC0, 0xF0, 0x1F, 0, 0x05, 0x00, 0x01, 0xFF,
        0x89, 0x99, 0x3D, 0x1D, 0, 0, 0, 0, b'I', b'E', b'N', b'D', 0xAE, 0x42, 0x60, 0x82,
    ];

    const CONTAINER: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
<rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles>
</container>"#;

    const OPF: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="2.0" unique-identifier="BookId">
<metadata xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:opf="http://www.idpf.org/2007/opf">
<dc:title>The Island</dc:title>
<dc:creator opf:role="aut">Ann Author</dc:creator>
<dc:language>en</dc:language>
<dc:identifier id="BookId">urn:uuid:5a0c1d2e-3f40-4b5c-8d6e-7f8091a2b3c4</dc:identifier>
</metadata>
<manifest>
<item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>
<item id="ch1" href="ch1.xhtml" media-type="application/xhtml+xml"/>
<item id="plate1" href="Plate%201%3A%20The%20Island.png" media-type="image/png"/>
</manifest>
<spine toc="ncx">
<itemref idref="ch1"/>
</spine>
</package>"#;

    const NCX: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<ncx xmlns="http://www.daisy.org/z3986/2005/ncx/" version="2005-1">
<head><meta name="dtb:uid" content="urn:uuid:5a0c1d2e-3f40-4b5c-8d6e-7f8091a2b3c4"/></head>
<docTitle><text>The Island</text></docTitle>
<navMap>
<navPoint id="p1" playOrder="1"><navLabel><text>The Map</text></navLabel><content src="ch1.xhtml"/></navPoint>
</navMap>
</ncx>"#;

    const CHAPTER: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE html PUBLIC "-//W3C//DTD XHTML 1.1//EN" "http://www.w3.org/TR/xhtml11/DTD/xhtml11.dtd">
<html xmlns="http://www.w3.org/1999/xhtml">
<head><title>The Map</title></head>
<body>
<h1>The Map</h1>
<p>The captain unrolled the map of the island on the table.</p>
<div><img src="Plate%201%3A%20The%20Island.png" alt="Plate 1: the map of the island"/></div>
<p>Nobody spoke for a long time.</p>
</body>
</html>"#;

    fn zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, data) in files {
            let method = if *name == "mimetype" {
                zip::CompressionMethod::Stored
            } else {
                zip::CompressionMethod::Deflated
            };
            let options = zip::write::SimpleFileOptions::default().compression_method(method);
            out.start_file(*name, options).expect("a ZIP entry");
            out.write_all(data).expect("ZIP data");
        }
        out.finish().expect("a ZIP archive").into_inner()
    }

    /// The number of pictures that Readwyn's reader shows in the chapter `ch1.xhtml`.
    fn pictures_in_reader(epub: &[u8]) -> usize {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let path = dir.path().join("book.epub");
        std::fs::write(&path, epub).expect("the EPUB file");
        let doc = ryn_reader::ReaderDoc::open(&path, &dir.path().join("images"))
            .expect("the reader opens the EPUB");
        let index = doc
            .chapters()
            .iter()
            .position(|c| c.ends_with("ch1.xhtml"))
            .expect("the chapter is in the spine");
        let chapter = doc.chapter(index).expect("the chapter renders");
        chapter
            .blocks
            .iter()
            .filter(|b| matches!(b, RenderBlock::Image(_)))
            .count()
    }

    #[test]
    fn a_picture_whose_file_name_has_a_colon_stays_in_the_converted_book() {
        let epub2 = zip_of(&[
            ("mimetype", b"application/epub+zip"),
            ("META-INF/container.xml", CONTAINER.as_bytes()),
            ("OEBPS/content.opf", OPF.as_bytes()),
            ("OEBPS/toc.ncx", NCX.as_bytes()),
            ("OEBPS/ch1.xhtml", CHAPTER.as_bytes()),
            ("OEBPS/Plate 1: The Island.png", PNG),
        ]);
        assert_eq!(
            pictures_in_reader(&epub2),
            1,
            "precondition: Readwyn's reader shows the picture of the source EPUB 2"
        );

        // "Add books" converts the EPUB 2; the reader opens the converted EPUB 3
        // (`BookDetail::reading_epub`).
        let conversion = ryn_convert::convert(&epub2).expect("the EPUB 2 converts");
        assert!(matches!(conversion.kind, ryn_convert::SourceKind::Epub2(_)));
        assert_eq!(
            pictures_in_reader(&conversion.epub),
            1,
            "the converted EPUB 3 loses the picture `Plate 1: The Island.png` in the reader: the \
         converter writes the reference as `Plate%201:%20The%20Island.png` (it encodes `#` and \
         `?`, not `:`), and a first segment with `:` reads as a URL scheme, so the reader does \
         not look for the file in the book"
        );
    }
}
