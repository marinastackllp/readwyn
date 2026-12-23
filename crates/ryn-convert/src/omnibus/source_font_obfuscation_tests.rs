//! The obfuscated fonts of a book to merge or split: the key keeps each character that is
//! not XML white space, each font is made plain once, only a font is made plain, a font
//! whose plain bytes are no font is dropped, the lookups of the named files take one map,
//! and the Adobe key is the UUID of the identifier that gives a font, the unique identifier
//! first.

use super::*;

use std::io::Write;
use std::time::Duration;

const UID: &str = "urn:uuid:3f1c2a9e-77b4-4d0e-9b1a-5c2e8d4f6a10";
const IDPF: &str = "http://www.idpf.org/2008/embedding";
const ADOBE: &str = "http://ns.adobe.com/pdf/enc#RC";
const FONT: &str = "OEBPS/fonts/serif.ttf";
const CONTAINER: &str = "<?xml version=\"1.0\"?><container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\"><rootfiles><rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>";
const SENTENCE: &str = "Every chapter is plain text and must stay readable.";

/// A stand-in for a font: the signature of an OpenType font, then table tags.
fn plain_font() -> Vec<u8> {
    let mut font = b"OTTO".to_vec();
    font.extend(b"GSUB".iter().cycle().take(2_000));
    font
}

/// `data` with its first `length` bytes XOR `key`, as the obfuscation makes it.
fn xor(data: &[u8], key: &[u8], length: usize) -> Vec<u8> {
    data.iter()
        .enumerate()
        .map(|(i, b)| {
            if i < length {
                b ^ key[i % key.len()]
            } else {
                *b
            }
        })
        .collect()
}

fn chapter(text: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?><html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>T</title></head><body><p>{text}</p></body></html>"
    )
}

