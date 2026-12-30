use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use ryn_fixtures::comics::{Packing, cb7};

use super::*;

use crate::test_zip::FailingRange;

fn corpus(name: &str) -> Option<std::path::PathBuf> {
    ryn_test_rules::private::file(&format!("corpus/comics/{name}"))
}

pub(crate) fn make_cb7(dir: &Path, files: &[(&str, Vec<u8>)]) -> Option<std::path::PathBuf> {
    // One thread and a small dictionary: the tests need the format, not a small file.
    make_cb7_with(dir, files, &["-mx1", "-mmt1"])
}

fn make_cb7_with(
    dir: &Path,
    files: &[(&str, Vec<u8>)],
    options: &[&str],
) -> Option<std::path::PathBuf> {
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
        .args(options)
        .arg(&out)
        .args(files.iter().map(|(n, _)| *n))
        .status()
        .ok()?;
    assert!(status.success());
    Some(out)
}

fn reversed_cb7(dir: &Path) -> (std::path::PathBuf, Vec<(&'static str, Vec<u8>)>) {
    let pages: Vec<(&str, Vec<u8>)> = ["9.jpg", "80.jpg", "700.jpg", "6000.jpg", "50000.jpg"]
        .into_iter()
        .zip(41..)
        .map(|(name, width)| {
            let mut bytes = super::super::image::tests::jpeg_header(width, 60, 0xC0, 0);
            bytes.resize(3_000, width as u8);
            (name, bytes)
        })
        .collect();
    let entries: Vec<(&str, Option<&[u8]>)> = pages
        .iter()
        .rev()
        .map(|(name, bytes)| (*name, Some(bytes.as_slice())))
        .collect();
    let path = dir.join("reversed.cb7");
    std::fs::write(&path, cb7(&entries, Packing::Copy, None)).unwrap();
    (path, pages)
}

fn sevenz(archive: &mut Archive) -> &mut SevenZ {
    match archive {
        Archive::SevenZ(sevenz) => sevenz,
        _ => panic!("not a 7z archive"),
    }
}

#[test]
fn a_read_of_one_7z_entry_decodes_no_later_entry() {
    let Some(path) = corpus("night-train-to-kyoto-1.cb7") else {
        return;
    };
    let (mut archive, listing) =
        Archive::open(&path, Format::Cb7, Probe::List, &Limits::DEFAULT).unwrap();
    let page = |n: &str| {
        listing
            .pages
            .iter()
            .find(|p| p.name == format!("Night Train to Kyoto/{n}"))
            .unwrap()
            .clone()
    };
    let first = archive.read(&page("001.jpg"), &Limits::DEFAULT).unwrap();
    assert_eq!(image_size(&first), Some((1000, 1500)));
    assert_eq!(sevenz(&mut archive).stats.visited, 1);
    sevenz(&mut archive).stats = Stats::default();
    archive.read(&page("003.jpg"), &Limits::DEFAULT).unwrap();
    assert_eq!(sevenz(&mut archive).stats.visited, 3);
}

#[test]
fn a_7z_in_reverse_order_spills_the_waiting_pages_to_files() {
    let dir = tempfile::tempdir().unwrap();
    let (path, files) = reversed_cb7(dir.path());
    let (mut archive, listing) =
        Archive::open(&path, Format::Cb7, Probe::List, &Limits::DEFAULT).unwrap();
    let mut pages = listing.pages;
    pages.sort_by(|a, b| super::super::natural_cmp(&a.name, &b.name));
    let limits = Limits {
        waiting: 5_000,
        ..Limits::DEFAULT
    };
    let mut seen: Vec<(usize, Vec<u8>)> = Vec::new();
    archive
        .each_in_order(&pages, &limits, &mut |i, reader| {
            let mut bytes = Vec::new();
            reader.read_to_end(&mut bytes)?;
            seen.push((i, bytes));
            Ok(())
        })
        .unwrap();
    let expected: Vec<(usize, Vec<u8>)> = files
        .iter()
        .enumerate()
        .map(|(i, (_, b))| (i, b.clone()))
        .collect();
    assert!(seen == expected, "the pages differ or come out of order");
    let stats = &sevenz(&mut archive).stats;
    assert_eq!((stats.spilled, stats.most_waiting), (3, 3_000));
}

#[test]
fn the_first_error_of_a_7z_pass_stops_it() {
    let Some(path) = corpus("night-train-to-kyoto-1.cb7") else {
        return;
    };
    let (mut archive, listing) =
        Archive::open(&path, Format::Cb7, Probe::List, &Limits::DEFAULT).unwrap();
    let mut pages = listing.pages;
    pages.sort_by(|a, b| super::super::natural_cmp(&a.name, &b.name));
    let mut calls = 0;
    let result = archive.each_in_order(&pages, &Limits::DEFAULT, &mut |i, _| {
        calls += 1;
        if i == 1 {
            Err(FormatError::Malformed("the disk is full".into()))
        } else {
            Ok(())
        }
    });
    assert!(matches!(result, Err(FormatError::Malformed(r)) if r == "the disk is full"));
    assert_eq!(calls, 2);
    assert_eq!(sevenz(&mut archive).stats.visited, 2);
}

#[test]
fn an_error_of_the_system_stays_an_io_error_and_another_error_is_a_malformed_file() {
    let disk = std::io::Error::from_raw_os_error(5);
    assert!(matches!(
        read_failed("the page p1.jpg does not read", disk),
        FormatError::Io(e) if e.raw_os_error() == Some(5)
    ));
    let cut = std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "the entry ends");
    assert!(matches!(
        read_failed("the page p1.jpg does not read", cut),
        FormatError::Malformed(reason) if reason.starts_with("the page p1.jpg does not read")
    ));
    let zip_disk = zip::result::ZipError::Io(std::io::Error::from_raw_os_error(5));
    assert!(matches!(
        zip_failed("the CBZ does not write", zip_disk),
        FormatError::Io(_)
    ));
    let zip_bad = zip::result::ZipError::InvalidArchive("no central directory".into());
    assert!(matches!(
        zip_failed("the CBZ does not write", zip_bad),
        FormatError::Malformed(_)
    ));
}

