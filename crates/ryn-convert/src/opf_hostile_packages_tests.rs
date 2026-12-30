use super::*;

use std::io::Write;

const OEB_HEAD: &str = "<?xml version=\"1.0\"?>\n<!DOCTYPE package PUBLIC \"+//ISBN 0-9673008-1-9//DTD OEB 1.2 Package//EN\" \"http://openebook.org/dtds/oeb-1.2/oebpkg12.dtd\">\n";

const DOCUMENT: &str = "text/x-oeb1-document";

fn chapter(text: &str) -> Vec<u8> {
    format!(
        "<?xml version=\"1.0\"?>\n<HTML><HEAD><TITLE>Zoo</TITLE></HEAD>\n<BODY><P>{text}</P></BODY></HTML>\n"
    )
    .into_bytes()
}

fn package(metadata: &str, items: &[(&str, &str, &str)], spine: &[&str], guide: &str) -> Vec<u8> {
    let mut out = format!(
        "{OEB_HEAD}<package unique-identifier=\"uid\"><metadata><dc-metadata xmlns:dc=\"http://purl.org/dc/elements/1.0/\"><dc:Identifier id=\"uid\">oeb-test-0001</dc:Identifier>{metadata}</dc-metadata></metadata><manifest>"
    );
    for (id, href, media) in items {
        out.push_str(&format!(
            "<item id=\"{id}\" href=\"{href}\" media-type=\"{media}\"/>"
        ));
    }
    out.push_str("</manifest><spine>");
    for id in spine {
        out.push_str(&format!("<itemref idref=\"{id}\"/>"));
    }
    out.push_str("</spine>");
    out.push_str(guide);
    out.push_str("</package>\n");
    out.into_bytes()
}

fn zip_of(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, data) in entries {
        zip.start_file(*name, stored).unwrap();
        zip.write_all(data).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn two_chapters(extra: &[(&str, &[u8])]) -> Vec<u8> {
    let opf = package(
        "<dc:Title>Zoo Book</dc:Title><dc:Language>en</dc:Language>",
        &[
            ("c0", "chap01.htm", DOCUMENT),
            ("c1", "chap02.htm", DOCUMENT),
        ],
        &["c0", "c1"],
        "",
    );
    let one = chapter("Zoo chapter one.");
    let two = chapter("Zoo chapter two.");
    let mut entries: Vec<(&str, &[u8])> = vec![
        ("book.opf", &opf),
        ("chap01.htm", &one),
        ("chap02.htm", &two),
    ];
    entries.extend_from_slice(extra);
    zip_of(&entries)
}

fn set_central_size(zip: &mut [u8], name: &str, size: u32) {
    let mut at = 0;
    while let Some(found) = zip[at..].windows(4).position(|w| w == b"PK\x01\x02") {
        let start = at + found;
        let length = usize::from(u16::from_le_bytes([zip[start + 28], zip[start + 29]]));
        if &zip[start + 46..start + 46 + length] == name.as_bytes() {
            zip[start + 24..start + 28].copy_from_slice(&size.to_le_bytes());
            return;
        }
        at = start + 4;
    }
    panic!("no central directory record of {name}");
}

fn spine_text(package: &Package) -> String {
    let by_id: HashMap<&str, &Item> = package.items.iter().map(|i| (i.id.as_str(), i)).collect();
    package
        .spine
        .iter()
        .filter_map(|s| by_id.get(s.idref.as_str()))
        .map(|i| String::from_utf8_lossy(&i.data).into_owned())
        .collect::<Vec<_>>()
        .join("\n")
}

fn dc<'a>(package: &'a Package, name: &str) -> Option<&'a str> {
    package
        .metadata
        .dc
        .iter()
        .find(|d| d.name == name)
        .map(|d| d.value.as_str())
}

#[test]
fn a_chapter_whose_header_gives_a_size_over_the_entry_limit_is_left_out() {
    let mut bytes = two_chapters(&[]);
    set_central_size(&mut bytes, "chap01.htm", 0xF000_0000);
    let package = convert(&bytes, Kind::Oeb).unwrap();
    assert_eq!(package.spine.len(), 1);
    let text = spine_text(&package);
    assert!(text.contains("Zoo chapter two."), "{text}");
    assert!(!text.contains("Zoo chapter one."), "{text}");
}

