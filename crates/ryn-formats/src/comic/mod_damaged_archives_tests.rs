use super::archive::MAX_TAR_NAME_BYTES;
use super::*;
use ryn_fixtures::comics::{Packing, cb7};
use std::io::Cursor;

fn page(width: u16, height: u16, len: usize) -> Vec<u8> {
    let mut bytes = image::tests::jpeg_header(width, height, 0xC0, 0);
    let mut state = u32::from(width) * 7919 + u32::from(height);
    while bytes.len() < len {
        state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        bytes.push((state >> 16) as u8);
    }
    bytes
}

fn write(dir: &Path, name: &str, bytes: &[u8]) -> PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, bytes).unwrap();
    path
}

fn names(scan: &ComicScan) -> Vec<&str> {
    scan.pages.iter().map(|p| p.name.as_str()).collect()
}

fn copy_names(path: &Path) -> Vec<String> {
    let copy = zip::ZipArchive::new(File::open(path).unwrap()).unwrap();
    copy.file_names().map(str::to_owned).collect()
}

pub(crate) fn raw_zip(entries: &[(&[u8], &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, data) in entries {
        let mut crc = flate2::Crc::new();
        crc.update(data);
        let offset = out.len() as u32;
        let len = data.len() as u32;
        let name_len = name.len() as u16;
        out.extend(b"PK\x03\x04");
        out.extend(20u16.to_le_bytes());
        out.extend([0u8; 2 + 2 + 2 + 2]);
        out.extend(crc.sum().to_le_bytes());
        out.extend(len.to_le_bytes());
        out.extend(len.to_le_bytes());
        out.extend(name_len.to_le_bytes());
        out.extend(0u16.to_le_bytes());
        out.extend(*name);
        out.extend(*data);
        central.extend(b"PK\x01\x02");
        central.extend(20u16.to_le_bytes());
        central.extend(20u16.to_le_bytes());
        central.extend([0u8; 2 + 2 + 2 + 2]);
        central.extend(crc.sum().to_le_bytes());
        central.extend(len.to_le_bytes());
        central.extend(len.to_le_bytes());
        central.extend(name_len.to_le_bytes());
        central.extend([0u8; 2 + 2 + 2 + 2 + 4]);
        central.extend(offset.to_le_bytes());
        central.extend(*name);
    }
    let start = out.len() as u32;
    let size = central.len() as u32;
    let count = entries.len() as u16;
    out.extend(central);
    out.extend(b"PK\x05\x06");
    out.extend([0u8; 4]);
    out.extend(count.to_le_bytes());
    out.extend(count.to_le_bytes());
    out.extend(size.to_le_bytes());
    out.extend(start.to_le_bytes());
    out.extend(0u16.to_le_bytes());
    out
}

pub(crate) fn tar_of(entries: &[(&str, Vec<u8>)]) -> Vec<u8> {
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

pub(crate) fn long_name_header(len: u64) -> Vec<u8> {
    let mut header = tar::Header::new_gnu();
    header.set_path("././@LongLink").unwrap();
    header.set_size(len);
    header.set_mode(0o644);
    header.set_entry_type(tar::EntryType::GNULongName);
    header.set_cksum();
    header.as_bytes().to_vec()
}

pub(crate) fn blocks(mut data: Vec<u8>) -> Vec<u8> {
    data.resize(data.len().div_ceil(512) * 512, 0);
    data
}

#[test]
fn a_long_name_over_the_limit_is_not_read_and_the_next_page_keeps_its_name() {
    let dir = tempfile::tempdir().unwrap();
    let mut bytes = long_name_header(MAX_TAR_NAME_BYTES + 1);
    bytes.extend(blocks(vec![b'a'; MAX_TAR_NAME_BYTES as usize + 1]));
    bytes.extend(tar_of(&[
        ("001.jpg", page(10, 20, 100)),
        ("002.jpg", page(30, 40, 100)),
    ]));
    let path = write(dir.path(), "long.cbt", &bytes);
    let scan = scan(&path, Format::Cbt).unwrap();
    assert_eq!(names(&scan), ["001.jpg", "002.jpg"]);
}

#[test]
fn a_short_long_name_names_the_next_page() {
    let dir = tempfile::tempdir().unwrap();
    let long = format!("{}/p1.jpg", "folder".repeat(30));
    let mut name = long.clone().into_bytes();
    name.push(0);
    let mut bytes = long_name_header(name.len() as u64);
    bytes.extend(blocks(name));
    bytes.extend(tar_of(&[("short.jpg", page(10, 20, 100))]));
    let path = write(dir.path(), "named.cbt", &bytes);
    let scan = scan(&path, Format::Cbt).unwrap();
    assert_eq!(names(&scan), [long.as_str()]);
}

#[test]
fn a_tar_header_whose_data_runs_past_the_end_ends_the_archive() {
    let dir = tempfile::tempdir().unwrap();
    let mut bytes = tar_of(&[
        ("001.jpg", page(10, 20, 100)),
        ("002.jpg", page(30, 40, 100)),
        ("003.jpg", page(50, 60, 100)),
    ]);
    let header = &mut bytes[1024..1536];
    header[124..136].copy_from_slice(b"77777777777\0");
    header[148..156].copy_from_slice(b"        ");
    let sum: u32 = header.iter().map(|&b| u32::from(b)).sum();
    header[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
    let path = write(dir.path(), "huge.cbt", &bytes);
    let scan = scan(&path, Format::Cbt).unwrap();
    assert_eq!(names(&scan), ["001.jpg"]);

    let whole = tar_of(&[
        ("001.jpg", page(10, 20, 100)),
        ("002.jpg", page(30, 40, 5_000)),
    ]);
    let cut = write(dir.path(), "cut.cbt", &whole[..2048]);
    assert_eq!(names(&scan_of(&cut, Format::Cbt)), ["001.jpg"]);
}

fn scan_of(path: &Path, format: Format) -> ComicScan {
    scan(path, format).unwrap()
}

#[test]
fn a_damaged_zip_page_is_left_out_of_the_copy() {
    let dir = tempfile::tempdir().unwrap();
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let deflated = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (name, bytes) in [
        ("001.jpg", page(10, 20, 20_000)),
        ("002.jpg", page(30, 40, 20_000)),
        ("003.jpg", page(50, 60, 20_000)),
    ] {
        zip.start_file(name, deflated).unwrap();
        zip.write_all(&bytes).unwrap();
    }
    let mut bytes = zip.finish().unwrap().into_inner();
    let header = bytes.windows(7).position(|w| w == b"002.jpg").unwrap() - 30;
    let extra = usize::from(u16::from_le_bytes([bytes[header + 28], bytes[header + 29]]));
    let data = header + 30 + 7 + extra;
    for byte in &mut bytes[data + 5_000..data + 5_064] {
        *byte ^= 0xFF;
    }
    let path = write(dir.path(), "bitten.cbz", &bytes);
    let scan = scan(&path, Format::Cbz).unwrap();
    assert_eq!(names(&scan), ["001.jpg", "002.jpg", "003.jpg"]);
    let out = dir.path().join("copy.cbz");
    write_cbz(&path, Format::Cbz, &out).unwrap();
    assert_eq!(copy_names(&out), ["001.jpg", "003.jpg"]);
    let mut copy = ZipPages::open(&out).unwrap();
    assert_eq!(copy.read("003.jpg").unwrap(), page(50, 60, 20_000));
}

#[test]
fn a_damaged_block_of_a_cb7_costs_only_its_own_page() {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("src");
    std::fs::create_dir_all(&src).unwrap();
    let pages: Vec<(&str, Vec<u8>)> = vec![
        ("001.jpg", page(10, 20, 30_000)),
        ("002.jpg", page(30, 40, 30_000)),
        ("003.jpg", page(50, 60, 30_000)),
    ];
    for (name, bytes) in &pages {
        std::fs::write(src.join(name), bytes).unwrap();
    }
    let out = dir.path().join("made.cb7");
    let status = std::process::Command::new("7zz")
        .current_dir(&src)
        .args(["a", "-bso0", "-t7z", "-mx=0", "-ms=off"])
        .arg(&out)
        .args(pages.iter().map(|(n, _)| *n))
        .status();
    let Ok(status) = status else {
        ryn_test_rules::skip("7zz is missing: the test does not run");
        return;
    };
    assert!(status.success());
    let mut bytes = std::fs::read(&out).unwrap();
    for byte in &mut bytes[32 + 30_000 + 10_000..32 + 30_000 + 10_064] {
        *byte ^= 0xFF;
    }
    let path = write(dir.path(), "bitten.cb7", &bytes);
    let scan = scan(&path, Format::Cb7).unwrap();
    assert_eq!(names(&scan), ["001.jpg", "002.jpg", "003.jpg"]);
    let copy = dir.path().join("copy.cbz");
    write_cbz(&path, Format::Cb7, &copy).unwrap();
    assert_eq!(copy_names(&copy), ["001.jpg", "003.jpg"]);
    let mut pages_of_copy = ZipPages::open(&copy).unwrap();
    assert_eq!(pages_of_copy.read("003.jpg").unwrap(), page(50, 60, 30_000));
}

#[test]
fn a_damaged_page_in_a_solid_block_of_a_cb7_costs_no_later_page() {
    let dir = tempfile::tempdir().unwrap();
    let mut image = Vec::new();
    ::image::DynamicImage::new_rgb8(30, 40)
        .write_to(&mut Cursor::new(&mut image), ::image::ImageFormat::Jpeg)
        .unwrap();
    let end = image.len();
    image.resize(end + 100_000, 0);
    let info = b"<ComicInfo><Manga>YesAndRightToLeft</Manga></ComicInfo>";
    for (kind, second, damage) in [
        ("whole", page(30, 40, 100_000), 50_000),
        ("tail", image, end + 50_000),
    ] {
        let (first, third) = (page(10, 20, 30_000), page(50, 60, 30_000));
        let entries: [(&str, Option<&[u8]>); 4] = [
            ("001.jpg", Some(&first)),
            ("002.jpg", Some(&second)),
            ("003.jpg", Some(&third)),
            ("ComicInfo.xml", Some(info)),
        ];
        let mut bytes = cb7(&entries, Packing::Copy, None);
        for byte in &mut bytes[32 + 30_000 + damage..][..64] {
            *byte ^= 0xFF;
        }
        let path = write(dir.path(), &format!("{kind}.cb7"), &bytes);

        let scan = scan(&path, Format::Cb7).unwrap();
        let sizes: Vec<(&str, u32, u32)> = scan
            .pages
            .iter()
            .map(|p| (p.name.as_str(), p.width, p.height))
            .collect();
        assert_eq!(
            sizes,
            [
                ("001.jpg", 10, 20),
                ("002.jpg", 30, 40),
                ("003.jpg", 50, 60)
            ],
            "{kind}"
        );
        assert_eq!(scan.direction, ReadingDirection::RightToLeft, "{kind}");
        let copy = dir.path().join(format!("{kind}.cbz"));
        write_cbz(&path, Format::Cb7, &copy).unwrap();
        let written = copy_names(&copy);
        assert_eq!(written, ["001.jpg", "003.jpg", "ComicInfo.xml"], "{kind}");
        let read = ZipPages::open(&copy).unwrap().read("003.jpg").unwrap();
        assert_eq!(read, third, "{kind}");
    }
}

#[test]
fn shift_jis_names_keep_their_pages() {
    let dir = tempfile::tempdir().unwrap();
    let first = page(10, 20, 100);
    let second = page(30, 40, 100);
    let third = page(50, 60, 100);
    let bytes = raw_zip(&[
        (&[0x95, 0x5C, b'.', b'j', b'p', b'g'], &first),
        (&[0x83, 0x5C, b'0', b'2', b'.', b'j', b'p', b'g'], &second),
        (
            &[
                0x91, 0xE6, b'1', 0x98, 0x62, b'/', b'0', b'0', b'3', b'.', b'j', b'p', b'g',
            ],
            &third,
        ),
    ]);
    let path = write(dir.path(), "manga.cbz", &bytes);
    let scan = scan(&path, Format::Cbz).unwrap();
    assert_eq!(scan.pages.len(), 3, "{:?}", names(&scan));
    let folders: Vec<bool> = scan.pages.iter().map(|p| p.name.contains('/')).collect();
    assert_eq!(
        folders.iter().filter(|&&f| f).count(),
        1,
        "{:?}",
        names(&scan)
    );
    let mut zip = ZipPages::open(&path).unwrap();
    let mut read: Vec<Vec<u8>> = scan
        .pages
        .iter()
        .map(|p| zip.read(&p.name).unwrap())
        .collect();
    read.sort();
    let mut expected = vec![first, second, third];
    expected.sort();
    assert_eq!(read, expected);
}

#[test]
fn big5_names_keep_their_pages() {
    let dir = tempfile::tempdir().unwrap();
    let first = page(10, 20, 100);
    let second = page(30, 40, 100);
    for (other, name) in [
        (&b"01.jpg"[..], &b"\xA6\xA8\xA5\x5C.jpg"[..]),
        (b"\xBB\xA1/01.jpg", b"\xBB\xA1/\xB3\x5C.jpg"),
        (b"\xBB\xA1\\01.jpg", b"\xBB\xA1\\\xBB\x5C.jpg"),
    ] {
        let bytes = raw_zip(&[(other, &first), (name, &second)]);
        let path = write(dir.path(), "manhua.cbz", &bytes);
        let scan = scan(&path, Format::Cbz).unwrap();
        assert_eq!(scan.pages.len(), 2, "{:?}", names(&scan));
        let folders: Vec<usize> = names(&scan)
            .iter()
            .map(|name| name.matches('/').count())
            .collect();
        let expected = usize::from(other.len() > 6);
        assert_eq!(folders, [expected; 2], "{:?}", names(&scan));
        let mut zip = ZipPages::open(&path).unwrap();
        let mut read: Vec<Vec<u8>> = names(&scan)
            .iter()
            .map(|name| zip.read(name).unwrap())
            .collect();
        read.sort();
        assert_eq!(read, [first.clone(), second.clone()]);
    }
}

#[test]
fn a_backslash_after_a_letter_outside_ascii_is_a_folder_if_the_archive_has_no_slash() {
    let dir = tempfile::tempdir().unwrap();
    let bytes = raw_zip(&[
        (b"\xA6\xA8\xA5\\01.jpg", &page(10, 20, 100)),
        (b"\xA6\xA8\xA5\\02.jpg", &page(30, 40, 100)),
    ]);
    let path = write(dir.path(), "folder.cbz", &bytes);
    let scan = scan(&path, Format::Cbz).unwrap();
    assert!(
        names(&scan)[0].ends_with("/01.jpg") && names(&scan)[1].ends_with("/02.jpg"),
        "{:?}",
        names(&scan)
    );
}

#[test]
fn a_tar_with_names_in_big5_or_shift_jis_keeps_its_pages() {
    let dir = tempfile::tempdir().unwrap();
    for name in [&b"\xA5\x5C.jpg"[..], b"\x95\x5C.jpg"] {
        let mut bytes = tar_of(&[("01.jpg", page(10, 20, 100)), ("zzzzzz", page(30, 40, 100))]);
        let header = &mut bytes[1024..1536];
        header[..name.len()].copy_from_slice(name);
        header[148..156].copy_from_slice(b"        ");
        let sum: u32 = header.iter().map(|&b| u32::from(b)).sum();
        header[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
        let path = write(dir.path(), "manga.cbt", &bytes);
        let scan = scan(&path, Format::Cbt).unwrap();
        assert_eq!(scan.pages.len(), 2, "{:?}", names(&scan));
        assert!(names(&scan).iter().all(|name| !name.contains('/')));
    }
}

#[test]
fn a_backslash_name_is_a_folder_in_the_copy() {
    let dir = tempfile::tempdir().unwrap();
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let stored =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for name in ["zoo\\deep\\p01.jpg", "C:\\zoo\\deep\\p02.jpg"] {
        zip.start_file(name, stored).unwrap();
        zip.write_all(&page(10, 20, 100)).unwrap();
    }
    let path = write(
        dir.path(),
        "slashes.cbz",
        &zip.finish().unwrap().into_inner(),
    );
    let scan = scan(&path, Format::Cbz).unwrap();
    assert_eq!(names(&scan), ["zoo/deep/p01.jpg", "zoo/deep/p02.jpg"]);
    let out = dir.path().join("copy.cbz");
    write_cbz(&path, Format::Cbz, &out).unwrap();
    let written = copy_names(&out);
    assert_eq!(written, ["zoo/deep/p01.jpg", "zoo/deep/p02.jpg"]);
    assert!(written.iter().all(|n| !n.contains('\\')));
    assert_eq!(
        ZipPages::open(&path)
            .unwrap()
            .read("zoo/deep/p02.jpg")
            .unwrap(),
        page(10, 20, 100)
    );
}
