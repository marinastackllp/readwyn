//! `docs/conversion/ebook.md` section 3.2: the MOBI 6 part (row 15) and the KF8 part
//! (row 16) of each combo file of row 9. The split tool cuts each combo file at its
//! `BOUNDARY` record and converts nothing; each part then gets the checks of section 4.1.

mod support;

use ryn_convert::SourceKind;
use support::{Run, assert_runs, cache, check_run, parallel, row, sha256};

fn records(bytes: &[u8]) -> Vec<Vec<u8>> {
    let count = u16::from_be_bytes([bytes[76], bytes[77]]) as usize;
    let offset =
        |i: usize| u32::from_be_bytes(bytes[78 + i * 8..82 + i * 8].try_into().unwrap()) as usize;
    (0..count)
        .map(|i| {
            let end = if i + 1 < count {
                offset(i + 1)
            } else {
                bytes.len()
            };
            bytes[offset(i)..end].to_vec()
        })
        .collect()
}

fn parts(bytes: &[u8]) -> (std::path::PathBuf, std::path::PathBuf) {
    let (mobi6, kf8) = ryn_convert::split_combo(bytes).unwrap();
    let a = cache().join(format!("part6-{}.mobi", sha256(bytes)));
    let b = cache().join(format!("part8-{}.azw3", sha256(bytes)));
    support::write_atomic(&a, &mobi6);
    support::write_atomic(&b, &kf8);
    (a, b)
}

#[test]
fn the_split_tool_cuts_at_the_boundary_and_converts_nothing() {
    let Some(combos) = row(9) else {
        return;
    };
    assert_eq!(combos.len(), 10);
    for entry in combos {
        let bytes = entry.bytes();
        let all = records(&bytes);
        let boundary = all.iter().position(|r| r.starts_with(b"BOUNDARY")).unwrap();
        let (a, b) = parts(&bytes);
        let (mobi6, kf8) = (std::fs::read(&a).unwrap(), std::fs::read(&b).unwrap());
        assert_eq!(
            ryn_convert::classify(&mobi6).unwrap(),
            SourceKind::Mobi(6),
            "{}",
            entry.file
        );
        assert_eq!(
            ryn_convert::classify(&kf8).unwrap(),
            SourceKind::Azw3,
            "{}",
            entry.file
        );
        assert_eq!(records(&mobi6), all[..boundary], "{}", entry.file);
        // The KF8 part is the records after it, unchanged except the first-image field of
        // its record 0, with copies of the shared resource records.
        let kf8_records = records(&kf8);
        let after = &all[boundary + 1..];
        assert_eq!(kf8_records[0][..0x6C], after[0][..0x6C], "{}", entry.file);
        assert_eq!(kf8_records[0][0x70..], after[0][0x70..], "{}", entry.file);
        for r in &after[1..] {
            assert!(
                kf8_records.contains(r),
                "{}: a KF8 record is missing",
                entry.file
            );
        }
        for r in &kf8_records[1..] {
            assert!(
                all.contains(r),
                "{}: a record that the combo file does not have",
                entry.file
            );
        }
    }
}

/// The runs of part `index` of each combo file, or `None` after a skip (`support::row`).
fn part_runs(index: usize) -> Option<Vec<Run>> {
    let combos = row(9)?;
    let runs = parallel(&combos, |entry| {
        let (a, b) = parts(&entry.bytes());
        let path = if index == 0 { a } else { b };
        let bytes = std::fs::read(&path).unwrap();
        check_run(
            &format!(
                "{} part {}",
                entry.file,
                if index == 0 { "MOBI 6" } else { "KF8" }
            ),
            &path,
            &bytes,
        )
    });
    Some(runs)
}

#[test]
fn row_15_the_mobi6_part_of_each_combo_file() {
    let Some(runs) = part_runs(0) else {
        return;
    };
    assert_runs(&runs);
}

#[test]
fn row_16_the_kf8_part_of_each_combo_file() {
    let (Some(runs), Some(combos)) = (part_runs(1), row(9)) else {
        return;
    };
    assert_runs(&runs);
    // The KF8 part converts to the same book as the combo file.
    for entry in combos {
        let combo = ryn_convert::convert(&entry.bytes()).unwrap();
        let (_, b) = parts(&entry.bytes());
        let part = ryn_convert::convert(&std::fs::read(b).unwrap()).unwrap();
        let (x, y) = (
            cache().join(format!("combo-{}.epub", sha256(&combo.epub))),
            cache().join(format!("combo-{}.epub", sha256(&part.epub))),
        );
        support::write_atomic(&x, &combo.epub);
        support::write_atomic(&y, &part.epub);
        let (x, y) = (
            ryn_convert::inspect::epub(&x).unwrap(),
            ryn_convert::inspect::epub(&y).unwrap(),
        );
        assert_eq!(x.text, y.text, "{}", entry.file);
        assert_eq!(x.images, y.images, "{}", entry.file);
    }
}
