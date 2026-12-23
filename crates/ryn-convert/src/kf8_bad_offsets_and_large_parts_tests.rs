use std::collections::BTreeSet;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use super::*;
use crate::indx::tests::{TestEntry, index_records};
use crate::mobi::tests::record0;
use crate::pdb::{Pdb, tests::pdb};

const SKELETON_INDEX: u32 = 2;

/// Builds a KF8 book: record 0, one uncompressed text record, the skeleton index, the
/// fragment index (if `fragments` is not empty), and the FDST record (if given).
fn book(
    text: &[u8],
    skeletons: &[TestEntry<'_>],
    fragments: &[TestEntry<'_>],
    fdst: Option<Vec<u8>>,
) -> Vec<u8> {
    let mut fields: Vec<(usize, u32)> = vec![(0x24, 8), (0xFC, SKELETON_INDEX)];
    let mut records = vec![Vec::new(), text.to_vec()];
    records.extend(index_records(&[(1, 1, 0x01), (6, 2, 0x02)], skeletons, &[]));
    if !fragments.is_empty() {
        fields.push((0xF8, records.len() as u32));
        records.extend(index_records(&[(6, 2, 0x01)], fragments, &[]));
    }
    if let Some(fdst) = fdst {
        fields.push((0xC0, records.len() as u32));
        records.push(fdst);
    }
    records[0] = record0(1, text.len(), 1, &fields, &[]);
    pdb("KF8", b"BOOKMOBI", &records)
}

/// A link `kindle:pos:fid:0000:off:FVVVVVVVVVVVV` names offset `usize::MAX` (13 base-32
/// digits). The fragment starts at 12, so the position `12 + usize::MAX` overflows.
/// A position past the end of the address space is
/// no position.
#[test]
fn fuzz_a_link_offset_near_usize_max_has_no_position() {
    let skeleton = b"<html><body></body></html>";
    let fragment = b"<p><a href=\"kindle:pos:fid:0000:off:FVVVVVVVVVVVV\">x</a></p>";
    let mut text = skeleton.to_vec();
    text.extend_from_slice(fragment);
    let data = book(
        &text,
        &[(
            "SKEL0000000",
            vec![(1, vec![1]), (6, vec![0, skeleton.len() as u64])],
        )],
        &[("12", vec![(6, vec![0, fragment.len() as u64])])],
        None,
    );
    let pdb = Pdb::parse(&data).unwrap();
    let section = Section::new(&pdb, 0, pdb.record_count()).unwrap();
    let assembled = assemble(&section).unwrap();
    assert_eq!(assembled.parts.len(), 1);
    assert_eq!(base32("FVVVVVVVVVVVV"), Some(usize::MAX));
    assert_eq!(assembled.position(0, usize::MAX), None);
    // The whole path: the targets of the links, the anchors, and the conversion.
    let _ = parts_for_inspection(&section);
    let _ = convert(&section, &data);
}

/// The fragment index gives the insert position as the entry name, in decimal: the name
/// `18446744073709551615` is `usize::MAX`. An NCX entry or a link with offset 1 in that
/// fragment then overflows the position.
#[test]
fn fuzz_a_fragment_insert_of_usize_max_has_no_position_after_it() {
    let assembled = Assembled {
        parts: Vec::new(),
        flows: Vec::new(),
        fragments: vec![Fragment {
            insert: usize::MAX,
            length: 0,
        }],
    };
    assert_eq!(assembled.position(0, 0), Some(usize::MAX));
    assert_eq!(assembled.position(0, 1), None);
}

#[test]
fn fuzz_overlapping_fdst_flows_do_not_copy_the_text_again_and_again() {
    let text = vec![b'a'; 4096];
    let count = 4000u32;
    let mut fdst = b"FDST".to_vec();
    fdst.extend_from_slice(&12u32.to_be_bytes());
    fdst.extend_from_slice(&count.to_be_bytes());
    for _ in 0..count {
        fdst.extend_from_slice(&0u32.to_be_bytes());
        fdst.extend_from_slice(&(text.len() as u32).to_be_bytes());
    }
    let data = book(
        &text,
        &[("S", vec![(1, vec![0]), (6, vec![0, text.len() as u64])])],
        &[],
        Some(fdst),
    );
    let pdb = Pdb::parse(&data).unwrap();
    let section = Section::new(&pdb, 0, pdb.record_count()).unwrap();
    if let Ok(assembled) = assemble(&section) {
        let total: usize = assembled.flows.iter().map(Vec::len).sum();
        assert!(
            total <= text.len(),
            "the flows hold {total} bytes of a text of {} bytes",
            text.len()
        );
    }
}

/// The resources of a converted book of one part with these flows after flow 0.
fn resources_of_flows(flows: impl Iterator<Item = (usize, usize)>, text: &[u8]) -> Vec<Resource> {
    let part = text.iter().position(|&b| b == b'\n').unwrap() + 1;
    let ranges: Vec<(usize, usize)> = std::iter::once((0, part)).chain(flows).collect();
    let mut fdst = b"FDST".to_vec();
    fdst.extend_from_slice(&12u32.to_be_bytes());
    fdst.extend_from_slice(&(ranges.len() as u32).to_be_bytes());
    for (start, end) in ranges {
        fdst.extend_from_slice(&(start as u32).to_be_bytes());
        fdst.extend_from_slice(&(end as u32).to_be_bytes());
    }
    let skeletons = [("S", vec![(1, vec![0]), (6, vec![0, part as u64])])];
    let data = book(text, &skeletons, &[], Some(fdst));
    let pdb = Pdb::parse(&data).unwrap();
    let section = Section::new(&pdb, 0, pdb.record_count()).unwrap();
    convert(&section, &data).unwrap().resources
}

#[test]
fn sec_empty_flows_become_no_files() {
    let text = b"<p>Zoo</p>\np { margin: 0 }";
    let flows = (0..100_000).map(|i| if i == 1 { (11, text.len()) } else { (0, 0) });
    let paths: Vec<String> = resources_of_flows(flows, text)
        .into_iter()
        .map(|r| r.path)
        .collect();
    assert!(paths.len() < 10, "the book has {} files", paths.len());
    // A `kindle:flow` link names a flow by its number, with the empty flows counted.
    assert!(
        paths.contains(&"styles/flow0002.css".to_owned()),
        "{paths:?}"
    );
}

#[test]
fn sec_many_flows_of_one_byte_become_a_bounded_count_of_files() {
    let text = [&b"<p>Zoo</p>\n"[..], &[b' '; 100_000]].concat();
    let flows = (11..text.len()).map(|at| (at, at + 1));
    let count = resources_of_flows(flows, &text).len();
    assert!(count <= 10_000, "the book has {count} files");
}

#[test]
fn fuzz_overlapping_skeletons_do_not_copy_flow_0_again_and_again() {
    let text = vec![b'a'; 4096];
    let skeletons: Vec<TestEntry<'_>> = (0..2000)
        .map(|_| ("S", vec![(1, vec![0]), (6, vec![0, text.len() as u64])]))
        .collect();
    let data = book(&text, &skeletons, &[], None);
    let pdb = Pdb::parse(&data).unwrap();
    let section = Section::new(&pdb, 0, pdb.record_count()).unwrap();
    if let Ok(assembled) = assemble(&section) {
        let total: usize = assembled.parts.iter().map(|p| p.html.len()).sum();
        assert!(
            total <= text.len(),
            "the parts hold {total} bytes of a flow of {} bytes",
            text.len()
        );
    }
}

#[test]
fn fuzz_many_position_links_without_an_offset_do_not_stall_the_targets() {
    let html = b"kindle:pos:fid:".repeat(280_000);
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(pos_targets(&html).len());
    });
    let got = rx.recv_timeout(Duration::from_secs(10));
    assert!(
        got.is_ok(),
        "the position links of a part of 4 MB took more than 10 s"
    );
}

