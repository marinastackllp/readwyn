use std::io::{Cursor, Write};

use ryn_parse::escape;

use crate::huff;

#[derive(Debug, Clone)]
pub struct BookSpec {
    pub title: String,
    pub subtitle: Option<String>,
    pub authors: Vec<String>,
    pub translators: Vec<String>,
    pub identifier: Option<String>,
    pub language: String,
    pub isbn: Option<String>,
    pub description: Option<String>,
    pub publisher: Option<String>,
    /// `YYYY-MM-DD`.
    pub date: Option<String>,
    pub series: Option<(String, f64)>,
    pub subjects: Vec<String>,
    pub chapters: Vec<Vec<String>>,
    pub cover: Option<Vec<u8>>,
    pub page_breaks: Vec<(usize, usize, String)>,
    pub footnotes: Vec<(usize, usize, String)>,
    pub markup: bool,
    pub blocks: Vec<(usize, usize, String)>,
    pub css: Option<String>,
    pub images: Vec<(String, Vec<u8>)>,
    pub toc: Vec<(usize, String)>,
}

impl BookSpec {
    pub fn new(title: &str, author: &str) -> BookSpec {
        BookSpec {
            title: title.to_owned(),
            subtitle: None,
            authors: vec![author.to_owned()],
            translators: Vec::new(),
            identifier: None,
            language: "en".to_owned(),
            isbn: None,
            description: None,
            publisher: None,
            date: None,
            series: None,
            subjects: Vec::new(),
            chapters: vec![vec![format!("This is the text of {title}.")]],
            cover: None,
            page_breaks: Vec::new(),
            footnotes: Vec::new(),
            markup: false,
            blocks: Vec::new(),
            css: None,
            images: Vec::new(),
            toc: Vec::new(),
        }
    }

    fn inner(&self, text: &str) -> String {
        if self.markup {
            text.to_owned()
        } else {
            escape::quoted(text)
        }
    }

    fn blocks_before(&self, chapter: usize, index: usize) -> String {
        self.blocks
            .iter()
            .filter(|(c, p, _)| (*c, *p) == (chapter, index))
            .map(|(_, _, block)| format!("{block}\n"))
            .collect()
    }

    fn head(&self) -> String {
        let link = if self.css.is_some() {
            "<link rel=\"stylesheet\" type=\"text/css\" href=\"../styles/book.css\"/>"
        } else {
            ""
        };
        format!(
            "<head><title>{}</title>{link}<style>p {{ margin: 0 }}</style></head>",
            escape::quoted(&self.title)
        )
    }

    fn ncx(&self) -> String {
        let points: String = self
            .toc
            .iter()
            .enumerate()
            .map(|(i, (chapter, title))| {
                format!(
                    "<navPoint id=\"np{i}\" playOrder=\"{}\"><navLabel><text>{}</text></navLabel><content src=\"text/chapter{}.xhtml\"/></navPoint>",
                    i + 1,
                    escape::quoted(title),
                    chapter + 1
                )
            })
            .collect();
        format!(
            "<?xml version=\"1.0\"?><ncx xmlns=\"http://www.daisy.org/z3986/2005/ncx/\" version=\"2005-1\"><head/><docTitle><text>t</text></docTitle><navMap>{points}</navMap></ncx>"
        )
    }

    pub fn with_chapter_words(title: &str, chapters: &[usize]) -> BookSpec {
        let mut spec = BookSpec::new(title, "Ann Author");
        spec.chapters = chapters
            .iter()
            .map(|n| paragraphs(1, *n, "alpha"))
            .collect();
        spec
    }

    pub fn word_count(&self) -> u64 {
        self.chapters
            .iter()
            .flatten()
            .map(|p| p.split_whitespace().count() as u64)
            .sum()
    }
}

fn write_resources(
    zip: &mut zip::ZipWriter<Cursor<Vec<u8>>>,
    spec: &BookSpec,
    join: &dyn Fn(&str) -> String,
    manifest: &mut String,
) {
    let deflated = crate::zip_options();
    if let Some(css) = &spec.css {
        manifest.push_str("<item id=\"css\" href=\"styles/book.css\" media-type=\"text/css\"/>");
        zip.start_file(join("styles/book.css"), deflated).unwrap();
        zip.write_all(css.as_bytes()).unwrap();
    }
    for (i, (name, bytes)) in spec.images.iter().enumerate() {
        manifest.push_str(&format!(
            "<item id=\"img{i}\" href=\"images/{name}\" media-type=\"image/jpeg\"/>"
        ));
        zip.start_file(join(&format!("images/{name}")), deflated)
            .unwrap();
        zip.write_all(bytes).unwrap();
    }
}

pub fn paragraphs(count: usize, words_each: usize, word: &str) -> Vec<String> {
    (0..count)
        .map(|_| vec![word; words_each].join(" "))
        .collect()
}

