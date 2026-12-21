//! Pages whose image is followed by many bytes (zeros that compress to almost nothing):
//! the cover, a page that the reader reads, the reading copy, and the pages of a CB7 that
//! wait for their turn keep the image only (`docs/security.md`, "Files from outside").
//! Many `ComicInfo.xml` candidates: the reader keeps the best one so far.

use super::archive::tests::make_cb7;
use super::*;
use std::io::Cursor;

/// A real JPEG of 100 x 150 pixels.
fn jpeg() -> Vec<u8> {
    ryn_fixtures::books::cover_jpeg_sized([200, 120, 40], [20, 20, 80], 100, 150)
}

fn padded(image: &[u8], zeros: usize) -> Vec<u8> {
    let mut bytes = image.to_vec();
    bytes.resize(image.len() + zeros, 0);
    bytes
}

/// A ZIP archive of deflated `entries` (name, bytes).
fn zip_of(entries: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (name, bytes) in entries {
        zip.start_file(*name, options).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// A TAR archive of `entries` (name, bytes).
fn tar_of(entries: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut builder = tar::Builder::new(Vec::new());
    for (name, data) in entries {
        let mut header = tar::Header::new_ustar();
        header.set_size(data.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        builder
            .append_data(&mut header, name, data.as_slice())
            .unwrap();
    }
    builder.into_inner().unwrap()
}

/// The entries of the CBZ at `path` (name, bytes), in archive order.
fn entries_of(path: &Path) -> Vec<(String, Vec<u8>)> {
    let mut zip = zip::ZipArchive::new(File::open(path).unwrap()).unwrap();
    (0..zip.len())
        .map(|i| {
            let mut entry = zip.by_index(i).unwrap();
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes).unwrap();
            (entry.name().to_owned(), bytes)
        })
        .collect()
}

const ZEROS: usize = 4 << 20;

#[test]
fn sec_a_padded_page_of_a_cbz_keeps_only_its_image() {
    let dir = tempfile::tempdir().unwrap();
    let image = jpeg();
    let path = dir.path().join("padded.cbz");
    let pages = [
        ("p1.jpg", padded(&image, ZEROS)),
        ("p2.jpg", padded(&image, ZEROS)),
    ];
    std::fs::write(&path, zip_of(&pages)).unwrap();

    let scan = scan(&path, Format::Cbz).unwrap();
    assert_eq!((scan.pages[0].width, scan.pages[0].height), (100, 150));
    assert_eq!(scan.cover.as_ref().map(|c| &c.bytes), Some(&image));
    assert_eq!(
        ZipPages::open(&path).unwrap().read("p2.jpg").unwrap(),
        image
    );

    let out = dir.path().join("copy.cbz");
    write_cbz(&path, Format::Cbz, &out).unwrap();
    for (name, bytes) in entries_of(&out) {
        assert_eq!(bytes, image, "{name}");
    }
    assert!(std::fs::metadata(&out).unwrap().len() < 4 * image.len() as u64);
}

#[test]
fn sec_a_padded_page_of_a_cbt_keeps_only_its_image() {
    let dir = tempfile::tempdir().unwrap();
    let image = jpeg();
    let path = dir.path().join("padded.cbt");
    let pages = [
        ("p1.jpg", padded(&image, ZEROS)),
        ("p2.jpg", padded(&image, ZEROS)),
    ];
    std::fs::write(&path, tar_of(&pages)).unwrap();

    let scan = scan(&path, Format::Cbt).unwrap();
    assert_eq!(scan.cover.as_ref().map(|c| &c.bytes), Some(&image));
    let out = dir.path().join("copy.cbz");
    write_cbz(&path, Format::Cbt, &out).unwrap();
    for (name, bytes) in entries_of(&out) {
        assert_eq!(bytes, image, "{name}");
    }
    assert!(std::fs::metadata(&out).unwrap().len() < 4 * image.len() as u64);
}

#[test]
fn sec_the_waiting_pages_of_a_padded_cb7_keep_only_their_images() {
    let dir = tempfile::tempdir().unwrap();
    let image = jpeg();
    // `7zz` stores the names in byte order: the reverse of their natural order, so each
    // page but the last stored comes before its turn.
    let files: Vec<(&str, Vec<u8>)> = ["9.jpg", "80.jpg", "700.jpg", "6000.jpg"]
        .into_iter()
        .map(|name| (name, padded(&image, ZEROS)))
        .collect();
    let Some(path) = make_cb7(dir.path(), &files) else {
        ryn_test_rules::skip("7zz is missing: the test does not run");
        return;
    };
    let scan = scan(&path, Format::Cb7).unwrap();
    assert_eq!(scan.cover.as_ref().map(|c| &c.bytes), Some(&image));
    // A small limit of the waiting pages in memory: the others go to temporary files.
    for waiting in [Limits::DEFAULT.waiting, 1_000] {
        let limits = Limits {
            waiting,
            ..Limits::DEFAULT
        };
        let out = dir.path().join(format!("copy-{waiting}.cbz"));
        write_cbz_limited(&path, Format::Cb7, &out, &limits).unwrap();
        let entries = entries_of(&out);
        let names: Vec<&str> = entries.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["9.jpg", "80.jpg", "700.jpg", "6000.jpg"]);
        for (name, bytes) in &entries {
            assert_eq!(bytes, &image, "{name}");
        }
        assert!(std::fs::metadata(&out).unwrap().len() < 8 * image.len() as u64);
    }
}

#[test]
fn a_page_without_a_clean_end_keeps_all_of_its_bytes() {
    let dir = tempfile::tempdir().unwrap();
    // A JPEG header with data that runs to the end of the entry: no end marker.
    let page = padded(&image::tests::jpeg_header(10, 20, 0xC0, 0), 1000);
    let path = dir.path().join("open.cbz");
    std::fs::write(&path, zip_of(&[("p1.jpg", page.clone())])).unwrap();
    assert_eq!(ZipPages::open(&path).unwrap().read("p1.jpg").unwrap(), page);
    let out = dir.path().join("copy.cbz");
    write_cbz(&path, Format::Cbz, &out).unwrap();
    assert_eq!(entries_of(&out), [("p1.jpg".to_owned(), page)]);
}

#[test]
fn of_many_comic_infos_in_a_cbt_the_one_at_the_root_wins_wherever_it_is() {
    let dir = tempfile::tempdir().unwrap();
    let info = |title: &str| format!("<ComicInfo><Title>{title}</Title></ComicInfo>");
    let mut entries: Vec<(String, Vec<u8>)> = vec![("001.jpg".to_owned(), jpeg())];
    for i in 0..5 {
        let name = format!("issue-{i}/ComicInfo.xml");
        entries.push((name, info(&format!("Wrong {i}")).into_bytes()));
    }
    entries.push(("ComicInfo.xml".to_owned(), info("Root").into_bytes()));
    for i in 5..10 {
        let name = format!("issue-{i}/ComicInfo.xml");
        entries.push((name, info(&format!("Wrong {i}")).into_bytes()));
    }
    let entries: Vec<(&str, Vec<u8>)> = entries
        .iter()
        .map(|(name, bytes)| (name.as_str(), bytes.clone()))
        .collect();
    let path = dir.path().join("infos.cbt");
    std::fs::write(&path, tar_of(&entries)).unwrap();
    let scanned = scan(&path, Format::Cbt).unwrap();
    assert_eq!(
        scanned.info.and_then(|info| info.title).as_deref(),
        Some("Root")
    );

    // Without a root candidate, the first in natural order of the shallowest wins.
    let entries = [
        ("001.jpg", jpeg()),
        ("b10/ComicInfo.xml", info("b10").into_bytes()),
        ("a/b/ComicInfo.xml", info("deep").into_bytes()),
        ("b2/ComicInfo.xml", info("b2").into_bytes()),
        ("b9/ComicInfo.xml", info("b9").into_bytes()),
    ];
    std::fs::write(&path, tar_of(&entries)).unwrap();
    let scanned = scan(&path, Format::Cbt).unwrap();
    assert_eq!(
        scanned.info.and_then(|info| info.title).as_deref(),
        Some("b2")
    );
}