/// An EPUB 3 with the `dc:identifier` elements `identifiers` (the ID of the unique
/// identifier is `uid`), two chapters, the font `FONT` (`font/ttf`) with the bytes `font`,
/// `extra` small files `OEBPS/fonts/f{i}.ttf` that the manifest does not list, and a
/// `META-INF/encryption.xml` that names each of `references` with `algorithm`.
fn epub_of(
    identifiers: &str,
    algorithm: &str,
    font: &[u8],
    references: &[String],
    extra: usize,
) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let mut encryption = String::from(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?><encryption xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\" xmlns:enc=\"http://www.w3.org/2001/04/xmlenc#\">",
    );
    for uri in references {
        encryption.push_str(&format!(
            "<enc:EncryptedData><enc:EncryptionMethod Algorithm=\"{algorithm}\"/><enc:CipherData><enc:CipherReference URI=\"{uri}\"/></enc:CipherData></enc:EncryptedData>"
        ));
    }
    encryption.push_str("</encryption>");
    let opf = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?><package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"uid\"><metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">{identifiers}<dc:title>Fonts</dc:title><dc:language>en</dc:language></metadata><manifest><item id=\"c1\" href=\"text/ch1.xhtml\" media-type=\"application/xhtml+xml\"/><item id=\"c2\" href=\"text/ch2.xhtml\" media-type=\"application/xhtml+xml\"/><item id=\"f\" href=\"fonts/serif.ttf\" media-type=\"font/ttf\"/></manifest><spine><itemref idref=\"c1\"/><itemref idref=\"c2\"/></spine></package>"
    );
    let entries: Vec<(String, Vec<u8>)> = vec![
        ("mimetype".into(), b"application/epub+zip".to_vec()),
        (
            "META-INF/container.xml".into(),
            CONTAINER.as_bytes().to_vec(),
        ),
        ("META-INF/encryption.xml".into(), encryption.into_bytes()),
        ("OEBPS/content.opf".into(), opf.into_bytes()),
        (
            "OEBPS/text/ch1.xhtml".into(),
            chapter(SENTENCE).into_bytes(),
        ),
        (
            "OEBPS/text/ch2.xhtml".into(),
            chapter(SENTENCE).into_bytes(),
        ),
        (FONT.into(), font.to_vec()),
    ];
    for (name, data) in entries {
        zip.start_file(name, stored).unwrap();
        zip.write_all(&data).unwrap();
    }
    for i in 0..extra {
        zip.start_file(format!("OEBPS/fonts/f{}.ttf", 300_000 + i), stored)
            .unwrap();
        zip.write_all(b"x").unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// The book of [`epub_of`] with the one identifier `uid` and the IDPF algorithm.
fn epub_with(uid: &str, font: &[u8], references: &[String], extra: usize) -> Vec<u8> {
    let identifier = format!("<dc:identifier id=\"uid\">{uid}</dc:identifier>");
    epub_of(&identifier, IDPF, font, references, extra)
}

fn epub(uid: &str, font: &[u8], references: &[&str]) -> Vec<u8> {
    let references: Vec<String> = references.iter().map(|r| (*r).to_owned()).collect();
    epub_with(uid, font, &references, 0)
}

fn idpf_key(uid: &str) -> Vec<u8> {
    Sha1::digest(uid.as_bytes()).to_vec()
}

#[test]
fn the_key_keeps_a_no_break_space_of_the_identifier() {
    // The OCF specification removes only space, tab, CR, and LF from the identifier.
    let uid = format!("{UID}\u{a0}");
    let font = plain_font();
    let hidden = xor(&font, &idpf_key(&uid), 1040);
    let source = Source::read(&epub(&uid, &hidden, &[FONT])).unwrap();
    assert_eq!(source.data(FONT), Some(&font));
}

#[test]
fn a_font_that_encryption_xml_names_three_times_is_made_plain_once() {
    let font = plain_font();
    let hidden = xor(&font, &idpf_key(UID), 1040);
    let names = [FONT, "OEBPS/Fonts/Serif.TTF", "OEBPS/fonts/./serif.ttf"];
    let source = Source::read(&epub(UID, &hidden, &names)).unwrap();
    assert_eq!(source.data(FONT), Some(&font));
}

#[test]
fn a_chapter_or_a_package_that_encryption_xml_names_keeps_its_bytes() {
    let font = plain_font();
    let hidden = xor(&font, &idpf_key(UID), 1040);
    let names = [
        "OEBPS/text/ch1.xhtml",
        "OEBPS/text/ch2.xhtml",
        "OEBPS/content.opf",
        FONT,
    ];
    let source = Source::read(&epub(UID, &hidden, &names)).unwrap();
    for name in ["OEBPS/text/ch1.xhtml", "OEBPS/text/ch2.xhtml"] {
        assert_eq!(
            source.data(name),
            Some(&chapter(SENTENCE).into_bytes()),
            "{name}"
        );
    }
    assert_eq!(source.data(FONT), Some(&font));
}

#[test]
fn a_font_whose_plain_bytes_are_a_page_is_dropped() {
    let page = chapter("<script>ZOO-FONT-SCRIPT</script>The font hides a page.");
    let hidden = xor(page.as_bytes(), &idpf_key(UID), 1040);
    let source = Source::read(&epub(UID, &hidden, &[FONT])).unwrap();
    assert_eq!(source.data(FONT), None);
    let marker = b"ZOO-FONT-SCRIPT";
    for (name, data) in &source.files {
        assert!(
            !data.windows(marker.len()).any(|w| w == marker),
            "{name} holds the page"
        );
    }
}

#[test]
fn a_font_that_is_not_obfuscated_keeps_its_bytes() {
    let font = plain_font();
    let source = Source::read(&epub(UID, &font, &[FONT])).unwrap();
    assert_eq!(source.data(FONT), Some(&font));
}

#[test]
fn many_names_of_missing_fonts_take_one_map() {
    // 40,000 files and 60,000 names of fonts that are not in the book: a search of all
    // files for each name takes 2.4 x 10^9 comparisons.
    let files = 40_000;
    let names: Vec<String> = (0..60_000)
        .map(|i| format!("OEBPS/fonts/f{}.ttf", 100_000 + i))
        .collect();
    let font = plain_font();
    let epub = epub_with(UID, &font, &names, files);
    // Over the budget of CPU time (`ryn_test_rules::cpu`), each name searches all files.
    // A run under nextest took 2.9 s to 3.0 s of CPU time (2026-12-18), so the budget is
    // about ten times that.
    let data = ryn_test_rules::cpu::within(
        Duration::from_secs(30),
        "the read of a book with the names of 60,000 missing fonts",
        move || Source::read(&epub).unwrap().data(FONT).cloned(),
    );
    assert_eq!(data, Some(font));
}

/// The UUID of an identifier that is not the unique identifier, and its 16 bytes.
const OTHER: &str = "urn:uuid:a1b2c3d4-e5f6-4789-8abc-def012345678";
const OTHER_KEY: [u8; 16] = [
    0xa1, 0xb2, 0xc3, 0xd4, 0xe5, 0xf6, 0x47, 0x89, 0x8a, 0xbc, 0xde, 0xf0, 0x12, 0x34, 0x56, 0x78,
];
/// The 16 bytes of the UUID of [`UID`].
const UID_KEY: [u8; 16] = [
    0x3f, 0x1c, 0x2a, 0x9e, 0x77, 0xb4, 0x4d, 0x0e, 0x9b, 0x1a, 0x5c, 0x2e, 0x8d, 0x4f, 0x6a, 0x10,
];

/// The font of a book that has the `dc:identifier` elements `identifiers`, after the read.
/// The Adobe algorithm with `key` obfuscates it.
fn adobe_font(identifiers: &str, key: &[u8; 16]) -> Option<Vec<u8>> {
    let hidden = xor(&plain_font(), key, 1024);
    let book = epub_of(identifiers, ADOBE, &hidden, &[FONT.to_owned()], 0);
    Source::read(&book).unwrap().data(FONT).cloned()
}

#[test]
fn the_adobe_key_is_the_uuid_of_the_unique_identifier_after_another_uuid() {
    let identifiers = format!(
        "<dc:identifier>{OTHER}</dc:identifier><dc:identifier id=\"uid\">{UID}</dc:identifier>"
    );
    assert!(
        adobe_font(&identifiers, &UID_KEY) == Some(plain_font()),
        "the font of the book is not plain, or it is gone"
    );
}

#[test]
fn the_adobe_key_is_the_uuid_of_another_identifier_if_the_unique_identifier_gives_no_font() {
    for unique in [UID, "9780000000002"] {
        let identifiers = format!(
            "<dc:identifier id=\"uid\">{unique}</dc:identifier><dc:identifier>{OTHER}</dc:identifier>"
        );
        assert!(
            adobe_font(&identifiers, &OTHER_KEY) == Some(plain_font()),
            "{unique}: the font of the book is not plain, or it is gone"
        );
    }
}
