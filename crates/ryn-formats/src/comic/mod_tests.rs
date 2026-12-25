use super::*;
use std::io::Cursor;

fn zip_of(entries: &[(&str, Vec<u8>, bool)]) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, bytes, deflated) in entries {
        let method = if *deflated {
            zip::CompressionMethod::Deflated
        } else {
            zip::CompressionMethod::Stored
        };
        let options = zip::write::SimpleFileOptions::default().compression_method(method);
        zip.start_file(*name, options).unwrap();
        zip.write_all(bytes).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn jpeg(width: u16, height: u16, len: usize) -> Vec<u8> {
    let mut bytes = image::tests::jpeg_header(width, height, 0xC0, 0);
    bytes.resize(len.max(bytes.len()), 0);
    bytes
}

fn jpeg_with_a_print_profile(width: u16, height: u16) -> Vec<u8> {
    let mut bytes = vec![0xFF, 0xD8];
    for _ in 0..9 {
        bytes.extend([0xFF, 0xE2, 0xFF, 0xFF]);
        bytes.extend([0; 0xFFFD]);
    }
    bytes.extend(&image::tests::jpeg_header(width, height, 0xC0, 0)[2..]);
    bytes
}

fn write(dir: &Path, name: &str, bytes: &[u8]) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

fn malformed(result: Result<impl std::fmt::Debug, FormatError>) -> String {
    match result {
        Err(FormatError::Malformed(reason)) => reason,
        other => panic!("expected a malformed error, got {other:?}"),
    }
}

#[test]
fn an_entry_that_gives_more_than_its_declared_size_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let mut bytes = zip_of(&[("p1.jpg", jpeg(10, 20, 8 << 20), true)]);
    let declared = 1000u32.to_le_bytes();
    assert_eq!(&bytes[..4], b"PK\x03\x04");
    bytes[22..26].copy_from_slice(&declared);
    let central = bytes.windows(4).rposition(|w| w == b"PK\x01\x02").unwrap();
    bytes[central + 24..central + 28].copy_from_slice(&declared);
    let path = write(dir.path(), "bomb.cbz", &bytes);

    let reason = malformed(ZipPages::open(&path).unwrap().read("p1.jpg"));
    assert!(reason.contains("declared size"), "{reason}");
    let reason = malformed(write_cbz(&path, Format::Cbz, &dir.path().join("out.cbz")));
    assert!(reason.contains("declared size"), "{reason}");
    let scan = scan(&path, Format::Cbz).unwrap();
    assert_eq!((scan.pages[0].width, scan.pages[0].height), (10, 20));
    assert_eq!(scan.cover, None);
}

#[test]
fn a_page_with_a_large_print_profile_has_its_size() {
    let dir = tempfile::tempdir().unwrap();
    let page = jpeg_with_a_print_profile(1500, 1000);
    let path = write(
        dir.path(),
        "print.cbz",
        &zip_of(&[("p1.jpg", page.clone(), false), ("p2.jpg", page, true)]),
    );
    for page in scan(&path, Format::Cbz).unwrap().pages {
        assert_eq!((page.width, page.height, page.spread), (1500, 1000, true));
    }
}

#[test]
fn a_page_over_the_page_limit_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let big = jpeg(10, 20, 300_000);
    let path = write(
        dir.path(),
        "big.cbz",
        &zip_of(&[
            ("p1.jpg", big.clone(), false),
            ("p2.jpg", jpeg(5, 5, 100), false),
        ]),
    );
    let limits = Limits {
        page: 100_000,
        ..Limits::DEFAULT
    };
    let reason = malformed(scan_limited(&path, Format::Cbz, &limits));
    assert!(
        reason.contains("p1.jpg") && reason.contains("100000"),
        "{reason}"
    );
    let out = dir.path().join("out.cbz");
    malformed(write_cbz_limited(&path, Format::Cbz, &out, &limits));
    assert!(!out.exists());
    let reason = malformed(
        ZipPages::open(&path)
            .unwrap()
            .read_limited("p1.jpg", 100_000),
    );
    assert!(reason.contains("p1.jpg"), "{reason}");
    assert_eq!(ZipPages::open(&path).unwrap().read("p1.jpg").unwrap(), big);
    scan(&path, Format::Cbz).unwrap();
    write_cbz(&path, Format::Cbz, &out).unwrap();
    assert_eq!(MAX_PAGE_BYTES, 256 << 20);
    assert_eq!(MAX_ARCHIVE_BYTES, 16 << 30);
}

