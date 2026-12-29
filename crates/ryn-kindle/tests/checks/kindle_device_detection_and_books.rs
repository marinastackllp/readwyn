use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use ryn_api::{DeviceFeature, Timestamp};
use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{KindleBook, MbpEntry, kindle_mbp, write_kindle};
use ryn_kindle::{Generation, KindleDevice, is_kindle};

const QUOTE: &str = "Fear is the mind-killer.";

fn mount_with(dirs: &[&str], files: &[(&str, &[u8])]) -> (tempfile::TempDir, PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    fs::create_dir_all(&mount).unwrap();
    for dir in dirs {
        fs::create_dir_all(mount.join(dir)).unwrap();
    }
    for (path, bytes) in files {
        let file = mount.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, bytes).unwrap();
    }
    (root, mount)
}

fn dune() -> KindleBook {
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![
        vec!["The first paragraph.".into()],
        vec![
            "I must not fear. Fear is the mind-killer.".into(),
            "Fear is the mind-killer. Again.".into(),
        ],
        vec!["The end.".into()],
    ];
    KindleBook::new("documents/Dune - Frank Herbert.mobi", spec, 0x0000_ABCD)
}

fn dune_device(date: u32) -> (tempfile::TempDir, KindleDevice, KindleBook) {
    let root = tempfile::tempdir().unwrap();
    let mut book = dune();
    let start = book.position_of(QUOTE, 1);
    let end = start + QUOTE.len() as u32;
    let note_at = book.position_of("Again.", 0);
    let length = book.html().len() as u32;
    book.mbp = Some(kindle_mbp(
        "Dune",
        book.uid,
        length / 2,
        date,
        &[
            MbpEntry::Highlight {
                start,
                end,
                text: QUOTE.into(),
            },
            MbpEntry::Note {
                start: note_at,
                end: note_at + 6,
                text: "Said twice.".into(),
            },
        ],
    ));
    let emma = KindleBook::new(
        "documents/Jane Austen/Emma - Jane Austen.mobi",
        BookSpec::new("Emma", "Jane Austen"),
        7,
    );
    let mount = root.path().join("Kindle");
    write_kindle(&mount, &[book.clone(), emma]);
    let device = KindleDevice::at(&mount).unwrap();
    (root, device, book)
}

fn generation_of(mount: &Path) -> Generation {
    KindleDevice::at(mount).expect("a Kindle").generation
}

#[test]
fn mut_is_kindle_needs_both_folders_and_no_kobo_folder() {
    let (_a, with_kobo) = mount_with(&["documents", "system", ".kobo"], &[]);
    assert!(!is_kindle(&with_kobo));
    let (_b, documents_only) = mount_with(&["documents"], &[]);
    assert!(!is_kindle(&documents_only));
    let (_c, system_only) = mount_with(&["system"], &[]);
    assert!(!is_kindle(&system_only));
    let (_d, both) = mount_with(&["documents", "system"], &[]);
    assert!(is_kindle(&both));
}

#[test]
fn mut_generation_classic_from_a_sign_or_from_an_mbp_file_alone() {
    let (_a, sign_only) = mount_with(
        &["documents", "system"],
        &[("system/userannotlog", b"".as_slice())],
    );
    assert_eq!(generation_of(&sign_only), Generation::Classic);
    let (_b, mbp_only) = mount_with(
        &["documents", "system"],
        &[
            ("documents/Old.mobi", b"not a mobi book".as_slice()),
            ("documents/Old.mbp", b"any".as_slice()),
        ],
    );
    assert_eq!(generation_of(&mbp_only), Generation::Classic);
    let (_c, nothing) = mount_with(&["documents", "system"], &[]);
    assert_eq!(generation_of(&nothing), Generation::Unknown);
}

#[test]
fn mut_generation_modern_from_an_sdr_folder_alone() {
    let (_a, direct) = mount_with(
        &["documents/Book.sdr", "system"],
        &[("documents/Book.azw3", b"not a mobi book".as_slice())],
    );
    assert_eq!(generation_of(&direct), Generation::Modern);
    let device = KindleDevice::at(&direct).unwrap();
    assert_eq!(device.firmware(), None);
    let missing: Vec<DeviceFeature> = device.unavailable().iter().map(|u| u.feature).collect();
    assert!(missing.contains(&DeviceFeature::Firmware), "{missing:?}");

    let (_b, nested) = mount_with(&["documents/Author/Deep.sdr", "system"], &[]);
    assert_eq!(generation_of(&nested), Generation::Modern);
}

#[test]
fn mut_generation_skips_sdr_folders_in_hidden_folders() {
    let (_a, mount) = mount_with(&["documents/.trash/Old.sdr", "system"], &[]);
    assert_eq!(generation_of(&mount), Generation::Unknown);
}

