//! The KEPUB holds no entry that is a symbolic link, and no file name that hides letters or
//! breaks a line.

use super::*;

const CONTAINER: &str = "<?xml version=\"1.0\"?><container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\"><rootfiles><rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>";

const OPF: &str = r#"<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="uid"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="uid">urn:uuid:1</dc:identifier><dc:title>Names</dc:title><dc:language>en</dc:language></metadata><manifest><item id="c1" href="text/ch1.xhtml" media-type="application/xhtml+xml"/><item id="c2" href="text/ch2.xhtml" media-type="application/xhtml+xml"/><item id="i1" href="images/Payment&#x202E;gpj.exe&#x200B;.png" media-type="image/png"/><item id="i2" href="images/line&#10;break&#13;tab&#9;.png" media-type="image/png"/><item id="s1" href="style.css" media-type="text/css"/></manifest><spine><itemref idref="c1"/><itemref idref="c2"/></spine></package>"#;

const CHAPTER: &str = r#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>One</title><link rel="stylesheet" href="../style.css"/></head><body><p>Before the picture.</p><p><img src="../images/Payment%E2%80%AEgpj.exe%E2%80%8B.png" alt="A receipt"/><img src="../images/line%0Abreak%0Dtab%09.png" alt="lines"/></p><p>After the picture.</p></body></html>"#;

const CSS: &str = "p { background: url(\"images/Payment%E2%80%AEgpj.exe%E2%80%8B.png\") }";

/// The bytes of a small image; the KEPUB copies them as they are.
const IMAGE: &[u8] = b"\x89PNG\r\n\x1a\nZOO-IMAGE";

fn epub() -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let entries: [(&str, &[u8]); 7] = [
        ("mimetype", b"application/epub+zip"),
        ("META-INF/container.xml", CONTAINER.as_bytes()),
        ("OEBPS/content.opf", OPF.as_bytes()),
        ("OEBPS/text/ch1.xhtml", CHAPTER.as_bytes()),
        ("OEBPS/style.css", CSS.as_bytes()),
        ("OEBPS/images/Payment\u{202E}gpj.exe\u{200B}.png", IMAGE),
        ("OEBPS/images/line\nbreak\rtab\t.png", IMAGE),
    ];
    for (name, data) in entries {
        zip.start_file(name, stored).unwrap();
        zip.write_all(data).unwrap();
    }
    zip.add_symlink("OEBPS/text/ch2.xhtml", "/etc/passwd", stored)
        .unwrap();
    zip.finish().unwrap().into_inner()
}

fn kepub() -> Vec<(String, String)> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("names.epub");
    std::fs::write(&path, epub()).unwrap();
    let bytes = convert(&path).unwrap();
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    (0..archive.len())
        .map(|index| {
            let mut entry = archive.by_index(index).unwrap();
            let mut data = Vec::new();
            entry.read_to_end(&mut data).unwrap();
            (
                entry.name().to_owned(),
                String::from_utf8_lossy(&data).into_owned(),
            )
        })
        .collect()
}

fn text_of<'a>(entries: &'a [(String, String)], name: &str) -> &'a str {
    &entries
        .iter()
        .find(|(n, _)| n == name)
        .unwrap_or_else(|| panic!("no entry {name}"))
        .1
}

#[test]
fn a_link_entry_is_no_file_of_the_kepub() {
    let entries = kepub();
    assert!(
        entries
            .iter()
            .all(|(name, _)| name != "OEBPS/text/ch2.xhtml"),
        "the link is left out"
    );
    for (name, text) in &entries {
        assert!(!text.contains("/etc/passwd"), "{name}: {text}");
    }
}

#[test]
fn a_name_that_is_not_clean_gets_a_clean_name_and_the_references_follow() {
    let entries = kepub();
    for (name, text) in &entries {
        assert!(ryn_parse::clean::is_clean(name), "{name:?}");
        for hidden in ['\u{202E}', '\u{200B}'] {
            assert!(!text.contains(hidden), "{hidden:?} in {name}: {text}");
        }
        assert!(!text.contains("line\nbreak"), "a line break in {name}");
    }
    for image in [
        "OEBPS/images/Paymentgpj.exe.png",
        "OEBPS/images/line break tab .png",
    ] {
        assert!(text_of(&entries, image).ends_with("ZOO-IMAGE"), "{image}");
    }
    let chapter = text_of(&entries, "OEBPS/text/ch1.xhtml");
    assert!(
        chapter.contains("src=\"../images/Paymentgpj.exe.png\""),
        "{chapter}"
    );
    assert!(
        chapter.contains("src=\"../images/line%20break%20tab%20.png\""),
        "{chapter}"
    );
    let opf = text_of(&entries, "OEBPS/content.opf");
    assert!(opf.contains("href=\"images/Paymentgpj.exe.png\""), "{opf}");
    assert!(
        opf.contains("href=\"images/line%20break%20tab%20.png\""),
        "{opf}"
    );
    let css = text_of(&entries, "OEBPS/style.css");
    assert!(css.contains("images/Paymentgpj.exe.png"), "{css}");
}
