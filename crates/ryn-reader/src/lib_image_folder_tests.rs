use super::*;
use crate::test_book::Book;

use std::io::Cursor;

fn png(tag: &str) -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01".to_vec();
    bytes.extend_from_slice(tag.as_bytes());
    bytes
}

fn book(images: &[&str]) -> Book {
    let mut files = vec![(
        "c0.xhtml",
        b"<html><body><p>Text</p></body></html>".to_vec(),
    )];
    files.extend(images.iter().map(|name| (*name, png(name))));
    Book::open(&files)
}

#[test]
fn the_spellings_of_one_entry_are_one_image() {
    let book = book(&["images/bigpicture.png"]);
    let budget = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
    let mut files = HashSet::new();
    for src in [
        "images/bigpicture.png",
        "images/Bigpicture.png",
        "images/bIgpicture.png",
        "IMAGES/BIGPICTURE.PNG",
    ] {
        let info = book.doc.image("c0.xhtml", src, &budget).unwrap();
        files.insert(info.path);
    }
    assert_eq!(files.len(), 1, "{files:?}");
    assert_eq!(book.image_files(), 1);
    assert_eq!(
        budget.get(),
        MAX_CHAPTER_IMAGE_BYTES - png("images/bigpicture.png").len() as u64
    );
}

#[test]
fn the_image_folder_takes_at_most_its_count_and_its_bytes_of_files() {
    let two_pictures = 2 * png("a.png").len() as u64;
    for (files, bytes) in [(3, u64::MAX), (usize::MAX, 1 + two_pictures)] {
        let mut book = book(&["a.png", "b.png", "c.png"]);
        fs::create_dir(book.images()).unwrap();
        fs::write(book.images().join("old"), b"x").unwrap();
        book.doc.limits.image_files = files;
        book.doc.limits.image_bytes = bytes;
        assert!(book.image("a.png").is_some());
        assert!(book.image("b.png").is_some());
        assert_eq!(book.image("c.png"), None, "{files} files, {bytes} bytes");
        assert_eq!(book.image_files(), 3);
        assert!(book.image("a.png").is_some());
    }
}

#[test]
fn a_link_entry_is_no_image() {
    let epub = ryn_fixtures::plain_book::epub(&[("c0.xhtml", "<p>Text</p>")]);
    let mut zip = zip::ZipWriter::new_append(Cursor::new(epub)).unwrap();
    let options = zip::write::SimpleFileOptions::default();
    zip.add_symlink("link.png", "/etc/hosts", options).unwrap();
    let book = Book::of(&zip.finish().unwrap().into_inner());
    assert_eq!(book.image("link.png"), None);
    assert_eq!(book.image_files(), 0);
}

#[test]
fn a_picture_that_is_cut_in_the_image_folder_is_whole_after_the_next_open() {
    let mut book = book(&["a.png", "b.png"]);
    let file = book.image("a.png").unwrap().path;
    let whole = fs::read(&file).unwrap();
    let stopped_process = u32::MAX;
    let left = book.images().join(format!(".a.{stopped_process}-0.tmp"));
    for cut in [whole[..9].to_vec(), vec![0; whole.len()]] {
        fs::write(&file, cut).unwrap();
        fs::write(&left, &whole[..9]).unwrap();
        book.open_again();
        book.doc.limits.image_files = 1;
        book.doc.limits.image_bytes = whole.len() as u64;
        let info = book.image("a.png").unwrap();
        assert_eq!(fs::read(info.path).unwrap(), whole);
        assert_eq!(book.image_files(), 1);
        assert_eq!(book.image("b.png"), None, "the folder is full");
    }
}

#[test]
fn a_picture_that_the_disk_refused_shows_after_the_fault() {
    let mut book = book(&["a.png"]);
    book.doc.limits.image_files = 1;
    book.doc.limits.image_bytes = png("a.png").len() as u64;
    fs::write(book.images(), b"a file where the folder goes").unwrap();
    assert_eq!(book.image("a.png"), None);
    fs::remove_file(book.images()).unwrap();
    let info = book.image("a.png").unwrap();
    assert_eq!(fs::read(info.path).unwrap(), png("a.png"));
}

#[test]
fn two_images_with_names_that_are_almost_equal_are_two_files() {
    let names = [
        "images/fig-1.png",
        "images/fig_1.png",
        "images/a.png",
        "images_a.png",
        "images/A.png",
    ];
    let book = book(&names);
    let mut files = HashSet::new();
    for name in names {
        let info = book.image(name).unwrap();
        assert_eq!(fs::read(&info.path).unwrap(), png(name), "{name}");
        assert_eq!(info.path.extension().unwrap(), "png");
        let file = info.path.file_name().unwrap().to_string_lossy();
        assert!(files.insert(file.to_lowercase()), "{name}: {file}");
    }
}

#[test]
fn an_image_with_a_path_longer_than_a_file_name_shows() {
    let name = format!("{0}/{0}/{0}.png", "a".repeat(100));
    let info = book(&[&name]).image(&name).unwrap();
    assert_eq!(info.path.extension().unwrap(), "png");
}
