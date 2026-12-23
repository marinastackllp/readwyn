//! The annotations of the files of the books (`.mbp`, a `.sdr` folder) read without the
//! list of calibre and without `My Clippings.txt` (`docs/security.md`). The device copy for
//! another Mac needs only them, and a read of the whole device took 3.7 s for a Kindle of
//! 100,000 books.

use super::*;
use ryn_fixtures::books::BookSpec;
use ryn_fixtures::kindle::{KindleBook, MbpEntry, kindle_mbp, write_kindle};

const QUOTE: &str = "Fear is the mind-killer.";

#[test]
fn sec_the_sidecar_annotations_are_those_of_the_whole_read_without_the_clippings() {
    let root = tempfile::tempdir().unwrap();
    let mut spec = BookSpec::new("Dune", "Frank Herbert");
    spec.chapters = vec![vec!["I must not fear. Fear is the mind-killer.".into()]];
    let mut dune = KindleBook::new("documents/Dune - Frank Herbert.mobi", spec, 0x0000_ABCD);
    let start = dune.position_of(QUOTE, 0);
    dune.mbp = Some(kindle_mbp(
        "Dune",
        dune.uid,
        0,
        1_790_000_000,
        &[MbpEntry::Highlight {
            start,
            end: start + QUOTE.len() as u32,
            text: QUOTE.into(),
        }],
    ));
    let emma = KindleBook::new(
        "documents/Emma - Jane Austen.mobi",
        BookSpec::new("Emma", "Jane Austen"),
        7,
    );
    let mount = root.path().join("Kindle");
    write_kindle(&mount, &[dune, emma]);
    let device = detect(root.path()).remove(0);

    let whole = device.read_annotations();
    let expected: Vec<DeviceAnnotation> = whole
        .into_iter()
        .filter(|a| !a.position.starts_with(clippings::LOCATION_PREFIX))
        .collect();
    assert!(!expected.is_empty());
    assert_eq!(device.read_sidecar_annotations().unwrap(), expected);
}
