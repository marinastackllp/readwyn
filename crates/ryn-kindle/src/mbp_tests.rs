use super::*;

/// An annotation header of the form of the Kindle's own, with `position`.
fn ebar(position: u32, kind: u32, size: usize) -> Vec<u8> {
    let mut c = vec![0u8; size];
    c[0..4].copy_from_slice(b"EBAR");
    c[4..8].copy_from_slice(&1u32.to_be_bytes());
    c[12..16].copy_from_slice(b"EBVS");
    c[0x2C..0x30].copy_from_slice(&position.to_be_bytes());
    c[0x30..0x34].copy_from_slice(&kind.to_be_bytes());
    c
}

fn text(t: &str) -> Vec<u8> {
    t.encode_utf16().flat_map(|u| u.to_be_bytes()).collect()
}

fn words(values: &[u32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_be_bytes()).collect()
}

/// An `.mbp` file of these records (tag, content, unique ID), in the layout of the
/// Kindle's files: the record list, 2 zero bytes, then the records.
pub fn file(name: &str, records: &[(&[u8; 4], Vec<u8>, u32)], date: u32) -> Vec<u8> {
    let mut out = vec![0u8; 0x4E];
    out[..name.len()].copy_from_slice(name.as_bytes());
    out[0x24..0x28].copy_from_slice(&date.to_be_bytes());
    out[0x28..0x2C].copy_from_slice(&date.to_be_bytes());
    out[0x3C..0x44].copy_from_slice(b"BPARMOBI");
    out[0x44..0x48].copy_from_slice(&(records.len() as u32).to_be_bytes());
    out[0x4C..0x4E].copy_from_slice(&(records.len() as u16).to_be_bytes());
    let mut at = 0x4E + 8 * records.len() + 2;
    let mut body = Vec::new();
    for (tag, content, id) in records.iter() {
        out.extend((at as u32).to_be_bytes());
        out.extend(id.to_be_bytes());
        body.extend(*tag);
        body.extend((content.len() as u32).to_be_bytes());
        body.extend(content);
        at += 8 + content.len();
    }
    out.extend([0, 0]);
    out.extend(body);
    out
}

/// The `BPAR` content of the Kindle's files: the last-read position and the ID of the
/// annotation header of the last reading.
pub fn bpar(last_read: u32, header_id: u32) -> Vec<u8> {
    let mut c = words(&[0xFFFF_FFFF, last_read, 7, header_id, 0xFFFF_FFFF, 0x7F]);
    c.resize(56, 0);
    c
}

/// A file with the last reading only, as the Kindle writes it for a book without
/// annotations.
pub fn last_read_only(position: u32, date: u32) -> Vec<u8> {
    file(
        "Dune_PAR",
        &[
            (b"BPAR", bpar(position, 1), 0),
            (b"DATA", ebar(position, 2, 88), 1),
        ],
        date,
    )
}

#[test]
fn the_last_read_position_and_its_date() {
    let data = last_read_only(11_958, 0x5CD3_5288);
    let mbp = read(&data).unwrap();
    assert_eq!(mbp.last_read, Some(11_958));
    assert_eq!(mbp.modified, Some(0x5CD3_5288));
    assert!(mbp.annotations.is_empty());
}

#[test]
fn highlights_and_notes_take_their_range_from_their_bkmk_records() {
    let data = file(
        "Dune_PAR",
        &[
            (b"BPAR", bpar(20_000, 9), 0),
            (b"DATA", ebar(24_000, 1, 144), 1),
            (b"DATA", text("Fear is the mind-killer."), 2),
            // A note in the form of the Kindle's user's guide: a header, an empty
            // record, the header again, an empty record, and the text.
            (b"DATA", ebar(37_118, 4, 144), 3),
            (b"DATA", Vec::new(), 4),
            (b"DATA", ebar(37_118, 4, 144), 5),
            (b"DATA", Vec::new(), 6),
            (b"DATA", text("A note."), 7),
            (b"DATA", ebar(20_000, 2, 88), 9),
            (b"BKMK", words(&[23_946, 23_970, 24_000]), 10),
            (b"BKMK", words(&[37_132, 37_272, 37_118]), 11),
            // A second record of the same position does not move it again.
            (b"BKMK", words(&[37_265, 37_272, 37_118]), 12),
            // The marker of the last reading.
            (b"BKMK", words(&[20_000, 20_000, 20_000]), 13),
        ],
        1_600_000_000,
    );
    let mbp = read(&data).unwrap();
    assert_eq!(mbp.last_read, Some(20_000));
    assert_eq!(
        mbp.annotations,
        vec![
            MbpAnnotation {
                kind: MbpKind::Highlight,
                header: 24_000,
                start: 23_946,
                end: Some(23_970),
                text: "Fear is the mind-killer.".into(),
            },
            MbpAnnotation {
                kind: MbpKind::Note,
                header: 37_118,
                start: 37_132,
                end: Some(37_272),
                text: "A note.".into(),
            },
        ]
    );
}

#[test]
fn a_damaged_or_foreign_file_reads_what_it_can() {
    assert_eq!(read(b"not an mbp file"), None);
    let mut data = last_read_only(500, 1);
    data.truncate(data.len() - 10);
    // The header record runs past the end: the last reading stays.
    assert_eq!(read(&data).unwrap().last_read, Some(500));
}

#[test]
fn the_last_read_position_changes_in_place() {
    let data = last_read_only(11_958, 0x5CD3_5288);
    let out = set_last_read(&data, 40_000, 1_790_000_000).unwrap();
    assert_eq!(out.len(), data.len());
    let mbp = read(&out).unwrap();
    assert_eq!(mbp.last_read, Some(40_000));
    assert_eq!(mbp.modified, Some(1_790_000_000));
    let changed: Vec<usize> = (0..data.len()).filter(|&i| data[i] != out[i]).collect();
    assert!(changed.iter().all(|&i| (0x28..0x2C).contains(&i)
        || (0x60 + 12..0x60 + 16).contains(&i)
        || (0xA0 + 8 + 0x2C..0xA0 + 8 + 0x30).contains(&i)));
    assert_eq!(&out[0x24..0x28], &data[0x24..0x28]);
}

#[test]
fn a_file_of_another_form_is_not_written() {
    let data = file(
        "Dune_PAR",
        &[(b"BPAR", bpar(500, 1), 0), (b"DATA", ebar(600, 2, 88), 1)],
        1,
    );
    assert_eq!(
        set_last_read(&data, 900, 2),
        Err(MbpWriteError::UnknownForm)
    );
    let data = file(
        "Dune_PAR",
        &[(b"BPAR", bpar(500, 5), 0), (b"DATA", ebar(500, 2, 88), 1)],
        1,
    );
    assert_eq!(
        set_last_read(&data, 900, 2),
        Err(MbpWriteError::UnknownForm)
    );
}