#[test]
fn fuzz_many_anchors_in_a_large_part_do_not_stall() {
    let html = vec![b'x'; 1 << 20];
    let positions: BTreeSet<usize> = (0..html.len()).step_by(64).collect();
    let assembled = Assembled {
        parts: vec![Part { start: 0, html }],
        flows: Vec::new(),
        fragments: Vec::new(),
    };
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let parts = anchor_parts(&assembled, &positions);
        let _ = tx.send(parts.iter().map(Vec::len).sum::<usize>());
    });
    let got = rx.recv_timeout(Duration::from_secs(10));
    assert!(
        got.is_ok(),
        "the anchors of a part of 1 MB with 16,384 targets took more than 10 s"
    );
}

#[test]
fn fuzz_a_font_size_field_does_not_reserve_gigabytes() {
    use std::io::Write;
    let font = b"\x00\x01\x00\x00 a small font";
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    z.write_all(font).unwrap();
    let data = z.finish().unwrap();
    let mut record = b"FONT".to_vec();
    record.extend_from_slice(&u32::MAX.to_be_bytes()); // the size of the font
    record.extend_from_slice(&1u32.to_be_bytes()); // the flags: compressed
    record.extend_from_slice(&24u32.to_be_bytes()); // the offset of the data
    record.extend_from_slice(&0u32.to_be_bytes()); // the length of the key
    record.extend_from_slice(&0u32.to_be_bytes()); // the offset of the key
    record.extend_from_slice(&data);
    if let Some(decoded) = decode_font(&record) {
        assert!(
            decoded.capacity() <= 1 << 24,
            "the decoder reserved {} bytes for a font of {} bytes",
            decoded.capacity(),
            decoded.len()
        );
    }
}

