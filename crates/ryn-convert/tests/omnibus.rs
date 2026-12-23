//! EPUB merge and split: synthetic books for each rule, and
//! the books of the corpus through `epubcheck`.

mod support;

use std::collections::BTreeMap;
use std::io::Read;
use std::path::PathBuf;

use ryn_convert::inspect;
use ryn_convert::omnibus::{
    MergeBook, MergeOptions, NewBook, SplitOptions, SplitPart, merge, outline, split,
};
use ryn_fixtures::books::{BookSpec, paragraphs};
use support::{cache, epubcheck, parallel, sha256, write_atomic};

fn files(epub: &[u8]) -> BTreeMap<String, Vec<u8>> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(epub)).unwrap();
    let mut out = BTreeMap::new();
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).unwrap();
        let mut data = Vec::new();
        f.read_to_end(&mut data).unwrap();
        out.insert(f.name().to_owned(), data);
    }
    out
}

fn text_of(files: &BTreeMap<String, Vec<u8>>, name: &str) -> String {
    String::from_utf8(files[name].clone()).unwrap()
}

fn keep(epub: &[u8]) -> PathBuf {
    let path = cache().join(format!("omnibus-{}.epub", sha256(epub)));
    write_atomic(&path, epub);
    path
}

fn canonical(epub: &[u8]) -> String {
    inspect::epub(&keep(epub)).unwrap().text
}

const PNG: &[u8] = &[
    0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0, 0x0D, b'I', b'H', b'D', b'R', 0, 0, 0,
    1, 0, 0, 0, 1, 8, 6, 0, 0, 0, 0x1F, 0x15, 0xC4, 0x89, 0, 0, 0, 0x0D, b'I', b'D', b'A', b'T',
    0x78, 0x9C, 0x63, 0xF8, 0xCF, 0xC0, 0xF0, 0x1F, 0, 0x05, 0x00, 0x01, 0xFF, 0x89, 0x99, 0x3D,
    0x1D, 0, 0, 0, 0, b'I', b'E', b'N', b'D', 0xAE, 0x42, 0x60, 0x82,
];

fn book(title: &str, word: &str, image: &[u8]) -> Vec<u8> {
    let mut spec = BookSpec::new(title, "Ann Author");
    spec.chapters = vec![paragraphs(3, 20, word), paragraphs(2, 15, word)];
    spec.toc = vec![(0, "One".into()), (1, "Two".into())];
    spec.css = Some("p { text-indent: 1em } .i { background: url(../images/shared.png) }".into());
    spec.images = vec![("shared.png".into(), image.to_vec())];
    spec.blocks = vec![(
        0,
        0,
        "<p><img src=\"../images/shared.png\" alt=\"\"/></p>".into(),
    )];
    ryn_fixtures::books::epub(&spec)
}

fn new_book(title: &str, uid: &str) -> NewBook {
    NewBook {
        title: title.into(),
        authors: vec!["Ann Author".into()],
        series: None,
        uid: uid.into(),
    }
}

fn two_books(cover_pages: bool) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    let a = book("First", "alpha", PNG);
    let b = book("Second", "beta", PNG);
    let merged = merge(
        &[
            MergeBook {
                epub: a.clone(),
                title: "First".into(),
                cover: Some(PNG.to_vec()),
            },
            MergeBook {
                epub: b.clone(),
                title: "Second".into(),
                cover: None,
            },
        ],
        &MergeOptions {
            book: new_book(
                "First & Second",
                "urn:uuid:11111111-2222-4333-8444-555555555555",
            ),
            cover: Some(PNG.to_vec()),
            cover_pages,
        },
    )
    .unwrap();
    (a, b, merged)
}

#[test]
fn a_merge_keeps_each_book_in_its_folder_and_stores_a_shared_image_once() {
    let (_, _, merged) = two_books(false);
    let f = files(&merged);
    assert!(
        f.contains_key("book-1/OEBPS/text/chapter1.xhtml"),
        "{:?}",
        f.keys()
    );
    assert!(f.contains_key("book-2/OEBPS/text/chapter1.xhtml"));
    assert!(f.contains_key("book-1/OEBPS/styles/book.css"));
    assert!(f.contains_key("book-2/OEBPS/styles/book.css"));
    // The image with the same bytes is stored once, and the second book points to it.
    assert!(f.contains_key("book-1/OEBPS/images/shared.png"));
    assert!(!f.contains_key("book-2/OEBPS/images/shared.png"));
    let chapter = text_of(&f, "book-2/OEBPS/text/chapter1.xhtml");
    assert!(
        chapter.contains("src=\"../../../book-1/OEBPS/images/shared.png\""),
        "{chapter}"
    );
    let css = text_of(&f, "book-2/OEBPS/styles/book.css");
    assert!(
        css.contains("url(../../../book-1/OEBPS/images/shared.png)"),
        "{css}"
    );
    let opf = text_of(&f, "content.opf");
    assert!(
        opf.contains("<dc:identifier id=\"uid\">urn:uuid:11111111-2222-4333-8444-555555555555</dc:identifier>"),
        "{opf}"
    );
    assert!(
        opf.contains("<dc:title>First &amp; Second</dc:title>"),
        "{opf}"
    );
    assert!(opf.contains("properties=\"cover-image\""), "{opf}");
    let nav = text_of(&f, "nav.xhtml");
    assert!(!nav.contains("page-list"), "{nav}");
    assert_eq!(
        inspect::epub(&keep(&merged))
            .unwrap()
            .toc
            .iter()
            .map(|(l, _)| l.as_str())
            .collect::<Vec<_>>(),
        ["First", "One", "Two", "Second", "One", "Two"]
    );
    let ncx = text_of(&f, "toc.ncx");
    let labels: Vec<&str> = ncx
        .split("<text>")
        .skip(2)
        .map(|s| s.split('<').next().unwrap())
        .collect();
    assert_eq!(labels, ["First", "One", "Two", "Second", "One", "Two"]);
    assert!(ncx.contains("<navPoint id=\"navpoint-1\" playOrder=\"1\"><navLabel><text>First</text></navLabel><content src=\"book-1/OEBPS/text/chapter1.xhtml\"/>\n<navPoint"), "{ncx}");
}

#[test]
fn start_each_book_with_its_cover_adds_a_cover_page_without_text() {
    let (a, b, merged) = two_books(true);
    let f = files(&merged);
    let opf = text_of(&f, "content.opf");
    let spine: Vec<&str> = opf
        .split("<itemref idref=\"")
        .skip(1)
        .map(|s| s.split('"').next().unwrap())
        .collect();
    assert_eq!(spine[0], "cover-page-1", "{opf}");
    // The second book has no cover of its own and none was given: no cover page.
    assert!(!opf.contains("cover-page-2"), "{opf}");
    let page = text_of(&f, "cover-1.xhtml");
    assert!(
        page.contains("src=\"book-1/OEBPS/images/shared.png\""),
        "{page}"
    );
    // The cover page adds no text.
    let text = canonical(&merged);
    assert_eq!(text, format!("{} {}", canonical(&a), canonical(&b)));
}

