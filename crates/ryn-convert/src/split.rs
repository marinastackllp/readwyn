//! Cuts a combo file at its `BOUNDARY` record into a standalone MOBI 6 file and a
//! standalone KF8 (AZW3) file. Nothing is converted: each file holds the records of its
//! book as they are.
//!
//! The KF8 book of a combo file uses the resource records (images, fonts) before the
//! boundary. The KF8 file gets a copy of them before its last record, and its first-image
//! field (MOBI header offset `0x6C`) names the first copy.

use crate::ConvertError;
use crate::pdb::Pdb;

const EOF: &[u8] = b"\xe9\x8e\r\n";

fn too_large() -> ConvertError {
    // Not UI text: a detail of the converter, for developers.
    ConvertError::Unsupported("the book is too large for a Palm database".into())
}

/// The Palm database of these records. The record list holds the count in a `u16` and
/// each offset in a `u32`, so a list that does not fit is refused: the KF8 file repeats
/// the resource records, and a crafted combo file can name many of them.
fn write_pdb(original: &Pdb, records: &[&[u8]]) -> Result<Vec<u8>, ConvertError> {
    let count = u16::try_from(records.len()).map_err(|_| too_large())?;
    let list = 78 + records.len() * 8 + 2;
    let body: usize = records.iter().map(|r| r.len()).sum();
    u32::try_from(list + body).map_err(|_| too_large())?;
    let mut out = original.data[..78].to_vec();
    out[72..76].copy_from_slice(&0u32.to_be_bytes());
    out[76..78].copy_from_slice(&count.to_be_bytes());
    let mut offset = list;
    for (index, record) in records.iter().enumerate() {
        out.extend_from_slice(&(offset as u32).to_be_bytes());
        out.extend_from_slice(&((index as u32) * 2).to_be_bytes());
        offset += record.len();
    }
    out.extend_from_slice(&[0, 0]);
    for record in records {
        out.extend_from_slice(record);
    }
    Ok(out)
}

/// Splits a combo file into `(MOBI 6 file, KF8 file)`.
pub fn split_combo(bytes: &[u8]) -> Result<(Vec<u8>, Vec<u8>), ConvertError> {
    let pdb = Pdb::parse(bytes)?;
    let boundary = pdb
        .boundary()
        // Not UI text: a detail of the converter, for developers.
        .ok_or_else(|| ConvertError::Unsupported("not a combo file: no BOUNDARY record".into()))?;
    let records: Vec<&[u8]> = (0..pdb.record_count())
        .map(|i| pdb.record(i).unwrap_or_default())
        .collect();
    let mobi6 = write_pdb(&pdb, &records[..boundary])?;

    let kf8_section = crate::mobi::Section::new(&pdb, boundary + 1, pdb.record_count())?;
    let resources: Vec<&[u8]> = crate::kf8::resources(&kf8_section)
        .into_iter()
        .map(|(_, r)| r)
        .collect();
    let mut kf8: Vec<Vec<u8>> = records[boundary + 1..].iter().map(|r| r.to_vec()).collect();
    let ends_with_eof = kf8.last().is_some_and(|r| r == EOF);
    let insert_at = if ends_with_eof {
        kf8.len() - 1
    } else {
        kf8.len()
    };
    for (k, r) in resources.iter().enumerate() {
        kf8.insert(insert_at + k, r.to_vec());
    }
    let record0 = kf8
        .first_mut()
        // Not UI text: a detail of the converter, for developers.
        .ok_or_else(|| ConvertError::corrupt("the KF8 book has no record 0"))?;
    if record0.len() < 0x70 {
        // Not UI text: a detail of the converter, for developers.
        return Err(ConvertError::corrupt("the KF8 record 0 is too short"));
    }
    let first = if resources.is_empty() {
        u32::MAX
    } else {
        // `insert_at` counts records of the input, whose list holds at most `u16::MAX`.
        insert_at as u32
    };
    record0[0x6C..0x70].copy_from_slice(&first.to_be_bytes());
    let kf8_refs: Vec<&[u8]> = kf8.iter().map(Vec::as_slice).collect();
    Ok((mobi6, write_pdb(&pdb, &kf8_refs)?))
}

#[cfg(test)]
#[path = "split_palm_database_limits_tests.rs"]
mod split_palm_database_limits_tests;
