use std::io::Write;

use flate2::Compression;
use flate2::write::ZlibEncoder;

/// Builds a ZIP file. The first entry is stored, the others are deflated.
pub fn zip_file(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (index, (name, bytes)) in entries.iter().enumerate() {
        let options = zip::write::SimpleFileOptions::default().compression_method(if index == 0 {
            zip::CompressionMethod::Stored
        } else {
            zip::CompressionMethod::Deflated
        });
        zip.start_file(*name, options).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

pub const CONTAINER: &[u8] = br#"<?xml version="1.0"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles><rootfile full-path="OPS/package.opf" media-type="application/oebps-package+xml"/></rootfiles>
</container>"#;

/// A PNG of 1 x 1 black pixel: a cover must decode (`ryn_formats::raster::decodes`).
pub const PNG: &[u8] =
    b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01\x08\0\0\0\0\x3a\x7e\x9b\x55\
\0\0\0\nIDAT\x78\x9c\x63\x60\0\0\0\x02\0\x01\x48\xaf\xa4\x71\0\0\0\0IEND\xae\x42\x60\x82";

/// An EPUB 3 file with refines-based creator roles and title types, a
/// `belongs-to-collection` series, a `cover-image` item, and a percent-encoded href.
pub fn epub3() -> Vec<u8> {
    let opf = r##"<?xml version="1.0" encoding="UTF-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="pub-id">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:identifier id="pub-id">urn:isbn:978-0-306-40615-7</dc:identifier>
    <dc:identifier>urn:uuid:11111111-2222-4333-8444-555555555555</dc:identifier>
    <dc:title id="t2">A Subtitle</dc:title>
    <dc:title id="t1">Main Title</dc:title>
    <meta refines="#t2" property="title-type">subtitle</meta>
    <meta refines="#t1" property="title-type">main</meta>
    <dc:creator id="c1">First Author</dc:creator>
    <meta refines="#c1" property="role" scheme="marc:relators">aut</meta>
    <dc:creator id="c2">An Illustrator</dc:creator>
    <meta refines="#c2" property="role" scheme="marc:relators">ill</meta>
    <dc:creator id="c3">Second Author</dc:creator>
    <dc:language>fr</dc:language>
    <dc:date>2012-05-17T00:00:00Z</dc:date>
    <meta property="dcterms:modified">2020-01-01T00:00:00Z</meta>
    <meta property="belongs-to-collection" id="s1">The Series</meta>
    <meta refines="#s1" property="collection-type">series</meta>
    <meta refines="#s1" property="group-position">3</meta>
    <dc:subject>Fiction</dc:subject>
    <dc:publisher>Éditions &amp; Co</dc:publisher>
  </metadata>
  <manifest>
    <item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>
    <item id="img1" href="images/pic.png" properties="cover-image svg" media-type="image/png"/>
    <item id="b" href="Text/ch%202.xhtml#start" media-type="application/xhtml+xml"/>
    <item id="a" href="Text/ch1.xhtml" media-type="application/xhtml+xml"/>
  </manifest>
  <spine><itemref idref="a"/><itemref idref="b"/></spine>
</package>"##;
    zip_file(&[
        ("mimetype", b"application/epub+zip"),
        ("META-INF/container.xml", CONTAINER),
        ("OPS/package.opf", opf.as_bytes()),
        (
            "OPS/nav.xhtml",
            b"<html><body><nav><p>Table of contents</p></nav></body></html>",
        ),
        ("OPS/images/pic.png", PNG),
        (
            "OPS/Text/ch1.xhtml",
            b"<html><head><title>Ignored</title></head><body><p>First chapter.</p></body></html>",
        ),
        (
            "OPS/Text/ch 2.xhtml",
            "\u{feff}<html><body><p>Second&nbsp;chapter &mdash; end.</p><script>no()</script></body></html>"
                .as_bytes(),
        ),
    ])
}

pub fn zlib(data: &[u8]) -> Vec<u8> {
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(data).unwrap();
    encoder.finish().unwrap()
}

pub fn octal_literal(bytes: &[u8]) -> Vec<u8> {
    let mut out = b"(".to_vec();
    for b in bytes {
        out.extend_from_slice(format!("\\{b:03o}").as_bytes());
    }
    out.push(b')');
    out
}

pub fn utf16be_with_bom(text: &str) -> Vec<u8> {
    let mut out = vec![0xFE, 0xFF];
    for unit in text.encode_utf16() {
        out.extend_from_slice(&unit.to_be_bytes());
    }
    out
}

/// Builds a PDF from object bodies (object `i + 1` is `objects[i]`) and a trailer
/// dictionary.
pub fn build_pdf(objects: &[Vec<u8>], trailer: &str) -> Vec<u8> {
    let mut out = b"%PDF-1.5\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offsets = Vec::new();
    for (index, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", index + 1).as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    out.extend_from_slice(
        format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes(),
    );
    for offset in offsets {
        out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(format!("trailer\n{trailer}\nstartxref\n{xref}\n%%EOF\n").as_bytes());
    out
}

pub fn stream(dict: &str, data: &[u8]) -> Vec<u8> {
    let mut out = format!("<< {dict} /Length {} >>\nstream\n", data.len()).into_bytes();
    out.extend_from_slice(data);
    out.extend_from_slice(b"\nendstream");
    out
}

/// A PDF with a FlateDecode content stream, TJ arrays, the ' operator, a Type0 font
/// with a ToUnicode CMap, an Info dictionary inside an object stream, and a catalog
/// language.
pub fn handmade_pdf() -> Vec<u8> {
    let content = b"BT /F1 12 Tf 72 700 Td [(Hel) -20 (lo) -400 (world)] TJ 0 -14 Td (Second) Tj (line) ' ET\n\
BT /F2 12 Tf 72 600 Td <00010002> Tj [<0003> -300 <0001>] TJ ET";
    let cmap = b"/CIDInit /ProcSet findresource begin 12 dict begin begincmap\n\
/CMapName /Test def\n1 begincodespacerange <0000> <FFFF> endcodespacerange\n\
1 beginbfchar <0001> <0B85> endbfchar\n\
1 beginbfrange <0002> <0003> <0B86> endbfrange\n\
endcmap CMapName currentdict /CMap defineresource pop end end";
    let mut info = b"<< /Title (Caf\\351 \\(draft\\)) /Author ".to_vec();
    info.extend(octal_literal(&utf16be_with_bom(
        "Ann Smith and Bob Jones; Cy",
    )));
    info.extend_from_slice(
        b" /Subject (A short description.) /Keywords (alpha; beta, gamma) /CreationDate (D:2001) >>",
    );
    // The object stream holds object 9 (the Info dictionary).
    let mut objstm_data = b"9 0 ".to_vec();
    let first = objstm_data.len();
    objstm_data.extend_from_slice(&info);
    let objects = vec![
        b"<< /Type /Catalog /Pages 2 0 R /Lang (ta) >>".to_vec(),
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 /Resources << /Font << /F1 5 0 R /F2 6 0 R >> >> >>".to_vec(),
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Contents [4 0 R] >>".to_vec(),
        stream("/Filter /FlateDecode", &zlib(content)),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_vec(),
        b"<< /Type /Font /Subtype /Type0 /BaseFont /Tamil /Encoding /Identity-H /ToUnicode 7 0 R >>".to_vec(),
        stream("", cmap),
        stream(
            &format!("/Type /ObjStm /N 1 /First {first} /Filter /FlateDecode"),
            &zlib(&objstm_data),
        ),
    ];
    build_pdf(&objects, "<< /Size 10 /Root 1 0 R /Info 9 0 R >>")
}
