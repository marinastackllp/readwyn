//! The KEPUB of a hostile EPUB holds no script, no event attribute, no form or frame, and
//! no URL that leaves the book.

use super::*;
use ryn_formats::BookText;

const CHAPTER: &str = "<?xml version=\"1.0\" encoding=\"utf-8\"?><html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:svg=\"http://www.w3.org/2000/svg\"><head><title>T</title><script>document.title = \"ZOO-RAN\";</script><base href=\"https://zoo.invalid/\"/></head><body onload=\"x()\"><p onclick=\"x()\">Visible one.</p><svg:svg><svg:script><![CDATA[ alert(\"ZOO-RAN\"); ]]></svg:script></svg:svg><form action=\"https://zoo.invalid/post\"><button>Send</button></form><iframe src=\"https://zoo.invalid/frame\"></iframe><p><a href=\"javascript:alert(1)\">Visible two.</a></p></body></html>";

const SVG: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\"><script>alert(\"ZOO-RAN\")</script><image href=\"../../../etc/passwd\"/><rect width=\"1\" height=\"1\"/></svg>";

const CSS: &str = "@import url(https://zoo.invalid/a.css);\np { color: red; }\n";

fn epub() -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default();
    for (name, data) in [
        ("mimetype", "application/epub+zip"),
        (
            "META-INF/container.xml",
            "<?xml version=\"1.0\"?><container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\"><rootfiles><rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>",
        ),
        (
            "OEBPS/content.opf",
            "<?xml version=\"1.0\"?><package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"uid\"><metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:identifier id=\"uid\">urn:uuid:1</dc:identifier><dc:title>T</dc:title><dc:language>en</dc:language></metadata><manifest><item id=\"c1\" href=\"text/ch1.xhtml\" media-type=\"application/xhtml+xml\"/><item id=\"pic\" href=\"images/pic.svg\" media-type=\"image/svg+xml\"/><item id=\"css\" href=\"styles/a.css\" media-type=\"text/css\"/></manifest><spine><itemref idref=\"c1\"/></spine></package>",
        ),
        ("OEBPS/text/ch1.xhtml", CHAPTER),
        ("OEBPS/images/pic.svg", SVG),
        ("OEBPS/styles/a.css", CSS),
    ] {
        zip.start_file(name, options).unwrap();
        zip.write_all(data.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn entry(archive: &mut zip::ZipArchive<Cursor<Vec<u8>>>, name: &str) -> String {
    let mut out = String::new();
    archive
        .by_name(name)
        .unwrap()
        .read_to_string(&mut out)
        .unwrap();
    out
}

#[test]
fn the_kepub_of_a_hostile_book_runs_nothing_and_loads_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("hostile.epub");
    std::fs::write(&path, epub()).unwrap();
    let bytes = convert(&path).unwrap();
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes.clone())).unwrap();

    let chapter = entry(&mut archive, "OEBPS/text/ch1.xhtml");
    let lower = chapter.to_ascii_lowercase();
    for gone in [
        "<script",
        "svg:script",
        "zoo-ran",
        "onload",
        "onclick",
        "<form",
        "<iframe",
        "<base",
        "zoo.invalid",
        "javascript:",
    ] {
        assert!(!lower.contains(gone), "{gone} in {chapter}");
    }
    assert!(chapter.contains("koboSpan"), "{chapter}");
    assert!(chapter.contains("Visible one.") && chapter.contains("Visible two."));

    let svg = entry(&mut archive, "OEBPS/images/pic.svg");
    assert!(!svg.contains("script") && !svg.contains("passwd"), "{svg}");
    assert!(svg.contains("<rect width=\"1\" height=\"1\"/>"), "{svg}");

    let css = entry(&mut archive, "OEBPS/styles/a.css");
    assert!(!css.contains("zoo.invalid"), "{css}");
    assert!(css.contains("p { color: red; }"), "{css}");

    // The text of the book stays: the chapter of the KEPUB has the text of the EPUB
    // without the script.
    let kepub_path = dir.path().join("hostile.kepub.epub");
    std::fs::write(&kepub_path, &bytes).unwrap();
    let kepub = BookText::open(&kepub_path).unwrap();
    let text = kepub.chapter("OEBPS/text/ch1.xhtml").unwrap().text();
    assert!(
        text.contains("Visible one.") && text.contains("Send") && text.contains("Visible two.")
    );
    assert!(!text.contains("ZOO-RAN"), "{text}");
}

