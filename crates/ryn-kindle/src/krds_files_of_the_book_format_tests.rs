//! Two books of one base name (`Dune.mobi` and `Dune.azw3`) share the folder `Dune.sdr`.
//! Each book reads the KRDS files of its own format (`docs/clean-room/kindle-krds.md`).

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
fn a_mobi_book_reads_its_own_annotation_file_beside_the_file_of_an_azw3_book() {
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

    // The MOBI book keeps `.mbs` and `.mbp1`, the AZW3 book `.azw3f` and `.azw3r`.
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

    // A highlight of "Fear is the mind-killer." in the MOBI book.
    let quote = "Fear is the mind-killer.";
    let start = mobi.position_of(quote, 0);
    let end = start + quote.len() as u32;
    fs::write(
        root.join("documents/Dune.sdr/Dune.mbp1"),
        one_highlight(start, end),
    )
    .unwrap();
    // A highlight of "The spice must flow." in the AZW3 book.
    let other = "The spice must flow.";
    let other_start = azw3.position_of(other, 0);
    fs::write(
        root.join("documents/Dune.sdr/Dune.azw3r"),
        one_highlight(other_start, other_start + other.len() as u32),
    )
    .unwrap();

    let kindle = KindleDevice::at(root).expect("the folder is a Kindle");
    let of_mobi: Vec<(String, String)> = kindle
        .read_annotations()
        .into_iter()
        .filter(|a| a.book_path == mobi.path)
        .map(|a| (a.text, a.position))
        .collect();
    assert_eq!(
        of_mobi,
        vec![(quote.to_owned(), format!("{start}-{end}"))],
        "the MOBI book took the `.azw3r` file of the AZW3 book in the same `.sdr` folder"
    );
}
