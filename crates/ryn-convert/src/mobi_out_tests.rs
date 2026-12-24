use std::io::Write;

use ryn_fixtures::books::{BookSpec, cover_jpeg, epub, showcase};
use ryn_formats::{BookText, ChapterText};

use super::*;
use crate::mobi::{Header, Section};
use crate::pdb::Pdb;
use ryn_parse::bytes::be_u32;

fn meta(title: &str) -> MobiMeta {
    MobiMeta {
        title: title.to_owned(),
        authors: vec!["An Author".to_owned(), "Another Author".to_owned()],
        language: Some("en".to_owned()),
        uid: 0x1234_5678,
        created: 1_700_000_000,
        asin: Some("B000TEST01".to_owned()),
        publisher: Some("A Publisher".to_owned()),
        description: Some("A description & more.".to_owned()),
        content_type: ryn_api::KindleContentType::Ebok,
    }
}

#[test]
fn a_personal_document_changes_only_the_content_type_of_exth_501() {
    let bytes = showcase_epub();
    let (_dir, path) = epub_file(&bytes);
    let book = epub_to_mobi6(&path, &meta("Twice")).unwrap().bytes;
    let personal = MobiMeta {
        content_type: ryn_api::KindleContentType::Pdoc,
        ..meta("Twice")
    };
    let document = epub_to_mobi6(&path, &personal).unwrap().bytes;
    assert_eq!(book.len(), document.len());
    let changed: Vec<usize> = (0..book.len())
        .filter(|&i| book[i] != document[i])
        .collect();
    let at = book
        .windows(4)
        .position(|w| w == b"EBOK")
        .expect("the book has EBOK");
    assert_eq!(&document[at..at + 4], b"PDOC");
    assert!(
        changed.iter().all(|&i| (at..at + 4).contains(&i)),
        "{changed:?}"
    );
    let pdb = Pdb::parse(&document).unwrap();
    let header = Header::parse(pdb.record(0).unwrap()).unwrap();
    let values: Vec<&[u8]> = header.exth_values(501).collect();
    assert_eq!(values, vec![&b"PDOC"[..]]);
}

#[test]
fn the_palm_header_has_the_date_of_the_metadata_not_the_time_of_the_write() {
    let bytes = showcase_epub();
    let (_dir, path) = epub_file(&bytes);
    let first = epub_to_mobi6(&path, &meta("Twice")).unwrap().bytes;
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let second = epub_to_mobi6(&path, &meta("Twice")).unwrap().bytes;
    assert_eq!(be_u32(&first, 36), Some(1_700_000_000));
    assert_eq!(be_u32(&first, 40), Some(1_700_000_000));
    assert!(
        first == second,
        "the same book gives the same bytes at each send"
    );
}

fn epub_file(bytes: &[u8]) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("book.epub");
    std::fs::write(&path, bytes).unwrap();
    (dir, path)
}

fn text_stream(bytes: &[u8]) -> Vec<u8> {
    let pdb = Pdb::parse(bytes).unwrap();
    let section = Section::new(&pdb, 0, pdb.record_count()).unwrap();
    section.text().unwrap()
}

fn source_chapters(path: &Path) -> Vec<(String, String)> {
    let book = BookText::open(path).unwrap();
    book.spine()
        .iter()
        .map(|p| {
            (
                p.clone(),
                book.chapter(p).map(|c| c.text()).unwrap_or_default(),
            )
        })
        .collect()
}

fn converted_chapters(mobi: &[u8]) -> Vec<String> {
    let conversion = crate::convert(mobi).unwrap();
    let (_dir, path) = epub_file(&conversion.epub);
    source_chapters(&path)
        .into_iter()
        .map(|(_, t)| t)
        .filter(|t| !t.is_empty())
        .collect()
}

fn texts_with_content(chapters: &[(String, String)]) -> Vec<String> {
    chapters
        .iter()
        .map(|(_, t)| t.clone())
        .filter(|t| !t.is_empty())
        .collect()
}

