use super::*;

fn format12(groups: &[(u32, u32)]) -> Vec<u8> {
    let count = u32::try_from(groups.len()).unwrap();
    let mut words = vec![12 << 16, 16 + 12 * count, 0, count];
    for &(first, last) in groups {
        words.extend([first, last, 1]);
    }
    words.into_iter().flat_map(u32::to_be_bytes).collect()
}

#[test]
fn sec_cmap_format12_maps_no_code_past_unicode() {
    let table = format12(&[(LAST_UNICODE, LAST_UNICODE + 9), (0x0100_0000, 0x0100_FFFF)]);
    let mut budget = MAX_CMAP_CODES;
    let map = subtable(&table, 0, &mut budget);
    assert_eq!(map, HashMap::from([(LAST_UNICODE, 1)]));
}

#[test]
fn sec_cmap_format12_overlapping_groups_stop_at_the_budget() {
    let table = format12(&[(0, 0xFF), (0, 0xFF), (0, 0xFF), (0x200, 0x200)]);
    let mut budget = 600;
    let map = subtable(&table, 0, &mut budget);
    assert_eq!(budget, 0);
    assert_eq!(map.len(), 0x100);
    assert_eq!(map.get(&0x41), Some(&0x42));
}
