use ryn_kindle::mbp::{self, MbpWriteError};

fn words(values: &[u32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_be_bytes()).collect()
}

/// An annotation header (`EBAR`) of the last reading at `position`, 88 bytes long.
fn ebar(position: u32) -> Vec<u8> {
    let mut c = vec![0u8; 88];
    c[0..4].copy_from_slice(b"EBAR");
    c[4..8].copy_from_slice(&1u32.to_be_bytes());
    c[12..16].copy_from_slice(b"EBVS");
    c[0x2C..0x30].copy_from_slice(&position.to_be_bytes());
    c[0x30..0x34].copy_from_slice(&2u32.to_be_bytes());
    c
}

/// The content of a `BPAR` record: the last-read position and the unique ID of the
/// annotation header of the last reading.
fn bpar(last_read: u32, header_id: u32) -> Vec<u8> {
    let mut c = words(&[0xFFFF_FFFF, last_read, 7, header_id, 0xFFFF_FFFF, 0x7F]);
    c.resize(56, 0);
    c
}

/// An `.mbp` file of these records (tag, content, unique ID), with the modification date
/// `date`: the record list, 2 zero bytes, then the records.
fn file(records: &[(&[u8; 4], Vec<u8>, u32)], date: u32) -> Vec<u8> {
    let mut out = vec![0u8; 0x4E];
    out[..8].copy_from_slice(b"Dune_PAR");
    out[0x24..0x28].copy_from_slice(&date.to_be_bytes());
    out[0x28..0x2C].copy_from_slice(&date.to_be_bytes());
    out[0x3C..0x44].copy_from_slice(b"BPARMOBI");
    out[0x44..0x48].copy_from_slice(&(records.len() as u32).to_be_bytes());
    out[0x4C..0x4E].copy_from_slice(&(records.len() as u16).to_be_bytes());
    let mut at = 0x4E + 8 * records.len() + 2;
    let mut body = Vec::new();
    for (tag, content, id) in records {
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

/// A modification date of 0 is no date: the reader then takes the time of the file.
#[test]
fn mut_a_modification_date_of_zero_is_no_date() {
    let data = file(&[(b"BPAR", bpar(500, 1), 0), (b"DATA", ebar(500), 1)], 0);
    let found = mbp::read(&data).expect("a BPAR database");
    assert_eq!(found.last_read, Some(500));
    assert_eq!(found.modified, None);
    let data = file(&[(b"BPAR", bpar(500, 1), 0), (b"DATA", ebar(500), 1)], 1);
    assert_eq!(mbp::read(&data).unwrap().modified, Some(1));
}

/// The first record must be the `BPAR` record. A file whose first record has another tag
/// is of another form and is not written, also if its content looks like a `BPAR` record.
#[test]
fn mut_a_first_record_that_is_not_bpar_is_not_written() {
    let good = file(&[(b"BPAR", bpar(500, 1), 0), (b"DATA", ebar(500), 1)], 1);
    assert!(mbp::set_last_read(&good, 900, 2).is_ok());
    let data = file(&[(b"XPAR", bpar(500, 1), 0), (b"DATA", ebar(500), 1)], 1);
    assert_eq!(
        mbp::set_last_read(&data, 900, 2),
        Err(MbpWriteError::UnknownForm)
    );
}
