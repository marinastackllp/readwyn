use super::*;

/// `segments` maps the codes from the first number to the second to the glyphs from 1.
fn format4(segments: &[(u16, u16)]) -> Vec<u8> {
    let count = u16::try_from(segments.len()).unwrap();
    let mut words = vec![4, 0, 0, count * 2, 0, 0, 0];
    words.extend(segments.iter().map(|(_, last)| last));
    words.push(0);
    words.extend(segments.iter().map(|(first, _)| first));
    words.extend(segments.iter().map(|(first, _)| 1u16.wrapping_sub(*first)));
    words.extend(segments.iter().map(|_| 0));
    words.into_iter().flat_map(u16::to_be_bytes).collect()
}

/// A font program whose `cmap` has one record for each index into `subtables`.
fn program(records: &[usize], subtables: &[Vec<u8>]) -> Vec<u8> {
    let mut cmap = vec![0, 0];
    cmap.extend(u16::try_from(records.len()).unwrap().to_be_bytes());
    for &record in records {
        let before: usize = subtables[..record].iter().map(Vec::len).sum();
        let offset = u32::try_from(4 + 8 * records.len() + before).unwrap();
        cmap.extend([0, 3, 0, 1]);
        cmap.extend(offset.to_be_bytes());
    }
    cmap.extend(subtables.concat());
    let mut out = vec![0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
    out.extend_from_slice(b"cmap");
    out.extend([0, 0, 0, 0, 0, 0, 0, 28]);
    out.extend(u32::try_from(cmap.len()).unwrap().to_be_bytes());
    out.extend(cmap);
    out
}

#[test]
fn sec_the_segments_of_all_format_4_subtables_share_one_budget() {
    let subtables = [format4(&[(0, 99), (0, 99)]), format4(&[(200, 499)])];
    let font = TrueType::parse_within(&program(&[0, 1], &subtables), 350).unwrap();
    let last_of_the_second = font.unicode.values().max();
    assert_eq!(last_of_the_second, Some(&char::from_u32(349).unwrap()));
}

#[test]
fn sec_a_subtable_of_many_records_is_read_once() {
    let subtables = [format4(&[(0, 99)]), format4(&[(200, 349)])];
    let records = [vec![0; 63], vec![1]].concat();
    let font = TrueType::parse_within(&program(&records, &subtables), 250).unwrap();
    assert_eq!(font.unicode.get(&150), Some(&char::from_u32(349).unwrap()));
}
