//! The comic archive reader over the corpus in `corpus/comics/` of the private files (made
//! by `tools/make-comics`; see `corpus/comics/README.md` there).

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use ryn_api::{Format, ReadingDirection};
use ryn_formats::comic::{self, Manga, ZipPages};
use ryn_formats::{FormatError, detect_format, read_metadata};

/// The folder `corpus/comics` of the private files (`ryn_test_rules::private`), or `None`
/// after a skip if the private files are absent. The caller returns.
fn comics() -> Option<PathBuf> {
    ryn_test_rules::private::file("corpus/comics")
}

fn names(scan: &comic::ComicScan) -> Vec<&str> {
    scan.pages.iter().map(|p| p.name.as_str()).collect()
}

fn zip_entries(path: &Path) -> Vec<(String, Vec<u8>, zip::CompressionMethod)> {
    let mut zip = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
    (0..zip.len())
        .map(|i| {
            let mut entry = zip.by_index(i).unwrap();
            let mut bytes = Vec::new();
            entry.read_to_end(&mut bytes).unwrap();
            (entry.name().to_owned(), bytes, entry.compression())
        })
        .collect()
}

fn tar_entries(path: &Path) -> Vec<(String, Vec<u8>)> {
    let mut archive = tar::Archive::new(std::fs::File::open(path).unwrap());
    archive
        .entries()
        .unwrap()
        .map(|e| {
            let mut e = e.unwrap();
            let name = e.path().unwrap().to_string_lossy().into_owned();
            let mut bytes = Vec::new();
            e.read_to_end(&mut bytes).unwrap();
            (name, bytes)
        })
        .collect()
}

#[test]
fn the_lantern_keeper_has_ten_pages_a_spread_and_its_comic_info() {
    let Some(comics) = comics() else {
        return;
    };
    let path = comics.join("the-lantern-keeper-1.cbz");
    let scan = comic::scan(&path, Format::Cbz).unwrap();
    assert_eq!(scan.format, Format::Cbz);
    assert_eq!(
        names(&scan),
        [
            "p01.jpg", "p02.jpg", "p03.jpg", "p04.jpg", "p05.jpg", "p06.jpg", "p07.jpg", "p08.jpg",
            "p09.jpg", "p10.png"
        ]
    );
    for (i, page) in scan.pages.iter().enumerate() {
        let expected = if i == 5 { (2000, 1500) } else { (1000, 1500) };
        assert_eq!((page.width, page.height), expected, "{}", page.name);
        assert_eq!(page.spread, i == 5, "{}", page.name);
    }
    assert_eq!(scan.cover_index, 0);
    assert_eq!(scan.direction, ReadingDirection::LeftToRight);
    let cover = scan.cover.as_ref().unwrap();
    assert_eq!(cover.extension, "jpg");
    assert_eq!(
        cover.bytes,
        ZipPages::open(&path).unwrap().read("p01.jpg").unwrap()
    );

    let info = scan.info.as_ref().unwrap();
    assert_eq!(info.volume, Some(1));
    assert_eq!(info.count, Some(4));
    assert_eq!(info.genres, ["Adventure", "Fantasy"]);
    assert_eq!(info.inkers, ["Ines Duarte"]);
    assert_eq!(info.colorists, ["Kenji Arakawa", "Lea Novak"]);
    assert_eq!(info.manga, Manga::No);
    assert_eq!(info.page_count, Some(10));

    let meta = read_metadata(&path, Format::Cbz).unwrap();
    assert_eq!(meta, comic::metadata(&scan));
    assert_eq!(meta.title.as_deref(), Some("The Lantern Keeper"));
    assert_eq!(meta.authors, ["Mira Okafor", "Tomas Lindqvist"]);
    let series = meta.series.unwrap();
    assert_eq!(
        (series.name.as_str(), series.index),
        ("The Lantern Keeper", 1.0)
    );
    assert_eq!(meta.publisher.as_deref(), Some("Harbour Light Press"));
    assert_eq!(meta.pubdate.as_deref(), Some("2024-03-15"));
    assert_eq!(meta.languages, ["en"]);
    assert_eq!(meta.identifiers["isbn"], "9780306406157");
    assert_eq!(meta.subjects, ["lighthouse", "sea", "ghosts"]);
    assert!(meta.description.unwrap().starts_with("A girl inherits"));
    assert_eq!(meta.cover.unwrap().extension, "jpg");
}

