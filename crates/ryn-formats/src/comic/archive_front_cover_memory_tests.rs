use super::tests::{make_cb7, reversed_pages};
use super::*;

#[test]
fn sec_a_cb7_with_every_page_a_front_cover_keeps_at_most_one_page() {
    // Five real JPEG pages, named so that they sort after `ComicInfo.xml` in the byte
    // order that `7zz` stores.
    let Some(pages) = reversed_pages() else {
        return;
    };
    let dir = std::env::temp_dir().join(format!(
        "ryn-sec-s11_0-{}-every-page-a-front-cover",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let pages: Vec<(String, Vec<u8>)> = pages
        .into_iter()
        .enumerate()
        .map(|(i, (_, bytes))| (format!("p{i}.jpg"), bytes))
        .collect();
    let info = "<ComicInfo><Pages>\
        <Page Image=\"0\" Type=\"FrontCover\"/>\
        <Page Image=\"1\" Type=\"FrontCover\"/>\
        <Page Image=\"2\" Type=\"FrontCover\"/>\
        <Page Image=\"3\" Type=\"FrontCover\"/>\
        <Page Image=\"4\" Type=\"FrontCover\"/>\
        </Pages></ComicInfo>";
    let mut files: Vec<(&str, Vec<u8>)> = vec![("ComicInfo.xml", info.as_bytes().to_vec())];
    files.extend(pages.iter().map(|(n, b)| (n.as_str(), b.clone())));
    let Some(path) = make_cb7(&dir, &files) else {
        ryn_test_rules::skip("7zz is missing: the test does not run");
        return;
    };
    let (mut archive, listing) =
        Archive::open(&path, Format::Cb7, Probe::Sizes, &Limits::DEFAULT).unwrap();
    assert!(
        listing.info.is_some(),
        "the probe did not read ComicInfo.xml"
    );
    let Archive::SevenZ(sevenz) = &mut archive else {
        panic!("not a 7z archive");
    };
    // The precondition: ComicInfo.xml is stored before the pages.
    assert_eq!(
        sevenz.archive.files.first().map(|f| f.name()),
        Some("ComicInfo.xml"),
        "ComicInfo.xml is not the first stored entry"
    );
    let kept_bytes: usize = sevenz.kept.values().map(Vec::len).sum();
    assert!(
        sevenz.kept.len() <= 1,
        "the probe keeps {} pages ({kept_bytes} bytes) in memory; the scan needs one cover",
        sevenz.kept.len()
    );
}
