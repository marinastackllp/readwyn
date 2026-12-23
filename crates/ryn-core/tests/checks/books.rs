#[path = "../support/mod.rs"]
mod support;

use std::fs;

use ryn_api::calls::*;
use ryn_api::{BookId, Format};
use ryn_fixtures::books::{self, BookSpec, MobiCompression};
use support::Env;

fn tamil_spec() -> BookSpec {
    let mut spec = BookSpec::new("அறம்", "ஜெயமோகன்");
    spec.language = "ta".into();
    spec.isbn = Some("978-81-8368-000-1".into());
    spec.description = Some("கதைகள்".into());
    spec.subjects = vec!["Novela".into()];
    spec.chapters = vec![
        books::paragraphs(10, 20, "அறம்"),
        books::paragraphs(10, 20, "கதை"),
    ];
    spec.cover = Some(books::cover_jpeg([200, 30, 30], [60, 10, 10]));
    spec
}

#[test]
fn adds_an_epub_with_its_embedded_metadata_and_unicode_names() {
    let env = Env::new();
    let lib = env.core.create_library("Tamil").unwrap().id;
    let spec = tamil_spec();
    let bytes = books::epub(&spec);
    let file = env.file("அறம் - ஜெயமோகன்.epub", &bytes);
    let report = env
        .core
        .add_books(&lib, std::slice::from_ref(&file))
        .unwrap();
    assert_eq!(report.added.len(), 1);
    let book = env.core.book(&lib, report.added[0]).unwrap();
    assert_eq!(book.row.title, "அறம்");
    assert_eq!(book.row.authors, ["ஜெயமோகன்"]);
    assert_eq!(book.row.languages, ["tam"]);
    assert_eq!(
        book.identifiers.get("isbn").map(String::as_str),
        Some("9788183680001")
    );
    assert_eq!(book.description.as_deref(), Some("கதைகள்"));
    assert_eq!(
        book.files[0].original_name.as_deref(),
        Some("அறம் - ஜெயமோகன்.epub")
    );
    assert_eq!(fs::read(&book.files[0].path).unwrap(), bytes);
    assert_eq!(
        fs::read(book.row.cover_path.unwrap()).unwrap(),
        spec.cover.clone().unwrap()
    );
    assert_eq!(book.word_count, Some(spec.word_count()));
    assert_eq!(book.page_count, Some(2));
    // Embedded subjects are not tags.
    assert!(book.tags.is_empty());
    assert_eq!(report.added[0], BookId(1));
}

#[test]
fn adds_mobi_and_pdf_files() {
    let env = Env::new();
    let lib = env.core.create_library("Main").unwrap().id;
    let mut spec = BookSpec::new("The Left Hand of Darkness", "Ursula K. Le Guin");
    spec.chapters = vec![books::paragraphs(40, 25, "winter")];
    let mobi = env.file("left.mobi", &books::mobi(&spec, MobiCompression::PalmDoc));
    let mut pdf_spec = BookSpec::new("Notes", "A. Writer");
    pdf_spec.chapters = vec![books::paragraphs(5, 10, "note")];
    let pdf = env.file("notes.pdf", &books::pdf(&pdf_spec));
    let report = env.core.add_books(&lib, &[mobi, pdf]).unwrap();
    assert_eq!(report.added.len(), 2, "{:?}", report.failed);
    let left = env.core.book(&lib, report.added[0]).unwrap();
    assert_eq!(left.row.title, "The Left Hand of Darkness");
    assert_eq!(left.row.formats, [Format::Mobi]);
    assert_eq!(left.word_count, Some(1000));
    let notes = env.core.book(&lib, report.added[1]).unwrap();
    assert_eq!(notes.row.authors, ["A. Writer"]);
    assert_eq!(notes.row.formats, [Format::Pdf]);
    assert_eq!(notes.word_count, Some(50));
}

#[test]
fn duplicates_and_unsupported_files_are_reported() {
    let env = Env::new();
    let lib = env.core.create_library("Main").unwrap().id;
    let bytes = books::epub(&BookSpec::new("Dune", "Frank Herbert"));
    let first = env.file("dune.epub", &bytes);
    let copy = env.file("dune copy.epub", &bytes);
    let text = env.file("notes.txt", b"plain text");
    let broken = env.file("broken.epub", b"PK not really");
    let report = env
        .core
        .add_books(&lib, &[first, copy.clone(), text.clone(), broken.clone()])
        .unwrap();
    assert_eq!(report.added.len(), 1);
    assert_eq!(report.duplicates, [(copy, report.added[0])]);
    let failed: Vec<_> = report.failed.iter().map(|(p, _)| p.clone()).collect();
    assert_eq!(failed, [text, broken]);
}

