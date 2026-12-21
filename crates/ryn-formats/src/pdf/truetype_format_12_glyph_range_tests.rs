//! A format 12 group holds 32-bit glyphs, and a glyph index has 16 bits. A code whose
//! glyph does not fit has no glyph: it must not map to the low 16 bits of its glyph.

use super::*;

/// A format 12 subtable with the groups `(first code, last code, first glyph)`.
fn format12(groups: &[(u32, u32, u32)]) -> Vec<u8> {
    let count = u32::try_from(groups.len()).unwrap();
    let mut sub = Vec::new();
    sub.extend_from_slice(&12u16.to_be_bytes());
    sub.extend_from_slice(&0u16.to_be_bytes());
    sub.extend_from_slice(&(16 + 12 * count).to_be_bytes());
    sub.extend_from_slice(&0u32.to_be_bytes());
    sub.extend_from_slice(&count.to_be_bytes());
    for &(start, end, glyph) in groups {
        sub.extend_from_slice(&start.to_be_bytes());
        sub.extend_from_slice(&end.to_be_bytes());
        sub.extend_from_slice(&glyph.to_be_bytes());
    }
    sub
}

fn map_of(groups: &[(u32, u32, u32)]) -> HashMap<u32, u16> {
    let mut budget = MAX_CMAP_CODES;
    subtable(&format12(groups), 0, &mut budget)
}

#[test]
fn a_glyph_past_16_bits_maps_to_nothing() {
    let map = map_of(&[(0x41, 0x41, 0x1_0005), (0x61, 0x62, 7)]);
    assert_eq!(map.get(&0x41), None);
    assert_eq!(map.get(&0x61), Some(&7));
    assert_eq!(map.get(&0x62), Some(&8));
}

#[test]
fn a_glyph_sum_past_u32_maps_to_nothing() {
    assert!(map_of(&[(0x41, 0x42, 0xFFFF_FFFF)]).is_empty());
}

#[test]
fn the_largest_glyph_index_still_maps() {
    let map = map_of(&[(0x50, 0x51, 0xFFFF)]);
    assert_eq!(map.get(&0x50), Some(&0xFFFF));
    assert_eq!(map.get(&0x51), None);
}
