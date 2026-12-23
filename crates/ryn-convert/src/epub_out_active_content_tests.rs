//! Each book that `Package::write` writes goes through the rules of
//! `ryn_formats::safe_markup`.

use super::*;

const SAFE: &str = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>S</title><link rel=\"stylesheet\" href=\"../styles/a.css\"/></head><body><p>Safe <a href=\"c1.xhtml\">text</a>.</p></body></html>";

fn item(id: &str, href: &str, media_type: &str, data: &str) -> Item {
    Item {
        id: id.into(),
        href: href.into(),
        media_type: media_type.into(),
        properties: vec!["scripted".into(), "remote-resources".into()],
        fallback: None,
        data: data.as_bytes().to_vec(),
    }
}

fn entry(zip: &mut zip::ZipArchive<std::io::Cursor<Vec<u8>>>, name: &str) -> String {
    let mut out = String::new();
    std::io::Read::read_to_string(&mut zip.by_name(name).unwrap(), &mut out).unwrap();
    out
}

#[test]
fn a_written_book_holds_no_script_and_no_remote_resource() {
    let mut safe = item("c2", "text/c2.xhtml", "application/xhtml+xml", SAFE);
    safe.properties.clear();
    let package = Package {
        dir: "OEBPS/".into(),
        opf_name: "content.opf".into(),
        items: vec![
            item(
                "c1",
                "text/c1.xhtml",
                "application/xhtml+xml",
                "<html><head><script>alert('ZOO-RAN')</script></head><body onload=\"x()\"><p onclick=\"x()\">Text</p><iframe src=\"https://zoo.invalid/f\"></iframe><img src=\"https://zoo.invalid/a.png\" alt=\"\"/><a href=\"javascript:alert(1)\">link</a></body></html>",
            ),
            safe,
            item(
                "pic",
                "images/p.svg",
                "image/svg+xml",
                "<svg xmlns=\"http://www.w3.org/2000/svg\"><script>alert('ZOO-RAN')</script><image href=\"https://zoo.invalid/a.png\"/></svg>",
            ),
            item(
                "css",
                "styles/a.css",
                "text/css",
                "@import url(https://zoo.invalid/a.css);\np { background: url(file:///etc/passwd); }\n",
            ),
        ],
        spine: vec![
            SpineRef {
                idref: "c1".into(),
                linear: true,
                properties: None,
            },
            SpineRef {
                idref: "c2".into(),
                linear: true,
                properties: None,
            },
        ],
        ..Package::default()
    };
    let bytes = package.write().unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    for name in [
        "OEBPS/text/c1.xhtml",
        "OEBPS/images/p.svg",
        "OEBPS/styles/a.css",
    ] {
        let text = entry(&mut zip, name);
        for gone in [
            "script",
            "ZOO-RAN",
            "onload",
            "onclick",
            "<iframe",
            "zoo.invalid",
            "javascript:",
            "file:",
        ] {
            assert!(!text.contains(gone), "{gone} in {name}: {text}");
        }
    }
    assert!(entry(&mut zip, "OEBPS/text/c1.xhtml").contains("<p>Text</p>"));
    // A document that the rules do not change keeps its bytes.
    assert_eq!(entry(&mut zip, "OEBPS/text/c2.xhtml"), SAFE);
    let opf = entry(&mut zip, "OEBPS/content.opf");
    assert!(!opf.contains("scripted"), "{opf}");
    assert!(!opf.contains("remote-resources"), "{opf}");
}

/// The file `OEBPS/look.css` of a written book whose manifest calls it a chapter.
fn chapter_named_as_a_style_sheet(data: &str) -> String {
    let package = Package {
        dir: "OEBPS/".into(),
        opf_name: "content.opf".into(),
        items: vec![item("c1", "look.css", "application/xhtml+xml", data)],
        spine: vec![SpineRef {
            idref: "c1".into(),
            linear: true,
            properties: None,
        }],
        ..Package::default()
    };
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(package.write().unwrap())).unwrap();
    entry(&mut zip, "OEBPS/look.css")
}

#[test]
fn a_chapter_with_the_name_of_a_style_sheet_holds_no_script() {
    assert_eq!(
        chapter_named_as_a_style_sheet(
            "<html><body onload=\"x()\"><script>alert('ZOO-RAN')</script><p>Text</p></body></html>"
        ),
        "<html><body><p>Text</p></body></html>"
    );
}

#[test]
fn a_removed_script_brings_no_remote_url_of_a_comment_back() {
    let once = "<script>/*</script>@import url(https://zoo.invalid/a.css);/* */";
    let nested = format!("{}{once}", "<script>/*</script>/* */".repeat(40));
    for data in [once, nested.as_str()] {
        let out = chapter_named_as_a_style_sheet(data);
        assert!(!out.contains("zoo.invalid"), "{out}");
    }
}

#[test]
fn an_obfuscated_font_of_a_written_book_keeps_its_bytes() {
    let font = ryn_fixtures::books::obfuscated_font();
    let mut item = item("f", "a.ttf", "application/vnd.ms-opentype", "");
    item.data = font.clone();
    let package = Package {
        dir: "OEBPS/".into(),
        opf_name: "content.opf".into(),
        items: vec![item],
        ..Package::default()
    };
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(package.write().unwrap())).unwrap();
    let mut written = Vec::new();
    std::io::Read::read_to_end(&mut zip.by_name("OEBPS/a.ttf").unwrap(), &mut written).unwrap();
    assert!(written == font);
}

#[test]
fn a_cleaned_document_in_another_encoding_names_utf_8() {
    let mut page = item("c1", "c1.xhtml", "application/xhtml+xml", "");
    page.data = b"<?xml version='1.0' encoding='windows-1251'?><html><body onload=\"x()\"><p>\xCF\xF0\xE8\xE2\xE5\xF2</p></body></html>".to_vec();
    let package = Package {
        opf_name: "content.opf".into(),
        items: vec![page],
        ..Package::default()
    };
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(package.write().unwrap())).unwrap();
    assert_eq!(
        entry(&mut zip, "c1.xhtml"),
        "<?xml version='1.0' encoding='utf-8'?><html><body><p>Привет</p></body></html>"
    );
}
