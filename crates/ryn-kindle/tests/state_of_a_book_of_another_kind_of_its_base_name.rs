//! A classic Kindle (firmware 1 to 4) keeps the reading state of each book format in its
//! own file beside the book: `.mbp` for a MOBI or TXT book, `.han` for a KF8 book (firmware
//! 4), `.pdr` for a PDF, `.tan` for a Topaz book. So `Dune - Frank Herbert.mbp` is the file of
//! `Dune - Frank Herbert.mobi` alone, also when `Dune - Frank Herbert.azw3` or
//! `Dune - Frank Herbert.pdf` is in the same folder.
//!
//! `docs/devices/kindle.md`, "The files beside a book": a book file of another kind than a file
//! beside a book is never an owner of that file, so neither the reads nor the progress
//! write of the AZW3 and of the PDF take the `.mbp` file of the MOBI book.

use std::fs;

use ryn_api::Timestamp;
use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{KindleBook, MbpEntry, kindle_mbp, write_kindle};
use ryn_kindle::KindleDevice;
use ryn_kindle::write::ProgressChange;

const QUOTE: &str = "Fear is the mind-killer.";
/// The MOBI book that Readwyn sent, opened on the Kindle: it has its `.mbp` file.
const MOBI: &str = "documents/Dune - Frank Herbert.mobi";
/// Its `.mbp` file (the short form, `docs/devices/kindle.md`).
const MBP: &str = "documents/Dune - Frank Herbert.mbp";
/// A KF8 book of the same base name that the user copied. The Kindle keeps its state in a
/// `.han` file, which is not there: the Kindle has not opened it.
const AZW3: &str = "documents/Dune - Frank Herbert.azw3";
/// A PDF of the same base name that the user copied. The Kindle keeps its state in a
/// `.pdr` file.
const PDF: &str = "documents/Dune - Frank Herbert.pdf";

/// A classic Kindle with the MOBI book, read to half of its text, with one highlight. The
/// last-read position of the MOBI book is returned.
fn classic_kindle_with_the_mobi(mount: &std::path::Path, more: &[KindleBook]) -> u32 {
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![
        vec!["The first paragraph.".into()],
        vec!["I must not fear. Fear is the mind-killer.".into()],
        vec!["The end.".into()],
    ];
    let mut book = KindleBook::new(MOBI, spec, 0x0000_ABCD);
    let start = book.position_of(QUOTE, 0);
    let end = start + QUOTE.len() as u32;
    let last_read = book.html().len() as u32 / 2;
    book.mbp = Some(kindle_mbp(
        "Dune",
        book.uid,
        last_read,
        1_790_000_000,
        &[MbpEntry::Highlight {
            start,
            end,
            text: QUOTE.into(),
        }],
    ));
    let mut books = vec![book];
    books.extend(more.iter().cloned());
    write_kindle(mount, &books);
    last_read
}

fn kf8_book() -> KindleBook {
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![
        vec!["The first paragraph of the KF8 edition.".into()],
        vec!["I must not fear. Fear is the mind-killer.".into()],
    ];
    // No `.mbp`: the Kindle keeps the state of a KF8 book in a `.han` file.
    KindleBook::new(AZW3, spec, 0x0000_BEEF)
}

#[test]
fn the_progress_of_an_azw3_does_not_go_into_the_mbp_file_of_the_mobi_of_its_base_name() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    let mobi_place = classic_kindle_with_the_mobi(&mount, &[kf8_book()]);
    let mbp_before = fs::read(mount.join(MBP)).unwrap();

    let device = KindleDevice::at(&mount).expect("a Kindle");
    assert_eq!(
        device.book_state(MOBI).last_read,
        Some(u64::from(mobi_place)),
        "precondition: the MOBI book has its last-read place"
    );

    // The AZW3 has no reading state on the Kindle: it must not show the place of the MOBI.
    let azw3_state = device.book_state(AZW3);
    let target = device.progress_target(AZW3);

    // Readwyn -> Device: the library progress of the AZW3 book (10 %).
    let backups = root.path().join("backups");
    let _ = device.write_progress(
        &[ProgressChange {
            path: AZW3.to_owned(),
            percent: 10,
            last_read: Some(Timestamp(1_795_000_000_000)),
        }],
        &backups,
        Timestamp(1_795_000_000_000),
    );

    assert_eq!(
        device.book_state(MOBI).last_read,
        Some(u64::from(mobi_place)),
        "Readwyn -> Device wrote the progress of `{AZW3}` into `{MBP}`, the file of the MOBI \
         book `{MOBI}` alone (a classic Kindle keeps the state of a KF8 book in a `.han` \
         file): the last-read place of the MOBI book on the Kindle is lost (progress_target \
         of the AZW3 gave {target:?})"
    );
    assert_eq!(
        fs::read(mount.join(MBP)).unwrap(),
        mbp_before,
        "the `.mbp` file of the MOBI book changed through a progress write of the AZW3"
    );
    assert_eq!(
        azw3_state.last_read, None,
        "the AZW3 book shows the last-read place of the MOBI book of its base name: Readwyn \
         read `{MBP}` as the state of `{AZW3}`"
    );
}

#[test]
fn a_pdf_does_not_take_the_highlights_of_the_mobi_of_its_base_name() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    classic_kindle_with_the_mobi(&mount, &[]);
    fs::write(mount.join(PDF), b"%PDF-1.4\n1 0 obj\n<<>>\nendobj\n%%EOF\n").unwrap();

    let device = KindleDevice::at(&mount).expect("a Kindle");
    let annotations = device.read_annotations();
    assert_eq!(
        annotations.iter().filter(|a| a.book_path == MOBI).count(),
        1,
        "precondition: the MOBI book has its highlight"
    );
    let of_the_pdf: Vec<&str> = annotations
        .iter()
        .filter(|a| a.book_path == PDF)
        .map(|a| a.text.as_str())
        .collect();
    assert!(
        of_the_pdf.is_empty(),
        "the PDF `{PDF}` took the highlights of the MOBI book from `{MBP}` (a classic Kindle \
         keeps the state of a PDF in a `.pdr` file): {of_the_pdf:?}"
    );
}