fn paragraph(spec: &BookSpec, chapter: usize, index: usize, inner: &str) -> String {
    let page: String = spec
        .page_breaks
        .iter()
        .filter(|(c, p, _)| (*c, *p) == (chapter, index))
        .map(|(_, _, label)| {
            format!("<span epub:type=\"pagebreak\" id=\"page{label}\" title=\"{label}\"/>")
        })
        .collect();
    let notes: String = spec
        .footnotes
        .iter()
        .enumerate()
        .filter(|(_, (c, p, _))| (*c, *p) == (chapter, index))
        .map(|(n, _)| {
            let n = n + 1;
            format!("<a epub:type=\"noteref\" href=\"notes.xhtml#fn{n}\" id=\"fnref{n}\">fn{n}</a>")
        })
        .collect();
    format!("<p>{page}{inner}{notes}</p>\n")
}

fn notes_document(spec: &BookSpec) -> Option<String> {
    if spec.footnotes.is_empty() {
        return None;
    }
    let asides: String = spec
        .footnotes
        .iter()
        .enumerate()
        .map(|(n, (chapter, _, text))| {
            let n = n + 1;
            format!(
                "<aside epub:type=\"footnote\" id=\"fn{n}\"><p><a href=\"chapter{}.xhtml#fnref{n}\">fn{n}</a> {}</p></aside>\n",
                chapter + 1,
                escape::quoted(text)
            )
        })
        .collect();
    Some(format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\"><head><title>Notes</title></head>\n<body>\n{asides}</body></html>"
    ))
}

pub fn epub(spec: &BookSpec) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored = crate::zip_options().compression_method(zip::CompressionMethod::Stored);
    let deflated = crate::zip_options();
    zip.start_file("mimetype", stored).unwrap();
    zip.write_all(b"application/epub+zip").unwrap();
    zip.start_file("META-INF/container.xml", deflated).unwrap();
    zip.write_all(
        br#"<?xml version="1.0"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles>
</container>"#,
    )
    .unwrap();

    let mut metadata = String::new();
    metadata.push_str(&format!(
        "    <dc:title>{}</dc:title>\n",
        escape::quoted(&spec.title)
    ));
    for author in &spec.authors {
        metadata.push_str(&format!(
            "    <dc:creator opf:role=\"aut\">{}</dc:creator>\n",
            escape::quoted(author)
        ));
    }
    if let Some(subtitle) = &spec.subtitle {
        metadata.push_str(&format!(
            "    <dc:title id=\"subtitle\">{}</dc:title>\n    <meta refines=\"#subtitle\" property=\"title-type\">subtitle</meta>\n",
            escape::quoted(subtitle)
        ));
    }
    for translator in &spec.translators {
        metadata.push_str(&format!(
            "    <dc:contributor opf:role=\"trl\">{}</dc:contributor>\n",
            escape::quoted(translator)
        ));
    }
    metadata.push_str(&format!(
        "    <dc:language>{}</dc:language>\n",
        spec.language
    ));
    let identifier = spec.identifier.as_deref();
    metadata.push_str(&format!(
        "    <dc:identifier id=\"uid\">{}</dc:identifier>\n",
        escape::quoted(identifier.unwrap_or("urn:uuid:00000000-0000-4000-8000-000000000000"))
    ));
    if let Some(isbn) = &spec.isbn {
        metadata.push_str(&format!(
            "    <dc:identifier opf:scheme=\"ISBN\">{isbn}</dc:identifier>\n"
        ));
    }
    if let Some(description) = &spec.description {
        metadata.push_str(&format!(
            "    <dc:description>{}</dc:description>\n",
            escape::quoted(description)
        ));
    }
    if let Some(publisher) = &spec.publisher {
        metadata.push_str(&format!(
            "    <dc:publisher>{}</dc:publisher>\n",
            escape::quoted(publisher)
        ));
    }
    if let Some(date) = &spec.date {
        metadata.push_str(&format!("    <dc:date>{date}</dc:date>\n"));
    }
    for subject in &spec.subjects {
        metadata.push_str(&format!(
            "    <dc:subject>{}</dc:subject>\n",
            escape::quoted(subject)
        ));
    }
    if let Some((name, index)) = &spec.series {
        metadata.push_str(&format!(
            "    <meta name=\"calibre:series\" content=\"{}\"/>\n    <meta name=\"calibre:series_index\" content=\"{index}\"/>\n",
            escape::quoted(name)
        ));
    }
    let mut manifest = String::new();
    let mut spine = String::new();
    if spec.cover.is_some() {
        metadata.push_str("    <meta name=\"cover\" content=\"cover-image\"/>\n");
        manifest.push_str(
            "    <item id=\"cover-image\" href=\"images/cover.jpg\" media-type=\"image/jpeg\"/>\n",
        );
    }
    for (index, chapter) in spec.chapters.iter().enumerate() {
        let name = format!("chapter{}.xhtml", index + 1);
        manifest.push_str(&format!(
            "    <item id=\"c{index}\" href=\"text/{name}\" media-type=\"application/xhtml+xml\"/>\n"
        ));
        spine.push_str(&format!("    <itemref idref=\"c{index}\"/>\n"));
        let mut body: String = chapter
            .iter()
            .enumerate()
            .map(|(i, p)| spec.blocks_before(index, i) + &paragraph(spec, index, i, &spec.inner(p)))
            .collect();
        body.push_str(&spec.blocks_before(index, chapter.len()));
        zip.start_file(format!("OEBPS/text/{name}"), deflated)
            .unwrap();
        write!(
            zip,
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\">{}\n<body>\n{body}</body></html>",
            spec.head()
        )
        .unwrap();
    }
    if let Some(notes) = notes_document(spec) {
        manifest.push_str(
            "    <item id=\"notes\" href=\"text/notes.xhtml\" media-type=\"application/xhtml+xml\"/>\n",
        );
        spine.push_str("    <itemref idref=\"notes\" linear=\"no\"/>\n");
        zip.start_file("OEBPS/text/notes.xhtml", deflated).unwrap();
        zip.write_all(notes.as_bytes()).unwrap();
    }
    manifest.push_str(
        "    <item id=\"ncx\" href=\"toc.ncx\" media-type=\"application/x-dtbncx+xml\"/>\n",
    );
    zip.start_file("OEBPS/toc.ncx", deflated).unwrap();
    zip.write_all(spec.ncx().as_bytes()).unwrap();
    write_resources(&mut zip, spec, &|p| format!("OEBPS/{p}"), &mut manifest);
    if let Some(cover) = &spec.cover {
        zip.start_file("OEBPS/images/cover.jpg", stored).unwrap();
        zip.write_all(cover).unwrap();
    }
    zip.start_file("OEBPS/content.opf", deflated).unwrap();
    write!(
        zip,
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<package xmlns=\"http://www.idpf.org/2007/opf\" version=\"2.0\" unique-identifier=\"uid\">\n  <metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:opf=\"http://www.idpf.org/2007/opf\">\n{metadata}  </metadata>\n  <manifest>\n{manifest}  </manifest>\n  <spine toc=\"ncx\">\n{spine}  </spine>\n</package>\n"
    )
    .unwrap();
    zip.finish().unwrap().into_inner()
}

