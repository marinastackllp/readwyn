// Proofs of the rules of a font file (`docs/security.md`, "Files from outside"): a font
// that the reader adds is hostile input. The reader of font files rejects it with an error.
// It does not panic, and it does not allocate from a length field without a limit.

use ryn_formats::font::{FontError, read_faces};

const FONT: &[u8] = include_bytes!("../../../ryn-ui/assets/fonts/Lexend-Regular.ttf");

/// The table records of `font`, as the places of their fields.
fn records(font: &[u8]) -> Vec<usize> {
    let tables = u16::from_be_bytes([font[4], font[5]]) as usize;
    (0..tables).map(|i| 12 + 16 * i).collect()
}

#[test]
fn a_changed_table_directory_gives_an_answer() {
    let end = 12 + 16 * records(FONT).len();
    for at in 0..end {
        for value in [0u8, 0xff] {
            let mut font = FONT.to_vec();
            font[at] = value;
            let _ = read_faces(&font);
        }
    }
}

#[test]
fn a_table_length_past_the_end_is_damaged() {
    for record in records(FONT) {
        let mut font = FONT.to_vec();
        font[record + 12..record + 16].copy_from_slice(&u32::MAX.to_be_bytes());
        assert_eq!(read_faces(&font), Err(FontError::Damaged));
    }
}

/// A table record with the tag of the record before it: a text system can read another
/// table than this reader checked.
#[test]
fn two_tables_with_one_tag_are_damaged() {
    let all = records(FONT);
    let mut font = FONT.to_vec();
    let (first, second) = (all[0], all[1]);
    let tag: [u8; 4] = font[first..first + 4].try_into().unwrap();
    font[second..second + 4].copy_from_slice(&tag);
    assert_eq!(read_faces(&font), Err(FontError::Damaged));
}

/// A collection whose faces all point at the same large table cannot make the reader
/// allocate without a limit: directories with the same tables give one face, and faces
/// that differ take at most `MAX_FACES_DATA` (96 MiB) together.
#[test]
fn the_faces_of_a_collection_have_a_limit_of_data() {
    let large = 20 * 1024 * 1024;
    let mut one = FONT.to_vec();
    one.resize(FONT.len() + large, 0);
    let tables = records(FONT);
    let count = 40usize;
    let directory = 12 + 16 * tables.len();
    let base = 12 + 4 * count + count * directory;
    let mut file = b"ttcf\0\x01\0\0".to_vec();
    file.extend_from_slice(&(count as u32).to_be_bytes());
    for k in 0..count {
        file.extend_from_slice(&((12 + 4 * count + k * directory) as u32).to_be_bytes());
    }
    // Face `k` has a table `post` from its place to the end of the file, less `k` bytes:
    // each face differs, and each holds 20 MiB.
    for k in 0..count {
        let mut dir = one[..directory].to_vec();
        for &record in &tables {
            let offset = u32::from_be_bytes(dir[record + 8..record + 12].try_into().unwrap());
            dir[record + 8..record + 12].copy_from_slice(&(offset + base as u32).to_be_bytes());
            if &dir[record..record + 4] == b"post" {
                let length = one.len() as u32 - offset - k as u32;
                dir[record + 12..record + 16].copy_from_slice(&length.to_be_bytes());
            }
        }
        file.extend_from_slice(&dir);
    }
    file.extend_from_slice(&one);
    let faces = read_faces(&file).unwrap();
    assert!(faces.len() > 1 && faces.len() < count, "{}", faces.len());
    let total: usize = faces.iter().map(|face| face.data.len()).sum();
    assert!(total <= 96 * 1024 * 1024, "{total}");

    // The same directory 40 times is one face.
    let mut same = b"ttcf\0\x01\0\0".to_vec();
    same.extend_from_slice(&(count as u32).to_be_bytes());
    for _ in 0..count {
        same.extend_from_slice(&((12 + 4 * count) as u32).to_be_bytes());
    }
    let mut face = one.clone();
    for &record in &tables {
        let offset = u32::from_be_bytes(face[record + 8..record + 12].try_into().unwrap());
        let moved = offset + (12 + 4 * count) as u32;
        face[record + 8..record + 12].copy_from_slice(&moved.to_be_bytes());
    }
    same.extend_from_slice(&face);
    assert_eq!(read_faces(&same).unwrap().len(), 1);
}
