use super::*;

#[test]
fn relative_paths_go_up_and_down() {
    assert_eq!(
        relative("OEBPS/text/", "OEBPS/images/a.jpg"),
        "../images/a.jpg"
    );
    assert_eq!(relative("OEBPS/", "OEBPS/text/a.xhtml"), "text/a.xhtml");
    assert_eq!(relative("", "a.css"), "a.css");
    assert_eq!(relative("a/b/", "c.css"), "../../c.css");
}

#[test]
fn joins_resolve_parent_segments() {
    assert_eq!(join("OEBPS/", "../Images/a.jpg"), "Images/a.jpg");
    assert_eq!(join("", "text/./a.xhtml"), "text/a.xhtml");
}

#[test]
fn media_types_come_from_the_bytes_first() {
    assert_eq!(media_type("x.bin", b"\xFF\xD8\xFF\xE0"), "image/jpeg");
    assert_eq!(media_type("f.dat", b"OTTO...."), "font/otf");
    assert_eq!(media_type("ch.html", b"<html>"), "application/xhtml+xml");
}

#[test]
fn writes_a_package_with_nav_ncx_and_cover() {
    let package = Package {
        dir: "OEBPS/".into(),
        opf_name: "content.opf".into(),
        metadata: Metadata {
            uid: "urn:uuid:1".into(),
            dc: vec![
                Dc::new("title", "A & B"),
                Dc::new("creator", "Ann").refine("role", "aut", Some("marc:relators")),
                Dc::new("language", "en"),
            ],
            lang: Some("en".into()),
            ..Metadata::default()
        },
        items: vec![
            Item {
                id: "c1".into(),
                href: "text/c 1.xhtml".into(),
                media_type: "application/xhtml+xml".into(),
                properties: vec![],
                fallback: None,
                data: b"<html/>".to_vec(),
            },
            Item {
                id: "img".into(),
                href: "images/i.jpg".into(),
                media_type: "image/jpeg".into(),
                properties: vec![],
                fallback: None,
                data: b"\xFF\xD8\xFF".to_vec(),
            },
        ],
        spine: vec![SpineRef {
            idref: "c1".into(),
            linear: true,
            properties: None,
        }],
        cover: Some("img".into()),
        ..Package::default()
    };
    let bytes = package.write().unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    assert_eq!(zip.by_index(0).unwrap().name(), "mimetype");
    let mut opf = String::new();
    std::io::Read::read_to_string(&mut zip.by_name("OEBPS/content.opf").unwrap(), &mut opf)
        .unwrap();
    assert!(opf.contains("<dc:title>A &amp; B</dc:title>"), "{opf}");
    assert!(
        opf.contains(
            "<meta refines=\"#creator1\" property=\"role\" scheme=\"marc:relators\">aut</meta>"
        ),
        "{opf}"
    );
    assert!(opf.contains("href=\"text/c%201.xhtml\""), "{opf}");
    assert!(opf.contains("properties=\"cover-image\""), "{opf}");
    assert!(
        opf.contains("<meta name=\"cover\" content=\"img\"/>"),
        "{opf}"
    );
    let mut nav = String::new();
    std::io::Read::read_to_string(&mut zip.by_name("OEBPS/nav.xhtml").unwrap(), &mut nav).unwrap();
    // Without a table of contents, the first document is the one entry.
    assert!(
        nav.contains("<a href=\"text/c%201.xhtml\">A &amp; B</a>"),
        "{nav}"
    );
    assert!(zip.by_name("OEBPS/toc.ncx").is_ok());
}

#[test]
fn two_files_of_one_name_give_an_error() {
    let item = |id: &str, href: &str| Item {
        id: id.into(),
        href: href.into(),
        media_type: "text/css".into(),
        properties: vec![],
        fallback: None,
        data: b"a".to_vec(),
    };
    let package = Package {
        opf_name: "content.opf".into(),
        items: vec![item("a", "mimetype")],
        ..Package::default()
    };
    assert!(matches!(package.write(), Err(ConvertError::Corrupt(_))));
    let package = Package {
        opf_name: "content.opf".into(),
        items: vec![item("a", "content.opf")],
        ..Package::default()
    };
    assert!(matches!(package.write(), Err(ConvertError::Corrupt(_))));
}

/// The system byte of "version made by" in each entry of the central directory.
fn made_by_systems(bytes: &[u8]) -> Vec<u8> {
    bytes
        .windows(6)
        .filter(|w| w[..4] == *b"PK\x01\x02")
        .map(|w| w[5])
        .collect()
}

#[test]
fn the_package_has_the_same_bytes_on_every_system() {
    // The zip crate names the system of the computer that writes the file (DOS on Windows,
    // Unix elsewhere). A package names Unix on every system, so that one book gives the
    // same bytes on Windows, macOS, and Linux.
    let package = Package {
        opf_name: "content.opf".into(),
        items: vec![Item {
            id: "c1".into(),
            href: "c1.xhtml".into(),
            media_type: "application/xhtml+xml".into(),
            properties: vec![],
            fallback: None,
            data: b"<html/>".to_vec(),
        }],
        ..Package::default()
    };
    let systems = made_by_systems(&package.write().unwrap());
    assert!(!systems.is_empty());
    assert!(systems.iter().all(|&s| s == 3), "{systems:?}");
}

#[test]
fn a_control_character_of_the_book_stays_out_of_each_attribute() {
    let package = Package {
        opf_name: "content.opf".into(),
        metadata: Metadata {
            lang: Some("en\0".into()),
            direction: Some("ltr\u{1}".into()),
            ..Metadata::default()
        },
        items: vec![Item {
            id: "c1".into(),
            href: "c1.xhtml".into(),
            media_type: "application/xhtml+xml".into(),
            properties: vec![],
            fallback: None,
            data: b"<html/>".to_vec(),
        }],
        page_progression: Some("rtl\u{1}".into()),
        ..Package::default()
    };
    let bytes = package.write().unwrap();
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    for name in ["content.opf", "nav.xhtml", "toc.ncx"] {
        let mut text = String::new();
        std::io::Read::read_to_string(&mut zip.by_name(name).unwrap(), &mut text).unwrap();
        assert!(text.chars().all(escape::is_xml_char), "{name}: {text:?}");
        assert!(text.contains(" xml:lang=\"en\""), "{name}: {text}");
    }
}