fn with_a_wrong_checksum(mut book: Vec<u8>, marker: &[u8]) -> Vec<u8> {
    let at = book
        .windows(marker.len())
        .position(|w| w == marker)
        .unwrap();
    book[at] ^= 0x01;
    book
}

#[test]
fn a_chapter_with_a_wrong_checksum_is_left_out() {
    let bytes = with_a_wrong_checksum(two_chapters(&[]), b"Zoo chapter one.");
    let package = convert(&bytes, Kind::Oeb).unwrap();
    let text = spine_text(&package);
    assert!(text.contains("Zoo chapter two."), "{text}");
    assert_eq!(package.spine.len(), 1);
}

fn note_messages(book: &[u8]) -> Vec<String> {
    let conversion = crate::convert(book).unwrap();
    conversion.notes.iter().map(|note| note.message()).collect()
}

#[test]
fn a_chapter_that_does_not_read_gives_a_note_with_its_name() {
    let notes = note_messages(&with_a_wrong_checksum(
        two_chapters(&[]),
        b"Zoo chapter one.",
    ));
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].contains("chap01.htm"), "{notes:?}");

    let mut too_large = two_chapters(&[]);
    set_central_size(&mut too_large, "chap02.htm", 0xF000_0000);
    let notes = note_messages(&too_large);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].contains("chap02.htm"), "{notes:?}");
}

#[test]
fn a_chapter_that_holds_no_text_gives_a_note_with_its_name() {
    let opf = package(
        "<dc:Title>Zoo Book</dc:Title>",
        &[
            ("c0", "chap01.htm", DOCUMENT),
            ("c1", "chap02.htm", DOCUMENT),
        ],
        &["c0", "c1"],
        "",
    );
    let bytes = zip_of(&[
        ("book.opf", &opf),
        ("chap01.htm", &[0; 512]),
        ("chap02.htm", &chapter("Zoo chapter two.")),
    ]);
    let notes = note_messages(&bytes);
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].contains("chap01.htm"), "{notes:?}");
}

#[test]
fn a_damaged_file_outside_the_reading_order_gives_no_note() {
    let bytes = with_a_wrong_checksum(two_chapters(&[("extra.png", b"zeros")]), b"zeros");
    assert_eq!(note_messages(&bytes), Vec::<String>::new());
}

#[test]
fn an_unlisted_entry_whose_header_gives_gigabytes_does_not_refuse_the_book() {
    let mut bytes = two_chapters(&[("images/fill.png", b"zeros")]);
    set_central_size(&mut bytes, "images/fill.png", 0xF000_0000);
    let package = convert(&bytes, Kind::Oeb).unwrap();
    let text = spine_text(&package);
    assert!(text.contains("Zoo chapter one."), "{text}");
    assert!(text.contains("Zoo chapter two."), "{text}");
}

#[test]
fn the_paths_of_the_converted_book_never_leave_it() {
    let opf = package(
        "<dc:Title>Zoo Book</dc:Title>",
        &[
            ("c0", "chap01.htm", DOCUMENT),
            ("esc", "..\\..\\zoo-escape.htm", DOCUMENT),
            ("drv", "C:/zoo/drive.htm", DOCUMENT),
            ("abs", "/tmp/zoo-abs.htm", DOCUMENT),
            ("unc", "//server/share/unc.htm", DOCUMENT),
        ],
        &["c0", "esc", "drv", "abs", "unc"],
        "",
    );
    let bytes = zip_of(&[
        ("../../book.opf", &opf),
        ("chap01.htm", &chapter("Zoo chapter one.")),
        ("..\\..\\zoo-escape.htm", &chapter("Zoo escaped chapter.")),
        ("C:/zoo/drive.htm", &chapter("Zoo drive chapter.")),
        ("/tmp/zoo-abs.htm", &chapter("Zoo absolute chapter.")),
        ("//server/share/unc.htm", &chapter("Zoo share chapter.")),
    ]);
    let package = convert(&bytes, Kind::Oeb).unwrap();
    assert_eq!(package.dir, "");
    let text = spine_text(&package);
    for words in [
        "Zoo chapter one.",
        "Zoo escaped chapter.",
        "Zoo drive chapter.",
        "Zoo absolute chapter.",
        "Zoo share chapter.",
    ] {
        assert!(text.contains(words), "{words} is missing: {text}");
    }
    let epub = package.write().unwrap();
    let archive = zip::ZipArchive::new(std::io::Cursor::new(epub)).unwrap();
    for name in archive.file_names() {
        assert!(
            !name.contains("..")
                && !name.contains('\\')
                && !name.contains(':')
                && !name.starts_with('/'),
            "the converted book has the entry {name}"
        );
    }
}