const CONTAINER: &str = "<?xml version=\"1.0\"?><container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\"><rootfiles><rootfile full-path=\"OEBPS/package.xml\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>";

const PACKAGE: &str = "<?xml version=\"1.0\"?><package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"uid\"><metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:identifier id=\"uid\">urn:uuid:1</dc:identifier><dc:title>T</dc:title><dc:language>en</dc:language></metadata><manifest><item id=\"c1\" href=\"ch1.xml\" media-type=\"application/xhtml+xml\"/><item id=\"c2\" href=\"ch2.xht\" media-type=\"application/xhtml+xml\"/><item id=\"c3\" href=\"CH3\" media-type=\"application/xhtml+xml\"/><item id=\"c4\" href=\"ch4.css\" media-type=\"application/xhtml+xml\"/><item id=\"c5\" href=\"text\\ch5\" media-type=\"application/xhtml+xml\"/><item id=\"c6\" href=\"ch6\" media-type=\"application/xhtml+xml\"/><item id=\"pic\" href=\"pic\" media-type=\"image/svg+xml\"/><item id=\"css\" href=\"look\" media-type=\"text/css\"/><item id=\"photo\" href=\"photo\" media-type=\"image/svg+xml\"/><item id=\"far\" href=\"https://zoo.invalid/far.xhtml\" media-type=\"application/xhtml+xml\"/></manifest><spine><itemref idref=\"c1\"/><itemref idref=\"c2\"/><itemref idref=\"c3\"/><itemref idref=\"c4\"/><itemref idref=\"c5\"/><itemref idref=\"c6\"/></spine></package>";

/// A GIF image of 1 x 1 pixels.
const GIF: &[u8] = b"GIF89a\x01\0\x01\0\x80\0\0\0\0\0\xff\xff\xff!\xf9\x04\x01\0\0\0\0,\0\0\0\0\x01\0\x01\0\0\x02\x02D\x01\0;";

/// A JPEG image that ends with a comment that the rules for markup would remove.
fn photo() -> Vec<u8> {
    let mut bytes = ryn_fixtures::books::cover_jpeg([1, 2, 3], [4, 5, 6]);
    bytes.extend_from_slice(b"<!-- <x> -->");
    bytes
}

/// The KEPUB of the EPUB with the entries `files`, as a file in `dir`.
fn kepub_of(dir: &Path, files: &[(&str, &[u8])]) -> std::path::PathBuf {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in files {
        zip.start_file(*name, SimpleFileOptions::default()).unwrap();
        zip.write_all(data).unwrap();
    }
    let path = dir.join("names.epub");
    std::fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();
    let kepub = dir.join("names.kepub.epub");
    std::fs::write(&kepub, convert(&path).unwrap()).unwrap();
    kepub
}

/// The KEPUB of a book whose manifest gives the media types that the names of its files
/// do not show.
fn kepub_of_other_names(dir: &Path) -> std::path::PathBuf {
    kepub_of(
        dir,
        &[
            ("META-INF/container.xml", CONTAINER.as_bytes()),
            ("OEBPS/package.xml", PACKAGE.as_bytes()),
            ("OEBPS/ch1.xml", CHAPTER.as_bytes()),
            ("OEBPS/ch2.xht", CHAPTER.as_bytes()),
            ("OEBPS/ch3", CHAPTER.as_bytes()),
            ("OEBPS/ch4.css", CHAPTER.as_bytes()),
            ("OEBPS/text\\ch5", CHAPTER.as_bytes()),
            ("OEBPS/ch6", &[GIF, CHAPTER.as_bytes()].concat()),
            ("OEBPS/pic", SVG.as_bytes()),
            ("OEBPS/look", CSS.as_bytes()),
            ("OEBPS/photo", &photo()),
        ],
    )
}

