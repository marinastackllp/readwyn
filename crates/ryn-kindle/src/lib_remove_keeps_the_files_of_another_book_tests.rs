use std::fs;

use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{KindleBook, MbpEntry, kindle_mbp, write_kindle};

use super::KindleDevice;

const QUOTE: &str = "Fear is the mind-killer.";
const MOBI: &str = "documents/Dune - Frank Herbert.mobi";
const PDF: &str = "documents/Dune - Frank Herbert.pdf";

#[test]
fn removing_a_pdf_keeps_the_mbp_of_the_mobi_of_the_same_name() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");

    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![
        vec!["The first paragraph.".into()],
        vec!["I must not fear. Fear is the mind-killer.".into()],
        vec!["The end.".into()],
    ];
    let mut book = KindleBook::new(MOBI, spec, 0x0000_ABCD);
    let start = book.position_of(QUOTE, 0);
    let end = start + QUOTE.len() as u32;
    let length = book.html().len() as u32;
    book.mbp = Some(kindle_mbp(
        "Dune",
        book.uid,
        length / 2,
        1_790_000_000,
        &[MbpEntry::Highlight {
            start,
            end,
            text: QUOTE.into(),
        }],
    ));
    write_kindle(&mount, &[book]);
    fs::write(mount.join(PDF), b"%PDF-1.4\n1 0 obj\n<<>>\nendobj\n%%EOF\n").unwrap();
    fs::write(
        mount.join(format!("{PDF}.pdr")),
        b"the page state of the PDF",
    )
    .unwrap();

    let device = KindleDevice::at(&mount).unwrap();
    let mobi_highlights = |device: &KindleDevice| {
        device
            .read_annotations()
            .into_iter()
            .filter(|a| a.book_path == MOBI)
            .count()
    };
    assert_eq!(
        mobi_highlights(&device),
        1,
        "precondition: the MOBI book has its highlight"
    );

    assert!(device.remove_book(PDF).unwrap());
    assert!(!mount.join(PDF).exists());
    assert!(
        !mount.join(format!("{PDF}.pdr")).exists(),
        "the file in the full form belongs to the PDF and goes with it"
    );
    assert!(
        mount.join(MOBI).exists(),
        "the MOBI book must stay on the Kindle"
    );
    assert!(
        mount.join("documents/Dune - Frank Herbert.mbp").exists(),
        "removing the PDF deleted `Dune - Frank Herbert.mbp`, the file of the highlights, \
         notes, and last-read place of the MOBI book that stays on the Kindle"
    );
    assert_eq!(
        mobi_highlights(&device),
        1,
        "removing the PDF lost the highlight of the MOBI book of the same name"
    );
}

const PDF_IN_CAPITALS: &str = "documents/Dune - Frank Herbert.PDF";
const SDR: &str = "documents/Dune - Frank Herbert.sdr";

fn finds_any_letter_case(mount: &std::path::Path) -> bool {
    mount.join("DOCUMENTS").exists()
}

fn dune(path: &str) -> KindleBook {
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![vec!["I must not fear. Fear is the mind-killer.".into()]];
    KindleBook::new(path, spec, 0x0000_ABCD)
}