#[test]
fn check_files_gives_the_format_that_adding_reads() {
    let env = Env::new();
    let spec = BookSpec::new("Dune", "Frank Herbert");
    let epub = env.file("dune.epub", &books::epub(&spec));
    let mobi = books::mobi(&spec, MobiCompression::PalmDoc);
    let azw3 = env.file("dune.azw3", &mobi);
    // The magic bytes win over a wrong extension.
    let named_pdf = env.file("dune-mobi.pdf", &mobi);
    let oeb = env.file("dune.zip", &books::oeb(&spec));
    let docx = env.file("notes.docx", b"PK\x03\x04 not a book");
    let folder = env.home().join("a folder.epub");
    fs::create_dir_all(&folder).unwrap();
    let files = [epub, azw3, named_pdf, oeb, docx, folder];
    let checks = env.core.check_files(&files);
    let formats: Vec<_> = checks.iter().map(|c| c.format).collect();
    assert_eq!(
        formats,
        [
            Some(Format::Epub),
            Some(Format::Mobi),
            Some(Format::Mobi),
            Some(Format::Oeb),
            None,
            None,
        ]
    );
    let folders: Vec<_> = checks.iter().map(|c| c.folder).collect();
    assert_eq!(folders, [false, false, false, false, false, true]);
    let paths: Vec<_> = checks.into_iter().map(|c| c.path).collect();
    assert_eq!(paths, files);
}

#[test]
fn a_file_without_a_title_uses_its_file_name() {
    let env = Env::new();
    let lib = env.core.create_library("Main").unwrap().id;
    let mut spec = BookSpec::new("", "");
    spec.authors.clear();
    let file = env.file("Mystery Notes.epub", &books::epub(&spec));
    let report = env.core.add_books(&lib, &[file]).unwrap();
    let book = env.core.book(&lib, report.added[0]).unwrap();
    assert_eq!(book.row.title, "Mystery Notes");
    assert_eq!(book.row.authors, ["Unknown"]);
}

#[test]
fn count_words_counts_locally_and_estimates_pages() {
    let env = Env::new();
    let lib = env.imported();
    // Piranesi has no page count: the count gives it the estimate.
    assert_eq!(env.core.book(&lib, BookId(7)).unwrap().page_count, None);
    let report = env.core.count_words(&lib, BookId(7)).unwrap();
    let piranesi = env.core.book(&lib, BookId(7)).unwrap();
    assert_eq!(piranesi.word_count, Some(report.words));
    assert_eq!(piranesi.page_count, Some(report.pages));
    assert!(piranesi.page_count_estimated);
    let report = env.core.count_words(&lib, BookId(1)).unwrap();
    // The Dune fixture has 2 chapters of 30 paragraphs of 25 words.
    assert_eq!(report.words, 1500);
    assert_eq!(report.pages, 6);
    assert_eq!(
        env.core.book(&lib, BookId(1)).unwrap().word_count,
        Some(1500)
    );
    assert!(env.http.requests().is_empty());
    let aram = env.core.count_words(&lib, BookId(9)).unwrap();
    assert_eq!(aram.words, 7);
}

/// "Count again" replaces only a page count that is missing or that is the estimate from
/// the word count. A page count that came from calibre or that the user typed stays: the
/// count gives only an estimate.
#[test]
fn count_words_keeps_a_page_count_that_is_not_an_estimate() {
    let env = Env::new();
    let lib = env.imported();
    // Dune has the page count 412 from its calibre column "Pages".
    env.core.count_words(&lib, BookId(1)).unwrap();
    let dune = env.core.book(&lib, BookId(1)).unwrap();
    assert_eq!(dune.word_count, Some(1500));
    assert_eq!(
        dune.page_count,
        Some(412),
        "the count replaced the page count of calibre"
    );
    assert!(!dune.page_count_estimated);

    // Piranesi gets the estimate, then a page count that the user types.
    env.core.count_words(&lib, BookId(7)).unwrap();
    let edit = ryn_api::BookEdit {
        page_count: Some(Some(272)),
        ..Default::default()
    };
    env.core.edit_details(&lib, BookId(7), &edit).unwrap();
    env.core.count_words(&lib, BookId(7)).unwrap();
    let piranesi = env.core.book(&lib, BookId(7)).unwrap();
    assert_eq!(
        piranesi.page_count,
        Some(272),
        "the count replaced a typed page count"
    );
}

