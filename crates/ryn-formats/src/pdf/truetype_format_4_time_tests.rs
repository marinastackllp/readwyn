use super::*;

use std::sync::mpsc;
use std::time::Duration;

/// A format 4 `cmap` subtable of `segments` segments. Each segment covers the codes
/// 0 to 0xFFFE with idRangeOffset 0 and idDelta 1, so each code maps to a glyph that
/// is not 0.
fn format4_full_segments(segments: u16) -> Vec<u8> {
    let mut sub = Vec::new();
    // format, length (not read), language, segCountX2, searchRange, entrySelector,
    // rangeShift.
    for v in [4u16, 0, 0, segments * 2, 0, 0, 0] {
        sub.extend_from_slice(&v.to_be_bytes());
    }
    // endCode[]
    for _ in 0..segments {
        sub.extend_from_slice(&0xFFFEu16.to_be_bytes());
    }
    // reservedPad
    sub.extend_from_slice(&0u16.to_be_bytes());
    // startCode[]
    for _ in 0..segments {
        sub.extend_from_slice(&0u16.to_be_bytes());
    }
    // idDelta[]
    for _ in 0..segments {
        sub.extend_from_slice(&1u16.to_be_bytes());
    }
    // idRangeOffset[]
    for _ in 0..segments {
        sub.extend_from_slice(&0u16.to_be_bytes());
    }
    sub
}

fn cmap_with_shared_subtable(records: u16, sub: &[u8]) -> Vec<u8> {
    let mut cmap = Vec::new();
    cmap.extend_from_slice(&0u16.to_be_bytes());
    cmap.extend_from_slice(&records.to_be_bytes());
    let offset = 4 + 8 * u32::from(records);
    for _ in 0..records {
        cmap.extend_from_slice(&3u16.to_be_bytes());
        cmap.extend_from_slice(&1u16.to_be_bytes());
        cmap.extend_from_slice(&offset.to_be_bytes());
    }
    cmap.extend_from_slice(sub);
    cmap
}

fn program_with_cmap(cmap: &[u8]) -> Vec<u8> {
    let mut out = vec![0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
    let offset = 12u32 + 16;
    out.extend_from_slice(b"cmap");
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&offset.to_be_bytes());
    out.extend_from_slice(&(cmap.len() as u32).to_be_bytes());
    out.extend_from_slice(cmap);
    out
}

#[test]
fn sec_cmap_format_4_with_many_full_segments_parses_in_time() {
    // About 262 KB: 64 encoding records point to one format 4 subtable of 32,767
    // segments, and each segment covers 65,535 codes. Without a limit on the codes,
    // that is about 1.4e11 map inserts.
    let program = program_with_cmap(&cmap_with_shared_subtable(
        64,
        &format4_full_segments(32_767),
    ));
    assert!(program.len() > 262_000);
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let parsed = TrueType::parse(&program).map(|font| font.unicode.len());
        let _ = tx.send(parsed);
    });
    let result = rx.recv_timeout(Duration::from_secs(10));
    assert!(
        result.is_ok(),
        "TrueType::parse of a 262 KB cmap did not finish within 10 s"
    );
}