pub fn oeb(spec: &BookSpec) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let deflated = crate::zip_options();
    let mut metadata = format!(
        "      <dc:Title>{}</dc:Title>\n",
        escape::quoted(&spec.title)
    );
    for author in &spec.authors {
        metadata.push_str(&format!(
            "      <dc:Creator role=\"aut\">{}</dc:Creator>\n",
            escape::quoted(author)
        ));
    }
    metadata.push_str(&format!(
        "      <dc:Language>{}</dc:Language>\n",
        spec.language
    ));
    metadata.push_str("      <dc:Identifier id=\"uid\">oeb-fixture-0001</dc:Identifier>\n");
    if let Some(publisher) = &spec.publisher {
        metadata.push_str(&format!(
            "      <dc:Publisher>{}</dc:Publisher>\n",
            escape::quoted(publisher)
        ));
    }
    let mut manifest = String::new();
    let mut spine = String::new();
    for (index, chapter) in spec.chapters.iter().enumerate() {
        let name = format!("chap{:02}.htm", index + 1);
        manifest.push_str(&format!(
            "    <item id=\"c{index}\" href=\"{name}\" media-type=\"text/x-oeb1-document\"/>\n"
        ));
        spine.push_str(&format!("    <itemref idref=\"c{index}\"/>\n"));
        let body: String = chapter
            .iter()
            .map(|p| format!("<P>{}</P>\n", spec.inner(p)))
            .collect();
        zip.start_file(name, deflated).unwrap();
        write!(
            zip,
            "<?xml version=\"1.0\"?>\n<!DOCTYPE html PUBLIC \"+//ISBN 0-9673008-1-9//DTD OEB 1.2 Document//EN\" \"http://openebook.org/dtds/oeb-1.2/oebdoc12.dtd\">\n<HTML><HEAD><TITLE>{}</TITLE></HEAD>\n<BODY>\n{body}</BODY></HTML>\n",
            escape::quoted(&spec.title)
        )
        .unwrap();
    }
    zip.start_file("book.opf", deflated).unwrap();
    write!(
        zip,
        "<?xml version=\"1.0\"?>\n<!DOCTYPE package PUBLIC \"+//ISBN 0-9673008-1-9//DTD OEB 1.2 Package//EN\" \"http://openebook.org/dtds/oeb-1.2/oebpkg12.dtd\">\n<package unique-identifier=\"uid\">\n  <metadata>\n    <dc-metadata xmlns:dc=\"http://purl.org/dc/elements/1.0/\" xmlns:oebpackage=\"http://openebook.org/namespaces/oeb-package/1.0/\">\n{metadata}    </dc-metadata>\n  </metadata>\n  <manifest>\n{manifest}  </manifest>\n  <spine>\n{spine}  </spine>\n</package>\n"
    )
    .unwrap();
    zip.finish().unwrap().into_inner()
}