#[test]
fn harbour_sketches_is_a_tar_in_natural_order_without_comic_info() {
    let Some(comics) = comics() else {
        return;
    };
    let path = comics.join("harbour-sketches.cbt");
    assert_eq!(detect_format(&path), Some(Format::Cbt));
    let scan = comic::scan(&path, Format::Cbt).unwrap();
    let expected: Vec<String> = (1..=12)
        .map(|n| format!("Harbour Sketches/page{n}.jpg"))
        .collect();
    assert_eq!(names(&scan), expected);
    assert!(
        scan.pages
            .iter()
            .all(|p| (p.width, p.height, p.spread) == (1000, 1500, false))
    );
    assert_eq!(scan.info, None);
    assert_eq!(scan.cover_index, 0);
    assert_eq!(scan.direction, ReadingDirection::LeftToRight);
    let page1 = tar_entries(&path)
        .into_iter()
        .find(|(n, _)| n == "Harbour Sketches/page1.jpg")
        .unwrap()
        .1;
    assert_eq!(scan.cover.as_ref().unwrap().bytes, page1);

    let meta = read_metadata(&path, Format::Cbt).unwrap();
    assert_eq!(meta.title, None);
    assert!(meta.authors.is_empty());
    assert_eq!(meta.cover.unwrap().bytes, page1);
}

#[test]
fn a_corrupt_page_has_no_size_and_the_scan_goes_on() {
    let Some(comics) = comics() else {
        return;
    };
    let path = comics.join("broken-page.cbz");
    let scan = comic::scan(&path, Format::Cbz).unwrap();
    assert_eq!(
        names(&scan),
        ["p01.jpg", "p02.jpg", "p03.jpg", "p04.gif", "p05.jpg"]
    );
    let broken = &scan.pages[2];
    assert_eq!((broken.width, broken.height, broken.spread), (0, 0, false));
    assert!(broken.is_corrupt());
    for page in [0, 1, 3, 4] {
        assert_eq!(
            (scan.pages[page].width, scan.pages[page].height),
            (600, 900)
        );
    }
    let meta = read_metadata(&path, Format::Cbz).unwrap();
    assert_eq!(meta.title.as_deref(), Some("Broken Page"));
    assert_eq!(meta.authors, ["Test Writer"]);
}

#[test]
fn an_archive_without_pages_does_not_scan() {
    let Some(comics) = comics() else {
        return;
    };
    let path = comics.join("no-pages.cbz");
    for result in [
        comic::scan(&path, Format::Cbz).map(|_| ()),
        read_metadata(&path, Format::Cbz).map(|_| ()),
    ] {
        match result {
            Err(FormatError::NoPages) => {}
            other => panic!("expected the no-pages error, got {other:?}"),
        }
    }
    let dir = tempfile::tempdir().unwrap();
    assert!(comic::write_cbz(&path, Format::Cbz, &dir.path().join("out.cbz")).is_err());
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn an_archive_that_does_not_open_is_malformed() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("bad.cbz");
    std::fs::write(&path, b"PK\x03\x04 this is not a zip").unwrap();
    for format in [Format::Cbz, Format::Cbt] {
        assert!(
            matches!(comic::scan(&path, format), Err(FormatError::Malformed(_))),
            "{format:?}"
        );
    }
    assert!(matches!(
        ZipPages::open(&path),
        Err(FormatError::Malformed(_))
    ));
    assert!(comic::scan(&dir.path().join("missing.cbz"), Format::Cbz).is_err());
}

#[test]
fn zip_pages_reads_entries_byte_identical() {
    let Some(comics) = comics() else {
        return;
    };
    let path = comics.join("the-lantern-keeper-1.cbz");
    let mut pages = ZipPages::open(&path).unwrap();
    for (name, bytes, _) in zip_entries(&path) {
        assert_eq!(pages.read(&name).unwrap(), bytes, "{name}");
    }
    assert!(matches!(
        pages.read("missing.jpg"),
        Err(FormatError::Malformed(_))
    ));
}