#[test]
fn mut_firmware_takes_the_first_dotted_word_of_digits() {
    let (_a, number_first) = mount_with(
        &["documents", "system"],
        &[(
            "system/version.txt",
            b"Build 4232540007 Kindle 5.16.2.1.1\n".as_slice(),
        )],
    );
    assert_eq!(
        KindleDevice::at(&number_first)
            .unwrap()
            .firmware()
            .as_deref(),
        Some("5.16.2.1.1")
    );
    let (_b, dotted_word_first) = mount_with(
        &["documents", "system"],
        &[(
            "system/version.txt",
            b"Kindle (build.x) 5.16.2.1.1\n".as_slice(),
        )],
    );
    assert_eq!(
        KindleDevice::at(&dotted_word_first)
            .unwrap()
            .firmware()
            .as_deref(),
        Some("5.16.2.1.1")
    );
}

#[test]
fn mut_space_of_a_mounted_folder() {
    let (_a, mount) = mount_with(&["documents", "system"], &[]);
    let space = KindleDevice::at(&mount).unwrap().space().expect("a space");
    assert!(space.total > 0);
    assert!(space.free <= space.total);
}

#[test]
fn mut_titles_from_file_names() {
    let names = [
        "Kindle_Users_Guide.azw",
        "Book_AB.azw",
        "Meditations_B01N3UKC6N.azw",
        "p20-casestudy-cdeKey_ZP37L74PF5GRPE5VAC5TIOM57Z5XG7SU.azw",
        "-cdeKey_ZP37L74PF5GRPE5VAC5TIOM57Z5XG7SU.azw",
    ];
    let files: Vec<(String, &[u8])> = names
        .iter()
        .map(|n| (format!("documents/{n}"), b"not a mobi book".as_slice()))
        .collect();
    let files: Vec<(&str, &[u8])> = files.iter().map(|(p, b)| (p.as_str(), *b)).collect();
    let (_a, mount) = mount_with(&["documents", "system"], &files);
    let device = KindleDevice::at(&mount).unwrap();
    let titles: HashMap<String, String> = device
        .list_books()
        .into_iter()
        .map(|b| (b.path, b.title))
        .collect();
    let title = |name: &str| titles[&format!("documents/{name}")].clone();
    assert_eq!(title("Kindle_Users_Guide.azw"), "Kindle_Users_Guide");
    assert_eq!(title("Book_AB.azw"), "Book_AB");
    assert_eq!(title("Meditations_B01N3UKC6N.azw"), "Meditations");
    assert_eq!(
        title("p20-casestudy-cdeKey_ZP37L74PF5GRPE5VAC5TIOM57Z5XG7SU.azw"),
        "p20-casestudy"
    );
    assert_eq!(
        title("-cdeKey_ZP37L74PF5GRPE5VAC5TIOM57Z5XG7SU.azw"),
        "-cdeKey"
    );
}

#[test]
fn mut_book_state_time_falls_back_to_the_mbp_file_time() {
    let (_root, device, book) = dune_device(0);
    let mbp = device.mount.join("documents/Dune - Frank Herbert.mbp");
    let millis = fs::metadata(&mbp)
        .unwrap()
        .modified()
        .unwrap()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_millis() as i64;
    let state = device.book_state(&book.path);
    assert!(state.last_read.is_some());
    assert_eq!(state.at, Some(Timestamp(millis)));
}

#[test]
fn mut_chapter_progress_is_the_share_of_the_section() {
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![
        vec!["The first paragraph.".into()],
        vec![format!("He said: {QUOTE}")],
        vec!["The end.".into()],
    ];
    let mut book = KindleBook::new("documents/Dune.mobi", spec, 0x0000_ABCD);
    let before = "<mbp:pagebreak/><p>He said: ";
    let from_the_quote = format!("{QUOTE}</p>");
    assert_eq!(before.len(), from_the_quote.len());
    let section = format!("{before}{from_the_quote}<mbp:pagebreak/>");
    assert!(book.html().contains(&section));
    let start = book.position_of(QUOTE, 0);
    let highlight = MbpEntry::Highlight {
        start,
        end: start + QUOTE.len() as u32,
        text: QUOTE.into(),
    };
    book.mbp = Some(kindle_mbp("Dune", book.uid, 0, 1_790_000_000, &[highlight]));
    let root = tempfile::tempdir().unwrap();
    write_kindle(root.path(), std::slice::from_ref(&book));
    let device = KindleDevice::at(root.path()).unwrap();
    let found = device.book_state(&book.path).annotations;
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].chapter_index, Some(1));
    assert_eq!(found[0].chapter_progress, 0.5);
}

