use super::*;

pub fn forward(mut value: u64) -> Vec<u8> {
    let mut out = vec![(value & 0x7F) as u8 | 0x80];
    value >>= 7;
    while value > 0 {
        out.insert(0, (value & 0x7F) as u8);
        value >>= 7;
    }
    out
}

/// The records of an index with one control byte. Each entry gives its name and the
/// values of each tag; every tag in `tags` must have values in every entry. A tag
/// is `(tag, values per entry, mask)`.
pub type TestEntry<'a> = (&'a str, Vec<(u8, Vec<u64>)>);

pub fn index_records(
    tags: &[(u8, u8, u8)],
    entries: &[TestEntry<'_>],
    cncx: &[&[u8]],
) -> Vec<Vec<u8>> {
    let mut tagx = b"TAGX".to_vec();
    tagx.extend_from_slice(&((12 + tags.len() * 4 + 4) as u32).to_be_bytes());
    tagx.extend_from_slice(&1u32.to_be_bytes());
    for &(tag, per, mask) in tags {
        tagx.extend_from_slice(&[tag, per, mask, 0]);
    }
    tagx.extend_from_slice(&[0, 0, 0, 1]);
    let mut header = vec![0u8; 192];
    header[..4].copy_from_slice(b"INDX");
    header[4..8].copy_from_slice(&192u32.to_be_bytes());
    header[24..28].copy_from_slice(&1u32.to_be_bytes());
    header[36..40].copy_from_slice(&(entries.len() as u32).to_be_bytes());
    header[52..56].copy_from_slice(&(cncx.len() as u32).to_be_bytes());
    header.extend_from_slice(&tagx);

    let mut body = Vec::new();
    let mut offsets = Vec::new();
    for (name, values) in entries {
        offsets.push(192 + body.len());
        body.push(name.len() as u8);
        body.extend_from_slice(name.as_bytes());
        let mut control = 0u8;
        let mut data = Vec::new();
        for &(tag, per, mask) in tags {
            let Some((_, vs)) = values.iter().find(|(t, _)| *t == tag) else {
                continue;
            };
            let count = vs.len() as u8 / per.max(1);
            if mask.count_ones() == 1 {
                control |= mask;
            } else {
                let shift = mask.trailing_zeros();
                control |= (count << shift) & mask;
            }
            for &v in vs {
                data.extend(forward(v));
            }
        }
        body.push(control);
        body.extend(data);
    }
    let mut record = vec![0u8; 192];
    record[..4].copy_from_slice(b"INDX");
    record[4..8].copy_from_slice(&192u32.to_be_bytes());
    let idxt = 192 + body.len();
    record[20..24].copy_from_slice(&(idxt as u32).to_be_bytes());
    record[24..28].copy_from_slice(&(entries.len() as u32).to_be_bytes());
    record.extend(body);
    record.extend_from_slice(b"IDXT");
    for o in offsets {
        record.extend_from_slice(&(o as u16).to_be_bytes());
    }
    let mut out = vec![header, record];
    for c in cncx {
        out.push(c.to_vec());
    }
    out
}

/// A CNCX record with these strings and the offset of each.
pub fn cncx_record(strings: &[&str]) -> (Vec<u8>, Vec<u64>) {
    let mut record = Vec::new();
    let mut offsets = Vec::new();
    for s in strings {
        offsets.push(record.len() as u64);
        record.extend(forward(s.len() as u64));
        record.extend_from_slice(s.as_bytes());
    }
    (record, offsets)
}

#[test]
fn forward_integers_end_at_the_high_bit() {
    assert_eq!(forward_int(&[0x81]), Some((1, 1)));
    assert_eq!(forward_int(&[0x01, 0x80]), Some((128, 2)));
    assert_eq!(forward_int(&forward(1_000_000)), Some((1_000_000, 3)));
    assert_eq!(forward_int(&[0x01]), None);
}

#[test]
fn reads_entries_tags_and_strings() {
    use crate::mobi::tests::record0;
    use crate::pdb::{Pdb, tests::pdb};

    let (cncx, offsets) = cncx_record(&["Chapter One", "Chapter Two"]);
    let index = index_records(
        &[(1, 1, 0x01), (3, 1, 0x02), (6, 2, 0x04)],
        &[
            ("000", vec![(1, vec![1234]), (3, vec![offsets[0]])]),
            (
                "001",
                vec![(1, vec![5678]), (3, vec![offsets[1]]), (6, vec![2, 40])],
            ),
        ],
        &[&cncx],
    );
    let mut records = vec![record0(1, 0, 0, &[], &[])];
    records.extend(index);
    let data = pdb("I", b"BOOKMOBI", &records);
    let pdb = Pdb::parse(&data).unwrap();
    let section = Section::new(&pdb, 0, pdb.record_count()).unwrap();
    let index = Index::read(&section, 1).unwrap();
    assert_eq!(index.entries.len(), 2);
    assert_eq!(index.entries[0].name_text(), "000");
    assert_eq!(index.entries[0].tag(1), Some(1234));
    assert_eq!(index.entries[0].tag(6), None);
    assert_eq!(index.entries[1].tag_values(6), &[2, 40]);
    let label = index.cncx(index.entries[1].tag(3).unwrap()).unwrap();
    assert_eq!(label, b"Chapter Two");
}

#[test]
fn a_broken_index_is_an_error() {
    use crate::mobi::tests::record0;
    use crate::pdb::{Pdb, tests::pdb};
    let records = vec![record0(1, 0, 0, &[], &[]), b"NOPE".to_vec()];
    let data = pdb("I", b"BOOKMOBI", &records);
    let pdb = Pdb::parse(&data).unwrap();
    let section = Section::new(&pdb, 0, pdb.record_count()).unwrap();
    assert!(Index::read(&section, 1).is_err());
    assert!(Index::read(&section, 7).is_err());
}