#[test]
fn count_words_of_a_book_without_text_stores_no_count() {
    let env = Env::new();
    let lib = env.core.create_library("Main").unwrap().id;
    let mut scan = BookSpec::new("Scanned Letters", "A. Writer");
    scan.chapters = vec![Vec::new(), Vec::new()];
    let file = env.file("scan.pdf", &books::pdf(&scan));
    let report = env.core.add_books(&lib, &[file]).unwrap();
    assert_eq!(report.added.len(), 1, "{:?}", report.failed);
    let counted = env.core.count_words(&lib, report.added[0]);
    let book = env.core.book(&lib, report.added[0]).unwrap();
    assert_eq!((book.word_count, book.page_count), (None, None));
    assert_eq!(
        counted.unwrap_err().message,
        ryn_text::text!("core-no-text-to-count")
    );
}

fn image_size(path: &std::path::Path) -> (u32, u32) {
    image::image_dimensions(path).unwrap()
}

#[test]
fn the_book_screen_gets_a_cover_thumbnail_of_its_size() {
    let env = Env::new();
    let lib = env.core.create_library("Main").unwrap().id;
    let add = |title: &str, width: u16, height: u16| {
        let mut spec = BookSpec::new(title, "Author");
        spec.cover = Some(books::cover_jpeg_sized(
            [200, 30, 30],
            [60, 10, 10],
            width,
            height,
        ));
        let file = env.file(&format!("{title}.epub"), &books::epub(&spec));
        env.core.add_books(&lib, &[file]).unwrap().added[0]
    };
    let tall = add("Tall", 1400, 2100);
    let small = add("Small", 600, 900);

    // The book screen shows a 290-point cover. Its thumbnail covers a box of 580 x 870
    // pixels (Retina scale), in the cache folder; the full cover stays the cover.
    let detail = env.core.book(&lib, tall).unwrap();
    let thumb = detail.row.thumb_path.clone().unwrap();
    assert!(
        thumb.starts_with(&env.paths.cache_root),
        "{}",
        thumb.display()
    );
    assert_eq!(image_size(&thumb), (580, 870));
    assert_ne!(detail.row.cover_path.as_ref(), Some(&thumb));
    let rows = env.core.list_books(&lib, &Default::default()).unwrap();
    let listed = rows.iter().find(|r| r.id == tall).unwrap();
    assert_eq!(image_size(listed.thumb_path.as_ref().unwrap()), (320, 480));
    // A cover less than 1.5 times the box is its own thumbnail.
    let detail = env.core.book(&lib, small).unwrap();
    assert_eq!(detail.row.thumb_path, detail.row.cover_path);
}

#[cfg(unix)]
#[test]
fn a_new_core_trusts_the_known_thumbnails_while_their_folder_is_unchanged() {
    use std::os::unix::fs::PermissionsExt;

    let mut env = Env::new();
    let lib = env.core.create_library("Main").unwrap().id;
    let mut add = Vec::new();
    for (title, width) in [("Large", 1000), ("Small", 120)] {
        let mut spec = BookSpec::new(title, "Author");
        spec.cover = Some(books::cover_jpeg_sized(
            [200, 30, 30],
            [60, 10, 10],
            width,
            width * 3 / 2,
        ));
        let file = env.file(&format!("{title}.epub"), &books::epub(&spec));
        add.push(env.core.add_books(&lib, &[file]).unwrap().added[0]);
    }
    let first = env.core.list_books(&lib, &Default::default()).unwrap();
    let thumb = |rows: &[ryn_api::BookRow], id: BookId| {
        rows.iter().find(|r| r.id == id).unwrap().thumb_path.clone()
    };
    let large = thumb(&first, add[0]).unwrap();
    let folder = large.parent().unwrap().to_owned();

    // A new process. Without the search permission of the folder, the core cannot
    // check a file in it, but the folder keeps its modification time. Only the
    // thumbnails that the first core saved can give the same paths.
    env.restart();
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o600)).unwrap();
    let again = env.core.list_books(&lib, &Default::default());
    fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
    let again = again.unwrap();
    assert_eq!(thumb(&again, add[0]).as_ref(), Some(&large));
    assert_eq!(thumb(&again, add[1]), thumb(&first, add[1]));

    // If the folder changes, the core checks the files again: a deleted thumbnail is
    // made again.
    env.restart();
    fs::remove_file(&large).unwrap();
    let rows = env.core.list_books(&lib, &Default::default()).unwrap();
    assert_eq!(thumb(&rows, add[0]).as_ref(), Some(&large));
    assert!(large.is_file());
}