/// `len` bytes that start with the signature of an OpenType font (`OTTO`), so that the
/// decoder takes them for a font.
fn otto(len: usize) -> Vec<u8> {
    let mut font = b"OTTO".to_vec();
    font.resize(len, 7);
    font
}

fn font_record(font: &[u8]) -> Vec<u8> {
    use std::io::Write;
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    z.write_all(font).unwrap();
    let data = z.finish().unwrap();
    let mut record = b"FONT".to_vec();
    record.extend_from_slice(&(font.len() as u32).to_be_bytes()); // the size of the font
    record.extend_from_slice(&1u32.to_be_bytes()); // the flags: compressed
    record.extend_from_slice(&24u32.to_be_bytes()); // the offset of the data
    record.extend_from_slice(&0u32.to_be_bytes()); // the length of the key
    record.extend_from_slice(&0u32.to_be_bytes()); // the offset of the key
    record.extend_from_slice(&data);
    record
}

#[test]
fn fuzz_a_font_of_the_limit_is_kept_and_a_longer_one_is_refused() {
    let font = otto(100);
    let record = font_record(&font);
    assert_eq!(decode_font_within(&record, 100), Ok(font.clone()));
    assert!(decode_font_within(&record, 99).is_err());
    assert_eq!(decode_font(&record), Some(font));

    let mut plain = b"FONT".to_vec();
    plain.extend_from_slice(&4u32.to_be_bytes());
    plain.extend_from_slice(&0u32.to_be_bytes()); // the flags: none
    plain.extend_from_slice(&24u32.to_be_bytes());
    plain.extend_from_slice(&0u32.to_be_bytes());
    plain.extend_from_slice(&0u32.to_be_bytes());
    plain.extend_from_slice(b"OTTO");
    assert_eq!(decode_font_within(&plain, 4), Ok(b"OTTO".to_vec()));
    assert!(decode_font_within(&plain, 3).is_err());
}

