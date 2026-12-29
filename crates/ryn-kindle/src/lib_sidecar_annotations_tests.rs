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
    let mount = root.path().join("Kindle");
    write_kindle(&mount, &[dune]);
    fs::write(mount.join("documents/Emma.kfx"), b"a KFX book").unwrap();
    fs::write(
        mount.join(clippings::CLIPPINGS),
        "Emma (Jane Austen)\r\n- Your Highlight on Location 1-2 | Added on Monday, September 28, 2026 1:03:31 AM\r\n\r\nHandsome, clever, and rich\r\n==========\r\n",
    )
    .unwrap();
    let device = detect(root.path()).remove(0);

    let whole = device.read_annotations();
    let texts = |found: &[DeviceAnnotation]| -> Vec<String> {
        found.iter().map(|a| a.text.clone()).collect()
    };
    assert_eq!(texts(&whole), [QUOTE, "Handsome, clever, and rich"]);
    let sidecar = device.read_sidecar_annotations().unwrap();
    assert_eq!(texts(&sidecar), [QUOTE]);
    assert_eq!(
        sidecar[0].position,
        format!("{start}-{}", start + QUOTE.len() as u32)
    );
    assert_eq!(sidecar[0], whole[0]);
}