/// A package whose one chapter is the file `href`.
fn package_of(href: &str) -> String {
    format!(
        "<?xml version=\"1.0\"?><package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\"><metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:title>T</dc:title></metadata><manifest><item id=\"c1\" href=\"{href}\" media-type=\"application/xhtml+xml\"/></manifest><spine><itemref idref=\"c1\"/></spine></package>"
    )
}

/// Asserts that each chapter that the package of `kepub` names runs nothing, loads
/// nothing, and has spans.
fn assert_clean_chapters(kepub: &Path) {
    let mut book = ryn_formats::Epub::open(kepub).unwrap();
    let chapters = book.spine_documents();
    assert!(!chapters.is_empty());
    for name in chapters {
        let chapter = String::from_utf8(book.read_entry(&name).unwrap().unwrap()).unwrap();
        for gone in ["ZOO-RAN", "zoo.invalid", "onload", "<form"] {
            assert!(!chapter.contains(gone), "{gone} in {name}: {chapter}");
        }
        assert!(chapter.contains("id=\"kobo.1.1\""), "{name}: {chapter}");
    }
}

#[test]
fn a_chapter_whose_name_hides_a_letter_gets_the_rules_of_its_clean_name() {
    for (entry, href) in [
        ("OEBPS/ch1.xht\u{200B}ml", "ch1.xhtml"),
        ("OEBPS/ch\u{200B}1", "ch1"),
    ] {
        let dir = tempfile::tempdir().unwrap();
        assert_clean_chapters(&kepub_of(
            dir.path(),
            &[
                ("META-INF/container.xml", CONTAINER.as_bytes()),
                ("OEBPS/package.xml", package_of(href).as_bytes()),
                (entry, CHAPTER.as_bytes()),
            ],
        ));
    }
}

#[test]
fn the_rules_follow_the_package_that_the_kepub_names() {
    let (seen, other) = (package_of("ch1"), package_of("other.xhtml"));
    let books: [&[(&str, &[u8])]; 3] = [
        // The EPUB has no container under the name that a reader looks for.
        &[
            ("META-INF\\container.xml", CONTAINER.as_bytes()),
            ("a.opf", other.as_bytes()),
            ("OEBPS/package.xml", seen.as_bytes()),
        ],
        // Two entries get the path of the package, and the first one counts.
        &[
            ("META-INF/container.xml", CONTAINER.as_bytes()),
            ("OEBPS\\package.xml", seen.as_bytes()),
            ("OEBPS/package.xml", other.as_bytes()),
        ],
        // Only the clean name of the package is the one of the container.
        &[
            ("META-INF/container.xml", CONTAINER.as_bytes()),
            ("OEBPS/pack\u{200B}age.xml", seen.as_bytes()),
        ],
    ];
    for files in books {
        let dir = tempfile::tempdir().unwrap();
        let mut files = files.to_vec();
        files.push(("OEBPS/ch1", CHAPTER.as_bytes()));
        assert_clean_chapters(&kepub_of(dir.path(), &files));
    }
}

#[test]
fn a_chapter_under_any_name_runs_nothing_and_has_spans() {
    let dir = tempfile::tempdir().unwrap();
    let kepub = BookText::open(&kepub_of_other_names(dir.path())).unwrap();
    let mut archive = zip::ZipArchive::new(Cursor::new(
        std::fs::read(dir.path().join("names.kepub.epub")).unwrap(),
    ))
    .unwrap();
    for name in [
        "OEBPS/ch1.xml",
        "OEBPS/ch2.xht",
        "OEBPS/ch3",
        "OEBPS/ch4.css",
        "OEBPS/text/ch5",
    ] {
        let chapter = entry(&mut archive, name);
        for gone in ["ZOO-RAN", "zoo.invalid", "onload", "<form"] {
            assert!(!chapter.contains(gone), "{gone} in {name}: {chapter}");
        }
        assert!(
            kepub.chapter(name).unwrap().element("kobo.1.1").is_some(),
            "{name}: {chapter}"
        );
    }
}

