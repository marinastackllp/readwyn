use std::io::Write;

use super::*;

use crate::epub_check::{EpubHealth, check};
use crate::test_zip::file_of;
use crate::{BookText, detect_format, is_protected};
use ryn_api::Format;

const CONTAINER: &str = r#"<container><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#;

const OPF: &str = r#"<package version="3.0"><metadata><title>Zoo</title></metadata><manifest>
<item id="a" href="Text/a.xhtml" media-type="application/xhtml+xml"/>
<item id="again" href="Text/A.xhtml" media-type="application/xhtml+xml"/>
<item id="i" href="front.png" media-type="image/png" properties="cover-image"/>
<item id="ncx" href="toc.ncx" media-type="application/x-dtbncx+xml"/>
</manifest><spine toc="ncx"><itemref idref="a"/></spine></package>"#;

const CHAPTER: &str = "<html><body><p>The zoo opens.</p></body></html>";

const NCX: &str =
    r#"<ncx><navMap><navPoint><content src="Text/a.xhtml"/></navPoint></navMap></ncx>"#;

fn book(container: &str, extra: &[(&str, &str)]) -> tempfile::NamedTempFile {
    let mut cover = Cursor::new(Vec::new());
    image::RgbImage::new(20, 30)
        .write_to(&mut cover, image::ImageFormat::Png)
        .unwrap();
    let mut entries = vec![
        (r"META-INF\container.xml", container.as_bytes()),
        (r"OEBPS\", b"".as_slice()),
        (r"OEBPS\content.opf", OPF.as_bytes()),
        (r"OEBPS\Text\a.xhtml", CHAPTER.as_bytes()),
        (r"OEBPS\front.png", cover.get_ref()),
        (r"OEBPS\toc.ncx", NCX.as_bytes()),
    ];
    entries.extend(extra.iter().map(|(name, data)| (*name, data.as_bytes())));
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in entries {
        zip.start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(data).unwrap();
    }
    let bytes = zip.finish().unwrap().into_inner();
    let archive = ZipArchive::new(Cursor::new(&bytes)).unwrap();
    assert!(archive.file_names().all(|name| name.contains('\\')));
    file_of(&bytes)
}

#[test]
fn a_book_with_backslashes_in_its_entry_names_has_its_text_and_its_cover() {
    for container in [CONTAINER, &CONTAINER.replace("OEBPS/", r"OEBPS\")] {
        let file = book(container, &[]);
        assert_eq!(detect_format(file.path()), Some(Format::Epub));
        let metadata = read_metadata(file.path()).unwrap();
        assert_eq!(metadata.title.as_deref(), Some("Zoo"));
        assert!(metadata.cover.is_some());
        assert_eq!(extract_text(file.path()).unwrap(), "The zoo opens.");
        let text = BookText::open_for_reading(file.path()).unwrap();
        assert_eq!(text.spine(), ["OEBPS/Text/a.xhtml"]);
        let [chapter, again] =
            ["OEBPS/Text/a.xhtml", "OEBPS/Text/A.xhtml"].map(|path| text.chapter(path).unwrap());
        assert!(std::ptr::eq(chapter, again));
    }
}

#[test]
fn the_head_of_a_book_with_backslashes_in_its_entry_names_keeps_its_container() {
    let other = OPF.replace("Zoo", "Another package");
    let file = book(CONTAINER, &[(r"B\b.opf", &other)]);
    let head = package_head(File::open(file.path()).unwrap()).unwrap();
    let metadata = read_metadata(file_of(&head).path()).unwrap();
    assert_eq!(metadata.title.as_deref(), Some("Zoo"));
}

#[test]
fn a_whole_book_with_backslashes_in_its_entry_names_is_not_broken() {
    let whole = book(CONTAINER, &[]);
    assert_eq!(check(whole.path()).unwrap(), EpubHealth::default());
    let stray = book(CONTAINER, &[(r"OEBPS\stray.txt", "x")]);
    let broken = check(stray.path()).unwrap().broken;
    assert_eq!(broken.len(), 1, "{broken:?}");
    assert!(broken[0].contains("stray.txt"), "{broken:?}");
}

#[test]
fn a_protected_book_with_backslashes_in_its_entry_names_is_protected() {
    let encryption = r#"<encryption><EncryptedData><EncryptionMethod Algorithm="http://www.w3.org/2001/04/xmlenc#aes128-cbc"/></EncryptedData></encryption>"#;
    for (name, content) in [
        (r"META-INF\encryption.xml", encryption),
        (r"META-INF\license.lcpl", "{}"),
    ] {
        assert!(!is_protected(book(CONTAINER, &[]).path(), Format::Epub).unwrap());
        let file = book(CONTAINER, &[(name, content)]);
        assert!(is_protected(file.path(), Format::Epub).unwrap(), "{name}");
    }
}