/// Checks that `out` holds the pages of `scan` in reading order with the bytes of
/// `originals`, then the comic info, all stored.
fn assert_cbz_copy(
    out: &Path,
    scan: &comic::ComicScan,
    originals: &[(String, Vec<u8>)],
    info: Option<&str>,
) {
    let entries = zip_entries(out);
    let mut expected: Vec<&str> = names(scan);
    expected.extend(info);
    let written: Vec<&str> = entries.iter().map(|(n, _, _)| n.as_str()).collect();
    assert_eq!(written, expected);
    for (name, bytes, method) in &entries {
        assert_eq!(*method, zip::CompressionMethod::Stored, "{name}");
        let original = &originals.iter().find(|(n, _)| n == name).unwrap().1;
        assert!(bytes == original, "{name} is not byte-identical");
    }
    let copy = comic::scan(out, Format::Cbz).unwrap();
    assert_eq!(copy.pages, scan.pages);
    assert_eq!(copy.info, scan.info);
    assert_eq!(copy.cover, scan.cover);
    assert_eq!(detect_format(out), Some(Format::Cbz));
}

#[test]
fn write_cbz_copies_a_cbz_and_a_cbt_byte_identical_in_reading_order() {
    let Some(comics) = comics() else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();

    let cbz = comics.join("the-lantern-keeper-1.cbz");
    let out = dir.path().join("lantern.cbz");
    comic::write_cbz(&cbz, Format::Cbz, &out).unwrap();
    let originals: Vec<(String, Vec<u8>)> = zip_entries(&cbz)
        .into_iter()
        .map(|(n, b, _)| (n, b))
        .collect();
    assert_cbz_copy(
        &out,
        &comic::scan(&cbz, Format::Cbz).unwrap(),
        &originals,
        Some("ComicInfo.xml"),
    );

    let cbt = comics.join("harbour-sketches.cbt");
    let out = dir.path().join("harbour.cbz");
    comic::write_cbz(&cbt, Format::Cbt, &out).unwrap();
    assert_cbz_copy(
        &out,
        &comic::scan(&cbt, Format::Cbt).unwrap(),
        &tar_entries(&cbt),
        None,
    );

    // The broken page copies as it is.
    let broken = comics.join("broken-page.cbz");
    let out = dir.path().join("broken.cbz");
    comic::write_cbz(&broken, Format::Cbz, &out).unwrap();
    let originals: Vec<(String, Vec<u8>)> = zip_entries(&broken)
        .into_iter()
        .map(|(n, b, _)| (n, b))
        .collect();
    assert_cbz_copy(
        &out,
        &comic::scan(&broken, Format::Cbz).unwrap(),
        &originals,
        Some("ComicInfo.xml"),
    );

    // Only the copies are in the folder: no temporary file stays.
    let mut files: Vec<String> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    files.sort();
    assert_eq!(files, ["broken.cbz", "harbour.cbz", "lantern.cbz"]);
}

#[test]
fn night_train_is_a_manga_that_reads_right_to_left() {
    let Some(comics) = comics() else {
        return;
    };
    let path = comics.join("night-train-to-kyoto-1.cb7");
    let scan = comic::scan(&path, Format::Cb7).unwrap();
    let mut expected: Vec<String> = (1..=11)
        .map(|n| format!("Night Train to Kyoto/{n:03}.jpg"))
        .collect();
    expected.push("Night Train to Kyoto/012.webp".into());
    assert_eq!(names(&scan), expected);
    for (i, page) in scan.pages.iter().enumerate() {
        assert_eq!(page.spread, i == 4, "{}", page.name);
        let width = if i == 4 { 2000 } else { 1000 };
        assert_eq!((page.width, page.height), (width, 1500), "{}", page.name);
    }
    assert_eq!(scan.direction, ReadingDirection::RightToLeft);
    assert_eq!(scan.cover_index, 0);
    assert_eq!(scan.cover.as_ref().unwrap().extension, "jpg");
    let meta = read_metadata(&path, Format::Cb7).unwrap();
    assert_eq!(meta.title.as_deref(), Some("Night Train to Kyoto"));
    assert_eq!(meta.authors, ["Aiko Tanabe"]);
    assert_eq!(meta.languages, ["ja"]);
    assert_eq!(meta.pubdate.as_deref(), Some("2023"));
    assert_eq!(
        scan.info.as_ref().unwrap().genres,
        ["Mystery", "Slice of life"]
    );

    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("night.cbz");
    comic::write_cbz(&path, Format::Cb7, &out).unwrap();
    let copy = comic::scan(&out, Format::Cbz).unwrap();
    assert_eq!(copy.pages, scan.pages);
    assert_eq!(copy.info, scan.info);
    let entries = zip_entries(&out);
    assert_eq!(
        entries.last().unwrap().0,
        "Night Train to Kyoto/ComicInfo.xml"
    );
}