#[test]
fn a_picture_a_style_sheet_and_a_package_under_any_name_load_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let kepub = kepub_of_other_names(dir.path());
    let mut archive = zip::ZipArchive::new(Cursor::new(std::fs::read(kepub).unwrap())).unwrap();
    let pic = entry(&mut archive, "OEBPS/pic");
    assert!(!pic.contains("script") && !pic.contains("passwd"), "{pic}");
    let css = entry(&mut archive, "OEBPS/look");
    assert!(!css.contains("zoo.invalid"), "{css}");
    let package = entry(&mut archive, "OEBPS/package.xml");
    assert!(!package.contains("zoo.invalid"), "{package}");
}

#[test]
fn an_image_that_the_manifest_calls_markup_keeps_its_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let kepub = kepub_of_other_names(dir.path());
    let mut archive = zip::ZipArchive::new(Cursor::new(std::fs::read(kepub).unwrap())).unwrap();
    let mut bytes = Vec::new();
    archive
        .by_name("OEBPS/photo")
        .unwrap()
        .read_to_end(&mut bytes)
        .unwrap();
    assert_eq!(bytes, photo());
}

#[test]
fn a_chapter_that_starts_with_an_image_runs_nothing() {
    assert_eq!(ryn_formats::checked_image_extension(GIF), Some("gif"));
    let dir = tempfile::tempdir().unwrap();
    let kepub = kepub_of_other_names(dir.path());
    let mut archive = zip::ZipArchive::new(Cursor::new(std::fs::read(kepub).unwrap())).unwrap();
    let mut bytes = Vec::new();
    archive
        .by_name("OEBPS/ch6")
        .unwrap()
        .read_to_end(&mut bytes)
        .unwrap();
    let chapter = String::from_utf8_lossy(&bytes);
    for gone in ["ZOO-RAN", "zoo.invalid", "onload", "<form"] {
        assert!(!chapter.contains(gone), "{gone} in {chapter}");
    }
}

#[test]
fn a_file_gets_the_rules_whatever_the_manifest_can_say_of_it() {
    let long = format!("{}ch3", "d/".repeat(600));
    let items = [
        ("ch1.opf", "application/xhtml+xml"),
        (&format!("{}ch2", "./".repeat(600)), "application/xhtml+xml"),
        (&long, "application/xhtml+xml"),
        ("look.opf", "text/css"),
        ("look.txt", "text/plain"),
        ("no type", ""),
        ("another type", "application/octet-stream"),
    ]
    .map(|(href, media_type)| {
        format!("<item id=\"i{href}\" href=\"{href}\" media-type=\"{media_type}\"/>")
    })
    .concat();
    let package = package_of("ch0").replace("<manifest>", &format!("<manifest>{items}"));
    let long = format!("OEBPS/{long}");
    let page = CHAPTER.as_bytes();
    let dir = tempfile::tempdir().unwrap();
    let kepub = kepub_of(
        dir.path(),
        &[
            ("META-INF/container.xml", CONTAINER.as_bytes()),
            ("OEBPS/package.xml", package.as_bytes()),
            ("OEBPS/ch0", page),
            ("OEBPS/ch1.opf", page),
            ("OEBPS/ch2", page),
            (&long, page),
            ("OEBPS/unlisted page", page),
            ("OEBPS/no type", page),
            ("OEBPS/another type", page),
            ("OEBPS/look.opf", CSS.as_bytes()),
            ("OEBPS/look.txt", CSS.as_bytes()),
            ("OEBPS/unlisted look", CSS.as_bytes()),
        ],
    );
    assert_clean_chapters(&kepub);
    let mut archive = zip::ZipArchive::new(Cursor::new(std::fs::read(kepub).unwrap())).unwrap();
    for name in ["OEBPS/ch1.opf", "OEBPS/ch2", &long] {
        let chapter = entry(&mut archive, name);
        assert!(chapter.contains("id=\"kobo.1.1\""), "{name}: {chapter}");
    }
    let names: Vec<String> = archive.file_names().map(str::to_owned).collect();
    assert_eq!(names.len(), 13, "{names:?}");
    for name in names {
        let text = entry(&mut archive, &name);
        for gone in ["ZOO-RAN", "zoo.invalid", "onload", "<form"] {
            assert!(!text.contains(gone), "{gone} in {name}: {text}");
        }
    }
}

