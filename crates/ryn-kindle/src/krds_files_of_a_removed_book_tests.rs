//! "Remove from device" of the AZW3 book `Dune.azw3` takes its KRDS files out of the
//! folder `Dune.sdr` that it shares with the MOBI book `Dune.mobi`: the MOBI book, alone
//! now, does not read them as its own.

use std::fs;

use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{KindleBook, kindle_mobi};

use super::tests::{annotation, cache, file};
use crate::KindleDevice;

/// A second file (`.mbp1` or `.azw3r`) with one highlight from `start` to `end`.
fn one_highlight(start: u32, end: u32) -> Vec<u8> {
    let highlight = annotation(
        "highlight",
        &start.to_string(),
        &end.to_string(),
        1_791_201_600_000,
        None,
    );
    file(&[cache(&[(1, vec![highlight])])])
}

#[test]
fn removing_the_azw3_book_does_not_give_its_highlights_to_the_mobi_book_of_the_same_name() {
    let mount = tempfile::tempdir().unwrap();
    let root = mount.path();
    // A Kindle of firmware 5 and later.
    fs::create_dir_all(root.join("system")).unwrap();
    fs::write(
        root.join("system/version.txt"),
        b"Kindle 5.16.2.1.1 (4207)\n",
    )
    .unwrap();
    fs::create_dir_all(root.join("documents/Dune.sdr")).unwrap();

    // Two books of one base name. The reader read and highlighted the AZW3 book; the
    // Kindle never opened the MOBI book, so the folder `Dune.sdr` holds only the files of
    // the AZW3 book (`.azw3r`).
    let mut mobi_spec = BookSpec::new("Dune", "Frank Herbert");
    mobi_spec.chapters = vec![
        vec!["Paul went to Arrakis.".into()],
        vec!["Fear is the mind-killer.".into()],
    ];
    let mobi = KindleBook::new("documents/Dune.mobi", mobi_spec, 0x0000_D00E);
    let mut azw3_spec = BookSpec::new("Dune", "Frank Herbert");
    azw3_spec.chapters = vec![
        vec!["The spice must flow.".into()],
        vec!["Long live the fighters.".into()],
    ];
    let azw3 = KindleBook::new("documents/Dune.azw3", azw3_spec, 0x0000_A3A3);
    fs::write(root.join(&mobi.path), kindle_mobi(&mobi.spec, mobi.uid)).unwrap();
    fs::write(root.join(&azw3.path), kindle_mobi(&azw3.spec, azw3.uid)).unwrap();
    let quote = "The spice must flow.";
    let start = azw3.position_of(quote, 0);
    fs::write(
        root.join("documents/Dune.sdr/Dune.azw3r"),
        one_highlight(start, start + quote.len() as u32),
    )
    .unwrap();

    let kindle = KindleDevice::at(root).expect("the folder is a Kindle");
    let of_mobi = |kindle: &KindleDevice| -> Vec<String> {
        kindle
            .read_annotations()
            .into_iter()
            .filter(|a| a.book_path == mobi.path)
            .map(|a| a.text)
            .collect()
    };
    assert!(
        of_mobi(&kindle).is_empty(),
        "precondition: the MOBI book, which the Kindle never opened, has no highlight"
    );

    // "Remove from device" of the AZW3 book. The folder `Dune.sdr` stays, because the
    // MOBI book of the same base name stays.
    assert!(kindle.remove_book(&azw3.path).unwrap());
    assert!(root.join(&mobi.path).exists(), "the MOBI book stays");

    assert_eq!(
        of_mobi(&kindle),
        Vec::<String>::new(),
        "after \"Remove from device\" of Dune.azw3, the MOBI book Dune.mobi reads the \
         `.azw3r` file that the removed AZW3 book left in the shared `Dune.sdr`: the \
         highlight of the AZW3 book comes in as a highlight of the MOBI book, on the words \
         of the MOBI book at the AZW3 book's offsets"
    );
}

#[test]
fn removing_the_azw3_book_keeps_the_krds_files_of_the_mobi_book() {
    let mount = tempfile::tempdir().unwrap();
    let root = mount.path();
    fs::create_dir_all(root.join("system")).unwrap();
    fs::write(
        root.join("system/version.txt"),
        b"Kindle 5.16.2.1.1 (4207)\n",
    )
    .unwrap();
    let sdr = root.join("documents/Dune.sdr");
    fs::create_dir_all(&sdr).unwrap();
    let mobi = KindleBook::new(
        "documents/Dune.mobi",
        BookSpec::new("Dune", "Frank Herbert"),
        1,
    );
    let azw3 = KindleBook::new(
        "documents/Dune.azw3",
        BookSpec::new("Dune", "Frank Herbert"),
        2,
    );
    fs::write(root.join(&mobi.path), kindle_mobi(&mobi.spec, mobi.uid)).unwrap();
    fs::write(root.join(&azw3.path), kindle_mobi(&azw3.spec, azw3.uid)).unwrap();
    for name in ["Dune.mbs", "Dune.mbp1", "Dune.azw3f", "Dune.azw3r"] {
        fs::write(sdr.join(name), one_highlight(0, 4)).unwrap();
    }

    let kindle = KindleDevice::at(root).expect("the folder is a Kindle");
    assert!(kindle.remove_book(&azw3.path).unwrap());

    assert!(
        sdr.join("Dune.mbs").is_file(),
        "the MOBI book keeps its files"
    );
    assert!(
        sdr.join("Dune.mbp1").is_file(),
        "the MOBI book keeps its files"
    );
    assert!(
        !sdr.join("Dune.azw3f").exists(),
        "the files of the AZW3 book go"
    );
    assert!(
        !sdr.join("Dune.azw3r").exists(),
        "the files of the AZW3 book go"
    );
}