#[test]
fn the_library_list_gives_small_cover_thumbnails() {
    let env = Env::new();
    let lib = env.core.create_library("Main").unwrap().id;
    let add = |title: &str, width: u16, height: u16| {
        let mut spec = BookSpec::new(title, "Author");
        spec.cover = Some(books::cover_jpeg_sized(
            [200, 30, 30],
            [60, 10, 10],
            width,
            height,
        ));
        let file = env.file(&format!("{title}.epub"), &books::epub(&spec));
        env.core.add_books(&lib, &[file]).unwrap().added[0]
    };
    let tall = add("Tall", 1000, 1500);
    let wide = add("Wide", 1500, 1000);
    let small = add("Small", 120, 180);
    let rows = env.core.list_books(&lib, &Default::default()).unwrap();
    let row = |id: BookId| rows.iter().find(|r| r.id == id).unwrap();

    // A large cover gets a thumbnail in the cache folder. The thumbnail covers a box of
    // 320 x 480 pixels (a 160-point tile at Retina scale) and keeps the aspect ratio.
    let thumb = row(tall).thumb_path.clone().unwrap();
    assert!(
        thumb.starts_with(&env.paths.cache_root),
        "{}",
        thumb.display()
    );
    assert_eq!(image_size(&thumb), (320, 480));
    assert_eq!(
        image_size(&row(wide).thumb_path.clone().unwrap()),
        (720, 480)
    );
    assert_eq!(row(small).thumb_path, row(small).cover_path);
    let detail = env.core.book(&lib, tall).unwrap();
    assert_eq!(detail.row.cover_path, row(tall).cover_path);
    assert_ne!(detail.row.cover_path.as_ref(), Some(&thumb));
    assert_ne!(detail.row.thumb_path.as_ref(), Some(&thumb));

    fs::remove_file(&thumb).unwrap();
    let rows = env.core.list_books(&lib, &Default::default()).unwrap();
    let again = rows.iter().find(|r| r.id == tall).unwrap();
    assert_eq!(again.thumb_path.as_ref(), Some(&thumb));
    assert_eq!(image_size(&thumb), (320, 480));
}

/// A MOBI book whose one PalmDOC text record is `text`, with the title "Zoo Book".
fn palmdoc_mobi(text: &[u8], text_length: u32) -> Vec<u8> {
    let mut r0 = vec![0u8; 16 + 232];
    r0[0..2].copy_from_slice(&2u16.to_be_bytes());
    r0[4..8].copy_from_slice(&text_length.to_be_bytes());
    r0[8..10].copy_from_slice(&1u16.to_be_bytes());
    r0[10..12].copy_from_slice(&4096u16.to_be_bytes());
    r0[16..20].copy_from_slice(b"MOBI");
    r0[20..24].copy_from_slice(&232u32.to_be_bytes());
    r0[0x1C..0x20].copy_from_slice(&65001u32.to_be_bytes());
    r0[0x24..0x28].copy_from_slice(&6u32.to_be_bytes());
    for at in [0x50usize, 0x6C, 0x70, 0xA8, 0xF4] {
        r0[at..at + 4].copy_from_slice(&u32::MAX.to_be_bytes());
    }
    r0[0x80..0x84].copy_from_slice(&0x40u32.to_be_bytes());
    r0.extend(b"EXTH");
    r0.extend(28u32.to_be_bytes());
    r0.extend(1u32.to_be_bytes());
    r0.extend(503u32.to_be_bytes());
    r0.extend(16u32.to_be_bytes());
    r0.extend(b"Zoo Book");
    let records = [r0, text.to_vec(), b"\xe9\x8e\r\n".to_vec()];
    let mut out = vec![0u8; 78];
    out[..8].copy_from_slice(b"Zoo Book");
    out[60..68].copy_from_slice(b"BOOKMOBI");
    out[76..78].copy_from_slice(&(records.len() as u16).to_be_bytes());
    let mut offset = 78 + records.len() * 8;
    for record in &records {
        out.extend((offset as u32).to_be_bytes());
        out.extend([0; 4]);
        offset += record.len();
    }
    for record in &records {
        out.extend(record);
    }
    out
}