pub fn kepub_spans(paragraphs: &[String]) -> Vec<Vec<(String, String)>> {
    paragraphs
        .iter()
        .enumerate()
        .map(|(p, paragraph)| {
            let mut sentences = Vec::new();
            let mut rest = paragraph.as_str();
            while let Some(i) = rest.find(". ") {
                sentences.push(rest[..i + 2].to_owned());
                rest = &rest[i + 2..];
            }
            if !rest.is_empty() {
                sentences.push(rest.to_owned());
            }
            sentences
                .into_iter()
                .enumerate()
                .map(|(s, text)| (format!("kobo.{}.{}", p + 1, s + 1), text))
                .collect()
        })
        .collect()
}

pub fn kepub(spec: &BookSpec, folder: &str) -> Vec<u8> {
    let join = |path: &str| {
        if folder.is_empty() {
            path.to_owned()
        } else {
            format!("{folder}/{path}")
        }
    };
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored = crate::zip_options().compression_method(zip::CompressionMethod::Stored);
    let deflated = crate::zip_options();
    zip.start_file("mimetype", stored).unwrap();
    zip.write_all(b"application/epub+zip").unwrap();
    zip.start_file("META-INF/container.xml", deflated).unwrap();
    write!(
        zip,
        "<?xml version=\"1.0\"?><container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\"><rootfiles><rootfile full-path=\"{}\" media-type=\"application/oebps-package+xml\"/></rootfiles></container>",
        join("content.opf")
    )
    .unwrap();
    let mut manifest = String::new();
    let mut spine = String::new();
    for (index, chapter) in spec.chapters.iter().enumerate() {
        let name = format!("text/chapter{}.xhtml", index + 1);
        manifest.push_str(&format!(
            "<item id=\"c{index}\" href=\"{name}\" media-type=\"application/xhtml+xml\"/>"
        ));
        spine.push_str(&format!("<itemref idref=\"c{index}\"/>"));
        let body: String = kepub_spans(chapter)
            .into_iter()
            .enumerate()
            .map(|(i, sentences)| {
                let spans: String = sentences
                    .into_iter()
                    .map(|(id, text)| {
                        format!(
                            "<span class=\"koboSpan\" id=\"{id}\">{}</span>",
                            spec.inner(&text)
                        )
                    })
                    .collect();
                spec.blocks_before(index, i) + &paragraph(spec, index, i, &spans)
            })
            .collect::<String>()
            + &spec.blocks_before(index, chapter.len());
        zip.start_file(join(&name), deflated).unwrap();
        write!(
            zip,
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\">{}\n<body><div class=\"book-inner\">\n{body}</div></body></html>",
            spec.head()
        )
        .unwrap();
    }
    if let Some(notes) = notes_document(spec) {
        manifest.push_str(
            "<item id=\"notes\" href=\"text/notes.xhtml\" media-type=\"application/xhtml+xml\"/>",
        );
        spine.push_str("<itemref idref=\"notes\" linear=\"no\"/>");
        zip.start_file(join("text/notes.xhtml"), deflated).unwrap();
        zip.write_all(notes.as_bytes()).unwrap();
    }
    write_resources(&mut zip, spec, &join, &mut manifest);
    zip.start_file(join("content.opf"), deflated).unwrap();
    let creators: String = spec
        .authors
        .iter()
        .map(|author| format!("<dc:creator>{}</dc:creator>", escape::quoted(author)))
        .collect();
    write!(
        zip,
        "<?xml version=\"1.0\" encoding=\"utf-8\"?><package xmlns=\"http://www.idpf.org/2007/opf\" version=\"2.0\"><metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\"><dc:title>{}</dc:title>{creators}</metadata><manifest>{manifest}</manifest><spine>{spine}</spine></package>",
        escape::quoted(&spec.title)
    )
    .unwrap();
    zip.finish().unwrap().into_inner()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MobiCompression {
    None,
    PalmDoc,
    Huff,
}

const MOBI_RECORD_SIZE: usize = 4096;

pub fn mobi(spec: &BookSpec, compression: MobiCompression) -> Vec<u8> {
    let html = format!(
        "<html><head><guide></guide></head><body>{}</body></html>",
        spec.chapters
            .iter()
            .flatten()
            .map(|p| format!("<p>{}</p>", escape::quoted(p)))
            .collect::<String>()
    );
    let text = html.as_bytes();
    let mut chunks: Vec<&[u8]> = Vec::new();
    let mut start = 0;
    while start < text.len() {
        let mut end = (start + MOBI_RECORD_SIZE).min(text.len());
        while end < text.len() && (text[end] & 0xC0) == 0x80 {
            end -= 1;
        }
        chunks.push(&text[start..end]);
        start = end;
    }
    let text_records: Vec<Vec<u8>> = chunks
        .iter()
        .map(|chunk| match compression {
            MobiCompression::None => chunk.to_vec(),
            MobiCompression::PalmDoc => palmdoc_literals(chunk),
            MobiCompression::Huff => {
                let phrases: Vec<usize> = chunk.iter().map(|&b| usize::from(b)).collect();
                huff::pack(&phrases, 8)
            }
        })
        .collect();
    let tables = match compression {
        MobiCompression::None | MobiCompression::PalmDoc => Vec::new(),
        MobiCompression::Huff => {
            let bytes: Vec<u8> = (0..=u8::MAX).collect();
            let phrases: Vec<(&[u8], bool)> = bytes.chunks(1).map(|b| (b, true)).collect();
            vec![huff::huff_record(8), huff::cdic_record(&phrases)]
        }
    };

    let mut exth_records: Vec<(u32, Vec<u8>)> = Vec::new();
    for author in &spec.authors {
        exth_records.push((100, author.as_bytes().to_vec()));
    }
    if let Some(publisher) = &spec.publisher {
        exth_records.push((101, publisher.as_bytes().to_vec()));
    }
    if let Some(description) = &spec.description {
        exth_records.push((103, description.as_bytes().to_vec()));
    }
    if let Some(isbn) = &spec.isbn {
        exth_records.push((104, isbn.as_bytes().to_vec()));
    }
    for subject in &spec.subjects {
        exth_records.push((105, subject.as_bytes().to_vec()));
    }
    if let Some(date) = &spec.date {
        exth_records.push((106, date.as_bytes().to_vec()));
    }
    exth_records.push((503, spec.title.as_bytes().to_vec()));
    exth_records.push((524, spec.language.as_bytes().to_vec()));
    let has_cover = spec.cover.is_some();
    if has_cover {
        exth_records.push((201, 0u32.to_be_bytes().to_vec()));
    }
    let mut exth = Vec::new();
    for (kind, data) in &exth_records {
        exth.extend_from_slice(&kind.to_be_bytes());
        exth.extend_from_slice(&(data.len() as u32 + 8).to_be_bytes());
        exth.extend_from_slice(data);
    }
    let exth_len = 12 + exth.len();
    let exth_padding = (4 - exth_len % 4) % 4;
    let mut exth_block = Vec::new();
    exth_block.extend_from_slice(b"EXTH");
    exth_block.extend_from_slice(&(exth_len as u32).to_be_bytes());
    exth_block.extend_from_slice(&(exth_records.len() as u32).to_be_bytes());
    exth_block.extend_from_slice(&exth);
    exth_block.extend(std::iter::repeat_n(0u8, exth_padding));

    const MOBI_HEADER_LEN: usize = 232;
    let first_table = text_records.len() as u32 + 1;
    let first_image = first_table + tables.len() as u32;
    let full_name = spec.title.as_bytes();
    let full_name_offset = 16 + MOBI_HEADER_LEN + exth_block.len();
    let mut record0 = vec![0u8; 16 + MOBI_HEADER_LEN];
    let put16 =
        |buf: &mut Vec<u8>, at: usize, v: u16| buf[at..at + 2].copy_from_slice(&v.to_be_bytes());
    let put32 =
        |buf: &mut Vec<u8>, at: usize, v: u32| buf[at..at + 4].copy_from_slice(&v.to_be_bytes());
    put16(
        &mut record0,
        0,
        match compression {
            MobiCompression::None => 1,
            MobiCompression::PalmDoc => 2,
            MobiCompression::Huff => 17480,
        },
    );
    put32(&mut record0, 4, text.len() as u32);
    put16(&mut record0, 8, text_records.len() as u16);
    put16(&mut record0, 10, MOBI_RECORD_SIZE as u16);
    record0[16..20].copy_from_slice(b"MOBI");
    put32(&mut record0, 0x14, MOBI_HEADER_LEN as u32);
    put32(&mut record0, 0x18, 2);
    put32(&mut record0, 0x1C, 65001);
    put32(&mut record0, 0x20, 0x1234_5678);
    put32(&mut record0, 0x24, 6);
    put32(&mut record0, 0x50, text_records.len() as u32 + 1);
    put32(&mut record0, 0x54, full_name_offset as u32);
    put32(&mut record0, 0x58, full_name.len() as u32);
    put32(
        &mut record0,
        0x6C,
        if has_cover { first_image } else { u32::MAX },
    );
    if !tables.is_empty() {
        put32(&mut record0, 0x70, first_table);
        put32(&mut record0, 0x74, tables.len() as u32);
    }
    put32(&mut record0, 0x80, 0x40);
    put16(&mut record0, 0xF2, 0);
    record0.extend_from_slice(&exth_block);
    record0.extend_from_slice(full_name);
    record0.extend_from_slice(&[0, 0]);
    while !record0.len().is_multiple_of(4) {
        record0.push(0);
    }

    let mut records = vec![record0];
    records.extend(text_records);
    records.extend(tables);
    if let Some(cover) = &spec.cover {
        records.push(cover.clone());
    }
    records.push(vec![0xE9, 0x8E, 0x0D, 0x0A]);

    let mut out = Vec::new();
    let mut name = spec
        .title
        .as_bytes()
        .iter()
        .copied()
        .filter(|b| b.is_ascii_alphanumeric())
        .take(31)
        .collect::<Vec<u8>>();
    if name.is_empty() {
        name.extend_from_slice(b"book");
    }
    name.resize(32, 0);
    out.extend_from_slice(&name);
    out.extend_from_slice(&[0u8; 4]);
    out.extend_from_slice(&[0u8; 24]);
    out.extend_from_slice(b"BOOKMOBI");
    out.extend_from_slice(&[0u8; 8]);
    out.extend_from_slice(&(records.len() as u16).to_be_bytes());
    let mut offset = 78 + records.len() * 8 + 2;
    for (index, record) in records.iter().enumerate() {
        out.extend_from_slice(&(offset as u32).to_be_bytes());
        out.extend_from_slice(&((index as u32 * 2) & 0x00FF_FFFF).to_be_bytes());
        offset += record.len();
    }
    out.extend_from_slice(&[0, 0]);
    for record in records {
        out.extend_from_slice(&record);
    }
    out
}

fn palmdoc_literals(input: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < input.len() {
        let b = input[i];
        if b == 0 || (0x09..=0x7F).contains(&b) {
            out.push(b);
            i += 1;
        } else {
            let run = input[i..].iter().take(8).count();
            out.push(run as u8);
            out.extend_from_slice(&input[i..i + run]);
            i += run;
        }
    }
    out
}

fn pdf_string(text: &str) -> String {
    if text.is_ascii() {
        format!(
            "({})",
            text.replace('\\', "\\\\")
                .replace('(', "\\(")
                .replace(')', "\\)")
        )
    } else {
        let mut hex = String::from("<FEFF");
        for unit in text.encode_utf16() {
            hex.push_str(&format!("{unit:04X}"));
        }
        hex.push('>');
        hex
    }
}

/// Page text must be ASCII, because the page font is Helvetica.
pub fn pdf(spec: &BookSpec) -> Vec<u8> {
    let mut objects: Vec<String> = Vec::new();
    let page_count = spec.chapters.len().max(1);
    let kids: Vec<String> = (0..page_count)
        .map(|i| format!("{} 0 R", 5 + i * 2))
        .collect();
    objects.push("<< /Type /Catalog /Pages 2 0 R >>".to_owned());
    objects.push(format!(
        "<< /Type /Pages /Kids [{}] /Count {page_count} >>",
        kids.join(" ")
    ));
    objects.push("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_owned());
    let mut info = format!(
        "<< /Title {} /Author {} /Producer (ryn-fixtures)",
        pdf_string(&spec.title),
        pdf_string(&spec.authors.join(", "))
    );
    if !spec.subjects.is_empty() {
        info.push_str(&format!(
            " /Keywords {}",
            pdf_string(&spec.subjects.join(", "))
        ));
    }
    if let Some(date) = &spec.date {
        info.push_str(&format!(
            " /CreationDate (D:{}000000Z)",
            date.replace('-', "")
        ));
    }
    info.push_str(" >>");
    objects.push(info);
    for index in 0..page_count {
        let paragraphs = spec.chapters.get(index).cloned().unwrap_or_default();
        let mut content = String::from("BT /F1 11 Tf 14 TL 50 780 Td\n");
        for paragraph in paragraphs {
            content.push_str(&format!("{} Tj T*\n", pdf_string(&paragraph)));
        }
        content.push_str("ET");
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>",
            6 + index * 2
        ));
        objects.push(format!(
            "<< /Length {} >>\nstream\n{content}\nendstream",
            content.len()
        ));
    }
    let mut out = String::from("%PDF-1.4\n");
    let mut offsets = Vec::new();
    for (index, object) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.push_str(&format!("{} 0 obj\n{object}\nendobj\n", index + 1));
    }
    let xref = out.len();
    out.push_str(&format!(
        "xref\n0 {}\n0000000000 65535 f \n",
        objects.len() + 1
    ));
    for offset in offsets {
        out.push_str(&format!("{offset:010} 00000 n \n"));
    }
    out.push_str(&format!(
        "trailer\n<< /Size {} /Root 1 0 R /Info 4 0 R >>\nstartxref\n{xref}\n%%EOF\n",
        objects.len() + 1
    ));
    out.into_bytes()
}

