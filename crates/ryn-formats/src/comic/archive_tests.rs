use super::*;

fn corpus(name: &str) -> Option<std::path::PathBuf> {
    ryn_test_rules::private::file(&format!("corpus/comics/{name}"))
}

pub(crate) fn make_cb7(dir: &Path, files: &[(&str, Vec<u8>)]) -> Option<std::path::PathBuf> {
    make_cb7_with(dir, files, &[])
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

pub(crate) fn reversed_pages() -> Option<Vec<(&'static str, Vec<u8>)>> {
    let mut lantern = ZipPages::open(&corpus("the-lantern-keeper-1.cbz")?).unwrap();
    let pages = ["9.jpg", "80.jpg", "700.jpg", "6000.jpg", "50000.jpg"]
        .into_iter()
        .enumerate()
        .map(|(i, name)| (name, lantern.read(&format!("p0{}.jpg", i + 1)).unwrap()))
        .collect();
    Some(pages)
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
    let Some(files) = reversed_pages() else {
        return;
    };
    let Some(path) = make_cb7(dir.path(), &files) else {
        ryn_test_rules::skip("7zz is missing: the test does not run");
        return;
    };
    let (mut archive, listing) =
        Archive::open(&path, Format::Cb7, Probe::List, &Limits::DEFAULT).unwrap();
    let stored: Vec<&str> = sevenz(&mut archive)
        .archive
        .files
        .iter()
        .map(|f| f.name())
        .collect();
    assert_eq!(
        stored,
        ["50000.jpg", "6000.jpg", "700.jpg", "80.jpg", "9.jpg"]
    );
    let mut pages = listing.pages;
    pages.sort_by(|a, b| super::super::natural_cmp(&a.name, &b.name));
    let limits = Limits {
        waiting: 50_000,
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
    assert!(stats.spilled >= 3, "{stats:?}");
    assert!(stats.most_waiting <= 50_000, "{stats:?}");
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

struct FailingRange {
    bytes: std::io::Cursor<Vec<u8>>,
    range: std::ops::Range<u64>,
    faults: usize,
}

impl Read for FailingRange {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.faults > 0 && self.range.contains(&self.bytes.position()) {
            self.faults -= 1;
            return Err(std::io::Error::from_raw_os_error(5));
        }
        self.bytes.read(buf)
    }
}

impl Seek for FailingRange {
    fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> {
        self.bytes.seek(to)
    }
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
            faults,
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