#[test]
fn a_disk_error_in_the_scan_of_a_cb7_is_an_error_and_not_a_corrupt_page() {
    let page = |width: u16| {
        let mut bytes = super::super::image::tests::jpeg_header(width, 60, 0xC0, 0);
        bytes.resize(30_000, width as u8);
        bytes
    };
    let info = format!(
        "<ComicInfo><Title>{}</Title></ComicInfo>",
        "Zoo ".repeat(50)
    );
    let files = [
        ("001.jpg", page(41)),
        ("002.jpg", page(42)),
        ("ComicInfo.xml", info.into_bytes()),
    ];
    let dir = tempfile::tempdir().unwrap();
    let Some(path) = make_cb7_with(dir.path(), &files, &["-mx=0", "-ms=off"]) else {
        ryn_test_rules::skip("7zz is missing: the test does not run");
        return;
    };
    let bytes = std::fs::read(path).unwrap();
    let scan = |range: std::ops::Range<u64>, faults: usize| {
        let source = FailingRange {
            bytes: std::io::Cursor::new(bytes.clone()),
            range,
            faults: Arc::new(faults.into()),
        };
        read_7z(source, bytes.len() as u64, Probe::Sizes, &Limits::DEFAULT)
            .map(|(_, listing)| listing)
    };
    let listing = scan(0..0, 0).unwrap();
    assert!(listing.pages.iter().all(|p| p.size.is_some()) && listing.info.is_some());
    for (name, data) in &files {
        let at = bytes.windows(data.len()).position(|w| w == data).unwrap() as u64;
        for faults in [1, usize::MAX] {
            let result = scan(at..at + data.len() as u64, faults);
            assert!(
                matches!(&result, Err(FormatError::Io(e)) if e.raw_os_error() == Some(5)),
                "{name}, {faults} faults: {result:?}"
            );
        }
    }
}

fn is_disk_error<T>(result: &Result<T, FormatError>) -> bool {
    matches!(result, Err(FormatError::Io(e)) if e.raw_os_error() == Some(5))
}

fn small_page(width: u16) -> Vec<u8> {
    let mut bytes = super::super::image::tests::jpeg_header(width, 60, 0xC0, 0);
    bytes.resize(3_000, width as u8);
    bytes
}

