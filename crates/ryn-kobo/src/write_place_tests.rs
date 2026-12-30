use super::*;
use ryn_fixtures::books::{self, BookSpec};
use ryn_fixtures::kobo::{KoboBook, KoboLayout, write_device_at};
use ryn_formats::PackageDetails;

const BOOK: &str = "Books/A - B.kepub.epub";
const VOLUME: &str = "file:///mnt/onboard/Books/A - B.kepub.epub";

fn device() -> (tempfile::TempDir, KoboDevice) {
    let mut spec = BookSpec::new("B", "A");
    spec.chapters = (1..=3)
        .map(|n| vec![format!("Chapter {n} has these words. ").repeat(20)])
        .collect();
    device_with(&spec)
}

fn device_with(spec: &BookSpec) -> (tempfile::TempDir, KoboDevice) {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("KOBOeReader");
    let mut book = KoboBook::new(BOOK, "B", "A");
    book.chapters = (1..=spec.chapters.len())
        .map(|n| (format!("OEBPS/text/chapter{n}.xhtml"), None))
        .collect();
    write_device_at(&mount, &[book], &KoboLayout::owners_libra_colour());
    let epub = root.path().join("B.epub");
    fs::write(&epub, books::epub(spec)).unwrap();
    let details = PackageDetails {
        title: "B".into(),
        authors: vec!["A".into()],
        ..PackageDetails::default()
    };
    let kepub = crate::kepubify::device_book(&epub, true, &details).unwrap();
    fs::create_dir_all(mount.join("Books")).unwrap();
    fs::write(mount.join(BOOK), kepub).unwrap();
    let device = crate::detect(root.path()).remove(0);
    (root, device)
}

fn place(device: &KoboDevice) -> (Option<String>, Option<f64>, i64) {
    device
        .open_for_reading()
        .unwrap()
        .query_row(
            "SELECT ChapterIDBookmarked, CurrentChapterProgress, ___PercentRead
             FROM content WHERE ContentID = ?1",
            [VOLUME],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap()
}

fn progress(device: &KoboDevice, backups: &Path, percent: u8) {
    let write = DeviceWrite {
        books: vec![BookChange {
            content_id: VOLUME.into(),
            read_status: Some(1),
            progress: Some((percent, Some(Timestamp(1_790_000_000_000)))),
            ..BookChange::default()
        }],
        ..DeviceWrite::default()
    };
    device
        .write_annotations(&write, backups, Timestamp(1_790_000_100_000))
        .unwrap();
}

#[test]
fn progress_to_the_kobo_moves_its_place_to_the_chapter_at_the_progress() {
    let (root, device) = device();
    let backups = root.path().join("backups");
    progress(&device, &backups, 50);
    let (chapter, share, percent) = place(&device);
    assert_eq!(
        chapter.as_deref(),
        Some("/mnt/onboard/Books/A - B.kepub.epub!!OEBPS/text/chapter2.xhtml")
    );
    let share = share.unwrap();
    assert!((0.4..=0.6).contains(&share), "{share}");
    assert_eq!(percent, 50);
    progress(&device, &backups, 90);
    let (chapter, share, _) = place(&device);
    assert_eq!(
        chapter.as_deref(),
        Some("/mnt/onboard/Books/A - B.kepub.epub!!OEBPS/text/chapter3.xhtml")
    );
    assert!((0.6..=0.8).contains(&share.unwrap()), "{share:?}");
}

#[test]
fn a_book_file_that_does_not_read_keeps_the_place_and_takes_the_progress() {
    let (root, device) = device();
    fs::write(device.mount.join(BOOK), b"not a zip").unwrap();
    progress(&device, &root.path().join("backups"), 50);
    let (chapter, _, percent) = place(&device);
    assert_eq!(chapter, None);
    assert_eq!(percent, 50);
}

#[test]
fn progress_in_a_book_of_pictures_moves_the_place_to_the_picture_at_the_progress() {
    let mut spec = BookSpec::new("B", "A");
    spec.chapters = vec![vec![]; 5];
    spec.images = vec![(
        "page.jpg".to_owned(),
        books::cover_jpeg([200, 30, 30], [30, 30, 200]),
    )];
    let picture = "<div><img src=\"../images/page.jpg\"/></div>";
    spec.blocks = (0..5)
        .map(|chapter| (chapter, 0, picture.repeat(2)))
        .collect();
    let (root, device) = device_with(&spec);
    let backups = root.path().join("backups");
    for (percent, chapter, share) in [(20, 2, 0.0), (50, 3, 0.5), (90, 5, 0.5), (100, 5, 1.0)] {
        progress(&device, &backups, percent);
        let path = format!("{}!!OEBPS/text/chapter{chapter}.xhtml", &VOLUME[7..]);
        let (at, at_share, _) = place(&device);
        assert_eq!((at, at_share), (Some(path), Some(share)), "{percent} %");
    }
}