#[test]
fn write_cbz_copies_a_cb7_byte_identical_in_reading_order() {
    let Some(comics) = comics() else {
        return;
    };
    let path = comics.join("night-train-to-kyoto-1.cb7");
    assert_eq!(detect_format(&path), Some(Format::Cb7));
    // `7zz` gives the reference bytes of each entry.
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("night.cbz");
    comic::write_cbz(&path, Format::Cb7, &out).unwrap();
    let scan = comic::scan(&path, Format::Cb7).unwrap();
    let extracted = dir.path().join("x");
    let status = std::process::Command::new("7zz")
        .arg("x")
        .arg("-bso0")
        .arg(format!("-o{}", extracted.display()))
        .arg(&path)
        .status();
    let Ok(status) = status else {
        ryn_test_rules::skip("7zz is missing: the bytes are not compared");
        return;
    };
    assert!(status.success());
    let mut originals: Vec<(String, Vec<u8>)> = names(&scan)
        .into_iter()
        .map(|n| (n.to_owned(), std::fs::read(extracted.join(n)).unwrap()))
        .collect();
    let info = "Night Train to Kyoto/ComicInfo.xml";
    originals.push((info.into(), std::fs::read(extracted.join(info)).unwrap()));
    assert_cbz_copy(&out, &scan, &originals, Some(info));
}

/// Makes a CB7 with `7zz` in `dir` from `files` (name, bytes). `7zz` stores the
/// entries in byte order of their names. `None` if `7zz` is missing.
fn make_cb7(dir: &Path, files: &[(&str, &[u8])]) -> Option<PathBuf> {
    let src = dir.join("src");
    for (name, bytes) in files {
        let path = src.join(name);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, bytes).unwrap();
    }
    let out = dir.join("made.cb7");
    let status = std::process::Command::new("7zz")
        .current_dir(&src)
        .args(["a", "-bso0", "-t7z"])
        .arg(&out)
        .args(files.iter().map(|(n, _)| *n))
        .status()
        .ok()?;
    assert!(status.success());
    Some(out)
}

#[test]
fn a_cb7_decodes_its_pages_out_of_stored_order_in_one_pass() {
    let Some(comics) = comics() else {
        return;
    };
    let mut lantern = ZipPages::open(&comics.join("the-lantern-keeper-1.cbz")).unwrap();
    let mut broken = ZipPages::open(&comics.join("broken-page.cbz")).unwrap();
    let tall = lantern.read("p01.jpg").unwrap();
    let small = broken.read("p01.jpg").unwrap();
    let wide = lantern.read("p06.jpg").unwrap();
    let info = br#"<ComicInfo><Pages><Page Image="1" Type="FrontCover"/></Pages></ComicInfo>"#;
    // The stored order is p1, p10, p2: p10 decodes before its turn. `ComicInfo.xml`
    // at the root comes first in the stored order; in a folder `zz/` it comes after the
    // front cover `p2`, and the cover takes a second pass.
    for info_name in ["ComicInfo.xml", "zz/ComicInfo.xml"] {
        let dir = tempfile::tempdir().unwrap();
        let Some(path) = make_cb7(
            dir.path(),
            &[
                ("p2.jpg", &small),
                ("p10.jpg", &wide),
                ("p1.jpg", &tall),
                (info_name, info),
            ],
        ) else {
            ryn_test_rules::skip("7zz is missing: the test does not run");
            return;
        };
        let scan = comic::scan(&path, Format::Cb7).unwrap();
        assert_eq!(names(&scan), ["p1.jpg", "p2.jpg", "p10.jpg"], "{info_name}");
        let sizes: Vec<_> = scan
            .pages
            .iter()
            .map(|p| (p.width, p.height, p.spread))
            .collect();
        assert_eq!(
            sizes,
            [(1000, 1500, false), (600, 900, false), (2000, 1500, true)]
        );
        assert_eq!(scan.cover_index, 1, "{info_name}");
        assert_eq!(scan.cover.as_ref().unwrap().bytes, small, "{info_name}");

        let out = dir.path().join("copy.cbz");
        comic::write_cbz(&path, Format::Cb7, &out).unwrap();
        let entries: Vec<(String, Vec<u8>)> = zip_entries(&out)
            .into_iter()
            .map(|(n, b, _)| (n, b))
            .collect();
        assert_eq!(
            entries,
            [
                ("p1.jpg".to_owned(), tall.clone()),
                ("p2.jpg".to_owned(), small.clone()),
                ("p10.jpg".to_owned(), wide.clone()),
                (info_name.to_owned(), info.to_vec()),
            ]
        );
    }
}