#[test]
fn fuzz_flows_in_order_are_read_unchanged() {
    let skeleton = b"<html><body>x</body></html>";
    let css = b"p { margin: 0 }";
    let mut text = skeleton.to_vec();
    text.extend_from_slice(css);
    let mut fdst = b"FDST".to_vec();
    fdst.extend_from_slice(&12u32.to_be_bytes());
    fdst.extend_from_slice(&2u32.to_be_bytes());
    for (start, end) in [(0, skeleton.len()), (skeleton.len(), text.len())] {
        fdst.extend_from_slice(&(start as u32).to_be_bytes());
        fdst.extend_from_slice(&(end as u32).to_be_bytes());
    }
    let data = book(
        &text,
        &[("S", vec![(1, vec![0]), (6, vec![0, skeleton.len() as u64])])],
        &[],
        Some(fdst),
    );
    let pdb = Pdb::parse(&data).unwrap();
    let section = Section::new(&pdb, 0, pdb.record_count()).unwrap();
    let assembled = assemble(&section).unwrap();
    assert_eq!(assembled.flows, vec![skeleton.to_vec(), css.to_vec()]);
    assert_eq!(assembled.parts.len(), 1);
    assert_eq!(assembled.parts[0].html, skeleton.to_vec());
}

#[test]
fn fuzz_skeletons_in_order_assemble_and_an_overlap_is_refused() {
    let s0 = b"<html><body></body></html>";
    let f0 = b"<p>a</p>";
    let s1 = b"<html><body></body></html>";
    let f1 = b"<p>b</p>";
    let mut text = Vec::new();
    let pieces: [&[u8]; 4] = [s0, f0, s1, f1];
    for piece in pieces {
        text.extend_from_slice(piece);
    }
    let s1_start = (s0.len() + f0.len()) as u64;
    let f1_insert = (s1_start + 12).to_string();
    let in_order = book(
        &text,
        &[
            ("S0", vec![(1, vec![1]), (6, vec![0, s0.len() as u64])]),
            (
                "S1",
                vec![(1, vec![1]), (6, vec![s1_start, s1.len() as u64])],
            ),
        ],
        &[
            ("12", vec![(6, vec![0, f0.len() as u64])]),
            (f1_insert.as_str(), vec![(6, vec![0, f1.len() as u64])]),
        ],
        None,
    );
    let pdb = Pdb::parse(&in_order).unwrap();
    let section = Section::new(&pdb, 0, pdb.record_count()).unwrap();
    let assembled = assemble(&section).unwrap();
    assert_eq!(assembled.parts.len(), 2);
    assert_eq!(
        assembled.parts[0].html,
        b"<html><body><p>a</p></body></html>".to_vec()
    );
    assert_eq!(assembled.parts[1].start, s1_start as usize);
    assert_eq!(
        assembled.parts[1].html,
        b"<html><body><p>b</p></body></html>".to_vec()
    );

    // The second skeleton starts inside the fragment of the first.
    let overlap = book(
        &text,
        &[
            ("S0", vec![(1, vec![1]), (6, vec![0, s0.len() as u64])]),
            ("S1", vec![(1, vec![0]), (6, vec![s0.len() as u64 + 2, 4])]),
        ],
        &[("12", vec![(6, vec![0, f0.len() as u64])])],
        None,
    );
    let pdb = Pdb::parse(&overlap).unwrap();
    let section = Section::new(&pdb, 0, pdb.record_count()).unwrap();
    assert!(assemble(&section).is_err());
}

/// A refused compressed font gives the bytes that the decoder inflated: one byte more
/// than the limit. A refused plain font inflated nothing.
#[test]
fn fuzz_a_refused_font_gives_the_bytes_that_it_inflated() {
    let record = font_record(&otto(200));
    assert_eq!(decode_font_within(&record, 100), Err(101));
    assert_eq!(decode_font_within(b"NOTAFONT", 100), Err(0));
}

/// Builds a KF8 book whose resources, from record 2, are `resources`.
fn book_with_resources(resources: &[Vec<u8>]) -> Vec<u8> {
    let text = b"<html><body></body></html>";
    let fields: Vec<(usize, u32)> = vec![(0x24, 8), (0x6C, 2)];
    let mut records = vec![Vec::new(), text.to_vec()];
    records.extend(resources.iter().cloned());
    records[0] = record0(1, text.len(), 1, &fields, &[]);
    pdb("KF8", b"BOOKMOBI", &records)
}