pub fn add_run_files(folder: &std::path::Path) -> Vec<std::path::PathBuf> {
    std::fs::create_dir_all(folder).unwrap();
    let epub_file = folder.join("piranesi.epub");
    let piranesi = BookSpec::new("Piranesi", "Susanna Clarke");
    std::fs::write(&epub_file, epub(&piranesi)).unwrap();
    let mobi_file = folder.join("the-lantern-shore.mobi");
    let mut shore = BookSpec::new("The Lantern Shore", "Ada Brook");
    shore.chapters = vec![paragraphs(6, 40, "lantern")];
    std::fs::write(&mobi_file, mobi(&shore, MobiCompression::PalmDoc)).unwrap();
    let broken = folder.join("broken.epub");
    std::fs::write(&broken, b"not a book").unwrap();
    vec![epub_file, mobi_file, broken]
}

pub fn cbz(title: &str, writer: &str, pages: usize) -> Vec<u8> {
    cbz_sized(title, writer, pages, 400, 600)
}

pub fn cbz_sized(title: &str, writer: &str, pages: usize, width: u16, height: u16) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored = crate::zip_options().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("ComicInfo.xml", crate::zip_options())
        .unwrap();
    write!(
        zip,
        "<?xml version=\"1.0\" encoding=\"utf-8\"?><ComicInfo><Title>{}</Title><Writer>{}</Writer><PageCount>{pages}</PageCount></ComicInfo>",
        escape::quoted(title),
        escape::quoted(writer)
    )
    .unwrap();
    for page in 0..pages {
        let shade = u8::try_from(page * 37 % 200).unwrap_or(0);
        zip.start_file(format!("{:03}.jpg", page + 1), stored)
            .unwrap();
        zip.write_all(&cover_jpeg_sized(
            [240, 230 - shade / 2, 200],
            [40 + shade, 60, 120],
            width,
            height,
        ))
        .unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// As one real font of some hundred, it starts with `<` and has no NUL byte in its obfuscated part:
/// the first 1,040 bytes, XOR the key.
pub fn obfuscated_font() -> Vec<u8> {
    let key = *b"\x3c\x9b\x47\xe2\x1d\x6a\xf5\x38\xc1\x7e\x13\xaa\x59\xd4\x26\x8f\x70\xbd\x1b\x64";
    let plain = (0..4_096u32).map(|i| {
        if i % 5 == 1 {
            1 + (i / 7 % 15) as u8
        } else {
            0
        }
    });
    let mut font: Vec<u8> = plain
        .enumerate()
        .map(|(i, byte)| if i < 1_040 { byte ^ key[i % 20] } else { byte })
        .collect();
    font.extend_from_slice(b"glyf<!-- <x> -->");
    font
}

pub fn cover_jpeg(top: [u8; 3], bottom: [u8; 3]) -> Vec<u8> {
    cover_jpeg_sized(top, bottom, 120, 180)
}

pub fn cover_jpeg_sized(top: [u8; 3], bottom: [u8; 3], width: u16, height: u16) -> Vec<u8> {
    let mut pixels = Vec::with_capacity(width as usize * height as usize * 3);
    for y in 0..height {
        let t = y as f32 / (height - 1) as f32;
        let pixel: [u8; 3] =
            std::array::from_fn(|c| (top[c] as f32 * (1.0 - t) + bottom[c] as f32 * t) as u8);
        pixels.extend_from_slice(&pixel.repeat(width as usize));
    }
    let mut out = Vec::new();
    jpeg_encoder::Encoder::new(&mut out, 85)
        .encode(&pixels, width, height, jpeg_encoder::ColorType::Rgb)
        .expect("the cover encodes");
    out
}

const SHOWCASE_SENTENCES: [&str; 24] = [
    "The house had more halls than anyone had counted",
    "Each morning the light came through the high windows at a slightly different angle",
    "I walked to the western halls to measure the tide marks on the stairs",
    "The statues stood in rows, each one turned a little towards the next",
    "A gull had built its nest on the shoulder of a stone woman holding a beehive",
    "Water moved in the lower halls with a sound like slow breathing",
    "I wrote the date in my journal and drew a small map of the vestibule",
    "Some doors opened onto halls that were completely dry and very quiet",
    "The clouds in the upper halls drifted between the columns like grey animals",
    "I found three fish in a shallow pool and returned them to deeper water",
    "My notes for the year filled two notebooks and part of a third",
    "The marble was warm where the sun had rested on it all afternoon",
    "At night I counted the stars that showed through the broken roof",
    "There was salt on every surface, fine and white like flour",
    "I keep a list of the statues that I like best, and why",
    "The tide would come at the fourth hour, so I climbed to the second floor",
    "Nothing in the house is wasted, and nothing is ever entirely lost",
    "The echo of my footsteps returned to me from a hall I had never seen",
    "I mended my shoes with a strip of leather and some fishing line",
    "A wind came from the north and rattled the panes of every window",
    "In the eastern halls the statues are smaller and they look tired",
    "I believe the house is kind, although it is also very large",
    "The birds know the hours better than I do and they are never late",
    "When the water went down I found a shell the colour of a sunset",
];

pub fn prose(seed: usize, count: usize, sentences: usize) -> Vec<String> {
    (0..count)
        .map(|i| showcase_paragraph(seed + i, sentences))
        .collect()
}

fn showcase_paragraph(seed: usize, sentences: usize) -> String {
    (0..sentences)
        .map(|i| {
            format!(
                "{}.",
                SHOWCASE_SENTENCES[(seed * 7 + i * 5) % SHOWCASE_SENTENCES.len()]
            )
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn showcase(title: &str, author: &str) -> BookSpec {
    let mut spec = BookSpec::new(title, author);
    spec.markup = true;
    let mut first: Vec<String> = (0..18).map(|i| showcase_paragraph(i, 5)).collect();
    first[1] = format!(
        "{} I call it <em>the House</em>, and the <span class=\"sc\">Other</span> calls it nothing at all. {}",
        showcase_paragraph(30, 2),
        showcase_paragraph(31, 2)
    );
    first[4] = "அறம் என்பது ஒரு கதை. இது இரண்டாம் பத்தி, ஒரு வீட்டின் கதை.".to_owned();
    let second: Vec<String> = (0..10).map(|i| showcase_paragraph(40 + i, 4)).collect();
    let third: Vec<String> = (0..6).map(|i| showcase_paragraph(60 + i, 3)).collect();
    spec.chapters = vec![first, second, third];
    spec.blocks = vec![
        (0, 0, "<h1 class=\"chapter\">The First Hall</h1>".to_owned()),
        (
            0,
            3,
            "<blockquote><p>The beauty of the house is immeasurable; its kindness infinite.</p></blockquote>"
                .to_owned(),
        ),
        (
            0,
            6,
            "<ul><li>The tide tables</li><li>The list of statues</li><li>The map of the halls</li></ul>"
                .to_owned(),
        ),
        (
            0,
            9,
            "<div class=\"figure\"><img src=\"../images/hall.jpg\" alt=\"A hall of statues\"/><p class=\"caption\">The First Vestibule</p></div>"
                .to_owned(),
        ),
        (
            0,
            12,
            "<table><tr><th>Hall</th><th>Statues</th></tr><tr><td>First Vestibule</td><td>48</td></tr><tr><td>Western Halls</td><td>112</td></tr></table>"
                .to_owned(),
        ),
        (1, 0, "<h1 class=\"chapter\">The Drowned Halls</h1>".to_owned()),
        (2, 0, "<h1 class=\"chapter\">Notes on the Tides</h1>".to_owned()),
        (
            2,
            6,
            "<ol><li>Low water at the first hour.</li><li>High water at the fourth hour.</li></ol><hr/><p class=\"end\">End of the notes.</p>"
                .to_owned(),
        ),
    ];
    spec.footnotes = vec![
        (0, 2, "The Other comes on Tuesdays and Fridays.".to_owned()),
        (1, 3, "Measured with a knotted string.".to_owned()),
    ];
    spec.page_breaks = vec![(0, 0, "1".into()), (0, 8, "2".into()), (1, 0, "3".into())];
    spec.css = Some(
        "p { text-indent: 1.5em; margin: 0 }\n\
         h1.chapter { text-align: center; margin-bottom: 1em }\n\
         .sc { font-variant: small-caps }\n\
         .caption { text-align: center; font-style: italic; text-indent: 0 }\n\
         .end { text-align: center; text-indent: 0 }\n"
            .to_owned(),
    );
    spec.images = vec![(
        "hall.jpg".to_owned(),
        cover_jpeg([200, 190, 170], [90, 80, 70]),
    )];
    spec.toc = vec![
        (0, "The First Hall".to_owned()),
        (1, "The Drowned Halls".to_owned()),
        (2, "Notes on the Tides".to_owned()),
    ];
    spec
}

#[cfg(test)]
#[path = "books_tests.rs"]
mod tests;