#[test]
fn an_office_file_of_a_book_keeps_its_bytes() {
    let office = b"PK\x03\x04\x14\0\x06\0\x08\0\0\0\xe9<!-- <x> --> url(https://a.invalid/b)";
    let media_type = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";
    let package = package_of("ch0").replace(
        "<manifest>",
        &format!("<manifest><item id=\"d\" href=\"task.docx\" media-type=\"{media_type}\"/>"),
    );
    let dir = tempfile::tempdir().unwrap();
    let kepub = kepub_of(
        dir.path(),
        &[
            ("META-INF/container.xml", CONTAINER.as_bytes()),
            ("OEBPS/package.xml", package.as_bytes()),
            ("OEBPS/ch0", CHAPTER.as_bytes()),
            ("OEBPS/task.docx", office),
        ],
    );
    let mut book = ryn_formats::Epub::open(&kepub).unwrap();
    assert_eq!(book.read_entry("OEBPS/task.docx").unwrap().unwrap(), office);
}

#[test]
fn an_obfuscated_font_of_a_book_keeps_its_bytes() {
    let font = ryn_fixtures::books::obfuscated_font();
    let package = package_of("ch0").replace(
        "<manifest>",
        "<manifest><item id=\"f\" href=\"a.ttf\" media-type=\"application/vnd.ms-opentype\"/>",
    );
    let dir = tempfile::tempdir().unwrap();
    let kepub = kepub_of(
        dir.path(),
        &[
            ("META-INF/container.xml", CONTAINER.as_bytes()),
            ("OEBPS/package.xml", package.as_bytes()),
            ("OEBPS/ch0", CHAPTER.as_bytes()),
            ("OEBPS/a.ttf", &font),
            ("OEBPS/unlisted.ttf", &font),
        ],
    );
    let mut book = ryn_formats::Epub::open(&kepub).unwrap();
    for name in ["OEBPS/a.ttf", "OEBPS/unlisted.ttf"] {
        assert!(book.read_entry(name).unwrap().unwrap() == font, "{name}");
    }
}

#[test]
fn a_changed_file_in_another_encoding_names_utf_8() {
    let page = b"<?xml version=\"1.0\" encoding=\"windows-1251\"?><html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>T</title></head><body onload=\"x()\"><p>\xCF\xF0\xE8\xE2\xE5\xF2</p></body></html>";
    let package = package_of("ch0").replace(
        "<?xml version=\"1.0\"?>",
        "<?xml version=\"1.0\" encoding=\"iso-8859-1\"?>",
    );
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("old.epub");
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in [
        ("META-INF/container.xml", CONTAINER.as_bytes()),
        ("OEBPS/package.xml", package.as_bytes()),
        ("OEBPS/ch0", page),
    ] {
        zip.start_file(name, SimpleFileOptions::default()).unwrap();
        zip.write_all(data).unwrap();
    }
    std::fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();
    let details = PackageDetails {
        title: "Café".into(),
        ..PackageDetails::default()
    };
    let kepub = device_book(&path, true, &details).unwrap();
    let mut archive = zip::ZipArchive::new(Cursor::new(kepub)).unwrap();
    for (name, text) in [("OEBPS/ch0", "Привет"), ("OEBPS/package.xml", "Café")] {
        let file = entry(&mut archive, name);
        assert!(file.contains(text), "{name}: {file}");
        assert!(
            file.starts_with("<?xml version=\"1.0\" encoding=\"utf-8\"?>"),
            "{name}: {file}"
        );
    }
}
