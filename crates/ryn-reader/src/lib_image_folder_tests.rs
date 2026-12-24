use super::*;

use std::io::Write;

fn png(tag: &str) -> Vec<u8> {
    let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR\0\0\0\x01\0\0\0\x01".to_vec();
    bytes.extend_from_slice(tag.as_bytes());
    bytes
}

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

#[test]
fn a_picture_that_is_cut_in_the_image_folder_is_whole_after_the_next_open() {
    let dir = tempfile::tempdir().unwrap();
    let path = book(dir.path(), &["a.png"]);
    let images = dir.path().join("img");
    let budget = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
    let doc = ReaderDoc::open(&path, &images).unwrap();
    let file = doc.image("c0.xhtml", "a.png", &budget).unwrap().path;
    let whole = fs::read(&file).unwrap();
    let stopped_process = u32::MAX;
    let left = images.join(format!(".a.{stopped_process}-0.tmp"));
    for cut in [whole[..9].to_vec(), vec![0; whole.len()]] {
        fs::write(&file, cut).unwrap();
        fs::write(&left, &whole[..9]).unwrap();
        let doc = ReaderDoc::open(&path, &images).unwrap();
        let info = doc.image("c0.xhtml", "a.png", &budget).unwrap();
        assert_eq!(fs::read(info.path).unwrap(), whole);
        assert_eq!(folder_files(&images), 1);
        let room = MAX_BOOK_IMAGE_BYTES - whole.len() as u64;
        assert_eq!(doc.write_room.get(), Some(room));
        assert_eq!(doc.files_left.get(), Some(MAX_BOOK_IMAGE_FILES - 1));
    }
}

#[test]
fn a_picture_that_the_disk_refused_shows_after_the_fault() {
    let dir = tempfile::tempdir().unwrap();
    let path = book(dir.path(), &["a.png"]);
    let images = dir.path().join("img");
    let doc = ReaderDoc::open(&path, &images).unwrap();
    doc.write_room.set(Some(png("a.png").len() as u64));
    doc.files_left.set(Some(1));
    let budget = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
    fs::write(&images, b"a file where the folder goes").unwrap();
    assert_eq!(doc.image("c0.xhtml", "a.png", &budget), None);
    fs::remove_file(&images).unwrap();
    let info = doc.image("c0.xhtml", "a.png", &budget).unwrap();
    assert_eq!(fs::read(info.path).unwrap(), png("a.png"));
}

#[test]
fn two_images_with_names_that_are_almost_equal_are_two_files() {
    let dir = tempfile::tempdir().unwrap();
    let names = [
        "images/fig-1.png",
        "images/fig_1.png",
        "images/a.png",
        "images_a.png",
        "images/A.png",
    ];
    let path = book(dir.path(), &names);
    let doc = ReaderDoc::open(&path, &dir.path().join("img")).unwrap();
    let budget = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
    let mut files = HashSet::new();
    for name in names {
        let info = doc.image("c0.xhtml", name, &budget).unwrap();
        assert_eq!(fs::read(&info.path).unwrap(), png(name), "{name}");
        assert_eq!(info.path.extension().unwrap(), "png");
        let file = info.path.file_name().unwrap().to_string_lossy();
        assert!(files.insert(file.to_lowercase()), "{name}: {file}");
    }
}

#[test]
fn an_image_with_a_path_longer_than_a_file_name_shows() {
    let dir = tempfile::tempdir().unwrap();
    let name = format!("{0}/{0}/{0}.png", "a".repeat(100));
    let path = book(dir.path(), &[&name]);
    let doc = ReaderDoc::open(&path, &dir.path().join("img")).unwrap();
    let budget = Cell::new(MAX_CHAPTER_IMAGE_BYTES);
    let info = doc.image("c0.xhtml", &name, &budget).unwrap();
    assert_eq!(fs::read(info.path).unwrap(), png(&name));
}