#[test]
fn a_merged_book_splits_back_into_its_books_with_the_same_text() {
    let (a, b, merged) = two_books(true);
    let entries = outline(&merged).unwrap();
    let starts: Vec<usize> = entries
        .entries
        .iter()
        .enumerate()
        .filter(|(_, e)| e.depth == 0)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(starts, [0, 3]);
    assert_eq!(entries.entries[0].words_before, 0);
    assert_eq!(
        entries.entries[3].words_before,
        canonical(&a).split_whitespace().count() as u64
    );
    let parts = split(
        &merged,
        &SplitOptions {
            parts: starts
                .iter()
                .enumerate()
                .map(|(k, &entry)| SplitPart {
                    entry,
                    book: new_book(&entries.entries[entry].label, &format!("urn:uuid:{k}")),
                })
                .collect(),
        },
    )
    .unwrap();
    assert_eq!(parts.len(), 2);
    assert_eq!(canonical(&parts[0]), canonical(&a));
    assert_eq!(canonical(&parts[1]), canonical(&b));
    // Each new book holds only the files that its documents use.
    let first = files(&parts[0]);
    assert!(
        first.keys().all(|k| !k.starts_with("book-2/")),
        "{:?}",
        first.keys()
    );
    let second = files(&parts[1]);
    assert!(
        second.contains_key("book-1/OEBPS/images/shared.png"),
        "{:?}",
        second.keys()
    );
    assert!(!second.contains_key("cover-1.xhtml"));
    let opf = text_of(&second, "content.opf");
    assert!(opf.contains("<dc:title>Second</dc:title>"), "{opf}");
    assert!(!opf.contains("cover-image"), "{opf}");
    assert_eq!(
        inspect::epub(&keep(&parts[1]))
            .unwrap()
            .toc
            .iter()
            .map(|(l, _)| l.as_str())
            .collect::<Vec<_>>(),
        ["Second", "One", "Two"]
    );
}

#[test]
fn a_split_in_the_middle_of_a_document_repeats_the_open_parents() {
    let mut spec = BookSpec::new("Omnibus", "Ann Author");
    spec.markup = true;
    spec.chapters = vec![vec![
        "<span>Intro text.</span>".into(),
        "First words.".into(),
        "Second words.".into(),
    ]];
    spec.blocks = vec![
        (
            0,
            1,
            "<section class=\"bk\"><h2 id=\"b1\">Book One</h2>".into(),
        ),
        (
            0,
            2,
            "</section><section class=\"bk\"><h2 id=\"b2\">Book Two</h2>".into(),
        ),
        (0, 3, "</section>".into()),
    ];
    let mut epub = ryn_fixtures::books::epub(&spec);
    // The fixture's NCX points at chapters; a table of contents with the two IDs.
    let mut f = files(&epub);
    let ncx = "<?xml version=\"1.0\"?><ncx xmlns=\"http://www.daisy.org/z3986/2005/ncx/\" version=\"2005-1\"><head/><docTitle><text>O</text></docTitle><navMap><navPoint id=\"a\" playOrder=\"1\"><navLabel><text>Book One</text></navLabel><content src=\"text/chapter1.xhtml#b1\"/></navPoint><navPoint id=\"b\" playOrder=\"2\"><navLabel><text>Book Two</text></navLabel><content src=\"text/chapter1.xhtml#b2\"/></navPoint></navMap></ncx>";
    f.insert("OEBPS/toc.ncx".into(), ncx.as_bytes().to_vec());
    epub = zip_files(&f);
    let parts = split(
        &epub,
        &SplitOptions {
            parts: vec![
                SplitPart {
                    entry: 0,
                    book: new_book("Book One", "urn:uuid:a"),
                },
                SplitPart {
                    entry: 1,
                    book: new_book("Book Two", "urn:uuid:b"),
                },
            ],
        },
    )
    .unwrap();
    let one = canonical(&parts[0]);
    let two = canonical(&parts[1]);
    assert!(one.starts_with("Book One First words."), "{one}");
    assert!(!one.contains("Intro"), "{one}");
    assert_eq!(two, "Book Two Second words.");
    let html = text_of(&files(&parts[1]), "OEBPS/text/chapter1.xhtml");
    assert!(
        html.contains("<section class=\"bk\"><h2 id=\"b2\">"),
        "{html}"
    );
}

fn zip_files(files: &BTreeMap<String, Vec<u8>>) -> Vec<u8> {
    use std::io::Write;
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    zip.start_file("mimetype", stored).unwrap();
    zip.write_all(&files["mimetype"]).unwrap();
    for (name, data) in files.iter().filter(|(n, _)| *n != "mimetype") {
        zip.start_file(name.as_str(), stored).unwrap();
        zip.write_all(data).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

#[test]
fn two_entries_at_one_place_are_refused() {
    let (_, _, merged) = two_books(false);
    // "First" and its "One" both start at the first document of the first book.
    let result = split(
        &merged,
        &SplitOptions {
            parts: vec![
                SplitPart {
                    entry: 0,
                    book: new_book("A", "urn:uuid:a"),
                },
                SplitPart {
                    entry: 1,
                    book: new_book("B", "urn:uuid:b"),
                },
            ],
        },
    );
    let error = result.unwrap_err().to_string();
    assert!(
        error.contains("“First” and “One” start at the same place"),
        "{error}"
    );
}

/// An `epubcheck` error without its place in the file: the code, the file in the book
/// without the folder of a merged book, and the message.
const CONTAINER: &str = r#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#;

/// An EPUB 3 of one package file `OEBPS/content.opf` with these manifest items and spine,
/// a navigation document with these entries (`href`, label), and the other files.
fn epub3(
    title: &str,
    manifest: &str,
    spine: &str,
    nav: &[(&str, &str)],
    others: &[(&str, &[u8])],
) -> Vec<u8> {
    let opf = format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="uid">
<metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
<dc:identifier id="uid">urn:uuid:{}</dc:identifier>
<dc:title>{title}</dc:title>
<dc:creator>Ann Author</dc:creator>
<dc:language>en</dc:language>
<meta property="dcterms:modified">2026-01-01T00:00:00Z</meta>
</metadata>
<manifest>
<item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>
{manifest}
</manifest>
<spine>{spine}</spine>
</package>"#,
        &sha256(title.as_bytes())[..36]
    );
    let entries: String = nav
        .iter()
        .map(|(href, label)| format!("<li><a href=\"{href}\">{label}</a></li>"))
        .collect();
    let nav = format!(
        r#"<?xml version="1.0" encoding="utf-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><head><title>Contents</title></head><body>
<nav epub:type="toc" id="toc"><ol>{entries}</ol></nav>
</body></html>"#
    );
    let mut files = BTreeMap::new();
    files.insert("mimetype".to_owned(), b"application/epub+zip".to_vec());
    files.insert(
        "META-INF/container.xml".to_owned(),
        CONTAINER.as_bytes().to_vec(),
    );
    files.insert("OEBPS/content.opf".to_owned(), opf.into_bytes());
    files.insert("OEBPS/nav.xhtml".to_owned(), nav.into_bytes());
    for (name, data) in others {
        files.insert((*name).to_owned(), data.to_vec());
    }
    zip_files(&files)
}

fn chapter(body_id: &str, heading: &str, body: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>{heading}</title></head><body{body_id}><h1>{heading}</h1>{body}</body></html>"
    )
}

