//! The image folder of a book: the spellings of one entry in other ASCII cases are one
//! image, the folder takes at most `MAX_BOOK_IMAGE_FILES` files, and an entry that is a
//! symbolic link is no image.

use super::*;

use std::io::Write;

/// The bytes of an image of `MAX_IMAGE_SIZE` or less: the reader checks its signature.
fn png(tag: &str) -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n".to_vec();
    bytes.extend_from_slice(tag.as_bytes());
    bytes
}

/// Writes an EPUB of one chapter, `c0.xhtml`, and the images `images` (their names), into
/// `dir`. The entry `link.png` is a symbolic link to `/etc/hosts`.
fn book(dir: &Path, images: &[&str]) -> PathBuf {
    let path = dir.join("book.epub");
    let mut zip = zip::ZipWriter::new(fs::File::create(&path).unwrap());
    let options = zip::write::SimpleFileOptions::default();
    let package = "<package version=\"3.0\"><manifest>\
        <item id=\"c0\" href=\"c0.xhtml\" media-type=\"application/xhtml+xml\"/>\
        </manifest><spine><itemref idref=\"c0\"/></spine></package>";
    let entries: [(&str, &[u8]); 3] = [
        (
            "META-INF/container.xml",
            b"<container><rootfiles><rootfile full-path=\"c.opf\" \
              media-type=\"application/oebps-package+xml\"/></rootfiles></container>",
        ),
        ("c.opf", package.as_bytes()),
        ("c0.xhtml", b"<html><body><p>Text</p></body></html>"),
    ];
    for (name, content) in entries {
        zip.start_file(name, options).unwrap();
        zip.write_all(content).unwrap();
    }
    for name in images {
        zip.start_file(*name, options).unwrap();
        zip.write_all(&png(name)).unwrap();
    }
    zip.add_symlink("link.png", "/etc/hosts", options).unwrap();
    zip.finish().unwrap();
    path
}

#[test]
fn the_spellings_of_one_entry_are_one_image() {
    let dir = tempfile::tempdir().unwrap();
    let path = book(dir.path(), &["images/bigpicture.png"]);
    let images = dir.path().join("img");
    let doc = ReaderDoc::open(&path, &images).unwrap();
    let budget = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
    let mut files = HashSet::new();
    for src in [
        "images/bigpicture.png",
        "images/Bigpicture.png",
        "images/bIgpicture.png",
        "IMAGES/BIGPICTURE.PNG",
    ] {
        let info = doc.image("c0.xhtml", src, &budget).unwrap();
        files.insert(info.path);
    }
    assert_eq!(files.len(), 1, "{files:?}");
    assert_eq!(folder_files(&images), 1);
    // The entry decompressed once.
    assert_eq!(
        budget.get(),
        MAX_CHAPTER_IMAGE_BYTES - png("images/bigpicture.png").len() as u64
    );
}

#[test]
fn the_image_folder_takes_at_most_its_count_of_files() {
    let dir = tempfile::tempdir().unwrap();
    let path = book(dir.path(), &["a.png", "b.png", "c.png"]);
    let images = dir.path().join("img");
    let doc = ReaderDoc::open(&path, &images).unwrap();
    doc.files_left.set(Some(2));
    let budget = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
    assert!(doc.image("c0.xhtml", "a.png", &budget).is_some());
    assert!(doc.image("c0.xhtml", "b.png", &budget).is_some());
    assert_eq!(doc.image("c0.xhtml", "c.png", &budget), None);
    assert_eq!(folder_files(&images), 2);
    // An image of the folder still shows.
    assert!(doc.image("c0.xhtml", "a.png", &budget).is_some());
}

#[test]
fn the_count_of_the_image_folder_counts_the_files_that_it_holds() {
    let dir = tempfile::tempdir().unwrap();
    let path = book(dir.path(), &["a.png"]);
    let images = dir.path().join("img");
    fs::create_dir(&images).unwrap();
    for n in 0..MAX_BOOK_IMAGE_FILES {
        fs::write(images.join(format!("old-{n}")), b"x").unwrap();
    }
    let doc = ReaderDoc::open(&path, &images).unwrap();
    let budget = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
    assert_eq!(doc.image("c0.xhtml", "a.png", &budget), None);
    assert_eq!(folder_files(&images), MAX_BOOK_IMAGE_FILES);
}

#[test]
fn a_link_entry_is_no_image() {
    let dir = tempfile::tempdir().unwrap();
    let path = book(dir.path(), &[]);
    let images = dir.path().join("img");
    let doc = ReaderDoc::open(&path, &images).unwrap();
    let budget = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
    assert_eq!(doc.image("c0.xhtml", "link.png", &budget), None);
    assert_eq!(folder_files(&images), 0);
}