#[test]
fn removing_a_mobi_keeps_the_sdr_files_of_a_pdf_whose_extension_is_in_capitals() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    write_kindle(&mount, &[dune(MOBI)]);
    fs::write(
        mount.join(PDF_IN_CAPITALS),
        b"%PDF-1.4\n1 0 obj\n<<>>\nendobj\n%%EOF\n",
    )
    .unwrap();
    let sdr = mount.join(SDR);
    fs::create_dir_all(&sdr).unwrap();
    fs::write(
        sdr.join("Dune - Frank Herbert.mbs"),
        b"the page state of the MOBI",
    )
    .unwrap();
    fs::write(
        sdr.join("Dune - Frank Herbert.mbp1"),
        b"the notes of the MOBI",
    )
    .unwrap();
    let pdf_state = sdr.join("Dune - Frank Herbert.pds");
    let pdf_notes = sdr.join("Dune - Frank Herbert.pdt");
    fs::write(&pdf_state, b"the last-read page of the PDF").unwrap();
    fs::write(&pdf_notes, b"the highlights of the PDF").unwrap();

    let device = KindleDevice::at(&mount).expect("a Kindle");
    assert!(
        device.remove_book(MOBI).unwrap(),
        "the MOBI book is removed"
    );
    assert!(!mount.join(MOBI).exists());
    assert!(
        mount.join(PDF_IN_CAPITALS).exists(),
        "the PDF stays on the Kindle"
    );
    assert!(
        pdf_state.exists() && pdf_notes.exists(),
        "\"Remove from device\" of the MOBI book deleted the whole folder `{SDR}`, with the \
         last-read page and the highlights of the PDF `{PDF_IN_CAPITALS}` that stays on the \
         Kindle"
    );
    assert!(
        !sdr.join("Dune - Frank Herbert.mbs").exists(),
        "the files of the format of the MOBI go with it"
    );
}

#[test]
#[cfg_attr(windows, ignore = "NTFS finds a name in any letter case by design")]
#[cfg_attr(
    target_os = "macos",
    ignore = "APFS of macOS finds a name in any letter case by design"
)]
fn removing_a_book_takes_its_sdr_folder_in_another_letter_case() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    write_kindle(&mount, &[dune(MOBI)]);
    if finds_any_letter_case(&mount) {
        ryn_test_rules::skip("the file system of the test finds a name in any letter case");
        return;
    }
    let sdr = mount.join("documents/Dune - Frank Herbert.SDR");
    fs::create_dir_all(&sdr).unwrap();
    fs::write(sdr.join("Dune - Frank Herbert.mbs"), b"the page state").unwrap();

    let device = KindleDevice::at(&mount).expect("a Kindle");
    assert!(device.remove_book(MOBI).unwrap());
    assert!(
        !sdr.exists(),
        "the `.sdr` folder of the removed book stays on the Kindle"
    );
}

#[test]
fn removing_a_book_whose_extension_is_in_capitals_takes_its_sdr_folder() {
    let book = "documents/Dune - Frank Herbert.MOBI";
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    write_kindle(&mount, &[dune(book)]);
    let sdr = mount.join(SDR);
    fs::create_dir_all(&sdr).unwrap();
    fs::write(sdr.join("Dune - Frank Herbert.mbs"), b"the page state").unwrap();

    let device = KindleDevice::at(&mount).expect("a Kindle");
    assert!(device.remove_book(book).unwrap());
    assert!(
        !sdr.exists(),
        "the `.sdr` folder of the removed book stays on the Kindle"
    );
}

const SENT: &str = "documents/Caf\u{e9} - Anne Martin.mobi";
const SENT_SDR: &str = "documents/Caf\u{e9} - Anne Martin.sdr";
const COPIED: &str = "documents/Cafe\u{301} - Anne Martin.mobi";
const COPIED_SDR: &str = "documents/Cafe\u{301} - Anne Martin.sdr";