#[test]
fn two_chapters_whose_paths_differ_only_in_case_stay_two_files() {
    let opf = package(
        "<dc:Title>Zoo Book</dc:Title>",
        &[
            ("c0", "chap01.htm", DOCUMENT),
            ("cu", "CHAP01.HTM", DOCUMENT),
            ("c1", "chap02.htm", DOCUMENT),
        ],
        &["c0", "cu", "c1"],
        "",
    );
    let bytes = zip_of(&[
        ("book.opf", &opf),
        ("chap01.htm", &chapter("Zoo lower twin.")),
        ("CHAP01.HTM", &chapter("Zoo upper twin.")),
        ("chap02.htm", &chapter("Zoo chapter two.")),
    ]);
    let package = convert(&bytes, Kind::Oeb).unwrap();
    assert_eq!(package.spine.len(), 3);
    let text = spine_text(&package);
    for words in ["Zoo lower twin.", "Zoo upper twin.", "Zoo chapter two."] {
        assert!(text.contains(words), "{words} is missing: {text}");
    }
    let mut seen = HashSet::new();
    for item in &package.items {
        assert!(
            seen.insert(item.href.to_ascii_lowercase()),
            "two files have the path {} in some case",
            item.href
        );
    }
}

#[test]
fn many_images_whose_paths_differ_only_in_case_convert_in_linear_time() {
    let name = |n: usize| -> String {
        let upper = |(i, c): (usize, char)| match n >> i & 1 {
            0 => c,
            _ => c.to_ascii_uppercase(),
        };
        "abcdefghijklmno.png".char_indices().map(upper).collect()
    };
    ryn_test_rules::cpu::assert_linear(
        "the conversion of many images",
        90,
        |count| {
            let names: Vec<String> = (0..count).map(name).collect();
            let images: Vec<(&str, &[u8])> = names
                .iter()
                .map(|name| (name.as_str(), b"\x89PNG\r\n\x1a\n".as_slice()))
                .collect();
            (two_chapters(&images), count)
        },
        |(bytes, count)| {
            let package = convert(&bytes, Kind::Oeb).unwrap();
            let paths: HashSet<String> = package
                .items
                .iter()
                .map(|item| item.href.to_ascii_lowercase())
                .filter(|path| path.ends_with(".png"))
                .collect();
            assert_eq!(paths.len(), count);
        },
    );
}

#[test]
fn an_href_whose_escapes_are_not_utf8_names_no_file() {
    assert_eq!(item_path("", "chap%FF02.htm"), None);
    assert_eq!(
        item_path("", "chap%2002.htm").as_deref(),
        Some("chap 02.htm")
    );
    let opf = package(
        "<dc:Title>Zoo Book</dc:Title>",
        &[
            ("c0", "chap01.htm", DOCUMENT),
            ("c1", "chap%FF02.htm", DOCUMENT),
        ],
        &["c0", "c1"],
        "",
    );
    let bytes = zip_of(&[
        ("book.opf", &opf),
        ("chap01.htm", &chapter("Zoo chapter one.")),
        ("chap\u{FFFD}02.htm", &chapter("Zoo decoy chapter.")),
    ]);
    let package = convert(&bytes, Kind::Oeb).unwrap();
    let text = spine_text(&package);
    assert!(text.contains("Zoo chapter one."), "{text}");
    assert!(!text.contains("Zoo decoy chapter."), "{text}");
}