/// A tiny JPEG with a SOF0 marker (1000 x 1500).
fn tiny_jpeg() -> Vec<u8> {
    let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10];
    jpeg.extend(b"JFIF\0\x01\x01\0\0\x01\0\x01\0\0");
    jpeg.extend([0xFF, 0xC0, 0x00, 0x11, 0x08, 0x05, 0xDC, 0x03, 0xE8, 0x03]);
    jpeg.extend([0x01, 0x22, 0x00, 0x02, 0x11, 0x01, 0x03, 0x11, 0x01]);
    jpeg.extend([0xFF, 0xDA, 0x00, 0x02, 0xFF, 0xD9]);
    jpeg
}

#[test]
fn a_chapter_folder_comes_before_a_folder_whose_name_adds_a_suffix() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("manga-volume-1.cbz");
    let file = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
    let mut zip = zip::ZipWriter::new(file);
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    // One folder per chapter, with a bonus chapter 1.5, stored in reading order.
    let entries = [
        "Chapter 1/01.jpg",
        "Chapter 1/02.jpg",
        "Chapter 1.5/01.jpg",
        "Chapter 2/01.jpg",
    ];
    for name in entries {
        zip.start_file(name, options).unwrap();
        zip.write_all(&tiny_jpeg()).unwrap();
    }
    zip.finish().unwrap();

    let scan = comic::scan(&path, Format::Cbz).unwrap();
    assert_eq!(names(&scan), entries);
    // The cover is the first page of the first chapter, not a page of the bonus chapter.
    assert_eq!(scan.pages[scan.cover_index].name, "Chapter 1/01.jpg");
}

/// Writes a CBZ of `pages` entries, each a tiny JPEG padded to `len` bytes, stored.
fn write_large_cbz(path: &Path, pages: usize, len: usize) {
    let mut jpeg = tiny_jpeg();
    // The coded data of the scan fills the page up to its end marker: a reader of a page
    // stops at the end of its image (`ryn_formats::image_end`).
    jpeg.truncate(jpeg.len() - 2);
    jpeg.resize(len - 2, 0);
    jpeg.extend([0xFF, 0xD9]);
    let file = std::io::BufWriter::new(std::fs::File::create(path).unwrap());
    let mut zip = zip::ZipWriter::new(file);
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for i in 0..pages {
        zip.start_file(format!("Issue/page{i}.jpg"), options)
            .unwrap();
        // A different byte per page, so that the pages differ.
        jpeg[len - 3] = i as u8;
        zip.write_all(&jpeg).unwrap();
    }
    zip.finish().unwrap();
}

#[test]
#[ignore = "on request, a measurement in a release build: writes a 1 GB archive; run with --ignored --release"]
fn a_large_cbz_scans_fast() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("large.cbz");
    write_large_cbz(&path, 1000, 1_000_000);
    // The CPU time (`ryn_test_rules::cpu`): the work took 0.36 s in a release build under
    // nextest on 2026-12-18, so the budget is about ten times that. A scan that reads each
    // page takes many times that.
    let (scan, bytes) = ryn_test_rules::cpu::within(
        std::time::Duration::from_secs(4),
        "a scan, an open, and one read of a 1 GB archive",
        move || {
            let scan = comic::scan(&path, Format::Cbz).unwrap();
            let mut pages = ZipPages::open(&path).unwrap();
            (scan, pages.read("Issue/page500.jpg").unwrap())
        },
    );
    assert_eq!(scan.pages.len(), 1000);
    assert_eq!(scan.pages[2].name, "Issue/page2.jpg");
    assert_eq!((scan.pages[0].width, scan.pages[0].height), (1000, 1500));
    assert_eq!(bytes.len(), 1_000_000);
}