#[test]
fn a_split_keeps_the_entries_and_links_that_point_to_the_body_of_a_chapter() {
    // The table of contents points to the ID of each chapter's `body`, as some book
    // makers write it.
    let ch1 = chapter(
        " id=\"c1\"",
        "Chapter One",
        "<p>Alpha words of the first tale.</p><p><a href=\"#c1\">Back to the start of the chapter</a></p>",
    );
    let ch2 = chapter(
        " id=\"c2\"",
        "Chapter Two",
        "<p>Beta words of the second tale.</p><p><a href=\"#c2\">Back to the start of the chapter</a></p>",
    );
    let source = epub3(
        "Two Tales",
        "<item id=\"ch1\" href=\"ch1.xhtml\" media-type=\"application/xhtml+xml\"/>\n\
         <item id=\"ch2\" href=\"ch2.xhtml\" media-type=\"application/xhtml+xml\"/>",
        "<itemref idref=\"ch1\"/><itemref idref=\"ch2\"/>",
        &[
            ("ch1.xhtml#c1", "Chapter One"),
            ("ch2.xhtml#c2", "Chapter Two"),
        ],
        &[
            ("OEBPS/ch1.xhtml", ch1.as_bytes()),
            ("OEBPS/ch2.xhtml", ch2.as_bytes()),
        ],
    );
    let sheet = outline(&source).unwrap();
    assert_eq!(sheet.entries.len(), 2);
    assert!(sheet.entries.iter().all(|e| e.splittable));

    let parts = split(
        &source,
        &SplitOptions {
            parts: vec![
                SplitPart {
                    entry: 0,
                    book: new_book(
                        "First Tale",
                        "urn:uuid:11111111-1111-4111-8111-111111111111",
                    ),
                },
                SplitPart {
                    entry: 1,
                    book: new_book(
                        "Second Tale",
                        "urn:uuid:22222222-2222-4222-8222-222222222222",
                    ),
                },
            ],
        },
    )
    .unwrap();
    assert_eq!(parts.len(), 2);

    for (part, label, file, id) in [
        (&parts[0], "Chapter One", "OEBPS/ch1.xhtml", "c1"),
        (&parts[1], "Chapter Two", "OEBPS/ch2.xhtml", "c2"),
    ] {
        let toc = inspect::epub_structure(part).unwrap().inspection.toc;
        let labels: Vec<&str> = toc.iter().map(|(l, _)| l.as_str()).collect();
        assert!(labels.contains(&label), "{labels:?}");
        let html = text_of(&files(part), file);
        assert!(html.contains(&format!("href=\"#{id}\"")), "{html}");
    }
}

#[test]
fn a_merge_and_a_split_keep_an_image_that_the_manifest_does_not_list() {
    // The chapter of the first book shows `images/map.png`, which is in the archive but
    // not in the manifest. The reader shows it, because it loads an image by its path.
    let with_map = chapter(
        "",
        "Chapter One",
        "<p>The captain unrolled the map of the island.</p><p><img src=\"images/map.png\" alt=\"The map\"/></p>",
    );
    let without = chapter(
        "",
        "Chapter One",
        "<p>The ship sailed on through the night.</p>",
    );
    let item = "<item id=\"ch1\" href=\"ch1.xhtml\" media-type=\"application/xhtml+xml\"/>";
    let spine = "<itemref idref=\"ch1\"/>";
    let nav = [("ch1.xhtml", "Chapter One")];
    let island = epub3(
        "The Island",
        item,
        spine,
        &nav,
        &[
            ("OEBPS/ch1.xhtml", with_map.as_bytes()),
            ("OEBPS/images/map.png", PNG),
        ],
    );
    let voyage = epub3(
        "The Voyage",
        item,
        spine,
        &nav,
        &[("OEBPS/ch1.xhtml", without.as_bytes())],
    );

    let merged = merge(
        &[
            MergeBook {
                epub: island.clone(),
                title: "The Island".into(),
                cover: None,
            },
            MergeBook {
                epub: voyage,
                title: "The Voyage".into(),
                cover: None,
            },
        ],
        &MergeOptions {
            book: new_book(
                "The Island & The Voyage",
                "urn:uuid:11111111-2222-4333-8444-555555555555",
            ),
            cover: None,
            cover_pages: false,
        },
    )
    .unwrap();
    let out = files(&merged);
    let html = text_of(&out, "book-1/OEBPS/ch1.xhtml");
    assert!(html.contains("src=\"images/map.png\""), "{html}");
    assert_eq!(
        out.get("book-1/OEBPS/images/map.png").map(Vec::as_slice),
        Some(PNG),
        "{:?}",
        out.keys().collect::<Vec<_>>()
    );

    // A split of the book keeps the image in the new book of its chapter.
    let parts = split(
        &island,
        &SplitOptions {
            parts: vec![SplitPart {
                entry: 0,
                book: new_book(
                    "The Island",
                    "urn:uuid:33333333-3333-4333-8333-333333333333",
                ),
            }],
        },
    )
    .unwrap();
    let out = files(&parts[0]);
    assert!(text_of(&out, "OEBPS/ch1.xhtml").contains("src=\"images/map.png\""));
    assert_eq!(
        out.get("OEBPS/images/map.png").map(Vec::as_slice),
        Some(PNG),
        "{:?}",
        out.keys().collect::<Vec<_>>()
    );
}

