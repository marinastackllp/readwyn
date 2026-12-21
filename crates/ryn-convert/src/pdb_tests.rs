use super::*;

pub fn pdb(name: &str, kind: &[u8; 8], records: &[Vec<u8>]) -> Vec<u8> {
    let mut out = vec![0u8; 78];
    out[..name.len().min(31)].copy_from_slice(&name.as_bytes()[..name.len().min(31)]);
    out[60..68].copy_from_slice(kind);
    out[76..78].copy_from_slice(&(records.len() as u16).to_be_bytes());
    let mut offset = 78 + records.len() * 8 + 2;
    for (index, record) in records.iter().enumerate() {
        out.extend_from_slice(&(offset as u32).to_be_bytes());
        out.extend_from_slice(&((index as u32) * 2).to_be_bytes());
        offset += record.len();
    }
    out.extend_from_slice(&[0, 0]);
    for record in records {
        out.extend_from_slice(record);
    }
    out
}

#[test]
fn reads_the_records_and_the_header() {
    let data = pdb(
        "A Book",
        b"BOOKMOBI",
        &[b"zero".to_vec(), b"one!!".to_vec()],
    );
    let pdb = Pdb::parse(&data).unwrap();
    assert_eq!(pdb.name, b"A Book");
    assert_eq!(&pdb.kind, b"BOOK");
    assert_eq!(&pdb.creator, b"MOBI");
    assert_eq!(pdb.record(0), Some(&b"zero"[..]));
    assert_eq!(pdb.record(1), Some(&b"one!!"[..]));
    assert_eq!(pdb.boundary(), None);
}

#[test]
fn finds_the_boundary_of_a_combo_file() {
    let mut kf8 = vec![0u8; 24];
    kf8[16..20].copy_from_slice(b"MOBI");
    let data = pdb(
        "Combo",
        b"BOOKMOBI",
        &[
            b"zero".to_vec(),
            b"BOUNDARY".to_vec(),
            kf8,
            b"BOUNDARY".to_vec(),
            b"CONT".to_vec(),
        ],
    );
    assert_eq!(Pdb::parse(&data).unwrap().boundary(), Some(1));
    // A BOUNDARY before the HD image container alone is not a combo boundary.
    let data = pdb(
        "HD",
        b"BOOKMOBI",
        &[b"zero".to_vec(), b"BOUNDARY".to_vec(), b"CONT".to_vec()],
    );
    assert_eq!(Pdb::parse(&data).unwrap().boundary(), None);
}

#[test]
fn rejects_a_broken_record_list() {
    assert!(Pdb::parse(b"short").is_err());
    let mut data = pdb("X", b"BOOKMOBI", &[b"zero".to_vec(), b"one".to_vec()]);
    // The second record starts past the end of the file.
    data[86..90].copy_from_slice(&9999u32.to_be_bytes());
    assert!(Pdb::parse(&data).is_err());
    let mut data = pdb("X", b"BOOKMOBI", &[b"zero".to_vec()]);
    data[76..78].copy_from_slice(&0u16.to_be_bytes());
    assert!(Pdb::parse(&data).is_err());
}
