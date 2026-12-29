use super::*;
use ryn_fixtures::comics::{Packing, cb7, file_of};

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

#[test]
fn a_cb7_that_needs_too_much_memory_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("large.cb7");
    let page = page(41);
    let long_name = format!("{}.jpg", "n".repeat(9 << 18));
    let small = Packing::Lzma2 { dictionary: 16 };
    let one_gib = Packing::Lzma2 { dictionary: 36 };
    let four_gib = Packing::Lzma2 { dictionary: 40 };
    let result = |name: &str, block: Packing, header: Option<Packing>| {
        std::fs::write(&path, cb7(&[(name, Some(&page))], block, header)).unwrap();
        scan(&path, Format::Cb7).map(|scan| scan.pages[0].width)
    };
    assert_eq!(result("p1.jpg", small, Some(small)).unwrap(), 41);
    for (what, name, block, header) in [
        ("a dictionary of 1 GiB", "p1.jpg", one_gib, None),
        ("the same for the header", "p1.jpg", small, Some(one_gib)),
        ("a dictionary of 4 GiB", "p1.jpg", four_gib, None),
        ("the same for the header", "p1.jpg", small, Some(four_gib)),
        ("a header over 4 MiB", &long_name, small, None),
        ("the same, compressed", &long_name, small, Some(small)),
    ] {
        let result = result(name, block, header);
        assert!(
            matches!(result, Err(FormatError::Malformed(_))),
            "{what}: {result:?}"
        );
    }
    let mut no_start = cb7(&[("p1.jpg", Some(&page))], small, Some(one_gib));
    no_start[8..32].fill(0);
    std::fs::write(&path, no_start).unwrap();
    let result = scan(&path, Format::Cb7);
    assert!(
        matches!(result, Err(FormatError::Malformed(_))),
        "{result:?}"
    );
}

#[test]
fn a_cb7_whose_coders_need_too_much_memory_together_is_refused() {
    const COPY: &[u8] = &[0x01, 0x00];
    const LZMA2_256_MIB: &[u8] = &[0x21, 0x21, 0x01, 32];
    const LZMA2_384_MIB: &[u8] = &[0x21, 0x21, 0x01, 33];
    const LZMA_384_MIB: &[u8] = &[0x23, 0x03, 0x01, 0x01, 5, 0x5D, 0, 0, 0, 0x18];
    const BCJ2: &[u8] = &[0x14, 0x03, 0x03, 0x01, 0x1B, 4, 1];
    let chain = |coders: &[&[u8]]| {
        let mut block = vec![coders.len() as u8];
        block.extend(coders.concat());
        block.extend((1..coders.len() as u8).flat_map(|i| [i, i - 1]));
        (block, coders.len())
    };
    let mut bcj2 = vec![2];
    bcj2.extend([BCJ2, LZMA2_256_MIB].concat());
    bcj2.extend([0, 1, 1, 2, 3, 4]);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("coders.cb7");
    let reason = |(block, coders): (Vec<u8>, usize)| {
        let mut next = vec![0x17, 0x06, 0, 4, 0x09, 1, 1, 1, 1, 0, 0x07, 0x0B, 1, 0];
        next.extend(block);
        next.push(0x0C);
        next.extend(vec![1; coders]);
        next.extend([0, 0]);
        std::fs::write(&path, file_of(&[0; 4], &next)).unwrap();
        match scan(&path, Format::Cb7) {
            Err(FormatError::Malformed(reason)) => reason,
            other => panic!("{other:?}"),
        }
    };
    let limit = "too much memory";
    assert!(!reason(chain(&[LZMA2_384_MIB])).contains(limit));
    assert!(reason(chain(&[LZMA2_384_MIB; 2])).contains(limit));
    assert!(!reason(chain(&[LZMA_384_MIB])).contains(limit));
    assert!(reason(chain(&[LZMA_384_MIB; 2])).contains(limit));
    assert!(!reason(chain(&[COPY; 32])).contains(limit));
    assert!(reason(chain(&[COPY; 33])).contains(limit));
    assert!(reason((bcj2, 2)).contains(limit));
}