#[test]
fn an_archive_over_the_archive_limit_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(
        dir.path(),
        "many.cbz",
        &zip_of(&[
            ("p1.jpg", jpeg(10, 20, 60_000), false),
            ("p2.jpg", jpeg(10, 20, 60_000), true),
        ]),
    );
    let limits = Limits {
        archive: 100_000,
        ..Limits::DEFAULT
    };
    for result in [
        scan_limited(&path, Format::Cbz, &limits).map(|_| ()),
        write_cbz_limited(&path, Format::Cbz, &dir.path().join("o.cbz"), &limits),
    ] {
        let reason = malformed(result);
        assert!(reason.contains("100000"), "{reason}");
    }
    let Some(cb7) = ryn_test_rules::private::file("corpus/comics/night-train-to-kyoto-1.cb7")
    else {
        return;
    };
    malformed(scan_limited(&cb7, Format::Cb7, &limits));
}

#[test]
fn an_archive_that_decompresses_to_many_times_its_length_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(
        dir.path(),
        "zeros.cbz",
        &zip_of(&[("p1.jpg", jpeg(10, 20, 2 << 20), true)]),
    );
    let limits = Limits {
        slack: 1_000_000,
        ..Limits::DEFAULT
    };
    let reason = malformed(scan_limited(&path, Format::Cbz, &limits));
    assert!(reason.contains("times its length"), "{reason}");
    let out = dir.path().join("o.cbz");
    malformed(write_cbz_limited(&path, Format::Cbz, &out, &limits));
    assert!(!out.exists());
    scan(&path, Format::Cbz).unwrap();
    let stored = write(
        dir.path(),
        "stored.cbz",
        &zip_of(&[("p1.jpg", jpeg(10, 20, 2 << 20), false)]),
    );
    let limits = Limits {
        slack: 0,
        ..Limits::DEFAULT
    };
    scan_limited(&stored, Format::Cbz, &limits).unwrap();
    assert_eq!(MAX_COMPRESSION_RATIO, 100);
    assert_eq!(RATIO_SLACK_BYTES, 64 << 20);
}

#[test]
fn the_first_pages_entry_of_an_index_counts() {
    let info = parse_comic_info(
        b"<ComicInfo><Pages>\
              <Page Image=\"-1\" Type=\"Deleted\"/>\
              <Page Image=\"0\" Type=\"Deleted\"/>\
              <Page Image=\"1\" Type=\"FrontCover\"/>\
              <Page Image=\"1\" Type=\"Deleted\"/>\
              <Page Image=\"2\" Type=\"FrontCover\"/>\
              </Pages></ComicInfo>",
    )
    .unwrap();
    let entries = page_entries(Some(&info));
    assert_eq!(entries.len(), 3);
    assert!(entries[&1].is("FrontCover"));
    assert_eq!(kept_and_cover(&entries, 4), (vec![1, 2, 3], 0));
    assert_eq!(kept_and_cover(&HashMap::new(), 3), (vec![0, 1, 2], 0));
    assert_eq!(kept_and_cover(&entries, 1), (vec![0], 0));
}

#[test]
fn absolute_names_lose_their_slashes_and_parent_parts_drop() {
    let dir = tempfile::tempdir().unwrap();
    let info = b"<ComicInfo><Title>Odd</Title></ComicInfo>".to_vec();
    let path = write(
        dir.path(),
        "odd.cbz",
        &zip_of(&[
            ("/p1.jpg", jpeg(1, 2, 10), false),
            ("//x/p2.jpg", jpeg(3, 4, 10), false),
            ("C:/p3.jpg", jpeg(5, 6, 10), false),
            ("../p4.jpg", jpeg(7, 8, 10), false),
            ("a/../p5.jpg", jpeg(9, 9, 10), false),
            ("/ComicInfo.xml", info.clone(), false),
        ]),
    );
    let scan = scan(&path, Format::Cbz).unwrap();
    let names: Vec<&str> = scan.pages.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["p1.jpg", "p3.jpg", "x/p2.jpg"]);
    assert_eq!(scan.info.unwrap().title.as_deref(), Some("Odd"));
    let mut pages = ZipPages::open(&path).unwrap();
    assert_eq!(pages.read("x/p2.jpg").unwrap(), jpeg(3, 4, 10));
    assert!(pages.read("../p4.jpg").is_err());

    let out = dir.path().join("out.cbz");
    write_cbz(&path, Format::Cbz, &out).unwrap();
    let copy = zip::ZipArchive::new(File::open(&out).unwrap()).unwrap();
    let written: Vec<&str> = copy.file_names().collect();
    assert_eq!(written, ["p1.jpg", "p3.jpg", "x/p2.jpg", "ComicInfo.xml"]);
}