/// A flood of PalmDOC back references: a MOBI book whose text
/// does not decompress within its limits has no text that the reader can show, so "Add
/// books" refuses it with a message. A sound book of the same form is added.
#[test]
fn a_mobi_book_whose_text_is_damaged_is_refused() {
    let env = Env::new();
    let lib = env.core.create_library("Main").unwrap().id;
    let mut bomb = b"aaaaaaaaaa".to_vec();
    for _ in 0..200_000 {
        bomb.extend([0x80, 0x0F]);
    }
    let damaged = env.file("Deep Text.mobi", &palmdoc_mobi(&bomb, 2_000_010));
    let sound = env.file("Zoo Book.mobi", &palmdoc_mobi(b"<p>Zoo text.</p>", 16));
    let report = env.core.add_books(&lib, &[damaged.clone(), sound]).unwrap();
    assert_eq!(report.added.len(), 1, "{:?}", report.failed);
    let failed: Vec<_> = report.failed.iter().map(|(p, _)| p.clone()).collect();
    assert_eq!(failed, [damaged]);
    assert!(
        report.failed[0]
            .1
            .contains(ryn_text::text!("core-file-does-not-read")),
        "{}",
        report.failed[0].1
    );
}

/// A MOBI book cut inside record 0,
/// whose record list names records past the end of the file. "Add books" refuses it with
/// the message of a damaged file, not with the bare error of the reader.
#[test]
fn a_mobi_book_cut_short_is_refused_with_the_message_of_a_damaged_file() {
    let env = Env::new();
    let lib = env.core.create_library("Main").unwrap().id;
    let whole = palmdoc_mobi(b"<p>Zoo text.</p>", 16);
    let cut = env.file("Zoo Book.mobi", &whole[..200]);
    let report = env
        .core
        .add_books(&lib, std::slice::from_ref(&cut))
        .unwrap();
    assert!(report.added.is_empty(), "{:?}", report.added);
    let failed: Vec<_> = report.failed.iter().map(|(p, _)| p.clone()).collect();
    assert_eq!(failed, [cut]);
    assert!(
        report.failed[0]
            .1
            .contains(ryn_text::text!("core-file-does-not-read")),
        "{}",
        report.failed[0].1
    );
}

/// A JPEG image named `.pdf` is no book
/// file. "Add books" refuses it with the message of a file that is no book, not with the
/// error of the reader of PDF files.
#[test]
fn a_file_named_pdf_without_the_pdf_header_is_no_book_file() {
    let env = Env::new();
    let lib = env.core.create_library("Main").unwrap().id;
    let jpeg = books::cover_jpeg([200, 30, 30], [60, 10, 10]);
    let image = env.file("Not A Book.pdf", &jpeg);
    let report = env
        .core
        .add_books(&lib, std::slice::from_ref(&image))
        .unwrap();
    assert!(report.added.is_empty());
    assert_eq!(report.failed.len(), 1);
    let message = &report.failed[0].1;
    assert!(
        message.contains(ryn_text::text!("core-not-a-book-file")),
        "{message}"
    );
    assert!(!message.contains("%PDF"), "{message}");
}

#[test]
fn an_encrypted_pdf_is_refused_with_the_message_of_a_protected_file() {
    let env = Env::new();
    let lib = env.core.create_library("Main").unwrap().id;
    let whole = books::pdf(&BookSpec::new("Notes", "A. Writer"));
    let whole = String::from_utf8(whole).unwrap();
    let encrypted = whole.replace(
        "trailer\n<<",
        "trailer\n<< /Encrypt << /Filter /Standard >>",
    );
    assert_ne!(encrypted, whole);
    let file = env.file("notes.pdf", encrypted.as_bytes());
    let report = env
        .core
        .add_books(&lib, std::slice::from_ref(&file))
        .unwrap();
    assert_eq!(
        report.failed,
        [(file, ryn_text::text!("core-file-protected").to_owned())]
    );
}