#[test]
fn a_chapter_that_holds_a_picture_or_an_archive_is_no_document() {
    let mut png = Vec::new();
    image::RgbImage::new(4, 4)
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    let archive = zip_of(&[("mimetype", b"application/epub+zip")]);
    let opf = package(
        "<dc:Title>Zoo Book</dc:Title>",
        &[
            ("c0", "chap01.htm", DOCUMENT),
            ("c1", "chap02.htm", DOCUMENT),
            ("c2", "chap03.htm", DOCUMENT),
        ],
        &["c0", "c1", "c2"],
        "",
    );
    let bytes = zip_of(&[
        ("book.opf", &opf),
        ("chap01.htm", &chapter("Zoo chapter one.")),
        ("chap02.htm", &png),
        ("chap03.htm", &archive),
    ]);
    let package = convert(&bytes, Kind::Oeb).unwrap();
    assert_eq!(package.spine.len(), 1);
    let text = spine_text(&package);
    assert!(text.contains("Zoo chapter one."), "{text}");
    assert!(
        !text.contains("IHDR") && !text.contains("mimetype"),
        "{text}"
    );
    let picture = package
        .items
        .iter()
        .find(|i| i.href == "chap02.htm")
        .unwrap();
    assert_eq!(picture.media_type, "image/png");
    assert!(package.items.iter().all(|i| i.href != "chap03.htm"));
}

#[test]
fn items_and_itemrefs_inside_unclosed_tags_count() {
    let opf = format!(
        "{OEB_HEAD}<package unique-identifier=uid>\n<metadata><dc-metadata xmlns:dc=\"http://purl.org/dc/elements/1.0/\"><dc:Title>Zoo Book</DC:TITLE><dc:Identifier id=\"uid\">oeb-test-0001</dc:Identifier></dc-metadata></METADATA>\n<manifest>\n<item id=\"c0\" href=\"chap01.htm\" media-type=\"text/x-oeb1-document\">\n<item id=\"c1\" href=\"chap02.htm\" media-type=\"text/x-oeb1-document\">\n</manifest>\n<spine>\n<itemref idref=\"c0\">\n<itemref idref=\"c1\">\n</package>\ntrailing text <after the end\n"
    );
    let bytes = zip_of(&[
        ("book.opf", opf.as_bytes()),
        ("chap01.htm", &chapter("Zoo chapter one.")),
        ("chap02.htm", &chapter("Zoo chapter two.")),
    ]);
    let package = convert(&bytes, Kind::Oeb).unwrap();
    assert_eq!(package.spine.len(), 2);
    assert_eq!(dc(&package, "title"), Some("Zoo Book"));
}

#[test]
fn the_names_of_the_book_keep_the_clean_text_rule() {
    let opf = package(
        "<dc:Title>Zoo \u{202E}cod.exe\u{202C} \u{2066}Book\u{2069}</dc:Title>\
         <dc:Creator role=\"aut\" file-as=\"Author\u{200B}, Zoo\">Zo\u{200B}o \u{2060}Author</dc:Creator>\
         <dc:Publisher>Zoo\u{2028}Fine P\u{AD}ress</dc:Publisher>\
         <dc:Description>Line one.\u{2028}Line \u{202E}two.</dc:Description>",
        &[("c0", "chap01.htm", DOCUMENT)],
        &["c0"],
        "",
    );
    let bytes = zip_of(&[("book.opf", &opf), ("chap01.htm", &chapter("One."))]);
    let package = convert(&bytes, Kind::Oeb).unwrap();
    assert_eq!(dc(&package, "title"), Some("Zoo cod.exe Book"));
    assert_eq!(dc(&package, "creator"), Some("Zoo Author"));
    assert_eq!(dc(&package, "publisher"), Some("Zoo Fine Press"));
    let creator = package
        .metadata
        .dc
        .iter()
        .find(|d| d.name == "creator")
        .unwrap();
    assert!(
        creator
            .refines
            .iter()
            .any(|(p, v, _)| p == "file-as" && v == "Author, Zoo"),
        "{:?}",
        creator.refines
    );
    assert!(dc(&package, "description").unwrap().contains('\u{202E}'));
}