fn two_books_of_one_name_in_two_forms(mount: &std::path::Path) -> Option<()> {
    let book = |path: &str, uid: u32| {
        let mut spec = BookSpec::new("Caf\u{e9}", "Anne Martin");
        spec.chapters = vec![vec!["The first paragraph of the book.".into()]];
        KindleBook::new(path, spec, uid)
    };
    write_kindle(mount, &[book(SENT, 0x0000_0A01), book(COPIED, 0x0000_0B02)]);
    let books = fs::read_dir(mount.join("documents")).unwrap().count();
    (books == 2).then_some(())
}

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "APFS finds a name in any Unicode form by design"
)]
fn removing_a_book_keeps_the_sdr_folder_of_a_book_whose_name_differs_only_in_unicode_form() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    if two_books_of_one_name_in_two_forms(&mount).is_none() {
        ryn_test_rules::skip("the file system of the test keeps one file for both Unicode forms");
        return;
    }
    let sent_sdr = mount.join(SENT_SDR);
    fs::create_dir_all(&sent_sdr).unwrap();
    fs::write(
        sent_sdr.join("Caf\u{e9} - Anne Martin.mbs"),
        b"the page state of the sent book",
    )
    .unwrap();
    let copied_sdr = mount.join(COPIED_SDR);
    fs::create_dir_all(&copied_sdr).unwrap();
    let copied_state = copied_sdr.join("Cafe\u{301} - Anne Martin.mbs");
    let copied_notes = copied_sdr.join("Cafe\u{301} - Anne Martin.mbp1");
    fs::write(&copied_state, b"the last-read place of the copied book").unwrap();
    fs::write(
        &copied_notes,
        b"the highlights and notes of the copied book",
    )
    .unwrap();

    let device = KindleDevice::at(&mount).expect("a Kindle");
    assert!(
        device.remove_book(SENT).unwrap(),
        "the sent book is removed"
    );
    assert!(!mount.join(SENT).exists(), "the file of the sent book goes");
    assert!(
        !sent_sdr.exists(),
        "the `.sdr` folder of the sent book goes with it"
    );
    assert!(
        mount.join(COPIED).exists(),
        "the other book stays on the Kindle"
    );
    assert!(
        copied_state.exists() && copied_notes.exists(),
        "\"Remove from device\" of `{SENT}` also deleted the `.sdr` folder of the other book \
         `{COPIED}` (its name in NFD), with its last-read place and its highlights"
    );
}

#[test]
#[cfg_attr(
    target_os = "macos",
    ignore = "APFS finds a name in any Unicode form by design"
)]
fn removing_a_book_without_a_sdr_folder_keeps_the_sdr_folder_of_its_name_in_another_form() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    if two_books_of_one_name_in_two_forms(&mount).is_none() {
        ryn_test_rules::skip("the file system of the test keeps one file for both Unicode forms");
        return;
    }
    let copied_sdr = mount.join(COPIED_SDR);
    fs::create_dir_all(&copied_sdr).unwrap();
    let copied_state = copied_sdr.join("Cafe\u{301} - Anne Martin.mbs");
    fs::write(&copied_state, b"the last-read place of the copied book").unwrap();
    let copied_mbp = mount.join("documents/Cafe\u{301} - Anne Martin.mbp");
    fs::write(&copied_mbp, b"the highlights of the copied book").unwrap();

    let device = KindleDevice::at(&mount).expect("a Kindle");
    assert!(
        device.remove_book(SENT).unwrap(),
        "the sent book is removed"
    );
    assert!(!mount.join(SENT).exists(), "the file of the sent book goes");
    assert!(
        mount.join(COPIED).exists(),
        "the other book stays on the Kindle"
    );
    assert!(
        copied_state.exists() && copied_mbp.exists(),
        "\"Remove from device\" of `{SENT}`, which has no `.sdr` folder, deleted the reading \
         state of the other book `{COPIED}` (its name in NFD)"
    );
}

#[test]
fn removing_a_book_keeps_the_krds_files_of_its_format_in_a_folder_that_a_book_of_that_format_shares()
 {
    let azw = "documents/Dune - Frank Herbert.azw";
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    write_kindle(&mount, &[dune(MOBI), dune(azw)]);
    let sdr = mount.join(SDR);
    fs::create_dir_all(&sdr).unwrap();
    let state = sdr.join("Dune - Frank Herbert.mbs");
    let notes = sdr.join("Dune - Frank Herbert.mbp1");
    fs::write(&state, b"the last-read place").unwrap();
    fs::write(&notes, b"the highlights").unwrap();

    let device = KindleDevice::at(&mount).expect("a Kindle");
    assert!(device.remove_book(MOBI).unwrap());
    assert!(!mount.join(MOBI).exists());
    assert!(mount.join(azw).exists(), "the AZW book stays on the Kindle");
    assert!(
        state.exists() && notes.exists(),
        "\"Remove from device\" of the MOBI book deleted the MOBI 7 files of the shared \
         `.sdr` folder, which can hold the reading state of the AZW book of the same format"
    );
}