/// A `FONT` record that inflates past the limit is refused, and the bytes that the
/// decoder inflated for it count against the total of the fonts of the book. Without
/// this, 300 records of 64 KB that each inflate to 1 GB make about 19 GB of inflation
/// work, because each one inflates up to the limit of one font and is then dropped.
#[test]
fn fuzz_a_refused_font_counts_against_the_total_of_the_fonts() {
    let small = otto(100);
    // Alone, the small font fits the total.
    let data = book_with_resources(&[font_record(&small)]);
    let pdb = Pdb::parse(&data).unwrap();
    let section = Section::new(&pdb, 0, pdb.record_count()).unwrap();
    let files = resource_files_within(&section, 2500);
    assert_eq!(files.len(), 1);
    assert!(matches!(&files[0], (1, ResourceFile::Font(f)) if *f == small));

    // A record that inflates to 3,000 bytes is refused after 2,501 bytes, which use up
    // the total: the small font after it is dropped too.
    let data = book_with_resources(&[font_record(&otto(3000)), font_record(&small)]);
    let pdb = Pdb::parse(&data).unwrap();
    let section = Section::new(&pdb, 0, pdb.record_count()).unwrap();
    let files = resource_files_within(&section, 2500);
    assert!(
        files.is_empty(),
        "{} fonts were kept after a refused record used up the total",
        files.len()
    );
}

/// The fragment insertion without the gap buffer: one splice into the part for each
/// fragment.
fn splice_reference(skeleton: &[u8], inserts: &[(usize, &[u8])]) -> Vec<u8> {
    let mut html = skeleton.to_vec();
    for &(at, bytes) in inserts {
        let mut at = at.min(html.len());
        if let Some(open) = html[..at].iter().rposition(|&b| b == b'<')
            && !html[open..at].contains(&b'>')
            && let Some(close) = html[at..].iter().position(|&b| b == b'>')
        {
            at += close + 1;
        }
        html.splice(at..at, bytes.iter().copied());
    }
    html
}

/// The gap buffer gives the part that one splice for each fragment gives, for fragments
/// in order, out of order, inside a tag, inside a tag without an end, and past the end.
#[test]
fn fuzz_the_part_buffer_assembles_as_splicing_does() {
    let skeleton: &[u8] = b"<html><head></head><body><div id=\"a\"></div><p></p></body></html>";
    let cases: Vec<Vec<(usize, &str)>> = vec![
        vec![(30, "<b>one</b>"), (40, "two"), (43, "<i>3</i>")],
        vec![(50, "late"), (3, "in a tag"), (0, "first"), (200, "end")],
        vec![(27, "<span>"), (27, "x"), (28, "y>")],
        vec![(64, "<unclosed"), (66, "z"), (5, "")],
        vec![(25, "a"), (25, "b"), (25, "c"), (24, "d")],
    ];
    for case in cases {
        let inserts: Vec<(usize, &[u8])> = case.iter().map(|&(at, t)| (at, t.as_bytes())).collect();
        let mut buffer = PartBuffer::new(skeleton);
        for &(at, bytes) in &inserts {
            buffer.insert(at, bytes);
        }
        assert_eq!(
            String::from_utf8_lossy(&buffer.into_html()),
            String::from_utf8_lossy(&splice_reference(skeleton, &inserts)),
            "inserts {inserts:?}"
        );
    }
}

#[test]
fn fuzz_fragments_in_order_take_linear_work() {
    let skeleton = vec![b'x'; 1 << 16];
    let mut buffer = PartBuffer::new(&skeleton);
    let mut work = 0;
    for i in 0..1000 {
        // Each fragment goes in after the previous one: 2 bytes of fragment, 64 bytes of
        // skeleton.
        work += buffer.insert(i * 66, b"<>");
    }
    assert!(
        work <= 4 * (skeleton.len() + 2000),
        "1,000 fragments in order took {work} bytes of work in a part of 64 KB"
    );
}