fn assert_sections(path: &Path, output: &MobiOutput) {
    let stream = text_stream(&output.bytes);
    let chapters = source_chapters(path);
    assert_eq!(
        output
            .sections
            .iter()
            .map(|s| s.chapter.clone())
            .collect::<Vec<_>>(),
        chapters.iter().map(|(p, _)| p.clone()).collect::<Vec<_>>(),
        "one section for each spine document, named as BookText names it"
    );
    for (section, (chapter, text)) in output.sections.iter().zip(&chapters) {
        let html = std::str::from_utf8(&stream[section.start as usize..section.end as usize])
            .expect("a section is whole UTF-8");
        assert_eq!(
            &ChapterText::parse(html).text(),
            text,
            "the section of {chapter}"
        );
    }
}

fn epub3(documents: &[(&str, &str)], nav: &str, files: &[(&str, &[u8], &str, &str)]) -> Vec<u8> {
    epub3_with("", documents, nav, files)
}

fn epub3_with(
    metadata: &str,
    documents: &[(&str, &str)],
    nav: &str,
    files: &[(&str, &[u8], &str, &str)],
) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("mimetype", stored).unwrap();
    zip.write_all(b"application/epub+zip").unwrap();
    zip.start_file("META-INF/container.xml", stored).unwrap();
    zip.write_all(
        br#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OPS/package.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
    )
    .unwrap();
    let mut manifest = String::from(
        r#"<item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>"#,
    );
    let mut spine = String::from(r#"<itemref idref="nav"/>"#);
    for (i, (path, content)) in documents.iter().enumerate() {
        manifest.push_str(&format!(
            r#"<item id="d{i}" href="{path}" media-type="application/xhtml+xml"/>"#
        ));
        spine.push_str(&format!(r#"<itemref idref="d{i}"/>"#));
        zip.start_file(format!("OPS/{path}"), stored).unwrap();
        zip.write_all(content.as_bytes()).unwrap();
    }
    for (i, (path, bytes, media, properties)) in files.iter().enumerate() {
        manifest.push_str(&format!(
            r#"<item id="f{i}" href="{path}" media-type="{media}" properties="{properties}"/>"#
        ));
        zip.start_file(format!("OPS/{path}"), stored).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.start_file("OPS/nav.xhtml", stored).unwrap();
    zip.write_all(nav.as_bytes()).unwrap();
    zip.start_file("OPS/package.opf", stored).unwrap();
    write!(
        zip,
        r#"<?xml version="1.0" encoding="utf-8"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="id"><metadata xmlns:dc="http://purl.org/dc/elements/1.1/"><dc:identifier id="id">x</dc:identifier><dc:title>T</dc:title><dc:language>en</dc:language>{metadata}</metadata><manifest>{manifest}</manifest><spine>{spine}</spine></package>"#
    )
    .unwrap();
    zip.finish().unwrap().into_inner()
}

fn xhtml(body: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?><html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops" xmlns:xlink="http://www.w3.org/1999/xlink"><head><title>Ignored title</title><link rel="stylesheet" href="style.css"/><style>.b {{ font-weight: bold }}</style></head><body>{body}</body></html>"#
    )
}

fn tricky_epub3(cover: &[u8]) -> Vec<u8> {
    let one = xhtml(
        r##"<section epub:type="chapter"><h1 class="c">One &amp; <em>only</em></h1>
<p>Text with &lt;angle&gt; brackets, a&#160;no-break space, ‘quotes’ and “more”, and an <a href="two.xhtml#target">internal link</a>.</p>
<p>Inline<span class="b">bold</span>text and a<br/>line break, <![CDATA[cdata & <text>]]> and <a href="https://example.com/?a=1&amp;b=2">an external link</a>.</p>
<figure><img src="images/pic.png" alt="A picture"/><figcaption>A caption</figcaption></figure>
<p>Big text <span style="/* new; */ font-style: italic">italic</span> and <sup>sup</sup><sub>sub</sub> and <a href="#here">here</a>.</p>
<div><p id="here">Here is the target.</p><ul><li>One</li><li>Two</li></ul></div>
<table><tr><td>Cell one</td><td>Cell two</td></tr></table>
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10"><title>An SVG title</title><text>SVG text</text></svg>
<p>Unclosed <b>bold <i>both</p><p>after</p></section>"##,
    );
    let two = xhtml(
        r#"<h2>Two</h2><p>Before.</p><p id="target">The target of the link.</p><p><a href="one.xhtml">Back to one</a> and <a href="missing.xhtml#x">a missing file</a>.</p>
<div><svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink"><image xlink:href="images/cover.jpg" width="10" height="10"/></svg></div>"#,
    );
    let nav = xhtml(
        r#"<nav epub:type="toc"><ol><li><a href="one.xhtml">One</a></li><li><a href="two.xhtml">Two</a></li></ol></nav><nav epub:type="landmarks"><ol><li><a epub:type="toc" href="nav.xhtml">Contents</a></li><li><a epub:type="bodymatter" href="one.xhtml">Start</a></li></ol></nav>"#,
    );
    let png = {
        let image =
            image::RgbImage::from_fn(8, 8, |x, y| image::Rgb([x as u8 * 30, y as u8 * 30, 9]));
        let mut out = std::io::Cursor::new(Vec::new());
        image.write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    };
    epub3(
        &[("one.xhtml", one.as_str()), ("two.xhtml", two.as_str())],
        &nav,
        &[
            ("images/pic.png", &png, "image/png", ""),
            ("images/cover.jpg", cover, "image/jpeg", "cover-image"),
            ("style.css", b".c { text-align: center }", "text/css", ""),
        ],
    )
}

fn showcase_epub() -> Vec<u8> {
    let mut spec = showcase("Piranesi", "Susanna Clarke");
    spec.cover = Some(cover_jpeg([10, 20, 30], [200, 210, 220]));
    epub(&spec)
}

fn tamil_epub() -> Vec<u8> {
    let mut spec = BookSpec::new("பொன்னியின் செல்வன்", "கல்கி");
    spec.language = "ta".to_owned();
    let paragraph = "ஆடித் திங்கள் பதினெட்டாம் நாள் முன்மாலை நேரத்தில் தமிழகத்து வீரர்கள் கௌரவத்துடன் நடந்தனர், பொன்னி நதி பெருக்கெடுத்து ஓடியது.";
    spec.chapters = (0..3)
        .map(|c| (0..120).map(|p| format!("{c}.{p} {paragraph}")).collect())
        .collect();
    epub(&spec)
}

#[test]
fn every_block_of_the_canonical_text_stays_a_block() {
    for name in crate::html::BLOCKS {
        assert!(matches!(kind(name), Kind::Block(_)), "{name}");
    }
    for name in [
        "span", "em", "a", "img", "image", "svg", "math", "main", "center", "q", "html", "tbody",
        "font", "small",
    ] {
        assert!(!matches!(kind(name), Kind::Block(_)), "{name}");
    }
    assert!(MOBI_BLOCKS.iter().all(|tag| crate::html::is_block(tag)));
}

#[test]
fn palmdoc_compression_round_trips() {
    let samples: Vec<Vec<u8>> = vec![
        Vec::new(),
        b"a".to_vec(),
        b"abcabcabcabcabcabc the the the the  spaces  and Words".to_vec(),
        "ஆடித் திங்கள் பதினெட்டாம் நாள் ஆடித் திங்கள்".as_bytes().to_vec(),
        (0..4096u32).map(|i| (i * 7919 % 251) as u8).collect(),
        vec![0u8; 4096],
        vec![b' '; 4096],
        (0..4096u32)
            .map(|i| [1u8, 8, 0x80, 0xFF, b' ', b'A'][i as usize % 6])
            .collect(),
    ];
    for sample in samples {
        let packed = palmdoc_compress(&sample);
        assert_eq!(
            ryn_formats::palmdoc_decompress(&packed).unwrap(),
            sample,
            "{:?}",
            &sample[..sample.len().min(20)]
        );
    }
    let text = "The house had more halls than anyone had counted. ".repeat(100);
    let text = &text.as_bytes()[..4096];
    assert!(palmdoc_compress(text).len() < text.len() / 2);
}

#[test]
fn a_book_round_trips_through_the_converter() {
    let bytes = showcase_epub();
    let (_dir, path) = epub_file(&bytes);
    let output = epub_to_mobi6(&path, &meta("Piranesi")).unwrap();
    assert_eq!(
        crate::classify(&output.bytes).unwrap(),
        crate::SourceKind::Mobi(6)
    );
    assert_eq!(
        converted_chapters(&output.bytes),
        texts_with_content(&source_chapters(&path))
    );
}

#[test]
fn each_section_holds_the_text_of_its_chapter() {
    for bytes in [
        showcase_epub(),
        tricky_epub3(&cover_jpeg([1, 2, 3], [4, 5, 6])),
    ] {
        let (_dir, path) = epub_file(&bytes);
        let output = epub_to_mobi6(&path, &meta("Sections")).unwrap();
        assert_sections(&path, &output);
        let stream = text_stream(&output.bytes);
        let text = std::str::from_utf8(&stream).unwrap();
        assert!(text.starts_with("<html><head><guide>"), "{}", &text[..60]);
        assert!(text.ends_with("</body></html>"));
        for pair in output.sections.windows(2) {
            assert_eq!(
                &text[pair[0].end as usize..pair[1].start as usize],
                "<mbp:pagebreak/>"
            );
        }
    }
}

#[test]
fn markup_maps_to_the_mobi_subset() {
    let (_dir, path) = epub_file(&tricky_epub3(&cover_jpeg([1, 2, 3], [4, 5, 6])));
    let output = epub_to_mobi6(&path, &meta("Tricky")).unwrap();
    assert_sections(&path, &output);
    let stream = String::from_utf8(text_stream(&output.bytes)).unwrap();
    assert!(stream.contains("&lt;angle&gt; brackets, a\u{a0}no-break space, ‘quotes’"));
    assert!(stream.contains("cdata &amp; &lt;text&gt;"));
    for gone in [
        "class=", "style=", "<svg", "<section", "<figure", "<span", "<em>",
    ] {
        assert!(!stream.contains(gone), "{gone} in the stream");
    }
    assert!(stream.contains("<b>bold</b>"));
    assert!(stream.contains("<i>italic</i>"));
    assert!(stream.contains("<i>only</i>"));
    assert!(stream.contains("<h1 align=\"center\">"));
    assert!(stream.contains("<sup>sup</sup><sub>sub</sub>"));
    assert!(stream.contains("<a href=\"https://example.com/?a=1&amp;b=2\">"));
    assert!(stream.contains("<a>a missing file</a>") || stream.contains("a missing file"));
    assert!(!stream.contains("missing.xhtml"));
}

#[test]
fn a_tamil_book_round_trips() {
    let bytes = tamil_epub();
    let (_dir, path) = epub_file(&bytes);
    let mut m = meta("பொன்னியின் செல்வன்");
    m.language = Some("ta".into());
    let output = epub_to_mobi6(&path, &m).unwrap();
    assert_sections(&path, &output);
    assert_eq!(
        converted_chapters(&output.bytes),
        texts_with_content(&source_chapters(&path))
    );
    let pdb = Pdb::parse(&output.bytes).unwrap();
    let header = Header::parse(pdb.record(0).unwrap()).unwrap();
    let flags = header.mobi.as_ref().unwrap().extra_flags;
    assert_eq!(flags, 1);
    let stream = text_stream(&output.bytes);
    let mut crossings = 0;
    for index in 1..=header.text_records {
        let record = pdb.record(index).unwrap();
        let trailing = ryn_formats::trailing_entries_size(record, flags).unwrap();
        let body = &record[..record.len() - trailing];
        let text = ryn_formats::palmdoc_decompress(body).unwrap();
        let start = (index - 1) * RECORD_SIZE;
        assert_eq!(text, &stream[start..start + text.len()]);
        if index < header.text_records {
            assert_eq!(text.len(), RECORD_SIZE);
        }
        let extra = &record[record.len() - trailing..record.len() - 1];
        assert_eq!(
            extra,
            &stream[start + text.len()..start + text.len() + extra.len()]
        );
        if !extra.is_empty() {
            crossings += 1;
            let end = start + text.len() + extra.len();
            assert!(end == stream.len() || (stream[end] & 0xC0) != 0x80);
        }
    }
    assert!(crossings > 5, "{crossings} records end inside a character");
    assert_eq!(header.mobi.as_ref().unwrap().locale & 0xFF, 0x49);
}

#[test]
fn each_form_of_a_language_gives_the_locale_of_the_language() {
    let (_dir, path) = epub_file(&showcase_epub());
    let locale = |language: &str| {
        let mut m = meta("Locale");
        m.language = Some(language.to_owned());
        let output = epub_to_mobi6(&path, &m).unwrap();
        let pdb = Pdb::parse(&output.bytes).unwrap();
        let header = Header::parse(pdb.record(0).unwrap()).unwrap();
        header.mobi.unwrap().locale & 0xFF
    };
    for (id, languages) in [
        (0x07, &["de", "deu", "ger", "de-AT", "DEU"][..]),
        (0x09, &["en", "eng", "en-GB"]),
        (0x0C, &["fr", "fra", "fre"]),
        (0x14, &["no", "nor", "nb", "nob", "nno"]),
        (0x49, &["ta", "tam"]),
        (0, &["grc", "x-unknown", ""]),
    ] {
        for language in languages {
            assert_eq!(locale(language), id, "{language:?}");
        }
    }
}

#[test]
fn filepos_links_reach_their_targets() {
    for bytes in [
        showcase_epub(),
        tricky_epub3(&cover_jpeg([1, 2, 3], [4, 5, 6])),
    ] {
        let (_dir, path) = epub_file(&bytes);
        let output = epub_to_mobi6(&path, &meta("Links")).unwrap();
        let stream = String::from_utf8(text_stream(&output.bytes)).unwrap();
        let mut count = 0;
        for (at, _) in stream.match_indices("filepos=") {
            let digits = &stream[at + 8..at + 18];
            assert!(digits.bytes().all(|b| b.is_ascii_digit()), "{digits}");
            assert!(!stream.as_bytes()[at + 18].is_ascii_digit());
            count += 1;
        }
        assert!(count > 0);
        let source = crate::inspect::epub(&path).unwrap();
        let written = crate::inspect::original(&output.bytes).unwrap();
        assert_eq!(written.text, source.text);
        assert!(!source.links.is_empty());
        for link in &source.links {
            assert!(
                written.links.contains(link),
                "{link:?} of {:?} is not in {:?}",
                source.links,
                written.links
            );
        }
    }
}

#[test]
fn the_guide_names_the_table_of_contents_and_the_start() {
    let (_dir, path) = epub_file(&tricky_epub3(&cover_jpeg([1, 2, 3], [4, 5, 6])));
    let output = epub_to_mobi6(&path, &meta("Guide")).unwrap();
    let stream = String::from_utf8(text_stream(&output.bytes)).unwrap();
    let head = &stream[..stream.find("<body>").unwrap()];
    let filepos = |kind: &str| -> usize {
        let at = head
            .find(&format!("<reference type=\"{kind}\""))
            .unwrap_or_else(|| panic!("no {kind} reference in {head}"));
        let rest = &head[at..];
        let f = rest.find("filepos=").unwrap();
        rest[f + 8..f + 18].parse().unwrap()
    };
    let start_of = |chapter: &str| {
        output
            .sections
            .iter()
            .find(|s| s.chapter.ends_with(chapter))
            .unwrap()
            .start as usize
    };
    assert_eq!(filepos("toc"), start_of("nav.xhtml"));
    assert_eq!(filepos("text"), start_of("one.xhtml"));
    let (_dir, path) = epub_file(&showcase_epub());
    let output = epub_to_mobi6(&path, &meta("No guide")).unwrap();
    let stream = String::from_utf8(text_stream(&output.bytes)).unwrap();
    assert!(stream.starts_with("<html><head><guide></guide></head><body>"));
}

#[test]
fn images_and_the_cover_become_records() {
    let cover = cover_jpeg([10, 20, 30], [200, 210, 220]);
    for bytes in [showcase_epub(), tricky_epub3(&cover)] {
        let (_dir, path) = epub_file(&bytes);
        let output = epub_to_mobi6(&path, &meta("Images")).unwrap();
        let pdb = Pdb::parse(&output.bytes).unwrap();
        let header = Header::parse(pdb.record(0).unwrap()).unwrap();
        let first = header.mobi.as_ref().unwrap().first_image as usize;
        let stream = String::from_utf8(text_stream(&output.bytes)).unwrap();
        assert!(stream.contains("<img recindex=\"00001\"/>"), "{stream}");
        let cover_at = header.exth_u32(201).unwrap() as usize;
        let thumb_at = header.exth_u32(202).unwrap() as usize;
        assert_eq!(header.exth_u32(203), Some(0));
        assert_eq!(pdb.record(first + cover_at).unwrap(), cover.as_slice());
        let thumb = image::load_from_memory(pdb.record(first + thumb_at).unwrap()).unwrap();
        assert!(thumb.width() <= THUMBNAIL.0 && thumb.height() <= THUMBNAIL.1);
        assert!(
            pdb.record(first + thumb_at)
                .unwrap()
                .starts_with(&[0xFF, 0xD8, 0xFF])
        );
        for (at, _) in stream.match_indices("recindex=\"") {
            let n: usize = stream[at + 10..at + 15].parse().unwrap();
            let record = pdb.record(first + n - 1).unwrap();
            assert!(ryn_formats::image_extension(record).is_some());
        }
        let source = crate::inspect::epub(&path).unwrap();
        let written = crate::inspect::original(&output.bytes).unwrap();
        assert_eq!(written.cover, Some(cover.clone()));
        for image in &source.images {
            assert!(
                written.images.contains(image),
                "an image is not byte-identical"
            );
        }
        let n = pdb.record_count();
        assert!(pdb.record(n - 3).unwrap().starts_with(b"FLIS"));
        assert!(pdb.record(n - 2).unwrap().starts_with(b"FCIS"));
        assert_eq!(pdb.record(n - 1).unwrap(), b"\xe9\x8e\r\n");
    }
}

#[test]
fn a_large_image_becomes_a_jpeg_that_fits() {
    let mut seed = 7u32;
    let noise = image::RgbImage::from_fn(700, 700, |_, _| {
        seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
        let v = seed.to_be_bytes();
        image::Rgb([v[0], v[1], v[2]])
    });
    let mut png = std::io::Cursor::new(Vec::new());
    noise.write_to(&mut png, image::ImageFormat::Png).unwrap();
    let png = png.into_inner();
    assert!(png.len() > MAX_IMAGE);
    let small = image::RgbaImage::from_fn(20, 10, |x, _| image::Rgba([x as u8, 0, 0, 128]));
    let mut webp = std::io::Cursor::new(Vec::new());
    small.write_to(&mut webp, image::ImageFormat::WebP).unwrap();
    let webp = webp.into_inner();
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg"><rect width="5" height="5"/></svg>"#;
    let one = xhtml(
        r#"<p>Noise <img src="big.png" alt=""/> webp <img src="small.webp"/> svg <img src="pic.svg" alt="drawing"/> end.</p>"#,
    );
    let bytes = epub3(
        &[("one.xhtml", one.as_str())],
        &xhtml("<p>Nav</p>"),
        &[
            ("big.png", &png, "image/png", ""),
            ("small.webp", &webp, "image/webp", ""),
            ("pic.svg", svg, "image/svg+xml", ""),
        ],
    );
    let (_dir, path) = epub_file(&bytes);
    let output = epub_to_mobi6(&path, &meta("Large")).unwrap();
    assert_sections(&path, &output);
    let pdb = Pdb::parse(&output.bytes).unwrap();
    let header = Header::parse(pdb.record(0).unwrap()).unwrap();
    let first = header.mobi.as_ref().unwrap().first_image as usize;
    let big = pdb.record(first).unwrap();
    assert!(big.starts_with(&[0xFF, 0xD8, 0xFF]));
    assert!(big.len() <= MAX_IMAGE, "{} bytes", big.len());
    let decoded = image::load_from_memory(big).unwrap();
    assert_eq!(decoded.width(), decoded.height());
    let small = pdb.record(first + 1).unwrap();
    assert!(small.starts_with(&[0xFF, 0xD8, 0xFF]));
    assert_eq!(image::load_from_memory(small).unwrap().width(), 20);
    let stream = String::from_utf8(text_stream(&output.bytes)).unwrap();
    assert_eq!(stream.matches("<img ").count(), 2);
    assert!(stream.contains("svg  end.") || stream.contains("svg end."));
    assert_eq!(header.exth_u32(201), None);
    assert!(pdb.record(first + 2).unwrap().starts_with(b"FLIS"));
}

#[test]
fn the_headers_describe_the_book() {
    let (_dir, path) = epub_file(&showcase_epub());
    let mut m = meta("A Title That Is Longer Than Thirty-One Bytes");
    m.language = Some("en-GB".into());
    let output = epub_to_mobi6(&path, &m).unwrap();
    let pdb = Pdb::parse(&output.bytes).unwrap();
    assert_eq!(pdb.name, b"A_Title_That_Is_Longer_Than_Thi");
    assert_eq!(&pdb.kind, b"BOOK");
    assert_eq!(&pdb.creator, b"MOBI");
    let record0 = pdb.record(0).unwrap();
    let header = Header::parse(record0).unwrap();
    assert_eq!(header.compression, crate::mobi::COMPRESSION_PALMDOC);
    assert_eq!(header.record_size, RECORD_SIZE);
    assert_eq!(header.encryption, 0);
    let stream = text_stream(&output.bytes);
    assert_eq!(header.text_length, stream.len());
    assert_eq!(header.text_records, stream.len().div_ceil(RECORD_SIZE));
    let mobi = header.mobi.as_ref().unwrap();
    assert_eq!(mobi.header_length, 0xE8);
    assert_eq!(mobi.mobi_type, 2);
    assert_eq!(mobi.encoding, crate::mobi::ENCODING_UTF8);
    assert_eq!(mobi.unique_id, 0x1234_5678);
    assert_eq!(mobi.version, 6);
    assert_eq!(mobi.locale & 0xFF, 0x09);
    assert_eq!(be_u32(record0, 0x68), Some(6));
    assert_eq!(mobi.exth_flags, 0x40);
    assert_eq!(mobi.drm_offset, crate::mobi::NO_INDEX);
    assert_eq!(mobi.drm_count, 0);
    assert_eq!(mobi.ncx_index, crate::mobi::NO_INDEX);
    assert_eq!(mobi.extra_flags, 1);
    let padding = header.text_records + 1;
    assert_eq!(pdb.record(padding), Some(&b"\0\0"[..]));
    assert_eq!(mobi.first_non_book as usize, padding);
    assert_eq!(mobi.first_image as usize, padding + 1);
    let n = pdb.record_count();
    assert_eq!(be_u32(record0, 0xC8), Some(n as u32 - 2), "FCIS");
    assert_eq!(be_u32(record0, 0xD0), Some(n as u32 - 3), "FLIS");
    assert_eq!(
        u32::from(ryn_parse::bytes::be_u16(record0, 0xC2).unwrap()),
        n as u32 - 4,
        "the last content record"
    );
    let section = Section::new(&pdb, 0, n).unwrap();
    assert_eq!(section.full_name().as_deref(), Some(m.title.as_str()));
    let exth = |kind: u32| -> Vec<String> {
        header
            .exth_values(kind)
            .map(|v| String::from_utf8(v.to_vec()).unwrap())
            .collect()
    };
    assert_eq!(exth(100), vec!["An Author", "Another Author"]);
    assert_eq!(exth(101), vec!["A Publisher"]);
    assert_eq!(exth(103), vec!["A description & more."]);
    assert_eq!(exth(503), vec![m.title.clone()]);
    assert_eq!(exth(524), vec!["en-GB"]);
    assert_eq!(exth(501), vec!["EBOK"]);
    assert_eq!(exth(113), vec!["B000TEST01"]);
    assert_eq!(exth(504), vec!["B000TEST01"]);
    let fcis = pdb.record(n - 2).unwrap();
    assert_eq!(be_u32(fcis, 20), Some(stream.len() as u32));
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("book.mobi");
    std::fs::write(&file, &output.bytes).unwrap();
    let read = ryn_formats::read_metadata(&file, ryn_api::Format::Mobi).unwrap();
    assert_eq!(read.title.as_deref(), Some(m.title.as_str()));
    assert_eq!(read.authors, m.authors);
    assert_eq!(read.languages, vec!["en-GB".to_owned()]);
    assert!(read.cover.is_some());
}

#[test]
fn the_metadata_comes_from_the_package() {
    let (_dir, path) = epub_file(&showcase_epub());
    let m = MobiMeta::from_epub(&path).unwrap();
    assert_eq!(m.title, "Piranesi");
    assert_eq!(m.authors, vec!["Susanna Clarke".to_owned()]);
    assert_eq!(m.language.as_deref(), Some("en"));
    assert_ne!(m.uid, 0);
}

#[test]
fn a_document_whose_head_has_no_end_tag_keeps_its_text() {
    let document = "<html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>T<body><p>Zoo text.</p></body></html>";
    let nav = xhtml("<nav><ol><li><a href=\"a.xhtml\">One</a></li></ol></nav>");
    let (_dir, path) = epub_file(&epub3(&[("a.xhtml", document)], &nav, &[]));
    let output = epub_to_mobi6(&path, &meta("Zoo")).unwrap();
    assert_sections(&path, &output);
    let stream = String::from_utf8(text_stream(&output.bytes)).unwrap();
    assert!(stream.contains("Zoo text."), "{stream}");
}

#[test]
fn a_creator_with_several_roles_is_an_author_if_one_of_them_is_author() {
    let creators = r##"<dc:creator id="c1">Ann Artist</dc:creator><meta refines="#c1" property="role">ill</meta><meta refines="#c1" property="role">aut</meta><dc:creator id="c2">Bob Writer</dc:creator><meta refines="#c2" property="role">aut</meta><dc:creator id="c3">Cid Editor</dc:creator><meta refines="#c3" property="role">edt</meta>"##;
    let page = "<html><body><p>Text</p></body></html>";
    let epub = epub3_with(creators, &[("c1.xhtml", page)], page, &[]);
    let (_dir, path) = epub_file(&epub);
    assert_eq!(
        MobiMeta::from_epub(&path).unwrap().authors,
        ["Ann Artist", "Bob Writer"]
    );
}