#[test]
fn a_language_that_is_no_language_code_is_left_out() {
    let opf = package(
        "<dc:Title>Zoo Book</dc:Title>\
         <dc:Language>en\"&gt;&lt;script&gt;zoo()&lt;/script&gt;&lt;x a=\"</dc:Language>\
         <dc:Language>pt-BR</dc:Language>",
        &[("c0", "chap01.htm", DOCUMENT)],
        &["c0"],
        "",
    );
    let bytes = zip_of(&[("book.opf", &opf), ("chap01.htm", &chapter("One."))]);
    let package = convert(&bytes, Kind::Oeb).unwrap();
    assert_eq!(package.metadata.lang.as_deref(), Some("pt-BR"));
    assert!(
        package
            .metadata
            .dc
            .iter()
            .all(|d| !d.value.contains('<') && !d.value.contains('"')),
        "{:?}",
        package.metadata.dc
    );
}

#[test]
fn each_name_of_the_package_keeps_at_most_max_metadata_list_values() {
    let creators: String = (0..MAX_METADATA_LIST + 500)
        .map(|i| format!("<dc:Creator role=\"aut\">Author {i}</dc:Creator>"))
        .collect();
    let opf = package(
        &format!("<dc:Title>Zoo Book</dc:Title>{creators}"),
        &[("c0", "chap01.htm", DOCUMENT)],
        &["c0"],
        "",
    );
    let bytes = zip_of(&[("book.opf", &opf), ("chap01.htm", &chapter("One."))]);
    let package = convert(&bytes, Kind::Oeb).unwrap();
    let count = package
        .metadata
        .dc
        .iter()
        .filter(|d| d.name == "creator")
        .count();
    assert_eq!(count, MAX_METADATA_LIST);
}

fn book_with_a_long_chapter(long: &[u8]) -> Vec<u8> {
    let opf = package(
        "<dc:Title>Zoo Book</dc:Title>",
        &[
            ("c0", "chap01.htm", DOCUMENT),
            ("c1", "chap02.htm", DOCUMENT),
        ],
        &["c0", "c1"],
        "",
    );
    zip_of(&[
        ("book.opf", &opf),
        ("chap01.htm", long),
        ("chap02.htm", &chapter("Paragraph 1 of chapter 2.")),
    ])
}

fn converted_within(limits: &Limits, long: &[u8]) -> (Package, Vec<ConversionNote>) {
    let mut notes = Vec::new();
    let package = convert_within(
        &book_with_a_long_chapter(long),
        Kind::Oeb,
        limits,
        &mut notes,
    )
    .unwrap();
    (package, notes)
}

#[test]
fn a_document_over_the_node_limit_is_cut_with_a_note_and_the_next_chapter_stays() {
    let paragraphs: String = (0..100).map(|i| format!("<P>p{i}</P>")).collect();
    let long = format!("<HTML><BODY>{paragraphs}</BODY></HTML>\n");
    let limits = Limits {
        document_nodes: 100,
        ..LIMITS
    };
    let (package, notes) = converted_within(&limits, long.as_bytes());
    let text = spine_text(&package);
    assert!(text.contains(">p0<"), "the start stays: {text}");
    assert!(!text.contains(">p99<"), "the end is cut: {text}");
    assert!(text.contains("Paragraph 1 of chapter 2."), "{text}");
    assert_eq!(
        notes,
        [ConversionNote::DocumentTooComplex {
            document: "chap01.htm".to_owned()
        }]
    );
}

#[test]
fn a_chapter_after_the_node_limit_of_the_book_is_cut_with_a_note() {
    let limits = Limits {
        book_nodes: 10,
        ..LIMITS
    };
    let (package, notes) = converted_within(&limits, &chapter("Zoo chapter one."));
    let text = spine_text(&package);
    assert!(text.contains("Zoo chapter one."), "{text}");
    assert!(!text.contains("Paragraph 1 of chapter 2."), "{text}");
    assert_eq!(
        notes,
        [ConversionNote::BookTooComplex {
            document: "chap02.htm".to_owned()
        }]
    );
}