#[test]
fn a_cb7_in_reverse_order_copies_byte_identical_with_a_small_memory_limit() {
    let dir = tempfile::tempdir().unwrap();
    let Some(files) = archive::tests::reversed_pages() else {
        return;
    };
    let Some(path) = archive::tests::make_cb7(dir.path(), &files) else {
        ryn_test_rules::skip("7zz is missing: the test does not run");
        return;
    };
    let limits = Limits {
        waiting: 50_000,
        ..Limits::DEFAULT
    };
    let out = dir.path().join("out.cbz");
    write_cbz_limited(&path, Format::Cb7, &out, &limits).unwrap();
    let mut copy = zip::ZipArchive::new(File::open(&out).unwrap()).unwrap();
    let mut entries = Vec::new();
    for i in 0..copy.len() {
        let mut entry = copy.by_index(i).unwrap();
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).unwrap();
        entries.push((entry.name().to_owned(), bytes));
    }
    let expected: Vec<(String, Vec<u8>)> =
        files.into_iter().map(|(n, b)| (n.to_owned(), b)).collect();
    assert!(entries == expected, "the copy differs");
}

fn scan_with(info: ComicInfo) -> ComicScan {
    ComicScan {
        format: Format::Cbz,
        pages: Vec::new(),
        direction: ReadingDirection::LeftToRight,
        info: Some(info),
        cover_index: 0,
        cover: None,
    }
}

#[test]
fn the_title_comes_from_the_title_then_the_series() {
    let mut info = ComicInfo {
        title: Some("A Title".into()),
        series: Some("A Series".into()),
        number: Some("7".into()),
        ..ComicInfo::default()
    };
    assert_eq!(
        metadata(&scan_with(info.clone())).title.as_deref(),
        Some("A Title")
    );
    info.title = None;
    assert_eq!(
        metadata(&scan_with(info.clone())).title.as_deref(),
        Some("A Series #7")
    );
    info.number = None;
    assert_eq!(
        metadata(&scan_with(info.clone())).title.as_deref(),
        Some("A Series")
    );
    info.series = None;
    assert_eq!(metadata(&scan_with(info)).title, None);
}

#[test]
fn the_authors_are_the_writers_and_pencillers_else_the_cover_artists() {
    let info = ComicInfo {
        writers: vec!["W".into(), "P".into()],
        pencillers: vec!["P".into(), "Q".into()],
        cover_artists: vec!["C".into()],
        ..ComicInfo::default()
    };
    assert_eq!(metadata(&scan_with(info)).authors, ["W", "P", "Q"]);
    let info = ComicInfo {
        inkers: vec!["I".into()],
        cover_artists: vec!["C".into(), "C".into()],
        ..ComicInfo::default()
    };
    assert_eq!(metadata(&scan_with(info)).authors, ["C"]);
    assert!(
        metadata(&scan_with(ComicInfo::default()))
            .authors
            .is_empty()
    );
}

#[test]
fn the_series_index_is_the_number() {
    let series = |number: Option<&str>| {
        metadata(&scan_with(ComicInfo {
            series: Some("S".into()),
            number: number.map(Into::into),
            ..ComicInfo::default()
        }))
        .series
        .map(|s| (s.name, s.index))
    };
    assert_eq!(series(Some("3")), Some(("S".into(), 3.0)));
    assert_eq!(series(Some("3.5")), Some(("S".into(), 3.5)));
    assert_eq!(series(Some("1/2")), Some(("S".into(), 1.0)));
    assert_eq!(series(Some("NaN")), Some(("S".into(), 1.0)));
    assert_eq!(series(None), Some(("S".into(), 1.0)));
    assert_eq!(metadata(&scan_with(ComicInfo::default())).series, None);
}

#[test]
fn the_date_has_only_its_valid_parts() {
    let date = |year, month, day| {
        metadata(&scan_with(ComicInfo {
            year,
            month,
            day,
            ..ComicInfo::default()
        }))
        .pubdate
    };
    assert_eq!(date(Some(2019), None, None).as_deref(), Some("2019"));
    assert_eq!(date(Some(2019), Some(4), None).as_deref(), Some("2019-04"));
    assert_eq!(
        date(Some(2019), Some(4), Some(7)).as_deref(),
        Some("2019-04-07")
    );
    assert_eq!(date(Some(2019), Some(13), Some(7)).as_deref(), Some("2019"));
    assert_eq!(
        date(Some(2019), Some(2), Some(30)).as_deref(),
        Some("2019-02")
    );
    assert_eq!(
        date(Some(2020), Some(2), Some(29)).as_deref(),
        Some("2020-02-29")
    );
    assert_eq!(date(Some(99), Some(2), Some(3)), None);
    assert_eq!(date(None, Some(2), Some(3)), None);
}