#[test]
fn mut_annotations_of_an_unreadable_book_keep_only_those_with_text() {
    let mbp = kindle_mbp(
        "Odd",
        1,
        5,
        1_790_000_000,
        &[
            MbpEntry::Highlight {
                start: 10,
                end: 20,
                text: "Kept text".into(),
            },
            MbpEntry::Note {
                start: 30,
                end: 36,
                text: "A note".into(),
            },
        ],
    );
    let (_a, mount) = mount_with(
        &["documents", "system"],
        &[
            ("system/userannotlog", b"".as_slice()),
            ("documents/Odd.mobi", b"not a mobi book".as_slice()),
            ("documents/Odd.mbp", mbp.as_slice()),
        ],
    );
    let device = KindleDevice::at(&mount).unwrap();
    let found = device.book_state("documents/Odd.mobi").annotations;
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].text, "Kept text");
}

#[test]
fn mut_a_book_without_a_length_has_no_progress() {
    let real = fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/real/red-rising-after-sleep.azw3f"),
    )
    .unwrap();
    let (_a, mount) = mount_with(
        &["documents/Red Rising.sdr", "system"],
        &[
            ("documents/Red Rising.azw3", b"not a mobi book".as_slice()),
            ("documents/Red Rising.sdr/Red Rising.azw3f", real.as_slice()),
        ],
    );
    let device = KindleDevice::at(&mount).unwrap();
    assert_eq!(
        device.book_state("documents/Red Rising.azw3").last_read,
        Some(50_343)
    );
    let books = device.list_books();
    assert_eq!(books.len(), 1);
    assert_eq!(books[0].percent_read, None);
    assert_eq!(books[0].last_read, None);
}

#[test]
fn mut_each_book_takes_the_title_of_its_calibre_entry() {
    let (_root, device, book) = dune_device(1_790_000_000);
    fs::write(
        device.mount.join("metadata.calibre"),
        r#"[{"lpath": "documents/Dune - Frank Herbert.mobi", "title": "Dune (calibre)"},
            {"lpath": "Jane Austen/Emma - Jane Austen.mobi", "title": "Emma (calibre)"}]"#,
    )
    .unwrap();
    let calibre = device.calibre_books();
    assert_eq!(calibre.len(), 2);
    assert_eq!(calibre[0].title, "Dune (calibre)");
    let titles: HashMap<String, String> = device
        .list_books()
        .into_iter()
        .map(|b| (b.path, b.title))
        .collect();
    assert_eq!(titles[&book.path], "Dune (calibre)");
    assert_eq!(
        titles["documents/Jane Austen/Emma - Jane Austen.mobi"],
        "Emma (calibre)"
    );
}

#[test]
fn mut_book_file_and_book_version_of_listed_books() {
    let (_root, device, _) = dune_device(1_790_000_000);
    let books = device.list_books();
    assert_eq!(books.len(), 2);
    for book in &books {
        assert_eq!(device.book_file(book), Some(device.mount.join(&book.path)));
        assert_eq!(device.book_version(book), None);
    }
}

#[test]
fn mut_write_book_writes_once_and_reports_a_change() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    write_kindle(&mount, &[]);
    let device = KindleDevice::at(&mount).unwrap();
    let relative = "documents/Sent/New Book - Someone.mobi";
    assert!(device.write_book(b"first", relative).unwrap());
    assert_eq!(fs::read(mount.join(relative)).unwrap(), b"first");
    assert!(!device.write_book(b"first", relative).unwrap());
    assert!(device.write_book(b"second", relative).unwrap());
    assert_eq!(fs::read(mount.join(relative)).unwrap(), b"second");
    let names: Vec<String> = fs::read_dir(mount.join("documents/Sent"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["New Book - Someone.mobi"]);
    assert!(device.write_book(b"x", "system/x.mobi").is_err());
    assert!(device.write_book(b"x", "documents/../x.mobi").is_err());
}

#[test]
fn mut_removing_the_last_book_keeps_the_documents_folder() {
    let root = tempfile::tempdir().unwrap();
    let mount = root.path().join("Kindle");
    write_kindle(
        &mount,
        &[KindleBook::new(
            "documents/Solo - Nobody.mobi",
            BookSpec::new("Solo", "Nobody"),
            5,
        )],
    );
    let device = KindleDevice::at(&mount).unwrap();
    assert!(device.remove_book("documents/Solo - Nobody.mobi").unwrap());
    assert!(!mount.join("documents/Solo - Nobody.mobi").exists());
    assert!(mount.join("documents").is_dir());
}