#[test]
fn a_document_cut_at_the_byte_limit_writes_a_note() {
    let long = format!(
        "<HTML><BODY><P>Zoo.</P><!--{}--></BODY></HTML>",
        "a".repeat(500)
    );
    let limits = Limits {
        document_bytes: 400,
        ..LIMITS
    };
    let (package, notes) = converted_within(&limits, long.as_bytes());
    assert!(spine_text(&package).contains("Zoo."));
    assert_eq!(
        notes,
        [ConversionNote::DocumentTooLarge {
            document: "chap01.htm".to_owned()
        }]
    );
}

#[test]
fn the_name_of_a_document_in_a_note_loses_its_hidden_characters() {
    let hidden = "chap\u{202E}01\u{200B}.htm";
    let opf = package(
        "<dc:Title>Zoo Book</dc:Title>",
        &[("c0", hidden, DOCUMENT), ("c1", "chap02.htm", DOCUMENT)],
        &["c0", "c1"],
        "",
    );
    let one = chapter("Zoo chapter one.");
    let two = chapter("Zoo chapter two.");
    let book = zip_of(&[("book.opf", &opf), (hidden, &one), ("chap02.htm", &two)]);
    let mut unread = book.clone();
    set_central_size(&mut unread, hidden, 0xF000_0000);
    let too_large = Limits {
        document_bytes: 40,
        ..LIMITS
    };
    let too_complex = Limits {
        document_nodes: 1,
        ..LIMITS
    };
    let book_too_complex = Limits {
        book_nodes: 1,
        ..LIMITS
    };
    let document = "chap01.htm".to_owned();
    for (bytes, limits, note) in [
        (
            &book,
            &too_large,
            ConversionNote::DocumentTooLarge {
                document: document.clone(),
            },
        ),
        (
            &book,
            &too_complex,
            ConversionNote::DocumentTooComplex {
                document: document.clone(),
            },
        ),
        (
            &book,
            &book_too_complex,
            ConversionNote::BookTooComplex {
                document: document.clone(),
            },
        ),
        (
            &unread,
            &LIMITS,
            ConversionNote::DocumentLeftOut { document },
        ),
    ] {
        let mut notes = Vec::new();
        convert_within(bytes, Kind::Oeb, limits, &mut notes).unwrap();
        assert_eq!(notes.first(), Some(&note));
    }
}

#[test]
fn files_over_the_total_refuse_the_book_and_unlisted_pictures_over_it_are_left_out() {
    let picture = [&b"\x89PNG\r\n\x1a\n"[..], &[7; 5_000]].concat();
    let book = two_chapters(&[("extra.png", &picture)]);
    let convert = |total: u64| {
        let limits = Limits { total, ..LIMITS };
        convert_within(&book, Kind::Oeb, &limits, &mut Vec::new())
    };
    let has_picture = |package: &Package| package.items.iter().any(|i| i.href == "extra.png");
    assert!(has_picture(&convert(8_000).unwrap()));
    let without = convert(4_000).unwrap();
    assert!(!has_picture(&without));
    assert_eq!(without.spine.len(), 2);
    let refused = convert(600);
    assert!(
        matches!(refused, Err(ConvertError::Unsupported(_))),
        "{:?}",
        refused.map(|package| package.spine.len())
    );
}

#[test]
fn a_book_under_the_limits_writes_no_note() {
    let conversion = crate::convert(&book_with_a_long_chapter(&chapter("Zoo."))).unwrap();
    assert!(conversion.notes.is_empty(), "{:?}", conversion.notes);
}

#[test]
fn text_head_keeps_whole_characters() {
    assert_eq!(text_head(b"abc", 5), b"abc");
    assert_eq!(text_head("a\u{E9}b".as_bytes(), 2), b"a");
    assert_eq!(text_head("a\u{E9}b".as_bytes(), 3), "a\u{E9}".as_bytes());
    assert_eq!(text_head(b"\xFF\xFEa\0b\0", 5), b"\xFF\xFEa\0");
}

