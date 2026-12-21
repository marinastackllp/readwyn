//! The KEPUB of an EPUB with a hostile archive: an entry that does not read is left out,
//! the first entry of a name counts, the paths stay inside the book, and the package and
//! the media overlays name no file outside the book.

use super::*;

const CONTAINER: &str = "<?xml version=\"1.0\"?><container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\"><rootfiles><rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>";

const OPF: &str = r#"<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="uid"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="uid">urn:uuid:1</dc:identifier><dc:title>Honest Title</dc:title><dc:language>en</dc:language></metadata><manifest><item id="c1" href="text/ch1.xhtml" media-type="application/xhtml+xml"/><item id="c2" href="text/ch2.xhtml" media-type="application/xhtml+xml"/><item id="drive" href="C:\zoo\drive.xhtml" media-type="application/xhtml+xml"/><item id="far" href="https://zoo.invalid/book/chapter.xhtml" media-type="application/xhtml+xml"/><item id="told" href="../voice/told.xhtml" media-type="application/xhtml+xml" media-overlay="ov"/><item id="ov" href="../voice/told.smil" media-type="application/smil+xml"/></manifest><spine><itemref idref="c1"/><itemref idref="c2"/><itemref idref="drive"/><itemref idref="far"/><itemref idref="told"/></spine></package>"#;

/// The second package file, which gets the name of the first one.
const OTHER_OPF: &str = "<?xml version=\"1.0\"?><package version=\"2.0\"><metadata><dc:title>Other Title</dc:title></metadata></package>";

const SMIL: &str = "<?xml version=\"1.0\" encoding=\"utf-8\"?><smil xmlns=\"http://www.w3.org/ns/SMIL\" version=\"3.0\"><body><par id=\"p1\"><text src=\"told.xhtml#s1\"/><audio src=\"https://zoo.invalid/audio/voice.mp3\" clipBegin=\"0s\" clipEnd=\"2s\"/></par></body></smil>";

fn chapter(text: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?><html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>T</title></head><body><p id=\"s1\">{text}</p></body></html>"
    )
}

/// The bytes of chapter 2: a byte of it changes after its checksum is written.
const BROKEN: &str = "ZOO-BROKEN-CHAPTER";

fn epub() -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let entries = [
        ("mimetype".to_owned(), "application/epub+zip".to_owned()),
        ("META-INF/container.xml".to_owned(), CONTAINER.to_owned()),
        ("OEBPS/content.opf".to_owned(), OPF.to_owned()),
        ("OEBPS/content.zzz".to_owned(), OTHER_OPF.to_owned()),
        (
            "OEBPS/text/ch1.xhtml".to_owned(),
            chapter("ZOO-GOOD-CHAPTER"),
        ),
        ("OEBPS/text/ch2.xhtml".to_owned(), chapter(BROKEN)),
        ("C:\\zoo\\drive.xhtml".to_owned(), chapter("A drive entry.")),
        (
            "voice/told.xhtml".to_owned(),
            chapter("ZOO-NARRATED-CHAPTER"),
        ),
        ("voice/told.smil".to_owned(), SMIL.to_owned()),
    ];
    for (name, data) in entries {
        zip.start_file(name, stored).unwrap();
        zip.write_all(data.as_bytes()).unwrap();
    }
    let mut bytes = zip.finish().unwrap().into_inner();
    let broken = BROKEN.as_bytes();
    let at = bytes
        .windows(broken.len())
        .position(|w| w == broken)
        .unwrap();
    bytes[at + broken.len() - 1] ^= 0x01;
    let (from, to) = (b"OEBPS/content.zzz", b"OEBPS/content.opf");
    let mut at = 0;
    while let Some(found) = bytes[at..].windows(from.len()).position(|w| w == from) {
        bytes[at + found..at + found + to.len()].copy_from_slice(to);
        at += found + to.len();
    }
    bytes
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
fn the_kepub_of_a_hostile_archive_stays_inside_the_book() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("hostile.epub");
    std::fs::write(&path, epub()).unwrap();
    let bytes = convert(&path).unwrap();
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let names: Vec<String> = archive.file_names().map(str::to_owned).collect();
    for name in &names {
        assert!(
            !name.contains('\\') && !name.contains(':') && !name.starts_with('/'),
            "{name}"
        );
    }
    assert!(names.iter().any(|n| n == "zoo/drive.xhtml"), "{names:?}");
    // The chapter that does not read is left out; the others stay.
    assert!(
        !names.iter().any(|n| n == "OEBPS/text/ch2.xhtml"),
        "{names:?}"
    );
    assert!(entry(&mut archive, "OEBPS/text/ch1.xhtml").contains("ZOO-GOOD-CHAPTER"));
    // The first package file of the name counts, and it names no file outside the book.
    let opf = entry(&mut archive, "OEBPS/content.opf");
    assert!(
        opf.contains("Honest Title") && !opf.contains("Other Title"),
        "{opf}"
    );
    for gone in ["zoo.invalid", "C:\\zoo", "idref=\"far\"", "idref=\"drive\""] {
        assert!(!opf.contains(gone), "{gone} in {opf}");
    }
    assert!(opf.contains("<itemref idref=\"told\"/>"), "{opf}");
    let smil = entry(&mut archive, "voice/told.smil");
    assert!(!smil.contains("zoo.invalid"), "{smil}");
    assert!(smil.contains("told.xhtml#s1"), "{smil}");
}
