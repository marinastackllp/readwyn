use super::*;
use crate::markup::Node;

use std::io::Write;

const OEB_HEAD: &str = "<?xml version=\"1.0\"?>\n<!DOCTYPE package PUBLIC \"+//ISBN 0-9673008-1-9//DTD OEB 1.2 Package//EN\" \"http://openebook.org/dtds/oeb-1.2/oebpkg12.dtd\">\n";

fn package(metadata: &str, manifest: &str) -> Vec<u8> {
    format!(
        "{OEB_HEAD}<package unique-identifier=\"uid\"><metadata><dc-metadata xmlns:dc=\"http://purl.org/dc/elements/1.0/\"><dc:Identifier id=\"uid\">oeb-test-0001</dc:Identifier>{metadata}</dc-metadata></metadata><manifest><item id=\"c0\" href=\"chap01.htm\" media-type=\"text/x-oeb1-document\"/>{manifest}</manifest><spine><itemref idref=\"c0\"/></spine></package>\n"
    )
    .into_bytes()
}

const CHAPTER: &[u8] = b"<HTML><BODY><P>Zoo chapter one.</P></BODY></HTML>";

fn oeb_file(entries: &[(&str, &[u8])]) -> tempfile::NamedTempFile {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, data) in entries {
        zip.start_file(*name, stored).unwrap();
        zip.write_all(data).unwrap();
    }
    let bytes = zip.finish().unwrap().into_inner();
    let mut file = tempfile::NamedTempFile::new().unwrap();
    file.write_all(&bytes).unwrap();
    file.flush().unwrap();
    file
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn png_header(width: u32, height: u32) -> Vec<u8> {
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |kind: &[u8], data: &[u8]| {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let mut body = kind.to_vec();
        body.extend_from_slice(data);
        out.extend_from_slice(&body);
        out.extend_from_slice(&crc32(&body).to_be_bytes());
    };
    let mut header = Vec::new();
    header.extend_from_slice(&width.to_be_bytes());
    header.extend_from_slice(&height.to_be_bytes());
    header.extend_from_slice(&[16, 6, 0, 0, 0]);
    chunk(b"IHDR", &header);
    chunk(b"IDAT", &[0x78, 0x9C, 0x03, 0x00, 0x00, 0x00, 0x00, 0x01]);
    chunk(b"IEND", &[]);
    out
}

#[test]
fn the_path_of_an_entry_never_leaves_the_book() {
    assert_eq!(archive_path("../../book.opf"), "book.opf");
    assert_eq!(archive_path("..\\..\\zoo.png"), "zoo.png");
    assert_eq!(archive_path("C:/zoo/drive.htm"), "zoo/drive.htm");
    assert_eq!(archive_path("C:zoo.htm"), "zoo.htm");
    assert_eq!(archive_path("/tmp/zoo-abs.htm"), "tmp/zoo-abs.htm");
    assert_eq!(
        archive_path("//server/share/unc.htm"),
        "server/share/unc.htm"
    );
    assert_eq!(
        archive_path("OEBPS/./text/../a%20b#c.htm"),
        "OEBPS/a%20b#c.htm"
    );
    assert_eq!(archive_path("OEBPS/text/c1.xhtml"), "OEBPS/text/c1.xhtml");
}

#[test]
fn the_package_file_is_the_shallowest_one() {
    let names = ["extras/z/decoy.opf", "chap01.htm", "BOOK.OPF", "a/b.opf"];
    assert_eq!(package_file(names), Some("BOOK.OPF"));
    assert_eq!(package_file(["b.opf", "a.opf"]), Some("a.opf"));
    assert_eq!(
        package_file(["../../deep.opf", "x/y.opf"]),
        Some("../../deep.opf")
    );
    assert_eq!(package_file(["chap01.htm"]), None);
}

#[test]
fn a_second_package_file_in_a_deeper_folder_is_no_decoy() {
    let decoy = package("<dc:Title>Decoy Book</dc:Title>", "");
    let real = package("<dc:Title>Zoo Book</dc:Title>", "");
    let file = oeb_file(&[
        ("extras/z/decoy.opf", &decoy),
        ("chap01.htm", CHAPTER),
        ("book.opf", &real),
    ]);
    let meta = read_metadata(file.path()).unwrap();
    assert_eq!(meta.title.as_deref(), Some("Zoo Book"));
}

#[test]
fn a_package_file_without_a_package_element_is_an_error() {
    let mut picture = Vec::new();
    image::RgbImage::new(20, 30)
        .write_to(
            &mut std::io::Cursor::new(&mut picture),
            image::ImageFormat::Png,
        )
        .unwrap();
    let file = oeb_file(&[("book.opf", &picture), ("chap01.htm", CHAPTER)]);
    assert!(matches!(
        Book::open(file.path()),
        Err(FormatError::Malformed(_))
    ));
    assert!(read_metadata(file.path()).is_err());
}

