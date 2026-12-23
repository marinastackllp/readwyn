use super::*;
use ryn_fixtures::comics::{Packing, cb7};

fn page(width: u16) -> Vec<u8> {
    let mut bytes = image::tests::jpeg_header(width, 60, 0xC0, 0);
    bytes.resize(3_000, width as u8);
    bytes
}

#[test]
fn a_folder_between_the_pages_of_a_block_hides_no_page() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("chapters.cb7");
    let pages = [page(41), page(42), page(43)];
    let info = b"<ComicInfo><Title>Zoo</Title></ComicInfo>";
    let entries: [(&str, Option<&[u8]>); 6] = [
        ("a/001.jpg", Some(&pages[0])),
        ("b", None),
        ("b/001.jpg", Some(&pages[1])),
        ("c", None),
        ("b/002.jpg", Some(&pages[2])),
        ("ComicInfo.xml", Some(info)),
    ];
    std::fs::write(&path, cb7(&entries, Packing::Copy, None)).unwrap();

    let scan = scan(&path, Format::Cb7).unwrap();
    let sizes: Vec<(&str, u32)> = scan
        .pages
        .iter()
        .map(|p| (p.name.as_str(), p.width))
        .collect();
    assert_eq!(
        sizes,
        [("a/001.jpg", 41), ("b/001.jpg", 42), ("b/002.jpg", 43)]
    );
    assert_eq!(scan.info.unwrap().title.as_deref(), Some("Zoo"));

    let out = dir.path().join("copy.cbz");
    write_cbz(&path, Format::Cb7, &out).unwrap();
    let mut copy = ZipPages::open(&out).unwrap();
    for ((name, _), bytes) in sizes.iter().zip(&pages) {
        assert_eq!(&copy.read(name).unwrap(), bytes, "{name}");
    }

    let (mut archive, listing) =
        Archive::open(&path, Format::Cb7, Probe::List, &Limits::DEFAULT).unwrap();
    let last = listing
        .pages
        .iter()
        .find(|p| p.name == "b/002.jpg")
        .unwrap();
    assert_eq!(archive.read(last, &Limits::DEFAULT).unwrap(), pages[2]);
}
