use ryn_fixtures::comics::{Packing, cb7};

use super::super::image::tests::jpeg_header;
use super::*;

#[test]
fn sec_a_cb7_with_every_page_a_front_cover_keeps_at_most_one_page() {
    let names: Vec<String> = (0..5).map(|n| format!("p{n}.jpg")).collect();
    // The first page is no front cover, but the reader keeps it until it has read ComicInfo.xml.
    let marks: String = (1..5)
        .map(|n| format!("<Page Image=\"{n}\" Type=\"FrontCover\"/>"))
        .collect();
    let info = format!("<ComicInfo><Pages>{marks}</Pages></ComicInfo>");
    let page = jpeg_header(40, 60, 0xC0, 0);
    let mut entries: Vec<(&str, Option<&[u8]>)> = names
        .iter()
        .map(|name| (name.as_str(), Some(&page[..])))
        .collect();
    entries.insert(1, ("ComicInfo.xml", Some(info.as_bytes())));
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("covers.cb7");
    std::fs::write(&path, cb7(&entries, Packing::Copy, None)).unwrap();
    let (archive, listing) =
        Archive::open(&path, Format::Cb7, Probe::Sizes, &Limits::DEFAULT).unwrap();
    assert_eq!((listing.pages.len(), listing.info.is_some()), (5, true));
    let Archive::SevenZ(sevenz) = &archive else {
        panic!("not a 7z archive");
    };
    assert_eq!(sevenz.kept.len(), 1, "the scan needs one cover");
}