#[test]
fn a_document_links_at_most_max_document_sheets_style_sheets() {
    let count = MAX_DOCUMENT_SHEETS + 36;
    let links: String = (0..count)
        .map(|i| format!("<LINK REL=\"stylesheet\" TYPE=\"text/css\" HREF=\"css/s{i}.css\"/>"))
        .collect();
    let document = format!(
        "<HTML><HEAD><TITLE>Zoo</TITLE>{links}</HEAD><BODY><P>Zoo chapter one.</P></BODY></HTML>"
    );
    let names: Vec<String> = (0..count).map(|i| format!("css/s{i}.css")).collect();
    let ids: Vec<String> = (0..count).map(|i| format!("s{i}")).collect();
    let mut items: Vec<(&str, &str, &str)> = vec![("c0", "chap01.htm", DOCUMENT)];
    for (id, name) in ids.iter().zip(&names) {
        items.push((id, name, "text/x-oeb1-css"));
    }
    let opf = package("<dc:Title>Zoo Book</dc:Title>", &items, &["c0"], "");
    let sheet = b".c { margin: 0 }\n".to_vec();
    let mut entries: Vec<(&str, &[u8])> =
        vec![("book.opf", &opf), ("chap01.htm", document.as_bytes())];
    for name in &names {
        entries.push((name, &sheet));
    }
    let package = convert(&zip_of(&entries), Kind::Oeb).unwrap();
    let chapter = package
        .items
        .iter()
        .find(|i| i.href == "chap01.htm")
        .unwrap();
    let chapter = String::from_utf8_lossy(&chapter.data);
    assert_eq!(chapter.matches("stylesheet").count(), MAX_DOCUMENT_SHEETS);
}

#[test]
fn a_style_sheet_over_the_limit_keeps_its_first_part() {
    let sheet: String = (0..100).map(|i| format!(".r{i}{{color:red}}\n")).collect();
    let opf = package(
        "<dc:Title>Zoo Book</dc:Title>",
        &[
            ("c0", "chap01.htm", DOCUMENT),
            ("css", "style.css", "text/x-oeb1-css"),
        ],
        &["c0"],
        "",
    );
    let bytes = zip_of(&[
        ("book.opf", &opf),
        ("chap01.htm", &chapter("Zoo chapter one.")),
        ("style.css", sheet.as_bytes()),
    ]);
    let limits = Limits {
        sheet_bytes: 1_000,
        ..LIMITS
    };
    let package = convert_within(&bytes, Kind::Oeb, &limits, &mut Vec::new()).unwrap();
    let css = package
        .items
        .iter()
        .find(|i| i.href == "style.css")
        .unwrap();
    let css = String::from_utf8_lossy(&css.data);
    assert!(css.contains(".r0 {"), "the first rule stays: {css}");
    assert!(
        !css.contains(".r99 {"),
        "the rules after the limit are left out: {css}"
    );
}

#[test]
fn the_table_of_contents_page_gives_at_most_the_entries_of_its_limit() {
    let links: String = (0..15)
        .map(|i| format!("<p><a href=\"chap01.htm\">Entry {i}</a></p>"))
        .collect();
    let page = format!("<html><body>{links}</body></html>");
    let labels: Vec<String> = toc_page("toc.htm", page.as_bytes(), 3)
        .into_iter()
        .map(|entry| entry.label)
        .collect();
    assert_eq!(labels, ["Entry 0", "Entry 1", "Entry 2"]);
}

#[test]
fn the_labels_of_the_table_of_contents_keep_the_clean_text_rule() {
    let page = "<html><body><p><a href=\"chap01.htm\">Chapter \u{202E}1\t\u{FEFF}\u{E0049}</a></p></body></html>";
    let entries = toc_page("toc.htm", page.as_bytes(), MAX_TOC_ENTRIES);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].label, "Chapter 1");
}

#[test]
fn a_zip_file_with_bookmobi_at_offset_60_is_an_oeb_package() {
    let opf = package(
        "<dc:Title>Zoo Book</dc:Title>",
        &[("c0", "chap01.htm", DOCUMENT)],
        &["c0"],
        "",
    );
    let name = format!("{}BOOKMOBI-notes.txt", "a".repeat(30));
    let bytes = zip_of(&[
        (name.as_str(), b"Notes.\n"),
        ("chap01.htm", &chapter("Zoo chapter one.")),
        ("book.opf", &opf),
    ]);
    assert_eq!(&bytes[60..68], b"BOOKMOBI");
    assert!(
        matches!(crate::classify(&bytes), Ok(crate::SourceKind::Oeb(_))),
        "{:?}",
        crate::classify(&bytes)
    );
}