/// A skeleton of 1 MB without a `<` and 2,000 empty fragments that all go into its
/// middle. Each fragment scans back over half the part for a `<`: 1 GB of scanning. The
/// work of the fragments of a book is bounded, so the book is refused.
#[test]
fn fuzz_many_empty_fragments_in_a_part_without_tags_are_refused() {
    let text = vec![b'x'; 1 << 20];
    let count = 2000u64;
    let fragments: Vec<TestEntry<'_>> = (0..count)
        .map(|_| ("524288", vec![(6, vec![0, 0])]))
        .collect();
    let data = book(
        &text,
        &[(
            "SKEL0000000",
            vec![(1, vec![count]), (6, vec![0, text.len() as u64])],
        )],
        &fragments,
        None,
    );
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let pdb = Pdb::parse(&data).unwrap();
        let section = Section::new(&pdb, 0, pdb.record_count()).unwrap();
        let _ = tx.send(assemble(&section).is_err());
    });
    let refused = rx.recv_timeout(Duration::from_secs(10));
    assert_eq!(
        refused,
        Ok(true),
        "2,000 empty fragments in the middle of a part of 1 MB were not refused in 10 s"
    );
}

#[test]
fn fuzz_anchors_in_a_long_run_of_page_breaks_do_not_stall() {
    let tag = b"<mbp:pagebreak/>";
    let html = tag.repeat(65_536);
    let positions: BTreeSet<usize> = (0..html.len()).step_by(tag.len()).collect();
    let length = html.len();
    let assembled = Assembled {
        parts: vec![Part { start: 0, html }],
        flows: Vec::new(),
        fragments: Vec::new(),
    };
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let parts = anchor_parts(&assembled, &positions);
        let _ = tx.send(parts);
    });
    let parts = rx
        .recv_timeout(Duration::from_secs(10))
        .expect("the anchors of a run of 65,536 page breaks took more than 10 s");
    // Every anchor goes after the whole run, as `anchor_place` puts each one.
    assert_eq!(parts.len(), 1);
    assert!(parts[0][..length] == tag.repeat(65_536)[..]);
    assert!(parts[0][length..].starts_with(format!("<a id=\"{ANCHOR}0\"></a>").as_bytes()));
}

/// The places that `anchor_parts` shares give the same result as a place for each
/// offset: offsets in and after runs of page breaks, inside tags, and inside characters.
#[test]
fn fuzz_shared_anchor_places_equal_a_place_for_each_offset() {
    let html = "<p>é</p><mbp:pagebreak/><MBP:PAGEBREAK />ü<b>x</b><mbp:pagebreak/>ä<i>"
        .as_bytes()
        .to_vec();
    let positions: BTreeSet<usize> = (0..=html.len()).collect();
    let tags = crate::mobi6::tag_ranges(&html);
    let mut expected: std::collections::BTreeMap<usize, Vec<usize>> = Default::default();
    for &o in &positions {
        expected
            .entry(crate::mobi6::anchor_place(&html, &tags, o))
            .or_default()
            .push(o);
    }
    let mut want = Vec::new();
    let mut last = 0;
    for (place, offsets) in expected {
        want.extend_from_slice(&html[last..place.max(last)]);
        for p in offsets {
            want.extend_from_slice(format!("<a id=\"{ANCHOR}{p}\"></a>").as_bytes());
        }
        last = place.max(last);
    }
    want.extend_from_slice(&html[last..]);
    let assembled = Assembled {
        parts: vec![Part { start: 0, html }],
        flows: Vec::new(),
        fragments: Vec::new(),
    };
    let got = anchor_parts(&assembled, &positions);
    assert_eq!(
        String::from_utf8_lossy(&got[0]),
        String::from_utf8_lossy(&want)
    );
}