fn info_of(title: &str) -> Vec<u8> {
    format!("<ComicInfo><Title>{title}</Title></ComicInfo>").into_bytes()
}

#[test]
fn a_disk_error_in_the_scan_of_a_cbz_is_an_error_and_not_a_corrupt_page() {
    let (first, second, info) = (small_page(41), small_page(42), info_of("Zoo"));
    let entries: [(&[u8], &[u8]); 3] = [
        (b"01.jpg", &first),
        (b"\x95\x5C2.jpg", &second),
        (b"ComicInfo.xml", &info),
    ];
    let bytes = super::super::damaged_archives_tests::raw_zip(&entries);
    let scan = |range: std::ops::Range<u64>, faults: usize| {
        let armed = Arc::new(AtomicUsize::new(0));
        let source = FailingRange {
            bytes: std::io::Cursor::new(bytes.clone()),
            range,
            faults: armed.clone(),
        };
        let mut zip = zip::ZipArchive::new(source).unwrap();
        armed.store(faults, Ordering::Relaxed);
        list_zip(&mut zip, bytes.len() as u64, Probe::Sizes, &Limits::DEFAULT)
    };
    let listing = scan(0..0, 0).unwrap();
    assert_eq!(listing.pages.len(), 2);
    assert!(listing.pages.iter().all(|p| p.size.is_some()) && listing.info.is_some());
    for (name, data) in entries {
        let data_at = bytes.windows(data.len()).position(|w| w == data).unwrap() as u64;
        let header = data_at - name.len() as u64 - 30..data_at;
        for (what, range) in [
            ("header", header),
            ("data", data_at..data_at + data.len() as u64),
        ] {
            for faults in [1, usize::MAX] {
                let result = scan(range.clone(), faults);
                let name = String::from_utf8_lossy(name);
                assert!(
                    is_disk_error(&result),
                    "{what} of {name}, {faults} faults: {result:?}"
                );
            }
        }
    }
}

#[test]
fn a_disk_error_in_the_scan_or_the_copy_of_a_cbt_does_not_end_the_archive() {
    use super::super::damaged_archives_tests::{blocks, long_name_header, tar_of};
    let long = format!("{}/02.jpg", "folder".repeat(30));
    let head = tar_of(&[("01.jpg", small_page(41))]);
    let mut bytes = head[..512 + 3_072].to_vec();
    let long_header = bytes.len() as u64;
    bytes.extend(long_name_header(long.len() as u64));
    bytes.extend(blocks(long.clone().into_bytes()));
    let second = bytes.len() as u64;
    bytes.extend(tar_of(&[
        ("short.jpg", small_page(42)),
        ("ComicInfo.xml", info_of("Zoo")),
        ("03.jpg", small_page(43)),
    ]));
    let info = second + 512 + 3_072;
    let third = info + 1_024;
    let list = |range: std::ops::Range<u64>, faults: usize, probe: Probe| {
        let source = FailingRange {
            bytes: std::io::Cursor::new(bytes.clone()),
            range,
            faults: Arc::new(faults.into()),
        };
        list_tar(source, bytes.len() as u64, probe, &Limits::DEFAULT)
    };
    let listing = list(0..0, 0, Probe::Sizes).unwrap();
    let names: Vec<&str> = listing.pages.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["01.jpg", long.as_str(), "03.jpg"]);
    assert!(listing.pages.iter().all(|p| p.size.is_some()) && listing.info.is_some());
    for (what, at, in_a_copy) in [
        ("the header of the long name", long_header, true),
        ("the long name", long_header + 512, true),
        ("the header of page 2", second, true),
        ("page 2", second + 512, false),
        ("the header of ComicInfo.xml", info, true),
        ("ComicInfo.xml", info + 512, true),
        ("the header of page 3", third, true),
        ("page 3", third + 512, false),
    ] {
        for faults in [1, usize::MAX] {
            let result = list(at..at + 512, faults, Probe::Sizes);
            assert!(is_disk_error(&result), "{what}, {faults}: {result:?}");
            if in_a_copy {
                let result = list(at..at + 512, faults, Probe::List);
                assert!(is_disk_error(&result), "{what}, {faults}: {result:?}");
            }
        }
    }
}