fn error_key(line: &str) -> String {
    let code = line.split(':').next().unwrap_or("").to_owned();
    let rest = line.split_once(".epub/").map_or(line, |(_, r)| r);
    let rest = match rest.split_once('/') {
        Some((first, after)) if first.starts_with("book-") => after,
        _ => rest,
    };
    let (file, message) = rest.split_once("): ").unwrap_or((rest, ""));
    let file = file.rsplit_once('(').map_or(file, |(f, _)| f);
    // The new book has its own navigation document and NCX, made from those of the
    // source: an error of one of them is an error of the navigation.
    let lower = file.to_ascii_lowercase();
    let file = if lower.ends_with(".ncx") || lower.ends_with("nav.xhtml") {
        "the navigation"
    } else {
        file
    };
    // `epubcheck` cuts each line at 400 characters, and a longer path leaves less of the
    // message: compare the start of the message.
    let message: String = without_book_folders(message).chars().take(80).collect();
    format!("{code} {file} {message}")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn without_book_folders(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(i) = rest.find("book-") {
        out.push_str(&rest[..i]);
        let after = &rest[i + 5..];
        let digits = after.chars().take_while(char::is_ascii_digit).count();
        if digits > 0 && after[digits..].starts_with('/') {
            rest = &after[digits + 1..];
        } else {
            out.push_str("book-");
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

/// The errors of `result` that no source book has in the same file: a merge or a split
/// cannot repair a source book, but it must not add an error.
fn new_errors(result: &[String], sources: &[&[u8]]) -> Vec<String> {
    let known: std::collections::HashSet<String> = sources
        .iter()
        .flat_map(|source| epubcheck(&keep(source)))
        .map(|e| error_key(&e))
        .collect();
    result
        .iter()
        .filter(|e| !known.contains(&error_key(e)))
        .cloned()
        .collect()
}

/// The EPUB that Readwyn reads for a book of the corpus: an EPUB 3 original, else the
/// converted EPUB 3.
fn reading_epub(entry: &support::Entry) -> Option<(String, Vec<u8>)> {
    let bytes = entry.bytes();
    let kind = ryn_convert::classify(&bytes).ok()?;
    if kind == ryn_convert::SourceKind::Pdf {
        return None;
    }
    if kind == ryn_convert::SourceKind::Epub3 {
        return Some((entry.title.clone(), bytes));
    }
    let cached = cache().join(format!("out-{}.epub", sha256(&bytes)));
    if let Ok(epub) = std::fs::read(&cached) {
        return Some((entry.title.clone(), epub));
    }
    let (_, conversion) = support::with_slot(|| support::convert(&bytes)).ok()?;
    Some((entry.title.clone(), conversion.epub))
}

/// The books of the corpus for merge and split: every source EPUB and EPUB 2 book, and
/// the first book of each other row. `None` after a skip (`support::manifest`).
fn corpus_books() -> Option<Vec<(String, Vec<u8>)>> {
    let mut entries: Vec<support::Entry> = Vec::new();
    let mut rows_seen = std::collections::HashSet::new();
    for e in support::manifest()? {
        if e.file.ends_with(".pdf") || e.file.contains("comics/") {
            continue;
        }
        match e.row {
            None | Some(13) | Some(14) => entries.push(e.clone()),
            Some(r) => {
                if rows_seen.insert(r) {
                    entries.push(e.clone());
                }
            }
        }
    }
    let books = parallel(&entries, reading_epub);
    Some(books.into_iter().flatten().collect())
}

#[test]
fn merged_and_split_books_of_the_corpus_pass_epubcheck_and_keep_their_text() {
    let Some(books) = corpus_books() else {
        return;
    };
    assert!(books.len() >= 25, "{} books", books.len());
    // Pairs of books in order; the last pair takes the odd book too.
    let mut groups: Vec<Vec<usize>> = (0..books.len() / 2)
        .map(|i| vec![2 * i, 2 * i + 1])
        .collect();
    if books.len() % 2 == 1 {
        groups.last_mut().unwrap().push(books.len() - 1);
    }
    let failures: Vec<String> = parallel(&groups, |group| {
        let mut failures = Vec::new();
        let sources: Vec<MergeBook> = group
            .iter()
            .map(|&i| MergeBook {
                epub: books[i].1.clone(),
                title: books[i].0.clone(),
                cover: None,
            })
            .collect();
        let name = group
            .iter()
            .map(|&i| books[i].0.as_str())
            .collect::<Vec<_>>()
            .join(" + ");
        let merged = match merge(
            &sources,
            &MergeOptions {
                book: new_book(&name, &format!("urn:uuid:{}", sha256(name.as_bytes()))),
                cover: None,
                cover_pages: true,
            },
        ) {
            Ok(m) => m,
            Err(e) => return vec![format!("{name}: merge: {e}")],
        };
        let originals: Vec<&[u8]> = group.iter().map(|&i| books[i].1.as_slice()).collect();
        for error in new_errors(&epubcheck(&keep(&merged)), &originals) {
            failures.push(format!("{name}: merged: {error}"));
        }
        let entries = outline(&merged).unwrap();
        let starts: Vec<usize> = entries
            .entries
            .iter()
            .enumerate()
            .filter(|(_, e)| e.depth == 0)
            .map(|(i, _)| i)
            .collect();
        let parts = match split(
            &merged,
            &SplitOptions {
                parts: starts
                    .iter()
                    .map(|&entry| SplitPart {
                        entry,
                        book: new_book(
                            &entries.entries[entry].label,
                            &format!("urn:uuid:p{entry}"),
                        ),
                    })
                    .collect(),
            },
        ) {
            Ok(p) => p,
            Err(e) => return vec![format!("{name}: split: {e}")],
        };
        for (part, &i) in parts.iter().zip(group) {
            for error in new_errors(&epubcheck(&keep(part)), &[books[i].1.as_slice()]) {
                failures.push(format!("{name}: part {}: {error}", books[i].0));
            }
            if let Some(d) = support::difference(&canonical(part), &canonical(&books[i].1)) {
                failures.push(format!(
                    "{}: the split part has another text {d}",
                    books[i].0
                ));
            }
        }
        failures
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn books_of_the_corpus_split_at_their_entries_pass_epubcheck_and_keep_their_text() {
    let Some(books) = corpus_books() else {
        return;
    };
    let failures: Vec<String> = parallel(&books, |(title, epub)| {
        let mut failures = Vec::new();
        let entries = match outline(epub) {
            Ok(o) => o,
            Err(e) => return vec![format!("{title}: outline: {e}")],
        };
        // Up to 4 entries at distinct places after the first, so that most cuts fall in
        // the middle of a document or at a later document.
        let mut seen = std::collections::HashSet::new();
        let chosen: Vec<usize> = entries
            .entries
            .iter()
            .enumerate()
            .filter(|(_, e)| e.splittable && seen.insert(e.words_before))
            .map(|(i, _)| i)
            .skip(1)
            .step_by(3)
            .take(4)
            .collect();
        if chosen.is_empty() {
            return failures;
        }
        let parts = match split(
            epub,
            &SplitOptions {
                parts: chosen
                    .iter()
                    .map(|&entry| SplitPart {
                        entry,
                        book: new_book(
                            &entries.entries[entry].label,
                            &format!("urn:uuid:s{entry}"),
                        ),
                    })
                    .collect(),
            },
        ) {
            Ok(p) => p,
            Err(e) => return vec![format!("{title}: split: {e}")],
        };
        let mut joined = String::new();
        for (k, part) in parts.iter().enumerate() {
            for error in new_errors(&epubcheck(&keep(part)), &[epub.as_slice()]) {
                failures.push(format!("{title}: part {k}: {error}"));
            }
            let text = canonical(part);
            if !text.is_empty() {
                if !joined.is_empty() {
                    joined.push(' ');
                }
                joined.push_str(&text);
            }
        }
        let source = canonical(epub);
        if !source.ends_with(&joined) {
            // The first difference, counted from the end.
            let a: String = source.chars().rev().collect();
            let b: String = joined.chars().rev().collect();
            failures.push(format!(
                "{title}: the parts are not the end of the book (from the end) {}",
                support::difference(&a, &b).unwrap_or_default()
            ));
        }
        failures
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Merge and split keep the table-of-contents entry of a chapter whose file name holds
/// `#` (`C#.xhtml`, named `C%23.xhtml` in the package and the navigation document).
///
/// `Source` keeps each entry as a decoded `path#fragment`, so the path of such an entry
/// is `OEBPS/C#.xhtml`. A cut at its first `#` would look for the file `OEBPS/C` and not
/// find the chapter: the path ends at the first `#` before which a file of the book ends.
mod hash_in_a_file_name {

    use std::io::Write;

    use ryn_convert::omnibus::{MergeBook, MergeOptions, NewBook, SplitOptions, SplitPart};

    fn zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, data) in files {
            let options = if *name == "mimetype" {
                zip::write::SimpleFileOptions::default()
                    .compression_method(zip::CompressionMethod::Stored)
            } else {
                zip::write::SimpleFileOptions::default()
                    .compression_method(zip::CompressionMethod::Deflated)
            };
            out.start_file(*name, options).expect("a ZIP entry");
            out.write_all(data).expect("ZIP data");
        }
        out.finish().expect("a ZIP archive").into_inner()
    }

    const CONTAINER: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
<rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles>
</container>"#;

    fn chapter(heading: &str, text: &str) -> String {
        format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>{heading}</title></head><body><h1>{heading}</h1><p>{text}</p></body></html>"
        )
    }

    /// An EPUB 3 with two chapters. The second chapter is the file `OEBPS/<second_file>`,
    /// which the package and the navigation document name `<second_href>`.
    fn epub3(
        title: &str,
        uuid: &str,
        second_file: &str,
        second_href: &str,
        labels: (&str, &str),
    ) -> Vec<u8> {
        let opf = format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="uid">
<metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
<dc:identifier id="uid">urn:uuid:{uuid}</dc:identifier>
<dc:title>{title}</dc:title>
<dc:creator>Ann Author</dc:creator>
<dc:language>en</dc:language>
<meta property="dcterms:modified">2026-01-01T00:00:00Z</meta>
</metadata>
<manifest>
<item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>
<item id="intro" href="intro.xhtml" media-type="application/xhtml+xml"/>
<item id="second" href="{second_href}" media-type="application/xhtml+xml"/>
</manifest>
<spine><itemref idref="intro"/><itemref idref="second"/></spine>
</package>"#
        );
        let nav = format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><head><title>Contents</title></head><body>
<nav epub:type="toc" id="toc"><ol>
<li><a href="intro.xhtml">{}</a></li>
<li><a href="{second_href}">{}</a></li>
</ol></nav>
</body></html>"#,
            labels.0, labels.1
        );
        let intro = chapter(
            labels.0,
            "The introduction of the book, before the language.",
        );
        let second = chapter(labels.1, "Generics in the language with the sharp sign.");
        let second_path = format!("OEBPS/{second_file}");
        zip_of(&[
            ("mimetype", b"application/epub+zip"),
            ("META-INF/container.xml", CONTAINER.as_bytes()),
            ("OEBPS/content.opf", opf.as_bytes()),
            ("OEBPS/nav.xhtml", nav.as_bytes()),
            ("OEBPS/intro.xhtml", intro.as_bytes()),
            (second_path.as_str(), second.as_bytes()),
        ])
    }

    fn learning_csharp() -> Vec<u8> {
        epub3(
            "Learning C#",
            "12345678-1234-4234-8234-123456789abc",
            "C#.xhtml",
            "C%23.xhtml",
            ("Introduction", "Generics in C#"),
        )
    }

    fn new_book(title: &str, uid: &str) -> NewBook {
        NewBook {
            title: title.into(),
            authors: vec!["Ann Author".into()],
            series: None,
            uid: uid.into(),
        }
    }

    /// The titles of the table of contents as Readwyn's reader shows them.
    fn reader_toc(epub: &[u8]) -> (Vec<String>, Vec<String>) {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let path = dir.path().join("book.epub");
        std::fs::write(&path, epub).expect("the EPUB file");
        let doc = ryn_reader::ReaderDoc::open(&path, &dir.path().join("images"))
            .expect("the reader opens the EPUB");
        let titles = doc.toc().iter().map(|e| e.title.clone()).collect();
        (titles, doc.chapters().to_vec())
    }

    #[test]
    fn a_merge_keeps_the_contents_entry_of_a_chapter_whose_file_name_has_a_hash() {
        let source = learning_csharp();
        // Precondition: the reader shows the entry in the source book.
        let (source_titles, _) = reader_toc(&source);
        assert!(
            source_titles.iter().any(|t| t == "Generics in C#"),
            "precondition: the source book lists the chapter: {source_titles:?}"
        );

        let other = epub3(
            "Learning Rust",
            "87654321-4321-4321-8321-cba987654321",
            "rust.xhtml",
            "rust.xhtml",
            ("Getting started", "Ownership"),
        );
        let merged = ryn_convert::omnibus::merge(
            &[
                MergeBook {
                    epub: source,
                    title: "Learning C#".into(),
                    cover: None,
                },
                MergeBook {
                    epub: other,
                    title: "Learning Rust".into(),
                    cover: None,
                },
            ],
            &MergeOptions {
                book: new_book(
                    "Learning C# & Learning Rust",
                    "urn:uuid:11111111-2222-4333-8444-555555555555",
                ),
                cover: None,
                cover_pages: false,
            },
        )
        .expect("the merge succeeds");

        let (titles, chapters) = reader_toc(&merged);
        assert!(
            chapters.iter().any(|c| c.ends_with("C#.xhtml")),
            "precondition: the merged book holds the chapter `C#.xhtml`: {chapters:?}"
        );
        assert!(
            titles.iter().any(|t| t == "Generics in C#"),
            "the merged book lost the contents entry \"Generics in C#\" of the chapter `C#.xhtml`: \
         the merge cuts the decoded entry `OEBPS/C#.xhtml` at its first `#` and looks for the \
         file `OEBPS/C`. The reader's contents: {titles:?}"
        );
    }

    #[test]
    fn the_split_sheet_can_start_a_book_at_a_chapter_whose_file_name_has_a_hash() {
        let source = learning_csharp();
        let sheet = ryn_convert::omnibus::outline(&source).expect("the outline reads");
        let entry = sheet
            .entries
            .iter()
            .position(|e| e.label == "Generics in C#")
            .expect("the outline lists the chapter");
        assert!(
            sheet.entries[entry].splittable,
            "the split sheet says that \"Generics in C#\" points to no document of the reading \
         order, so its checkbox is off: the split cuts the decoded entry `OEBPS/C#.xhtml` at \
         its first `#`. Entries: {:?}",
            sheet.entries
        );

        let parts = ryn_convert::omnibus::split(
            &source,
            &SplitOptions {
                parts: vec![
                    SplitPart {
                        entry: 0,
                        book: new_book(
                            "Introduction",
                            "urn:uuid:33333333-3333-4333-8333-333333333333",
                        ),
                    },
                    SplitPart {
                        entry,
                        book: new_book(
                            "Generics in C#",
                            "urn:uuid:44444444-4444-4444-8444-444444444444",
                        ),
                    },
                ],
            },
        )
        .expect("the split at the chapter `C#.xhtml` succeeds");
        assert_eq!(parts.len(), 2);
        let (titles, chapters) = reader_toc(&parts[1]);
        assert!(
            chapters.iter().any(|c| c.ends_with("C#.xhtml")),
            "the second book holds the chapter `C#.xhtml`: {chapters:?}"
        );
        assert!(
            titles.iter().any(|t| t == "Generics in C#"),
            "the second book lists its chapter in its contents: {titles:?}"
        );
    }
}

/// "Merge into one book…" merges an EPUB 3 whose manifest lists one style sheet twice
/// (two items, two IDs, one file). Readwyn's reader opens such a book, and the EPUB 2
/// converter keeps one item for each file. One item for each manifest item would put the
/// file twice in the merged archive, and `Package::write` would refuse the whole merge.
mod a_file_that_the_manifest_lists_twice {

    use std::io::Write;

    use ryn_convert::omnibus::{MergeBook, MergeOptions, NewBook};

    fn zip_of(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut out = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (name, data) in files {
            let method = if *name == "mimetype" {
                zip::CompressionMethod::Stored
            } else {
                zip::CompressionMethod::Deflated
            };
            let options = zip::write::SimpleFileOptions::default().compression_method(method);
            out.start_file(*name, options).expect("a ZIP entry");
            out.write_all(data).expect("ZIP data");
        }
        out.finish().expect("a ZIP archive").into_inner()
    }

    const CONTAINER: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
<rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles>
</container>"#;

    /// An EPUB 3 with one chapter that uses `styles/book.css`. With `twice`, the manifest
    /// lists the style sheet twice, with two IDs.
    fn epub3(title: &str, uuid: &str, text: &str, twice: bool) -> Vec<u8> {
        let second = if twice {
            "<item id=\"print-css\" href=\"styles/book.css\" media-type=\"text/css\"/>"
        } else {
            ""
        };
        let opf = format!(
            r#"<?xml version="1.0" encoding="utf-8"?>
<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="uid">
<metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
<dc:identifier id="uid">urn:uuid:{uuid}</dc:identifier>
<dc:title>{title}</dc:title>
<dc:creator>Ann Author</dc:creator>
<dc:language>en</dc:language>
<meta property="dcterms:modified">2026-01-01T00:00:00Z</meta>
</metadata>
<manifest>
<item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>
<item id="css" href="styles/book.css" media-type="text/css"/>
{second}
<item id="ch1" href="ch1.xhtml" media-type="application/xhtml+xml"/>
</manifest>
<spine><itemref idref="ch1"/></spine>
</package>"#
        );
        let nav = r#"<?xml version="1.0" encoding="utf-8"?>
<!DOCTYPE html>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><head><title>Contents</title></head><body>
<nav epub:type="toc" id="toc"><ol><li><a href="ch1.xhtml">Chapter One</a></li></ol></nav>
</body></html>"#;
        let chapter = format!(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!DOCTYPE html>\n<html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title>Chapter One</title><link rel=\"stylesheet\" type=\"text/css\" href=\"styles/book.css\"/></head><body><h1>Chapter One</h1><p>{text}</p></body></html>"
        );
        let css = format!("p {{ text-indent: 1em }} /* {title} */");
        zip_of(&[
            ("mimetype", b"application/epub+zip"),
            ("META-INF/container.xml", CONTAINER.as_bytes()),
            ("OEBPS/content.opf", opf.as_bytes()),
            ("OEBPS/nav.xhtml", nav.as_bytes()),
            ("OEBPS/styles/book.css", css.as_bytes()),
            ("OEBPS/ch1.xhtml", chapter.as_bytes()),
        ])
    }

    fn chapter_text(epub: &[u8], ending: &str) -> String {
        let dir = tempfile::tempdir().expect("a temporary folder");
        let path = dir.path().join("book.epub");
        std::fs::write(&path, epub).expect("the EPUB file");
        let doc = ryn_reader::ReaderDoc::open(&path, &dir.path().join("images"))
            .expect("the reader opens the EPUB");
        let index = doc
            .chapters()
            .iter()
            .position(|c| c.ends_with(ending))
            .expect("the chapter is in the spine");
        doc.chapter_text(index)
            .map(|c| c.text())
            .unwrap_or_default()
    }

    #[test]
    fn a_merge_takes_a_book_whose_manifest_lists_its_style_sheet_twice() {
        let island = epub3(
            "The Island",
            "0b6f3c2e-5d1a-4a8e-9f00-3c2d1e0f9a71",
            "The captain unrolled the map of the island.",
            true,
        );
        let voyage = epub3(
            "The Voyage",
            "1c7a4d3f-6e2b-4b9f-8a11-4d3e2f1a0b82",
            "The ship sailed on through the night.",
            false,
        );
        // Precondition: Readwyn's reader opens the book with the twice-listed style sheet.
        assert!(
            chapter_text(&island, "ch1.xhtml").contains("map of the island"),
            "precondition: the reader opens the book"
        );

        let merged = ryn_convert::omnibus::merge(
            &[
                MergeBook {
                    epub: island,
                    title: "The Island".into(),
                    cover: None,
                },
                MergeBook {
                    epub: voyage,
                    title: "The Voyage".into(),
                    cover: None,
                },
            ],
            &MergeOptions {
                book: NewBook {
                    title: "The Island & The Voyage".into(),
                    authors: vec!["Ann Author".into()],
                    series: None,
                    uid: "urn:uuid:11111111-2222-4333-8444-555555555555".into(),
                },
                cover: None,
                cover_pages: false,
            },
        );
        let merged = match merged {
            Ok(merged) => merged,
            Err(error) => panic!(
                "\"Merge\" fails for a book whose manifest lists its style sheet twice: the merge \
             writes one item for each manifest item, so `book-1/OEBPS/styles/book.css` comes \
             twice and the writer refuses the book: {error}"
            ),
        };
        assert!(chapter_text(&merged, "book-1/OEBPS/ch1.xhtml").contains("map of the island"));
        assert!(chapter_text(&merged, "book-2/OEBPS/ch1.xhtml").contains("through the night"));
    }
}

#[test]
fn an_entry_with_a_million_hashes_opens_the_split_sheet_in_time() {
    let lost = format!("missing{}", "#".repeat(1 << 20));
    let page = chapter("", "Chapter One", "<p>Words.</p>");
    let source = epub3(
        "Hashes",
        "<item id=\"ch1\" href=\"ch1.xhtml\" media-type=\"application/xhtml+xml\"/>",
        "<itemref idref=\"ch1\"/>",
        &[(&lost, "Lost"), ("ch1.xhtml", "Chapter One")],
        &[("OEBPS/ch1.xhtml", page.as_bytes())],
    );
    let sheet = ryn_test_rules::cpu::within(
        std::time::Duration::from_secs(5),
        "the outline of an entry with a million `#`",
        move || outline(&source).unwrap(),
    );
    let splittable: Vec<bool> = sheet.entries.iter().map(|e| e.splittable).collect();
    assert_eq!(splittable, [false, true]);
}

#[test]
fn a_chapter_that_links_to_the_package_document_goes_into_a_new_book() {
    let page = chapter(
        "",
        "Chapter One",
        "<p><a href=\"content.opf\">The package</a></p>",
    );
    let source = epub3(
        "Its Own Package",
        "<item id=\"ch1\" href=\"ch1.xhtml\" media-type=\"application/xhtml+xml\"/>\
         <item id=\"self\" href=\"content.opf\" media-type=\"application/oebps-package+xml\"/>",
        "<itemref idref=\"ch1\"/>",
        &[("ch1.xhtml", "Chapter One")],
        &[("OEBPS/ch1.xhtml", page.as_bytes())],
    );
    let options = SplitOptions {
        parts: vec![SplitPart {
            entry: 0,
            book: new_book("Part", "urn:uuid:part"),
        }],
    };
    let parts = split(&source, &options).unwrap();
    let opf = text_of(&files(&parts[0]), "OEBPS/content.opf");
    assert!(
        opf.contains("ch1.xhtml") && !opf.contains("id=\"self\""),
        "{opf}"
    );
}

/// `text` in UTF-16LE with its byte order mark.
fn utf16(text: &str) -> Vec<u8> {
    let units = text.encode_utf16().flat_map(u16::to_le_bytes);
    b"\xFF\xFE".iter().copied().chain(units).collect()
}

/// `text`, whose characters are all below U+0100, in ISO-8859-1.
fn latin1(text: &str) -> Vec<u8> {
    text.chars().map(|c| u8::try_from(c).unwrap()).collect()
}

/// Two chapters, in ISO-8859-1 and in UTF-16, that say so, with an image of a name that is
/// not clean and a style sheet in ISO-8859-1.
fn book_in_other_encodings(title: &str, image: &str) -> Vec<u8> {
    let page = |encoding: &str| {
        format!(
            "<?xml version=\"1.0\" encoding=\"{encoding}\"?>\n<html xmlns=\"http://www.w3.org/1999/xhtml\"><head><meta http-equiv=\"Content-Type\" content=\"text/html; charset={encoding}\"/><link rel=\"stylesheet\" href=\"a.css\"/><title>Café</title></head><body><p>Café, charset=iso-8859-1</p><p><img src=\"{image}\" alt=\"\"/></p></body></html>"
        )
    };
    let css = format!(
        "@charset \"iso-8859-1\";\np::before {{ content: \"é\"; background: url({image}) }}\n"
    );
    epub3(
        title,
        &format!(
            "<item id=\"ch1\" href=\"ch1.xhtml\" media-type=\"application/xhtml+xml\"/>\
             <item id=\"ch2\" href=\"ch2.xhtml\" media-type=\"application/xhtml+xml\"/>\
             <item id=\"css\" href=\"a.css\" media-type=\"text/css\"/>\
             <item id=\"img\" href=\"{image}\" media-type=\"image/png\"/>"
        ),
        "<itemref idref=\"ch1\"/><itemref idref=\"ch2\"/>",
        &[("ch1.xhtml", "One"), ("ch2.xhtml", "Two")],
        &[
            ("OEBPS/ch1.xhtml", &latin1(&page("iso-8859-1"))),
            ("OEBPS/ch2.xhtml", &utf16(&page("UTF-16"))),
            ("OEBPS/a.css", &latin1(&css)),
            (&format!("OEBPS/{}", image.replace("%09", "\t")), PNG),
        ],
    )
}

/// Each chapter of the book `epub` is in UTF-8 and says so; its text stays.
fn assert_chapters_in_utf8(epub: &[u8], chapters: &[&str]) {
    let files = files(epub);
    for name in chapters {
        let html = text_of(&files, name);
        assert!(
            html.starts_with("<?xml version=\"1.0\" encoding=\"utf-8\"?>"),
            "{name}: {html}"
        );
        assert!(
            html.contains("content=\"text/html; charset=utf-8\""),
            "{name}: {html}"
        );
        assert!(
            html.contains("<p>Café, charset=iso-8859-1</p>"),
            "{name}: {html}"
        );
    }
}

fn merge_two(first: Vec<u8>, second: Vec<u8>) -> Vec<u8> {
    let books = [first, second].map(|epub| MergeBook {
        epub,
        title: "A Book".into(),
        cover: None,
    });
    let options = MergeOptions {
        book: new_book("Both", "urn:uuid:both"),
        cover: None,
        cover_pages: false,
    };
    merge(&books, &options).unwrap()
}

#[test]
fn a_split_of_a_book_in_another_encoding_names_utf_8() {
    let source = book_in_other_encodings("Old", "a.png");
    let part = |entry| SplitPart {
        entry,
        book: new_book("Part", "urn:uuid:part"),
    };
    let parts = split(
        &source,
        &SplitOptions {
            parts: vec![part(0), part(1)],
        },
    )
    .unwrap();
    assert_chapters_in_utf8(&parts[0], &["OEBPS/ch1.xhtml"]);
    assert_chapters_in_utf8(&parts[1], &["OEBPS/ch2.xhtml"]);
}

#[test]
fn a_merge_that_changes_a_document_in_another_encoding_names_utf_8() {
    // The image of the second book is the one of the first, so its references change.
    let merged = merge_two(
        book_in_other_encodings("Old", "a.png"),
        book_in_other_encodings("Older", "a.png"),
    );
    let second = ["book-2/OEBPS/ch1.xhtml", "book-2/OEBPS/ch2.xhtml"];
    assert_chapters_in_utf8(&merged, &second);
    let css = text_of(&files(&merged), "book-2/OEBPS/a.css");
    assert!(css.starts_with("@charset \"utf-8\";"), "{css}");
    assert!(css.contains("content: \"é\""), "{css}");
    // A document that nothing changes keeps its bytes.
    let first = files(&merged).remove("book-1/OEBPS/ch2.xhtml").unwrap();
    assert!(first.starts_with(b"\xFF\xFE"));
}

#[test]
fn a_merge_that_gives_a_file_a_clean_name_names_utf_8() {
    let merged = merge_two(
        book_in_other_encodings("Old", "a%09b.png"),
        book("Second", "beta", b"GIF89a"),
    );
    assert_chapters_in_utf8(
        &merged,
        &["book-1/OEBPS/ch1.xhtml", "book-1/OEBPS/ch2.xhtml"],
    );
}

/// The EPUB `epub` with `to` for `from` in its file `name`.
fn with(epub: &[u8], name: &str, from: &str, to: &str) -> Vec<u8> {
    let mut f = files(epub);
    let text = text_of(&f, name);
    assert!(text.contains(from), "{text}");
    f.insert(name.to_owned(), text.replace(from, to).into_bytes());
    zip_files(&f)
}

/// An EPUB 3 with the chapters `ch1.xhtml` and `ch2.xhtml`, and its contents page as the
/// first page. The first chapter links to the contents page.
fn book_with_contents_page(title: &str) -> Vec<u8> {
    let link = "<p><a href=\"nav.xhtml\">Contents</a></p>";
    epub3(
        title,
        "<item id=\"c1\" href=\"ch1.xhtml\" media-type=\"application/xhtml+xml\"/><item id=\"c2\" href=\"ch2.xhtml\" media-type=\"application/xhtml+xml\"/>",
        "<itemref idref=\"nav\"/><itemref idref=\"c1\"/><itemref idref=\"c2\"/>",
        &[("ch1.xhtml", "One"), ("ch2.xhtml", "Two")],
        &[
            ("OEBPS/ch1.xhtml", chapter("", "One", link).as_bytes()),
            (
                "OEBPS/ch2.xhtml",
                chapter("", "Two", "<p>Text.</p>").as_bytes(),
            ),
        ],
    )
}

/// The start tag of each `itemref` of the package document `opf`, in order.
fn itemrefs(opf: &str) -> Vec<&str> {
    let tags = opf.split("<itemref ").skip(1);
    tags.map(|t| t.split("/>").next().unwrap()).collect()
}

#[test]
fn a_merge_keeps_a_contents_page_of_the_reading_order_that_the_spine_names_as_its_ncx() {
    let source = with(
        &book_with_contents_page("Contents"),
        "OEBPS/content.opf",
        "<spine>",
        "<spine toc=\"nav\">",
    );
    let f = files(&merge_two(source, book("Second", "beta", PNG)));
    assert!(f.contains_key("book-1/OEBPS/nav.xhtml"), "{:?}", f.keys());
    let opf = text_of(&f, "content.opf");
    assert_eq!(itemrefs(&opf)[0], "idref=\"b1-nav\"", "{opf}");
    let chapter = text_of(&f, "book-1/OEBPS/ch1.xhtml");
    assert!(chapter.contains("<a href=\"nav.xhtml\">"), "{chapter}");
}

#[test]
fn a_merge_reads_an_ncx_with_the_type_of_plain_xml_and_leaves_it_out() {
    let source = with(
        &book("First", "alpha", PNG),
        "OEBPS/content.opf",
        "application/x-dtbncx+xml",
        "text/xml",
    );
    let merged = merge_two(source, book("Second", "beta", PNG));
    let toc = inspect::epub(&keep(&merged)).unwrap().toc;
    let labels: Vec<&str> = toc.iter().map(|(l, _)| l.as_str()).collect();
    assert_eq!(labels, ["A Book", "One", "Two", "A Book", "One", "Two"]);
    assert!(!files(&merged).contains_key("book-1/OEBPS/toc.ncx"));
}

/// [`book_with_contents_page`] with these rendition properties.
fn book_with_rendition(title: &str, properties: &[(&str, &str)]) -> Vec<u8> {
    let metas: String = properties
        .iter()
        .map(|(name, value)| format!("<meta property=\"rendition:{name}\">{value}</meta>"))
        .collect();
    with(
        &book_with_contents_page(title),
        "OEBPS/content.opf",
        "</metadata>",
        &format!("{metas}</metadata>"),
    )
}

#[test]
fn a_merge_of_a_fixed_and_a_reflowable_book_keeps_the_layout_of_each_page() {
    let fixed = book_with_rendition("Fixed", &[("layout", "pre-paginated"), ("spread", "none")]);
    let fixed = with(
        &fixed,
        "OEBPS/content.opf",
        "<itemref idref=\"nav\"/><itemref idref=\"c1\"/>",
        "<itemref idref=\"nav\" properties=\"rendition:layout-reflowable\"/><itemref idref=\"c1\" properties=\"page-spread-left\"/>",
    );
    let flowing = book_with_rendition("Flowing", &[("layout", "reflowable")]);
    let opf = text_of(&files(&merge_two(fixed, flowing)), "content.opf");
    assert_eq!(
        itemrefs(&opf),
        [
            "idref=\"b1-nav\" properties=\"rendition:layout-reflowable rendition:spread-none\"",
            "idref=\"b1-c1\" properties=\"page-spread-left rendition:layout-pre-paginated rendition:spread-none\"",
            "idref=\"b1-c2\" properties=\"rendition:layout-pre-paginated rendition:spread-none\"",
            "idref=\"b2-nav\"",
            "idref=\"b2-c1\"",
            "idref=\"b2-c2\"",
        ],
        "{opf}"
    );
    assert!(!opf.contains("property=\"rendition:"), "{opf}");
}

#[test]
fn a_merge_of_fixed_books_is_fixed_and_its_new_cover_pages_are_not() {
    let source = |title: &str, spread: &str| MergeBook {
        epub: book_with_rendition(title, &[("layout", "pre-paginated"), ("spread", spread)]),
        title: title.into(),
        cover: Some(PNG.to_vec()),
    };
    let options = MergeOptions {
        book: new_book("Both", "urn:uuid:both"),
        cover: None,
        cover_pages: true,
    };
    let merged = merge(&[source("A", "both"), source("B", "auto")], &options).unwrap();
    let opf = text_of(&files(&merged), "content.opf");
    assert_eq!(opf.matches("property=\"rendition:layout\"").count(), 1);
    assert!(opf.contains(">pre-paginated</meta>"), "{opf}");
    let spread = |id: &str| format!("idref=\"{id}\" properties=\"rendition:spread-both\"");
    assert_eq!(
        itemrefs(&opf),
        [
            // A cover page has no size of its own, which a page of a fixed layout needs.
            "idref=\"cover-page-1\" properties=\"rendition:layout-reflowable\"",
            &spread("b1-nav"),
            &spread("b1-c1"),
            &spread("b1-c2"),
            "idref=\"cover-page-2\" properties=\"rendition:layout-reflowable\"",
            "idref=\"b2-nav\"",
            "idref=\"b2-c1\"",
            "idref=\"b2-c2\"",
        ],
        "{opf}"
    );
}

#[test]
fn a_split_of_a_fixed_book_gives_fixed_books() {
    let source = book_with_rendition(
        "Fixed",
        &[
            ("layout", "pre-paginated"),
            ("orientation", "landscape"),
            ("spread", "none"),
        ],
    );
    let part = |entry| SplitPart {
        entry,
        book: new_book("Part", "urn:uuid:part"),
    };
    let options = SplitOptions {
        parts: vec![part(0), part(1)],
    };
    for epub in split(&source, &options).unwrap() {
        let opf = text_of(&files(&epub), "OEBPS/content.opf");
        let read = ryn_formats::read_accessibility(&keep(&epub)).unwrap();
        assert!(read.fixed_layout, "{opf}");
        assert!(opf.contains(">landscape</meta>"), "{opf}");
        assert!(opf.contains(">none</meta>"), "{opf}");
    }
}

/// The label and the depth of each entry of the split sheet.
fn sheet_of(epub: &[u8]) -> Vec<(String, u32)> {
    let entries = outline(epub).unwrap().entries;
    entries.into_iter().map(|e| (e.label, e.depth)).collect()
}

fn labels(entries: &[(&str, u32)]) -> Vec<(String, u32)> {
    entries.iter().map(|(l, d)| ((*l).into(), *d)).collect()
}

/// An omnibus whose contents group the chapters under headings without a link. The first
/// chapter is a page of one image.
fn book_with_headings() -> Vec<u8> {
    let ids = ["c1", "c2", "c3", "c4"];
    let manifest: String = ids
        .iter()
        .map(|id| {
            format!("<item id=\"{id}\" href=\"{id}.xhtml\" media-type=\"application/xhtml+xml\"/>")
        })
        .collect();
    let spine: String = ids
        .iter()
        .map(|id| format!("<itemref idref=\"{id}\"/>"))
        .collect();
    let cover = "<html xmlns=\"http://www.w3.org/1999/xhtml\"><head><title/></head><body><img src=\"a.png\" alt=\"\"/></body></html>";
    let text = chapter("", "Chapter", "<p>Text.</p>");
    let epub = epub3(
        "Omnibus",
        &format!("{manifest}<item id=\"png\" href=\"a.png\" media-type=\"image/png\"/>"),
        &spine,
        &[],
        &[
            ("OEBPS/c1.xhtml", cover.as_bytes()),
            ("OEBPS/c2.xhtml", text.as_bytes()),
            ("OEBPS/c3.xhtml", text.as_bytes()),
            ("OEBPS/c4.xhtml", text.as_bytes()),
            ("OEBPS/a.png", PNG),
        ],
    );
    with(
        &epub,
        "OEBPS/nav.xhtml",
        "<ol></ol>",
        "<ol><li><span>Book One: The Harbour</span><ol><li><a href=\"c1.xhtml\">Front</a></li><li><a href=\"c2.xhtml\">1</a></li></ol></li><li><span>No chapter</span></li><li><span>Book Two</span><ol><li><a href=\"c3.xhtml\">1</a></li><li><a href=\"c4.xhtml\">2</a></li></ol></li></ol>",
    )
}

#[test]
fn a_heading_of_the_contents_without_a_link_stays_in_the_split_sheet_and_the_new_books() {
    let source = book_with_headings();
    let one = [("Book One: The Harbour", 0), ("Front", 1), ("1", 1)];
    let two = [("Book Two", 0), ("1", 1), ("2", 1)];
    assert_eq!(sheet_of(&source), labels(&[one, two].concat()));
    // A new book can start at the heading.
    let part = |entry| SplitPart {
        entry,
        book: new_book("Part", "urn:uuid:part"),
    };
    let options = SplitOptions {
        parts: vec![part(0), part(3)],
    };
    let parts = split(&source, &options).unwrap();
    assert_eq!(sheet_of(&parts[0]), labels(&one));
    assert_eq!(sheet_of(&parts[1]), labels(&two));
}

#[test]
fn a_merge_keeps_a_heading_of_the_contents_without_a_link() {
    // The merge leaves out the page of one image, the first page under the heading.
    let merged = merge_two(book_with_headings(), book("Second", "beta", PNG));
    let expected = [
        ("A Book", 0),
        ("Book One: The Harbour", 1),
        ("1", 2),
        ("Book Two", 1),
        ("1", 2),
        ("2", 2),
        ("A Book", 0),
        ("One", 1),
        ("Two", 1),
    ];
    assert_eq!(sheet_of(&merged), labels(&expected));
}

#[test]
fn a_heading_of_an_ncx_without_a_target_stays_with_its_chapters() {
    let source = with(
        &book("Old", "alpha", PNG),
        "OEBPS/toc.ncx",
        "<navMap>",
        "<navMap><navPoint id=\"h\" playOrder=\"9\"><navLabel><text>Part One</text></navLabel><navPoint id=\"h1\" playOrder=\"9\"><navLabel><text>Start</text></navLabel><content src=\"text/chapter1.xhtml\"/></navPoint></navPoint>",
    );
    let expected = [("Part One", 0), ("Start", 1), ("One", 0), ("Two", 0)];
    assert_eq!(sheet_of(&source), labels(&expected));
}