#[test]
fn the_other_fields_map_directly() {
    let mut info = ComicInfo {
        summary: Some("Sum".into()),
        publisher: Some("Pub".into()),
        language: Some("ja".into()),
        tags: vec!["t1".into(), "t2".into()],
        genres: vec!["Not a subject".into()],
        gtin: Some("978-0-306-40615-7".into()),
        ..ComicInfo::default()
    };
    let meta = metadata(&scan_with(info.clone()));
    assert_eq!(meta.description.as_deref(), Some("Sum"));
    assert_eq!(meta.publisher.as_deref(), Some("Pub"));
    assert_eq!(meta.languages, ["ja"]);
    assert_eq!(meta.subjects, ["t1", "t2"]);
    assert_eq!(meta.identifiers["isbn"], "9780306406157");
    for gtin in [
        "012345678905",
        "9780306406158",
        "5901234123457",
        "0000000000000",
    ] {
        info.gtin = Some(gtin.into());
        let meta = metadata(&scan_with(info.clone()));
        assert_eq!(meta.identifiers.get("gtin").map(String::as_str), Some(gtin));
        assert!(!meta.identifiers.contains_key("isbn"));
    }
}

#[test]
fn a_comic_without_comic_info_has_only_its_cover() {
    let cover = Cover {
        bytes: vec![1, 2, 3],
        extension: "jpg".into(),
    };
    let scan = ComicScan {
        info: None,
        cover: Some(cover.clone()),
        ..scan_with(ComicInfo::default())
    };
    assert_eq!(
        metadata(&scan),
        EmbeddedMetadata {
            cover: Some(cover),
            ..EmbeddedMetadata::default()
        }
    );
}

#[test]
fn the_temporary_file_of_a_copy_names_this_process() {
    let temp = temp_path(Path::new("/cache/comics/abc.cbz"));
    assert_eq!(temp.parent(), Some(Path::new("/cache/comics")));
    let name = temp.file_name().unwrap().to_string_lossy().into_owned();
    assert!(name.starts_with(".abc.cbz."), "{name}");
    assert_eq!(
        ryn_api::fs_temp::temporary_process(&name),
        Some(std::process::id())
    );
}

#[test]
fn a_copy_that_cannot_be_renamed_leaves_no_temporary_file_and_keeps_the_io_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = write(
        dir.path(),
        "in.cbz",
        &zip_of(&[("p1.jpg", jpeg(10, 10, 100), false)]),
    );
    let out = dir.path().join("out.cbz");
    std::fs::create_dir(&out).unwrap();
    std::fs::write(out.join("keep"), b"x").unwrap();
    let result = write_cbz(&path, Format::Cbz, &out);
    assert!(matches!(result, Err(FormatError::Io(_))), "{result:?}");
    let mut names: Vec<String> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names, ["in.cbz", "out.cbz"]);
}

#[test]
fn the_pages_of_a_folder_whose_name_starts_with_a_dot_count() {
    let dir = tempfile::tempdir().unwrap();
    let scanned = |name: &str, entries: &[&str]| {
        let entries: Vec<(&str, Vec<u8>, bool)> = entries
            .iter()
            .map(|name| (*name, jpeg(10, 20, 0), false))
            .collect();
        let path = write(dir.path(), name, &zip_of(&entries));
        scan(&path, Format::Cbz)
            .map(|scan| scan.pages.into_iter().map(|p| p.name).collect::<Vec<_>>())
            .map_err(|e| e.to_string())
    };

    let series = [".hack GU v01/001.jpg", ".hack GU v01/002.jpg"];
    let junk = [
        "__MACOSX/.hack GU v01/._001.jpg",
        ".hack GU v01/._001.jpg",
        ".Trashes/501/001.jpg",
        ".thumbnails/001.jpg",
    ];
    assert_eq!(
        scanned("series.cbz", &[&series[..], &junk[..]].concat()),
        Ok(series.map(str::to_owned).to_vec())
    );
    let chapters = ["...And Then/001.jpg", "01 Start/001.jpg"];
    assert_eq!(
        scanned("chapters.cbz", &chapters),
        Ok(chapters.map(str::to_owned).to_vec())
    );
}