#[test]
fn a_cover_that_takes_too_much_memory_when_it_decodes_is_no_cover() {
    let large = png_header(8000, 8000);
    assert_eq!(crate::decoded_image_bytes(&large), Some(8000 * 8000 * 8));
    assert!(crate::image_too_large(&large));
    let opf = package(
        "<dc:Title>Zoo Book</dc:Title><meta name=\"cover\" content=\"cover\"/>",
        "<item id=\"cover\" href=\"images/cover.png\" media-type=\"image/png\"/>",
    );
    let file = oeb_file(&[
        ("book.opf", &opf),
        ("chap01.htm", CHAPTER),
        ("images/cover.png", &large),
    ]);
    let meta = read_metadata(file.path()).unwrap();
    assert!(meta.cover.is_none());

    let mut small = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut small, 100, 100);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Sixteen);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&[0u8; 100 * 100 * 8]).unwrap();
    }
    assert!(!crate::image_too_large(&small));
    let file = oeb_file(&[
        ("book.opf", &opf),
        ("chap01.htm", CHAPTER),
        ("images/cover.png", &small),
    ]);
    let meta = read_metadata(file.path()).unwrap();
    assert!(meta.cover.is_some());
}

#[test]
fn a_language_that_is_no_language_code_is_left_out() {
    for good in ["en", "pt-BR", "en_US", "English", "zh-Hant-TW"] {
        assert!(crate::is_language_code(good), "{good}");
    }
    for bad in ["", "en\"><script>", "en us", "<x>", &"a".repeat(36)] {
        assert!(!crate::is_language_code(bad), "{bad}");
    }
    let opf = package(
        "<dc:Title>Zoo Book</dc:Title><dc:Language>en\"&gt;&lt;script&gt;zoo()&lt;/script&gt;</dc:Language><dc:Language>en</dc:Language>",
        "",
    );
    let file = oeb_file(&[("book.opf", &opf), ("chap01.htm", CHAPTER)]);
    let meta = crate::read_metadata(file.path(), crate::Format::Oeb).unwrap();
    assert_eq!(meta.languages, vec!["en".to_owned()]);
}

#[test]
fn the_ncx_is_the_one_that_the_spine_names() {
    let ncx = r#"<item id="old" href="old.ncx" media-type="application/x-dtbncx+xml"/><item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>"#;
    let opf = String::from_utf8(package("", ncx)).unwrap();
    for (attribute, expected) in [
        (r#"<spine toc="ncx">"#, "toc.ncx"),
        ("<spine>", "old.ncx"),
        (r#"<spine toc="c0">"#, "old.ncx"),
    ] {
        let opf = opf.replace("<spine>", attribute);
        let file = oeb_file(&[("book.opf", opf.as_bytes()), ("chap01.htm", CHAPTER)]);
        let book = Book::open(file.path()).unwrap();
        assert_eq!(
            book.ncx_document().as_deref(),
            Some(expected),
            "{attribute}"
        );
    }
}

#[test]
fn sec_many_creators_and_many_roles_of_one_id_take_linear_time() {
    const CREATORS: usize = 300;
    let element = |name: &str, attrs: &[(&str, &str)], text: String| Element {
        name: name.into(),
        attrs: attrs
            .iter()
            .map(|&(name, value)| (name.to_owned(), value.to_owned()))
            .collect(),
        children: vec![Node::Text(text)],
    };
    let creator = element("creator", &[("id", "a")], "Ada".to_owned());
    let roles: Vec<Element> = (0..4 * CREATORS)
        .map(|i| {
            element(
                "meta",
                &[("refines", "#a"), ("property", "role")],
                format!("r{i}"),
            )
        })
        .collect();
    let roles: Vec<&Element> = roles.iter().collect();
    ryn_test_rules::cpu::assert_linear(
        "the roles of many creators",
        CREATORS,
        |creators| &roles[..creators],
        |roles| {
            let refines = Refines::of(roles);
            for _ in roles {
                assert_eq!(refines.has_role(&creator, "trl"), Some(false));
            }
        },
    );
}

#[test]
fn creators_with_many_roles_of_one_id_are_one_author() {
    let creators = "<dc:creator id=\"a\">Ada</dc:creator>".repeat(3);
    let roles = "<meta refines=\"#a\" property=\"role\">ill</meta>".repeat(3);
    let opf = format!(
        "<?xml version=\"1.0\"?><package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\"><metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">{creators}{roles}</metadata><manifest/><spine/></package>"
    );
    let zip = crate::test_zip::stored_zip(&[("OPS/content.opf".to_owned(), opf.into_bytes())]);
    let book = Book::from_bytes(zip).unwrap();
    assert_eq!(book.package_metadata().authors, ["Ada"]);
    assert_eq!(book.work_details().translators, Vec::<String>::new());
}
