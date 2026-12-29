use ryn_formats::font::{FontError, read_faces};

const FONT: &[u8] = include_bytes!("../../../ryn-ui/assets/fonts/Lexend-Regular.ttf");

fn records(font: &[u8]) -> Vec<usize> {
    let tables = u16::from_be_bytes([font[4], font[5]]) as usize;
    (0..tables).map(|i| 12 + 16 * i).collect()
}

#[test]
fn a_table_past_the_end_is_damaged() {
    for record in records(FONT) {
        for (what, field) in [("place", record + 8), ("length", record + 12)] {
            let mut font = FONT.to_vec();
            font[field..field + 4].copy_from_slice(&u32::MAX.to_be_bytes());
            let tag = String::from_utf8_lossy(&FONT[record..record + 4]);
            assert_eq!(
                read_faces(&font),
                Err(FontError::Damaged),
                "the {what} of {tag}"
            );
        }
    }
}

#[test]
fn two_tables_with_one_tag_are_damaged() {
    let all = records(FONT);
    let mut font = FONT.to_vec();
    let (first, second) = (all[0], all[1]);
    let tag: [u8; 4] = font[first..first + 4].try_into().unwrap();
    font[second..second + 4].copy_from_slice(&tag);
    assert_eq!(read_faces(&font), Err(FontError::Damaged));
}
